//! The editor's colours, text and feel, in one place so every panel agrees

use bevy::prelude::*;

/// How far in logical pixels a press must move before it drags.
pub const DRAG_THRESHOLD: f32 = 3.0;

/// Shows in the gaps between the panels.
pub const BACKGROUND: Color = Color::srgb(0.08, 0.08, 0.09);
/// The bar along the top of the window.
pub const BAR: Color = Color::srgb(0.2, 0.21, 0.24);
/// The bar along the top of a panel, with the panel's name.
pub const PANEL_BAR: Color = Color::srgb(0.19, 0.2, 0.23);
/// The docks and the bottom panel.
pub const DOCK: Color = Color::srgb(0.16, 0.17, 0.2);
/// Behind the edited scene.
pub const VIEWPORT: Color = Color::srgb(0.11, 0.12, 0.14);
/// Text on a dock.
pub const TEXT: Color = Color::srgb(0.86, 0.87, 0.9);
/// Text that labels or explains, quieter than `TEXT`.
pub const TEXT_MUTED: Color = Color::srgb(0.55, 0.57, 0.62);
/// The letter of an x value.
pub const AXIS_X: Color = Color::srgb(0.94, 0.47, 0.47);
/// The letter of a y value.
pub const AXIS_Y: Color = Color::srgb(0.53, 0.83, 0.47);
/// The border of a field without the focus.
pub const FIELD_BORDER: Color = Color::srgb(0.27, 0.28, 0.32);
/// Behind the selected row of a list.
pub const SELECTED: Color = Color::srgb(0.24, 0.38, 0.62);
/// Over the rows of the item that a dragged row would land inside: `SELECTED`,
/// see-through.
pub const DROP_SHADE: Color = Color::srgba(0.24, 0.38, 0.62, 0.2);

/// A line of text in the editor's font.
pub fn text(text: impl Into<String>, size: f32, color: Color) -> impl Scene {
    let text = text.into();
    bsn! {
        Text(text)
        TextFont {
            font_size: px(size),
        }
        TextColor(color)
    }
}
