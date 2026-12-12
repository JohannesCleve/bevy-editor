//! The inspector: the selected entity's name and position

use bevy::prelude::*;

use crate::selection::Selection;
use crate::theme::{AXIS_X, AXIS_Y, TEXT, TEXT_MUTED};

pub fn plugin(app: &mut App) {
    app.add_systems(Update, inspect_selection);
}

/// Marks a UI node that shows the selected entity. This module owns its children.
#[derive(Component, Default, Clone)]
pub struct Inspector;

/// What an inspector shows about the selected entity.
#[derive(PartialEq)]
struct Shown {
    name: String,
    position: Option<Vec2>,
}

/// Rebuilds each `Inspector`'s children when what it shows changes.
fn inspect_selection(
    mut commands: Commands,
    selection: Res<Selection>,
    entities: Query<(Option<&Name>, Option<&Transform>)>,
    inspectors: Query<Entity, With<Inspector>>,
    added: Query<(), Added<Inspector>>,
    mut last: Local<Option<Shown>>,
) {
    let shown = selection
        .0
        .and_then(|entity| entities.get(entity).ok())
        .map(|(name, transform)| Shown {
            name: name.map_or("(unnamed)", Name::as_str).to_string(),
            position: transform.map(|t| t.translation.truncate()),
        });
    if shown == *last && added.is_empty() {
        return;
    }
    for inspector in &inspectors {
        commands
            .entity(inspector)
            .despawn_children()
            .queue_spawn_related_scenes::<Children>(contents(shown.as_ref()));
    }
    *last = shown;
}

/// The inspector's children for what it shows.
fn contents(shown: Option<&Shown>) -> Box<dyn SceneList> {
    let Some(shown) = shown else {
        return Box::new(bsn_list! {
            @text("Nothing selected", 14.0, TEXT_MUTED)
        });
    };
    let name = shown.name.clone();
    let position = shown.position.map(|p| {
        bsn_list! {
            Node {
                justify_content: JustifyContent::SpaceBetween,
            }
            Children [
                @text("Position", 14.0, TEXT_MUTED)
                --
                Node {
                    column_gap: px(16),
                }
                Children [ @axis("x", p.x, AXIS_X) -- @axis("y", p.y, AXIS_Y) ]
            ]
        }
    });
    Box::new(bsn_list! {
        @text(name, 16.0, TEXT)
        --
        {position}
    })
}

/// One value with its axis letter in front, as in `x -200`.
fn axis(letter: &'static str, value: f32, tint: Color) -> impl Scene {
    let value = number(value);
    bsn! {
        Node {
            column_gap: px(6),
        }
        Children [ @text(letter, 14.0, tint) -- @text(value, 14.0, TEXT) ]
    }
}

/// A line of text in the editor's font.
fn text(text: impl Into<String>, size: f32, color: Color) -> impl Scene {
    let text = text.into();
    bsn! {
        Text(text)
        TextFont {
            font_size: px(size),
        }
        TextColor(color)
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
    use super::number;

    #[test]
    fn numbers_show_at_most_two_decimals() {
        assert_eq!(number(-200.0), "-200");
        assert_eq!(number(100.0), "100");
        assert_eq!(number(12.5), "12.5");
        assert_eq!(number(0.333_333), "0.33");
        assert_eq!(number(-0.001), "0");
    }
}
