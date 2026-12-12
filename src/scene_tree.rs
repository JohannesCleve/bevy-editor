//! The scene tree: a list of the edited scene's entities by name

use bevy::prelude::*;

use crate::scene::SceneRoot;
use crate::selection::Selection;

const TEXT: Color = Color::srgb(0.86, 0.87, 0.9);
const SELECTED: Color = Color::srgb(0.24, 0.38, 0.62);

pub fn plugin(app: &mut App) {
    app.add_observer(clear_on_click)
        .add_systems(Update, list_scene)
        .add_systems(Update, highlight_rows.run_if(resource_changed::<Selection>));
}

/// Marks a UI node that lists the edited scene. This module owns its children.
#[derive(Component, Default, Clone)]
pub struct SceneTree;

/// Names the scene entity that a row of the list stands for.
#[derive(Component, FromTemplate, Clone, Copy)]
struct RowFor(Entity);

/// One line of the list: how deep the entity sits, which entity it is, and its name.
#[derive(PartialEq)]
struct Row {
    depth: usize,
    entity: Entity,
    name: String,
}

/// Rebuilds each `SceneTree`'s rows when the scene's rows change.
fn list_scene(
    mut commands: Commands,
    roots: Query<Entity, With<SceneRoot>>,
    entities: Query<(Option<&Name>, Option<&Children>)>,
    trees: Query<Entity, With<SceneTree>>,
    added: Query<(), Added<SceneTree>>,
    selection: Res<Selection>,
    mut last: Local<Vec<Row>>,
) {
    let mut rows = Vec::new();
    for root in &roots {
        walk(root, 0, &entities, &mut rows);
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
    rows: &mut Vec<Row>,
) {
    let Ok((name, children)) = entities.get(entity) else {
        return;
    };
    rows.push(Row {
        depth,
        entity,
        name: name.map_or("(unnamed)", Name::as_str).to_string(),
    });
    for &child in children.into_iter().flatten() {
        walk(child, depth + 1, entities, rows);
    }
}

/// One line of the list, indented 16 logical pixels per level.
fn row(row: &Row, selected: bool) -> impl Scene {
    let entity = row.entity;
    let name = row.name.clone();
    let indent = 4.0 + 16.0 * row.depth as f32;
    bsn! {
        RowFor(entity)
        Node {
            padding: UiRect::new(px(indent), px(4), px(4), px(4)),
            border_radius: BorderRadius::all(px(4)),
        }
        row_background(selected)
        Text(name)
        TextFont {
            font_size: px(14.0),
        }
        TextColor(TEXT)
        on(select_row)
    }
}

/// The one place that decides a row's background.
fn row_background(selected: bool) -> BackgroundColor {
    BackgroundColor(if selected { SELECTED } else { Color::NONE })
}

/// Selects the entity of a row that the primary button clicks.
fn select_row(mut click: On<PointerClick>, rows: Query<&RowFor>, mut selection: ResMut<Selection>) {
    if click.button != PointerButton::Primary {
        return;
    }
    if let Ok(RowFor(entity)) = rows.get(click.event_target()) {
        selection.0 = Some(*entity);
        // Otherwise the click reaches the tree, which would clear the selection.
        click.propagate(false);
    }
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
