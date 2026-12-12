//! The inspector: the selected entity's name, position and size

use bevy::camera::primitives::Aabb;
use bevy::prelude::*;

use crate::selection::Selection;
use crate::theme::{AXIS_X, AXIS_Y, TEXT, TEXT_MUTED, text};

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (build_inspectors, show_values).chain());
}

/// Marks a UI node that shows the selected entity. This module owns its children.
#[derive(Component, Default, Clone)]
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
/// text differs.
fn show_values(
    selection: Res<Selection>,
    entities: Query<Inspected>,
    mut texts: Query<(&Shows, &mut Text)>,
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
}

/// The text of one value of the selected entity.
fn value(shows: Shows, (name, transform, aabb): Inspected) -> String {
    let transform = transform.copied().unwrap_or_default();
    let size = aabb.map_or(Vec2::ZERO, |aabb| size(aabb, transform.scale));
    match shows {
        Shows::Name => name.map_or("(unnamed)", Name::as_str).to_string(),
        Shows::X => number(transform.translation.x),
        Shows::Y => number(transform.translation.y),
        Shows::Width => number(size.x),
        Shows::Height => number(size.y),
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
    let position = rows
        .position
        .then(|| row("Position", [("x", Shows::X), ("y", Shows::Y)], inspected));
    let size = rows.size.then(|| {
        row(
            "Size",
            [("w", Shows::Width), ("h", Shows::Height)],
            inspected,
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

/// A label with two values on the right, as in `Position  x -200  y 0`.
fn row(
    label: &'static str,
    [(x, x_shows), (y, y_shows)]: [(&'static str, Shows); 2],
    inspected: Inspected,
) -> impl SceneList {
    let x_value = value(x_shows, inspected);
    let y_value = value(y_shows, inspected);
    bsn_list! {
        Node {
            justify_content: JustifyContent::SpaceBetween,
        }
        Children [
            @text(label, 14.0, TEXT_MUTED)
            --
            Node {
                column_gap: px(16),
            }
            Children [
                @axis(x, x_value, x_shows, AXIS_X)
                --
                @axis(y, y_value, y_shows, AXIS_Y)
            ]
        ]
    }
}

/// The width and height of a bounding box under `scale`, ignoring rotation.
fn size(aabb: &Aabb, scale: Vec3) -> Vec2 {
    2.0 * aabb.half_extents.truncate() * scale.truncate().abs()
}

/// One value with its axis letter in front, as in `x -200`.
fn axis(letter: &'static str, value: String, shows: Shows, tint: Color) -> impl Scene {
    bsn! {
        Node {
            column_gap: px(6),
        }
        Children [
            @text(letter, 14.0, tint)
            --
            @text(value, 14.0, TEXT)
            shows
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
    use super::{Aabb, Vec3, number, size};

    #[test]
    fn numbers_show_at_most_two_decimals() {
        assert_eq!(number(-200.0), "-200");
        assert_eq!(number(100.0), "100");
        assert_eq!(number(12.5), "12.5");
        assert_eq!(number(0.333_333), "0.33");
        assert_eq!(number(-0.001), "0");
    }

    #[test]
    fn size_is_the_box_under_the_absolute_scale() {
        let rectangle =
            Aabb::from_min_max(Vec3::new(-80.0, -60.0, 0.0), Vec3::new(80.0, 60.0, 0.0));
        assert_eq!(size(&rectangle, Vec3::ONE).to_array(), [160.0, 120.0]);
        assert_eq!(
            size(&rectangle, Vec3::new(1.5, -0.5, 1.0)).to_array(),
            [240.0, 60.0]
        );
    }
}
