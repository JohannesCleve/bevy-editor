//! The editor's colours, in one place so every panel agrees

use bevy::prelude::*;

/// Shows in the gaps between the panels.
pub const BACKGROUND: Color = Color::srgb(0.08, 0.08, 0.09);
/// The bar along the top of the window.
pub const BAR: Color = Color::srgb(0.2, 0.21, 0.24);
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
/// Behind the selected row of a list.
pub const SELECTED: Color = Color::srgb(0.24, 0.38, 0.62);
