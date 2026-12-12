//! The scene tree: a list of the current scene's entities by name, each renamed
//! in place by a double-click or by Enter, and moved by dragging its row above,
//! below or onto another

use std::ops::Range;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::input_focus::{AutoFocus, FocusedInput, InputFocus};
use bevy::picking::events::PointerState;
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui_widgets::{SelectAllOnFocus, TextInput};
use bevy::window::PrimaryWindow;

use crate::scene::Scenes;
use crate::selection::Selection;
use crate::theme::{BACKGROUND, DRAG_THRESHOLD, SELECTED, TEXT};

pub fn plugin(app: &mut App) {
    app.init_resource::<Renaming>()
        .init_resource::<Listed>()
        .init_resource::<Dragging>()
        .add_observer(clear_on_click)
        .add_observer(rename_on_enter)
        .add_observer(drop_row)
        .add_systems(Startup, drop_line.spawn())
        // A field that lost focus gives up its text before the rows are rebuilt.
        .add_systems(Update, (end_on_blur, list_scene).chain())
        .add_systems(Update, highlight_rows.run_if(resource_changed::<Selection>))
        .add_systems(Update, show_drop.run_if(resource_changed::<Dragging>));
}

/// Marks a UI node that lists the current scene. This module owns its children.
#[derive(Component, Default, Clone)]
pub struct SceneTree;

/// Names the scene entity that a row of the list stands for.
#[derive(Component, FromTemplate, Clone, Copy)]
struct RowFor(Entity);

/// The scene entity whose row shows a field to rename it, if any.
#[derive(Resource, Default)]
struct Renaming(Option<Entity>);

/// Names the scene entity that a field renames.
#[derive(Component, FromTemplate, Clone, Copy)]
struct RenameField(Entity);

/// One line of the list: how deep the entity sits, which entity it is, its name,
/// and whether it is being renamed.
#[derive(PartialEq)]
struct Row {
    depth: usize,
    entity: Entity,
    name: String,
    renaming: bool,
}

/// The rows of the current scene as the trees list them, top to bottom.
#[derive(Resource, Default)]
struct Listed(Vec<Row>);

/// The row being dragged, once its press has moved far enough to drag.
#[derive(Resource, Default, PartialEq)]
struct Dragging(Option<Drag>);

/// A dragged row: the entity it stands for and, while the pointer is over a row
/// where that entity can land, the row's entity and the place in it.
#[derive(Clone, Copy, PartialEq)]
struct Drag {
    entity: Entity,
    aim: Option<(Entity, Place)>,
}

/// Where a drop on a row puts the dragged entity.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    /// Beside the row's entity, just before it.
    Above,
    /// Beside the row's entity, just after it, or first inside it when rows sit
    /// under it.
    Below,
    /// Inside the row's entity, after its children.
    On,
}

/// Marks the line that shows where a dragged row would land.
#[derive(Component, Default, Clone)]
struct DropLine;

/// Rebuilds each `SceneTree`'s rows when the current scene's rows change.
fn list_scene(
    mut commands: Commands,
    scenes: Res<Scenes>,
    entities: Query<(Option<&Name>, Option<&Children>)>,
    trees: Query<Entity, With<SceneTree>>,
    added: Query<(), Added<SceneTree>>,
    selection: Res<Selection>,
    renaming: Res<Renaming>,
    mut listed: ResMut<Listed>,
) {
    let mut rows = Vec::new();
    if let Some(root) = scenes.current() {
        walk(root, 0, &entities, renaming.0, &mut rows);
    }
    if rows == listed.0 && added.is_empty() {
        return;
    }
    for tree in &trees {
        let scenes: Vec<_> = rows
            .iter()
            .map(|r| row(r, selection.0 == Some(r.entity)))
            .collect();
        commands
            .entity(tree)
            .despawn_children()
            .queue_spawn_related_scenes::<Children>(scenes);
    }
    listed.0 = rows;
}

/// Adds the rows for `entity` and everything below it, depth first.
fn walk(
    entity: Entity,
    depth: usize,
    entities: &Query<(Option<&Name>, Option<&Children>)>,
    renaming: Option<Entity>,
    rows: &mut Vec<Row>,
) {
    let Ok((name, children)) = entities.get(entity) else {
        return;
    };
    rows.push(Row {
        depth,
        entity,
        name: name.map_or("(unnamed)", Name::as_str).to_string(),
        renaming: renaming == Some(entity),
    });
    for &child in children.into_iter().flatten() {
        walk(child, depth + 1, entities, renaming, rows);
    }
}

/// One line of the list. The row being renamed holds a field in place of its
/// name.
fn row(row: &Row, selected: bool) -> impl Scene {
    let entity = row.entity;
    let name = row.name.clone();
    let indent = indent(row.depth);
    let content: Box<dyn Scene> = if row.renaming {
        Box::new(bsn! {
            Node {
                padding: UiRect::left(px(indent)),
            }
            Children [ @rename_field(entity, name) ]
        })
    } else {
        Box::new(bsn! {
            Node {
                padding: UiRect::new(px(4.0 + indent), px(4), px(4), px(4)),
            }
            Text(name)
            TextFont {
                font_size: px(14.0),
            }
            TextColor(TEXT)
        })
    };
    bsn! {
        RowFor(entity)
        Node {
            border_radius: BorderRadius::all(px(4)),
        }
        row_background(selected)
        row_outline(false)
        @{content}
        on(select_row)
        on(drag_row)
        on(aim_at_row)
        on(leave_row)
    }
}

/// How far right a row's name moves for an entity `depth` levels below the
/// root: 16 logical pixels per level.
fn indent(depth: usize) -> f32 {
    16.0 * depth as f32
}

/// The line that shows where a dragged row would land, hidden until then. It
/// floats above the panels and lets the pointer through.
fn drop_line() -> impl Scene {
    bsn! {
        DropLine
        Node {
            position_type: PositionType::Absolute,
            display: Display::None,
            height: px(2),
        }
        BackgroundColor(SELECTED)
        GlobalZIndex(1)
        Pickable::IGNORE
    }
}

/// A field that renames `entity`, focused and holding `name` all selected.
/// Its border and padding put its text where the row's name sat.
fn rename_field(entity: Entity, name: String) -> impl Scene {
    bsn! {
        RenameField(entity)
        Node {
            flex_grow: 1.0,
            border: UiRect::all(px(1)),
            padding: UiRect::all(px(3)),
            border_radius: BorderRadius::all(px(4)),
        }
        BorderColor::all(SELECTED)
        BackgroundColor(BACKGROUND)
        TextInput
        EditableText::new(name)
        TextLayout::no_wrap()
        TextFont {
            font_size: px(14.0),
        }
        TextColor(TEXT)
        TextCursorStyle {
            color: TEXT,
            selection_color: SELECTED,
        }
        SelectAllOnFocus
        // Without a tab index, a click inside the field would take its focus away.
        TabIndex(0)
        AutoFocus
        on(end_on_key)
    }
}

/// The one place that decides a row's background.
fn row_background(selected: bool) -> BackgroundColor {
    BackgroundColor(if selected { SELECTED } else { Color::NONE })
}

/// The one place that decides a row's outline, which shows while a drop would
/// put the dragged entity on the row.
fn row_outline(on: bool) -> Outline {
    Outline::new(px(1), px(0), if on { SELECTED } else { Color::NONE })
}

/// Selects the entity of a row that the primary button clicks, and starts
/// renaming it on a double-click. A press that dragged its row is no click.
fn select_row(
    mut click: On<PointerClick>,
    rows: Query<&RowFor>,
    dragging: Res<Dragging>,
    mut selection: ResMut<Selection>,
    mut renaming: ResMut<Renaming>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    if let Ok(&RowFor(entity)) = rows.get(click.event_target()) {
        // Bevy sends the click before `drop_row` ends the drag.
        if dragging.0.is_none() {
            selection.0 = Some(entity);
            // Again on the row being renamed, this leaves the rows as they are.
            if click.count == 2 {
                renaming.0 = Some(entity);
            }
        }
        // Otherwise the click reaches the tree, which would clear the selection.
        click.propagate(false);
    }
}

/// Starts dragging a row and selects its entity once the primary button's press
/// on it has moved `DRAG_THRESHOLD`. The root's row stays put, and so does a row
/// being renamed, where a drag selects text.
fn drag_row(
    drag: On<PointerDrag>,
    rows: Query<&RowFor>,
    scenes: Res<Scenes>,
    renaming: Res<Renaming>,
    mut selection: ResMut<Selection>,
    mut dragging: ResMut<Dragging>,
) {
    if drag.button != PointerButton::Primary
        || dragging.0.is_some()
        || drag.distance.length() < DRAG_THRESHOLD
    {
        return;
    }
    if let Ok(&RowFor(entity)) = rows.get(drag.event_target())
        && scenes.current() != Some(entity)
        && renaming.0 != Some(entity)
    {
        selection.0 = Some(entity);
        dragging.0 = Some(Drag { entity, aim: None });
    }
}

/// Aims the dragged row at the row under the pointer, at the place the pointer's
/// height in it picks. A row where the dragged entity cannot land takes no aim.
fn aim_at_row(
    over: On<PointerDragOver>,
    rows: Query<&RowFor>,
    scenes: Res<Scenes>,
    listed: Res<Listed>,
    mut dragging: ResMut<Dragging>,
) {
    if over.button == PointerButton::Primary
        && let Some(drag) = dragging.0
        && let Ok(&RowFor(target)) = rows.get(over.event_target())
    {
        // The UI backend measures from -0.5 at a node's top to 0.5 at its bottom.
        let height = over.hit.position.map_or(0.0, |p| p.y);
        let place = place(height, scenes.current() == Some(target));
        let aim = destination(&listed.0, drag.entity, target, place).map(|_| (target, place));
        dragging.set_if_neq(Dragging(Some(Drag { aim, ..drag })));
    }
}

/// Takes the dragged row's aim off a row that the pointer leaves.
fn leave_row(leave: On<PointerDragLeave>, rows: Query<&RowFor>, mut dragging: ResMut<Dragging>) {
    if let Some(drag) = dragging.0
        && let Ok(&RowFor(target)) = rows.get(leave.event_target())
        && drag.aim.is_some_and(|(aimed, _)| aimed == target)
    {
        dragging.0 = Some(Drag { aim: None, ..drag });
    }
}

/// Moves a dragged entity to where its row aims when the primary button lets go,
/// wherever the pointer is then. An entity that changes parent keeps its place
/// on screen.
fn drop_row(
    end: On<PointerDragEnd>,
    mut dragging: ResMut<Dragging>,
    listed: Res<Listed>,
    parents: Query<&ChildOf>,
    globals: Query<&GlobalTransform>,
    mut transforms: Query<&mut Transform>,
    mut commands: Commands,
) {
    // Every drag's end comes here once for each entity on its way up, and the
    // row may be gone. Only the first time finds a drag to take.
    if end.button != PointerButton::Primary || dragging.0.is_none() {
        return;
    }
    let Some(Drag {
        entity,
        aim: Some((target, place)),
    }) = dragging.0.take()
    else {
        return;
    };
    let Some((parent, index)) = destination(&listed.0, entity, target, place) else {
        return;
    };
    if parents.get(entity).map(ChildOf::parent).ok() != Some(parent)
        && let Ok(global) = globals.get(entity)
        && let Ok(parent_global) = globals.get(parent)
        && let Ok(mut transform) = transforms.get_mut(entity)
    {
        *transform = global.reparented_to(parent_global);
    }
    commands.entity(parent).insert_children(index, &[entity]);
}

/// The place in a row for the pointer at `height`, from -0.5 at the row's top to
/// 0.5 at its bottom: above in the top quarter, below in the bottom quarter and
/// on it between. The `root`'s row is all on, since nothing sits beside the root.
fn place(height: f32, root: bool) -> Place {
    if root {
        Place::On
    } else if height < -0.25 {
        Place::Above
    } else if height > 0.25 {
        Place::Below
    } else {
        Place::On
    }
}

/// Where a drop at `place` of `target`'s row puts `dragged`, given the rows of
/// its scene: the parent it lands under and its index among that parent's other
/// children, which is where `insert_children` puts a child whether it had that
/// parent or not. None where it cannot land: at itself or anything inside it,
/// and beside the root.
fn destination(
    rows: &[Row],
    dragged: Entity,
    target: Entity,
    place: Place,
) -> Option<(Entity, usize)> {
    let at = |entity| rows.iter().position(|row| row.entity == entity);
    let (from, to) = (at(dragged)?, at(target)?);
    if subtree(rows, from).contains(&to) {
        return None;
    }
    // The entities one level inside the entity in row `parent`, but the dragged one.
    let others = |parent: usize| -> Vec<Entity> {
        subtree(rows, parent)
            .map(|i| &rows[i])
            .filter(|row| row.depth == rows[parent].depth + 1 && row.entity != dragged)
            .map(|row| row.entity)
            .collect()
    };
    let beside = |after: usize| {
        // The nearest row above that sits one level up is the parent's.
        let parent = rows[..to]
            .iter()
            .rposition(|row| row.depth + 1 == rows[to].depth)?;
        let index = others(parent).iter().position(|&entity| entity == target)? + after;
        Some((rows[parent].entity, index))
    };
    match place {
        Place::Above => beside(0),
        // The line below a row with rows under it is the top of the first of them.
        Place::Below if subtree(rows, to).len() > 1 => Some((target, 0)),
        Place::Below => beside(1),
        Place::On => Some((target, others(to).len())),
    }
}

/// The rows of the entity in row `index` and of everything inside it.
fn subtree(rows: &[Row], index: usize) -> Range<usize> {
    let inside = rows[index + 1..]
        .iter()
        .take_while(|row| row.depth > rows[index].depth)
        .count();
    index..index + 1 + inside
}

/// Starts renaming the selected entity when Enter reaches the window. It gets
/// there when no field has the focus, since every field stops Enter.
fn rename_on_enter(
    key: On<FocusedInput<KeyboardInput>>,
    windows: Query<(), With<PrimaryWindow>>,
    selection: Res<Selection>,
    mut renaming: ResMut<Renaming>,
) {
    if windows.contains(key.event_target())
        && key.input.state.is_pressed()
        && !key.input.repeat
        && key.input.logical_key == Key::Enter
        && let Some(entity) = selection.0
    {
        renaming.0 = Some(entity);
    }
}

/// Ends a rename on Enter, keeping the typed name, or on Escape, dropping it.
fn end_on_key(
    mut key: On<FocusedInput<KeyboardInput>>,
    mut focus: ResMut<InputFocus>,
    mut renaming: ResMut<Renaming>,
) {
    if !key.input.state.is_pressed() {
        return;
    }
    match key.input.logical_key {
        // `end_on_blur` keeps the name. Like every field, this one keeps Enter
        // from the window, which renames the selection.
        Key::Enter => {
            focus.clear();
            key.propagate(false);
        }
        // The field blurs itself on Escape, and `end_on_blur` then finds no rename.
        Key::Escape => renaming.0 = None,
        _ => {}
    }
}

/// Ends the rename whose field has lost focus and gives its entity the typed
/// name, once no pointer button is held. The entity may be gone by then.
fn end_on_blur(
    focus: Res<InputFocus>,
    pointers: Res<PointerState>,
    mut renaming: ResMut<Renaming>,
    fields: Query<(Entity, &RenameField, &EditableText)>,
    mut names: Query<&mut Name>,
) {
    // A press elsewhere blurs the field. Renaming then would rebuild the rows or
    // tabs under the pointer, and the release would click nothing.
    if pointers
        .pointer_buttons
        .values()
        .any(|button| !button.pressing.is_empty())
    {
        return;
    }
    for (field, &RenameField(entity), text) in &fields {
        if renaming.0 != Some(entity) || focus.get() == Some(field) {
            continue;
        }
        renaming.0 = None;
        if let Some(name) = new_name(&text.value().to_string())
            && let Ok(mut old) = names.get_mut(entity)
        {
            old.set(name.to_string());
        }
    }
}

/// The name that a rename keeps for the typed `text`: the text trimmed, or none
/// when nothing is left.
fn new_name(text: &str) -> Option<&str> {
    let name = text.trim();
    (!name.is_empty()).then_some(name)
}

/// Clears the selection when the primary button clicks a tree's empty area.
fn clear_on_click(
    click: On<PointerClick>,
    trees: Query<(), With<SceneTree>>,
    mut selection: ResMut<Selection>,
) {
    if click.button == PointerButton::Primary && trees.contains(click.event_target()) {
        selection.0 = None;
    }
}

/// Highlights the selected row and no other.
fn highlight_rows(selection: Res<Selection>, mut rows: Query<(&RowFor, &mut BackgroundColor)>) {
    for (RowFor(entity), mut background) in &mut rows {
        *background = row_background(selection.0 == Some(*entity));
    }
}

/// Outlines the row that a dragged row aims on, or puts the drop line on the top
/// or bottom edge of the row it aims above or below, from where the row's text
/// starts to its right end.
fn show_drop(
    dragging: Res<Dragging>,
    listed: Res<Listed>,
    mut rows: Query<(&RowFor, &UiGlobalTransform, &ComputedNode, &mut Outline)>,
    mut line: Single<&mut Node, With<DropLine>>,
) {
    let aim = dragging.0.and_then(|drag| drag.aim);
    for (&RowFor(entity), .., mut outline) in &mut rows {
        *outline = row_outline(aim == Some((entity, Place::On)));
    }
    let edge = aim.and_then(|(target, place)| {
        let depth = listed.0.iter().find(|row| row.entity == target)?.depth;
        let (_, transform, node, _) = rows.iter().find(|(row, ..)| row.0 == target)?;
        let scale = node.inverse_scale_factor();
        let size = node.size() * scale;
        let top_left = transform.translation * scale - size / 2.0;
        // The same inset as the text in `row`.
        let start = 4.0 + indent(depth);
        let y = match place {
            Place::Above => top_left.y,
            Place::Below => top_left.y + size.y,
            Place::On => return None,
        };
        Some((top_left.x + start, y, size.x - start))
    });
    match edge {
        Some((x, y, width)) => {
            line.display = Display::Flex;
            line.left = px(x);
            // The line's 2 pixels straddle the edge.
            line.top = px(y - 1.0);
            line.width = px(width);
        }
        None => line.display = Display::None,
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::SystemState;
    use bevy::prelude::*;

    use super::{Place, destination, new_name, place, walk};

    #[test]
    fn a_rename_keeps_the_trimmed_text_unless_nothing_is_left() {
        assert_eq!(new_name("Ball"), Some("Ball"));
        assert_eq!(new_name("  Big Ball \t"), Some("Big Ball"));
        assert_eq!(new_name(""), None);
        assert_eq!(new_name("   "), None);
    }

    #[test]
    fn a_row_is_above_in_its_top_quarter_below_in_its_bottom_quarter_on_between() {
        assert_eq!(place(-0.5, false), Place::Above);
        assert_eq!(place(-0.26, false), Place::Above);
        assert_eq!(place(-0.25, false), Place::On);
        assert_eq!(place(0.0, false), Place::On);
        assert_eq!(place(0.25, false), Place::On);
        assert_eq!(place(0.26, false), Place::Below);
        assert_eq!(place(0.5, false), Place::Below);
    }

    #[test]
    fn the_root_row_is_on_all_over() {
        for height in [-0.5, -0.3, 0.0, 0.3, 0.5] {
            assert_eq!(place(height, true), Place::On);
        }
    }

    /// A scene like the sample, with a Dot inside the Circle.
    fn scene() -> (World, Entity) {
        let mut world = World::new();
        let root = world
            .spawn((
                Name::new("Scene"),
                children![
                    (Name::new("Circle"), children![Name::new("Dot")]),
                    Name::new("Rectangle"),
                    Name::new("Triangle"),
                ],
            ))
            .id();
        (world, root)
    }

    /// The entity named `name`.
    fn named(world: &mut World, name: &str) -> Entity {
        let mut names = world.query::<(Entity, &Name)>();
        let (entity, _) = names
            .iter(world)
            .find(|(_, n)| n.as_str() == name)
            .expect(name);
        entity
    }

    /// The rows of the scene, as `list_scene` lists them.
    fn rows(world: &mut World, root: Entity) -> Vec<super::Row> {
        let mut state = SystemState::<Query<(Option<&Name>, Option<&Children>)>>::new(world);
        let entities = state.get(world).expect("query");
        let mut rows = Vec::new();
        walk(root, 0, &entities, None, &mut rows);
        rows
    }

    /// The rows' names, indented two spaces per level.
    fn outline(world: &mut World, root: Entity) -> Vec<String> {
        rows(world, root)
            .iter()
            .map(|row| format!("{}{}", "  ".repeat(row.depth), row.name))
            .collect()
    }

    /// Drops the entity named `dragged` at `place` of the row named `target` as
    /// `drop_row` does, and returns the outline after. None where it cannot land.
    fn drop(dragged: &str, place: Place, target: &str) -> Option<Vec<String>> {
        let (mut world, root) = scene();
        let rows = rows(&mut world, root);
        let dragged = named(&mut world, dragged);
        let target = named(&mut world, target);
        let (parent, index) = destination(&rows, dragged, target, place)?;
        world.entity_mut(parent).insert_children(index, &[dragged]);
        Some(outline(&mut world, root))
    }

    #[test]
    fn a_drop_within_a_parent_moves_up_or_down() {
        use Place::*;
        let one_up = drop("Triangle", Above, "Rectangle");
        assert_eq!(
            one_up.unwrap(),
            ["Scene", "  Circle", "    Dot", "  Triangle", "  Rectangle"]
        );
        let one_down = drop("Circle", Below, "Rectangle");
        assert_eq!(
            one_down.unwrap(),
            ["Scene", "  Rectangle", "  Circle", "    Dot", "  Triangle"]
        );
        let to_first = drop("Triangle", Above, "Circle");
        assert_eq!(
            to_first.unwrap(),
            ["Scene", "  Triangle", "  Circle", "    Dot", "  Rectangle"]
        );
        let to_last = drop("Circle", Below, "Triangle");
        assert_eq!(
            to_last.unwrap(),
            ["Scene", "  Rectangle", "  Triangle", "  Circle", "    Dot"]
        );
    }

    #[test]
    fn a_drop_at_its_own_place_changes_nothing() {
        use Place::*;
        let unchanged = ["Scene", "  Circle", "    Dot", "  Rectangle", "  Triangle"];
        assert_eq!(drop("Rectangle", Above, "Triangle").unwrap(), unchanged);
        assert_eq!(drop("Triangle", Below, "Rectangle").unwrap(), unchanged);
        assert_eq!(drop("Dot", Below, "Circle").unwrap(), unchanged);
    }

    #[test]
    fn a_drop_below_a_row_with_rows_under_it_moves_first_inside_it() {
        use Place::*;
        let first = drop("Rectangle", Below, "Circle");
        assert_eq!(
            first.unwrap(),
            [
                "Scene",
                "  Circle",
                "    Rectangle",
                "    Dot",
                "  Triangle"
            ]
        );
    }

    #[test]
    fn a_drop_beside_another_level_moves_there() {
        use Place::*;
        let into = drop("Triangle", Above, "Dot");
        assert_eq!(
            into.unwrap(),
            [
                "Scene",
                "  Circle",
                "    Triangle",
                "    Dot",
                "  Rectangle"
            ]
        );
        let out = drop("Dot", Below, "Rectangle");
        assert_eq!(
            out.unwrap(),
            ["Scene", "  Circle", "  Rectangle", "  Dot", "  Triangle"]
        );
    }

    #[test]
    fn a_drop_on_a_row_moves_after_its_children() {
        use Place::*;
        let grouped = drop("Triangle", On, "Circle");
        assert_eq!(
            grouped.unwrap(),
            [
                "Scene",
                "  Circle",
                "    Dot",
                "    Triangle",
                "  Rectangle"
            ]
        );
        let ungrouped = drop("Dot", On, "Scene");
        assert_eq!(
            ungrouped.unwrap(),
            ["Scene", "  Circle", "  Rectangle", "  Triangle", "  Dot"]
        );
        let last = drop("Circle", On, "Scene");
        assert_eq!(
            last.unwrap(),
            ["Scene", "  Rectangle", "  Triangle", "  Circle", "    Dot"]
        );
        let unchanged = ["Scene", "  Circle", "    Dot", "  Rectangle", "  Triangle"];
        assert_eq!(drop("Dot", On, "Circle").unwrap(), unchanged);
    }

    #[test]
    fn nothing_lands_at_itself_inside_itself_or_beside_the_root() {
        use Place::*;
        for place in [Above, Below, On] {
            assert_eq!(drop("Circle", place, "Circle"), None);
            assert_eq!(drop("Circle", place, "Dot"), None);
            assert_eq!(drop("Scene", place, "Circle"), None);
        }
        assert_eq!(drop("Triangle", Above, "Scene"), None);
    }
}
