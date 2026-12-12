//! The scene tree: a list of the current scene's entities by name, each renamed
//! in place by a double-click or by Enter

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
use crate::theme::{BACKGROUND, SELECTED, TEXT};

pub fn plugin(app: &mut App) {
    app.init_resource::<Renaming>()
        .add_observer(clear_on_click)
        .add_observer(rename_on_enter)
        // A field that lost focus gives up its text before the rows are rebuilt.
        .add_systems(Update, (end_on_blur, list_scene).chain())
        .add_systems(Update, highlight_rows.run_if(resource_changed::<Selection>));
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

/// Rebuilds each `SceneTree`'s rows when the current scene's rows change.
fn list_scene(
    mut commands: Commands,
    scenes: Res<Scenes>,
    entities: Query<(Option<&Name>, Option<&Children>)>,
    trees: Query<Entity, With<SceneTree>>,
    added: Query<(), Added<SceneTree>>,
    selection: Res<Selection>,
    renaming: Res<Renaming>,
    mut last: Local<Vec<Row>>,
) {
    let mut rows = Vec::new();
    if let Some(root) = scenes.current() {
        walk(root, 0, &entities, renaming.0, &mut rows);
    }
    if rows == *last && added.is_empty() {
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
    *last = rows;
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

/// One line of the list, indented 16 logical pixels per level. The row being
/// renamed holds a field in place of its name.
fn row(row: &Row, selected: bool) -> impl Scene {
    let entity = row.entity;
    let name = row.name.clone();
    let indent = 16.0 * row.depth as f32;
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
        @{content}
        on(select_row)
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

/// Selects the entity of a row that the primary button clicks, and starts
/// renaming it on a double-click.
fn select_row(
    mut click: On<PointerClick>,
    rows: Query<&RowFor>,
    mut selection: ResMut<Selection>,
    mut renaming: ResMut<Renaming>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    if let Ok(&RowFor(entity)) = rows.get(click.event_target()) {
        selection.0 = Some(entity);
        // Again on the row being renamed, this leaves the rows as they are.
        if click.count == 2 {
            renaming.0 = Some(entity);
        }
        // Otherwise the click reaches the tree, which would clear the selection.
        click.propagate(false);
    }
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

#[cfg(test)]
mod tests {
    use super::new_name;

    #[test]
    fn a_rename_keeps_the_trimmed_text_unless_nothing_is_left() {
        assert_eq!(new_name("Ball"), Some("Ball"));
        assert_eq!(new_name("  Big Ball \t"), Some("Big Ball"));
        assert_eq!(new_name(""), None);
        assert_eq!(new_name("   "), None);
    }
}
