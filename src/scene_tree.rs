//! The scene tree: a list of the edited scene's entities by name

use bevy::prelude::*;

use crate::scene::SceneRoot;

const TEXT: Color = Color::srgb(0.86, 0.87, 0.9);

pub fn plugin(app: &mut App) {
    app.add_systems(Update, list_scene);
}

/// Marks a UI node that lists the edited scene. This module owns its children.
#[derive(Component, Default, Clone)]
pub struct SceneTree;

/// One line of the list: how deep the entity sits, and its name.
type Row = (usize, String);

/// Rebuilds each `SceneTree`'s rows when the scene's rows change.
fn list_scene(
    mut commands: Commands,
    roots: Query<Entity, With<SceneRoot>>,
    entities: Query<(Option<&Name>, Option<&Children>)>,
    trees: Query<Entity, With<SceneTree>>,
    added: Query<(), Added<SceneTree>>,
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
        let scenes: Vec<_> = rows.iter().map(|(depth, name)| row(*depth, name)).collect();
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
    rows.push((depth, name.map_or("(unnamed)", Name::as_str).to_string()));
    for &child in children.into_iter().flatten() {
        walk(child, depth + 1, entities, rows);
    }
}

/// One line of the list, indented 16 logical pixels per level.
fn row(depth: usize, name: &str) -> impl Scene {
    bsn! {
        Node {
            padding: UiRect::left(px(16.0 * depth as f32)),
        }
        Text(name)
        TextFont {
            font_size: px(14.0),
        }
        TextColor(TEXT)
    }
}
