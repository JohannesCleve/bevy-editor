//! The inspector: the selected entity's name, position and size, with fields
//! that edit the position

use bevy::camera::primitives::Aabb;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::input_focus::{FocusedInput, InputFocus};
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle, TextEdit};
use bevy::ui_widgets::{SelectAllOnFocus, TextInput};

use crate::selection::Selection;
use crate::theme::{AXIS_X, AXIS_Y, BACKGROUND, FIELD_BORDER, SELECTED, TEXT, TEXT_MUTED, text};

pub fn plugin(app: &mut App) {
    app.init_resource::<Editing>()
        // A field that lost focus writes its text before the rows are rebuilt.
        .add_systems(
            Update,
            (write_position, build_inspectors, show_values).chain(),
        )
        .add_systems(
            Update,
            outline_fields.run_if(resource_changed::<InputFocus>),
        );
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

/// Names the entity whose position a field edits.
#[derive(Component, FromTemplate, Clone, Copy)]
struct Edits(Entity);

/// The field being edited, if any: the one that last had the focus, until it
/// writes its text or Escape drops it.
#[derive(Resource, Default)]
struct Editing(Option<Entity>);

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

/// Writes the text of the field being edited into its entity's position once
/// the field has lost the focus, then follows the focus to the next field.
/// Text that is no number, or that the field would show anyway, writes nothing.
fn write_position(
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
                match shows {
                    Shows::X => transform.translation.x = number,
                    Shows::Y => transform.translation.y = number,
                    // Only the position has fields.
                    Shows::Name | Shows::Width | Shows::Height => {}
                }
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
    key: On<FocusedInput<KeyboardInput>>,
    mut focus: ResMut<InputFocus>,
    mut editing: ResMut<Editing>,
) {
    if !key.input.state.is_pressed() {
        return;
    }
    match key.input.logical_key {
        // `write_position` writes the text.
        Key::Enter => focus.clear(),
        // The field blurs itself on Escape, and `write_position` then finds no
        // field being edited. `show_values` puts the value back.
        Key::Escape => editing.0 = None,
        _ => {}
    }
}

/// Outlines the field with the focus in the selection colour and every other
/// field quietly.
fn outline_fields(
    focus: Res<InputFocus>,
    mut fields: Query<(Entity, &mut BorderColor), With<Edits>>,
) {
    for (field, mut border) in &mut fields {
        *border = BorderColor::all(field_border(focus.get() == Some(field)));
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
    let position = rows.position.then(|| {
        row(
            "Position",
            [("x", Shows::X), ("y", Shows::Y)],
            inspected,
            Some(rows.entity),
        )
    });
    let size = rows.size.then(|| {
        row(
            "Size",
            [("w", Shows::Width), ("h", Shows::Height)],
            inspected,
            None,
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
/// values are fields that edit `edits`, or plain text when it is `None`.
fn row(
    label: &'static str,
    [(x, x_shows), (y, y_shows)]: [(&'static str, Shows); 2],
    inspected: Inspected,
    edits: Option<Entity>,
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
fn axis(letter: &'static str, tint: Color, value: Box<dyn Scene>) -> impl Scene {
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

/// The box of a value, as a field that edits `edits` or as plain text. Both
/// put the text in the same place.
fn cell(value: String, shows: Shows, edits: Option<Entity>) -> Box<dyn Scene> {
    let cell = bsn! {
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
    };
    let Some(entity) = edits else {
        return Box::new(bsn! {
            @{cell}
            Text(value)
        });
    };
    Box::new(bsn! {
        @{cell}
        Edits(entity)
        BorderColor::all(field_border(false))
        BackgroundColor(BACKGROUND)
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
    })
}

/// `value` with at most two decimals and no trailing zeros, never `-0`.
fn number(value: f32) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0" } else { text }.to_string()
}

#[cfg(test)]
mod tests {
    use super::{Aabb, Vec3, number, parse_number, size};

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
        let rectangle =
            Aabb::from_min_max(Vec3::new(-80.0, -60.0, 0.0), Vec3::new(80.0, 60.0, 0.0));
        assert_eq!(size(&rectangle, Vec3::ONE).to_array(), [160.0, 120.0]);
        assert_eq!(
            size(&rectangle, Vec3::new(1.5, -0.5, 1.0)).to_array(),
            [240.0, 60.0]
        );
    }
}
