//! The inspector: the selected entity's name, position and size, with fields
//! that edit the position and size, by typing or by dragging

use bevy::camera::primitives::Aabb;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::tab_navigation::{TabGroup, TabIndex, TabNavigationPlugin};
use bevy::input_focus::{FocusCause, FocusedInput, InputFocus};
use bevy::picking::hover::HoverMap;
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle, TextEdit};
use bevy::ui_widgets::{SelectAllOnFocus, TextInput};
use bevy::window::{CursorIcon, PrimaryWindow, SystemCursorIcon};

use crate::selection::Selection;
use crate::theme::{AXIS_X, AXIS_Y, BACKGROUND, FIELD_BORDER, SELECTED, TEXT, TEXT_MUTED, text};

pub fn plugin(app: &mut App) {
    app.add_plugins(TabNavigationPlugin)
        .init_resource::<Editing>()
        .init_resource::<Dragging>()
        // A field that lost focus writes its text before the rows are rebuilt.
        .add_systems(Update, (write_value, build_inspectors, show_values).chain())
        .add_systems(
            Update,
            outline_fields
                .run_if(resource_changed::<InputFocus>.or_eager(resource_changed::<Dragging>)),
        )
        .add_systems(Update, show_drag_cursor);
}

/// How far in logical pixels a press must move before it drags a number.
const DRAG_THRESHOLD: f32 = 3.0;

/// Marks a UI node that shows the selected entity. This module owns its children.
/// Tab moves between its fields in reading order.
#[derive(Component, Default, Clone)]
#[require(TabGroup)]
pub struct Inspector;

/// Which entity an inspector shows and which rows it has for it.
#[derive(PartialEq, Clone, Copy)]
struct Rows {
    entity: Entity,
    position: bool,
    size: bool,
}

/// Marks a node whose text shows one value of the selected entity.
#[derive(Component, Default, Clone, Copy)]
enum Shows {
    // `bsn!` starts every component from its default.
    #[default]
    Name,
    X,
    Y,
    Width,
    Height,
}

/// Names the entity whose value a field edits.
#[derive(Component, FromTemplate, Clone, Copy)]
struct Edits(Entity);

/// The field being edited, if any: the one that last had the focus, until it
/// writes its text or Escape drops it.
#[derive(Resource, Default)]
struct Editing(Option<Entity>);

/// Marks the node that holds a field. It takes the pointer while its field has
/// no focus.
#[derive(Component, Default, Clone)]
struct Holder;

/// The press on a field without the focus, if any, which drags its number.
#[derive(Resource, Default)]
struct Dragging(Option<Press>);

impl Dragging {
    /// The field being dragged, once its press has moved far enough to drag.
    fn field(&self) -> Option<Entity> {
        let press = self.0.as_ref()?;
        press.from.map(|_| press.field)
    }
}

/// A press on a field: the field, what it edits, the value when the press began,
/// and how far right of the press the drag began, once it has.
struct Press {
    field: Entity,
    shows: Shows,
    entity: Entity,
    start: f32,
    from: Option<f32>,
}

/// What the inspector reads from the selected entity.
type Inspected<'a> = (Option<&'a Name>, Option<&'a Transform>, Option<&'a Aabb>);

/// Rebuilds each `Inspector`'s children when its rows change: another entity is
/// selected, or the selected one gains or loses a row.
fn build_inspectors(
    mut commands: Commands,
    selection: Res<Selection>,
    entities: Query<Inspected>,
    inspectors: Query<Entity, With<Inspector>>,
    added: Query<(), Added<Inspector>>,
    mut last: Local<Option<Rows>>,
) {
    let selected = selection.0.and_then(|entity| {
        let inspected @ (_, transform, aabb) = entities.get(entity).ok()?;
        let rows = Rows {
            entity,
            position: transform.is_some(),
            size: aabb.is_some(),
        };
        Some((rows, inspected))
    });
    let rows = selected.map(|(rows, _)| rows);
    if rows == *last && added.is_empty() {
        return;
    }
    for inspector in &inspectors {
        commands
            .entity(inspector)
            .despawn_children()
            .queue_spawn_related_scenes::<Children>(contents(selected));
    }
    *last = rows;
}

/// Writes the selected entity's values into the nodes that show them, where the
/// text differs. A field with the focus keeps what is typed.
fn show_values(
    selection: Res<Selection>,
    focus: Res<InputFocus>,
    entities: Query<Inspected>,
    mut texts: Query<(&Shows, &mut Text)>,
    mut fields: Query<(Entity, &Shows, &mut EditableText)>,
) {
    let Some(inspected) = selection.0.and_then(|entity| entities.get(entity).ok()) else {
        return;
    };
    for (&shows, mut text) in &mut texts {
        let value = value(shows, inspected);
        if text.0 != value {
            text.0 = value;
        }
    }
    for (field, &shows, mut text) in &mut fields {
        let value = value(shows, inspected);
        if focus.get() != Some(field) && text.value() != value.as_str() {
            text.queue_edit(TextEdit::SelectAll);
            text.queue_edit(TextEdit::Insert(value.into()));
        }
    }
}

/// Writes the text of the field being edited into its entity's transform once
/// the field has lost the focus, then follows the focus to the next field.
/// Text that is no number, or that the field would show anyway, writes nothing.
fn write_value(
    focus: Res<InputFocus>,
    mut editing: ResMut<Editing>,
    fields: Query<(&Shows, &Edits, &EditableText)>,
    mut entities: Query<(Option<&Name>, &mut Transform, Option<&Aabb>)>,
) {
    if let Some(field) = editing.0
        && focus.get() != Some(field)
    {
        editing.0 = None;
        // The entity is gone when its scene was closed.
        if let Ok((&shows, &Edits(entity), text)) = fields.get(field)
            && let Ok((name, mut transform, aabb)) = entities.get_mut(entity)
        {
            let text = text.value().to_string();
            if text != value(shows, (name, Some(&transform), aabb))
                && let Some(number) = parse_number(&text)
            {
                set_value(shows, number, &mut transform, aabb);
            }
        }
    }
    if let Some(field) = focus.get()
        && fields.contains(field)
    {
        editing.0 = Some(field);
    }
}

/// Leaves a field on Enter, keeping its text, or on Escape, dropping it.
fn leave_on_key(
    mut key: On<FocusedInput<KeyboardInput>>,
    mut focus: ResMut<InputFocus>,
    mut editing: ResMut<Editing>,
) {
    if !key.input.state.is_pressed() {
        return;
    }
    match key.input.logical_key {
        // `write_value` writes the text. Enter must not reach the window, which
        // would rename the selection.
        Key::Enter => {
            focus.clear();
            key.propagate(false);
        }
        // The field blurs itself on Escape, and `write_value` then finds no
        // field being edited. `show_values` puts the value back.
        Key::Escape => editing.0 = None,
        _ => {}
    }
}

/// Starts a press of the primary button on a field without the focus. The press
/// takes the focus from any other field, which writes that field.
fn press_number(
    press: On<PointerPress>,
    holders: Query<&Children>,
    fields: Query<(&Shows, &Edits)>,
    entities: Query<(&Transform, Option<&Aabb>)>,
    mut dragging: ResMut<Dragging>,
) {
    if press.button != PointerButton::Primary {
        return;
    }
    if let Some(&field) = holders
        .get(press.event_target())
        .ok()
        .and_then(|c| c.first())
        && let Ok((&shows, &Edits(entity))) = fields.get(field)
        && let Ok((&transform, aabb)) = entities.get(entity)
    {
        let start = amount(shows, transform, aabb);
        dragging.0 = Some(Press {
            field,
            shows,
            entity,
            start,
            from: None,
        });
    }
}

/// Sets the pressed field's value from how far the press has moved.
fn drag_number(
    drag: On<PointerDrag>,
    mut dragging: ResMut<Dragging>,
    mut entities: Query<(&mut Transform, Option<&Aabb>)>,
) {
    if drag.button != PointerButton::Primary {
        return;
    }
    let Some(press) = dragging.0.as_mut() else {
        return;
    };
    let Some((from, number)) = dragged(press.shows, press.start, press.from, drag.distance) else {
        return;
    };
    press.from = Some(from);
    if let Ok((mut transform, aabb)) = entities.get_mut(press.entity) {
        set_value(press.shows, number, &mut transform, aabb);
    }
}

/// Gives a pressed field the focus, with its text all selected, when the press
/// ends on it without having dragged.
fn click_number(
    click: On<PointerClick>,
    mut dragging: ResMut<Dragging>,
    mut focus: ResMut<InputFocus>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    if let Some(Press {
        field, from: None, ..
    }) = dragging.0.take()
    {
        // Unlike `Pressed`, this cause selects the text at once.
        focus.set(field, FocusCause::Navigated);
    }
}

/// Ends a drag wherever the pointer lets go. Bevy sends the click first.
fn end_drag(end: On<PointerDragEnd>, mut dragging: ResMut<Dragging>) {
    if end.button == PointerButton::Primary {
        dragging.0 = None;
    }
}

/// Outlines the field with the focus, or the one being dragged, in the
/// selection colour and every other field quietly. Only the field with the
/// focus takes the pointer. Any other passes it to its holder, which drags it.
fn outline_fields(
    focus: Res<InputFocus>,
    dragging: Res<Dragging>,
    mut fields: Query<(Entity, &mut BorderColor, &mut Pickable), With<Edits>>,
) {
    let dragged = dragging.field();
    for (field, mut border, mut pickable) in &mut fields {
        let focused = focus.get() == Some(field);
        let lit = focused || dragged == Some(field);
        border.set_if_neq(BorderColor::all(field_border(lit)));
        pickable.set_if_neq(if focused {
            Pickable::default()
        } else {
            Pickable::IGNORE
        });
    }
}

/// Shows the left-right arrow while a pointer is over a number it can drag, or
/// is dragging one. A field with the focus takes the pointer itself, so its
/// holder is under no pointer then.
fn show_drag_cursor(
    hover_map: Res<HoverMap>,
    dragging: Res<Dragging>,
    holders: Query<(), With<Holder>>,
    window: Single<Entity, With<PrimaryWindow>>,
    mut commands: Commands,
    mut shown: Local<bool>,
) {
    let over = hover_map
        .values()
        .any(|hits| hits.keys().any(|&hit| holders.contains(hit)));
    let show = over || dragging.field().is_some();
    if show == *shown {
        return;
    }
    *shown = show;
    let mut window = commands.entity(*window);
    if show {
        window.insert(CursorIcon::from(SystemCursorIcon::EwResize));
    } else {
        // Without the component the window shows its default cursor.
        window.remove::<CursorIcon>();
    }
}

/// The one place that decides a field's border.
fn field_border(focused: bool) -> Color {
    if focused { SELECTED } else { FIELD_BORDER }
}

/// The number in `text`, with a comma or a point as the decimal mark. None for
/// anything that is not a finite number.
fn parse_number(text: &str) -> Option<f32> {
    text.trim()
        .replace(',', ".")
        .parse::<f32>()
        .ok()
        .filter(|number| number.is_finite())
}

/// The text of one value of the selected entity.
fn value(shows: Shows, (name, transform, aabb): Inspected) -> String {
    match shows {
        Shows::Name => name.map_or("(unnamed)", Name::as_str).to_string(),
        _ => number(amount(shows, transform.copied().unwrap_or_default(), aabb)),
    }
}

/// One number of an entity with the bounding box `aabb`. The name has none.
fn amount(shows: Shows, transform: Transform, aabb: Option<&Aabb>) -> f32 {
    let size = aabb.map_or(Vec2::ZERO, |aabb| size(aabb, transform.scale));
    match shows {
        Shows::X => transform.translation.x,
        Shows::Y => transform.translation.y,
        Shows::Width => size.x,
        Shows::Height => size.y,
        Shows::Name => 0.0,
    }
}

/// The value of a number dragged from `start` by a press that has moved
/// `distance` logical pixels, one unit per pixel to the right, and how far right
/// of the press the drag began. The drag begins once the press has moved
/// `DRAG_THRESHOLD`, at `from` if it already has. None while the press is still
/// a click. A size stops at zero.
fn dragged(shows: Shows, start: f32, from: Option<f32>, distance: Vec2) -> Option<(f32, f32)> {
    let from = from.or((distance.length() >= DRAG_THRESHOLD).then_some(distance.x))?;
    let number = start + (distance.x - from).round();
    let number = match shows {
        Shows::Width | Shows::Height => number.max(0.0),
        _ => number,
    };
    Some((from, number))
}

/// Sets one value of an entity with the bounding box `aabb` to `number`. A size
/// sets the scale that gives the box that size, keeping the scale's sign.
fn set_value(shows: Shows, number: f32, transform: &mut Transform, aabb: Option<&Aabb>) {
    let extent = aabb.map_or(Vec2::ZERO, |aabb| size(aabb, Vec3::ONE));
    match shows {
        Shows::X => transform.translation.x = number,
        Shows::Y => transform.translation.y = number,
        Shows::Width => scale_to(&mut transform.scale.x, extent.x, number),
        Shows::Height => scale_to(&mut transform.scale.y, extent.y, number),
        // The name has no field.
        Shows::Name => {}
    }
}

/// Sets `scale` so that `extent` under it measures `size`, keeping its sign. A
/// negative size, or an extent that no scale can stretch, leaves it alone.
fn scale_to(scale: &mut f32, extent: f32, size: f32) {
    if size >= 0.0 && extent > 0.0 {
        *scale = (size / extent).copysign(*scale);
    }
}

/// The inspector's children for the rows of the selected entity, holding its
/// values.
fn contents(selected: Option<(Rows, Inspected)>) -> Box<dyn SceneList> {
    let Some((rows, inspected)) = selected else {
        return Box::new(bsn_list! {
            @text("Nothing selected", 14.0, TEXT_MUTED)
        });
    };
    let name = value(Shows::Name, inspected);
    let position = rows.position.then(|| {
        row(
            "Position",
            [("x", Shows::X), ("y", Shows::Y)],
            inspected,
            rows.entity,
        )
    });
    let size = rows.size.then(|| {
        row(
            "Size",
            [("w", Shows::Width), ("h", Shows::Height)],
            inspected,
            rows.entity,
        )
    });
    Box::new(bsn_list! {
        @text(name, 16.0, TEXT)
        Shows::Name
        --
        {position}
        --
        {size}
    })
}

/// A label with two values on the right, as in `Position  x -200  y 0`. The
/// values are fields that edit `edits`.
fn row(
    label: &'static str,
    [(x, x_shows), (y, y_shows)]: [(&'static str, Shows); 2],
    inspected: Inspected,
    edits: Entity,
) -> impl SceneList {
    let x_value = value(x_shows, inspected);
    let y_value = value(y_shows, inspected);
    bsn_list! {
        Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
        }
        Children [
            @text(label, 14.0, TEXT_MUTED)
            --
            Node {
                column_gap: px(16),
            }
            Children [
                @axis(x, AXIS_X, cell(x_value, x_shows, edits))
                --
                @axis(y, AXIS_Y, cell(y_value, y_shows, edits))
            ]
        ]
    }
}

/// The width and height of a bounding box under `scale`, ignoring rotation.
fn size(aabb: &Aabb, scale: Vec3) -> Vec2 {
    2.0 * aabb.half_extents.truncate() * scale.truncate().abs()
}

/// One value with its axis letter in front, as in `x -200`. The letter's fixed
/// width lines up the values of the rows.
fn axis(letter: &'static str, tint: Color, value: impl Scene) -> impl Scene {
    bsn! {
        Node {
            column_gap: px(6),
            align_items: AlignItems::Center,
        }
        Children [
            @text(letter, 14.0, tint)
            Node {
                width: px(10),
            }
            --
            @{value}
        ]
    }
}

/// The field of a value, which edits `edits`, in a holder that drags its number
/// while it has no focus.
fn cell(value: String, shows: Shows, edits: Entity) -> impl Scene {
    bsn! {
        Node
        Holder
        on(press_number)
        on(drag_number)
        on(click_number)
        on(end_drag)
        Children [
            Node {
                // Wide enough for `-1234.56`.
                width: px(80),
                border: UiRect::all(px(1)),
                padding: UiRect::axes(px(5), px(3)),
                border_radius: BorderRadius::all(px(4)),
            }
            shows
            TextFont {
                font_size: px(14.0),
            }
            TextColor(TEXT)
            Edits(edits)
            BorderColor::all(field_border(false))
            BackgroundColor(BACKGROUND)
            Pickable::IGNORE
            TextInput
            EditableText::new(value)
            TextLayout::no_wrap()
            TextCursorStyle {
                color: TEXT,
                selection_color: SELECTED,
            }
            SelectAllOnFocus
            // Without a tab index, a click inside the field would take its focus away.
            TabIndex(0)
            on(leave_on_key)
        ]
    }
}

/// `value` with at most two decimals and no trailing zeros, never `-0`.
fn number(value: f32) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0" } else { text }.to_string()
}

#[cfg(test)]
mod tests {
    use super::{
        Aabb, Shows, Transform, Vec2, Vec3, dragged, number, parse_number, set_value, size,
    };

    /// The value of `shows` dragged from `start` through each point of `path`,
    /// given as the distance to the right of the press, as `drag_number` steps
    /// through them. None while the press is still a click.
    fn drag(shows: Shows, start: f32, path: &[f32]) -> Option<f32> {
        let mut from = None;
        let mut value = None;
        for &x in path {
            if let Some((began, number)) = dragged(shows, start, from, Vec2::new(x, 0.0)) {
                from = Some(began);
                value = Some(number);
            }
        }
        value
    }

    #[test]
    fn a_press_that_moves_less_than_three_pixels_is_a_click() {
        assert_eq!(drag(Shows::X, -200.0, &[1.0, 2.0, -2.9]), None);
        assert_eq!(drag(Shows::X, -200.0, &[2.0, 3.0]), Some(-200.0));
        assert_eq!(dragged(Shows::X, -200.0, None, Vec2::new(2.0, 2.0)), None);
    }

    #[test]
    fn a_drag_counts_from_where_it_began_without_a_jump() {
        assert_eq!(drag(Shows::X, -200.0, &[3.0, 4.0]), Some(-199.0));
        assert_eq!(drag(Shows::X, -200.0, &[3.0, 53.0]), Some(-150.0));
        assert_eq!(drag(Shows::X, -200.0, &[-3.0, -123.0]), Some(-320.0));
        // Begun on a diagonal, the drag counts only the move to the right.
        let begun = dragged(Shows::Y, 0.0, None, Vec2::new(2.0, 2.5));
        assert_eq!(begun, Some((2.0, 0.0)));
        let later = dragged(Shows::Y, 0.0, Some(2.0), Vec2::new(12.0, 40.0));
        assert_eq!(later, Some((2.0, 10.0)));
    }

    #[test]
    fn a_drag_adds_whole_pixels_and_keeps_the_fraction() {
        assert_eq!(drag(Shows::X, 12.25, &[3.0, 13.4]), Some(22.25));
        assert_eq!(drag(Shows::X, 12.25, &[3.0, 13.6]), Some(23.25));
    }

    #[test]
    fn a_dragged_size_stops_at_zero_and_comes_back() {
        assert_eq!(drag(Shows::Width, 160.0, &[-3.0, -300.0]), Some(0.0));
        assert_eq!(
            drag(Shows::Height, 160.0, &[-3.0, -300.0, -103.0]),
            Some(60.0)
        );
        assert_eq!(drag(Shows::X, 160.0, &[-3.0, -300.0]), Some(-137.0));
    }

    #[test]
    fn numbers_show_at_most_two_decimals() {
        assert_eq!(number(-200.0), "-200");
        assert_eq!(number(100.0), "100");
        assert_eq!(number(12.5), "12.5");
        assert_eq!(number(0.333_333), "0.33");
        assert_eq!(number(-0.001), "0");
    }

    #[test]
    fn a_number_takes_a_comma_or_a_point_and_must_be_finite() {
        assert_eq!(parse_number("-300"), Some(-300.0));
        assert_eq!(parse_number(" 12.5\t"), Some(12.5));
        assert_eq!(parse_number("12,5"), Some(12.5));
        assert_eq!(parse_number("-0,25"), Some(-0.25));
        for rejected in ["", "  ", "abc", "12a", "1,2,3", "inf", "-infinity", "NaN"] {
            assert_eq!(parse_number(rejected), None, "{rejected:?}");
        }
    }

    #[test]
    fn size_is_the_box_under_the_absolute_scale() {
        assert_eq!(size(&rectangle(), Vec3::ONE).to_array(), [160.0, 120.0]);
        assert_eq!(
            size(&rectangle(), Vec3::new(1.5, -0.5, 1.0)).to_array(),
            [240.0, 60.0]
        );
    }

    /// The Rectangle's box: 160 wide and 120 high.
    fn rectangle() -> Aabb {
        Aabb::from_min_max(Vec3::new(-80.0, -60.0, 0.0), Vec3::new(80.0, 60.0, 0.0))
    }

    /// The transform after setting `shows` to `number` on `transform`.
    fn set(shows: Shows, number: f32, mut transform: Transform, aabb: &Aabb) -> Transform {
        set_value(shows, number, &mut transform, Some(aabb));
        transform
    }

    #[test]
    fn a_size_sets_the_scale_that_gives_the_box_that_size() {
        let wider = set(Shows::Width, 240.0, Transform::default(), &rectangle());
        assert_eq!(wider.scale, Vec3::new(1.5, 1.0, 1.0));
        let flatter = set(Shows::Height, 60.0, Transform::default(), &rectangle());
        assert_eq!(flatter.scale, Vec3::new(1.0, 0.5, 1.0));
        let gone = set(Shows::Width, 0.0, Transform::default(), &rectangle());
        assert_eq!(gone.scale, Vec3::new(0.0, 1.0, 1.0));
    }

    #[test]
    fn a_size_keeps_a_flipped_scale_flipped() {
        let flipped = Transform::from_scale(Vec3::new(-1.0, 1.0, 1.0));
        let wider = set(Shows::Width, 320.0, flipped, &rectangle());
        assert_eq!(wider.scale, Vec3::new(-2.0, 1.0, 1.0));
    }

    #[test]
    fn a_negative_size_or_a_flat_box_changes_nothing() {
        let scaled = Transform::from_scale(Vec3::new(1.25, 0.75, 1.0));
        assert_eq!(set(Shows::Width, -50.0, scaled, &rectangle()), scaled);
        assert_eq!(set(Shows::Height, -0.5, scaled, &rectangle()), scaled);
        let line = Aabb::from_min_max(Vec3::new(-80.0, 0.0, 0.0), Vec3::new(80.0, 0.0, 0.0));
        assert_eq!(set(Shows::Height, 40.0, scaled, &line), scaled);
        let point = Aabb::from_min_max(Vec3::ZERO, Vec3::ZERO);
        assert_eq!(set(Shows::Width, 40.0, scaled, &point), scaled);
    }

    #[test]
    fn a_position_sets_the_translation_and_nothing_else() {
        let transform = Transform::from_xyz(1.0, 2.0, 3.0).with_scale(Vec3::new(1.5, 0.5, 1.0));
        let moved = set(Shows::X, -300.0, transform, &rectangle());
        assert_eq!(
            moved,
            transform.with_translation(Vec3::new(-300.0, 2.0, 3.0))
        );
        let moved = set(Shows::Y, 50.0, transform, &rectangle());
        assert_eq!(moved, transform.with_translation(Vec3::new(1.0, 50.0, 3.0)));
    }
}
