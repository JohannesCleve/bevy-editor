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
/// Behind the selected row of a list.
pub const SELECTED: Color = Color::srgb(0.24, 0.38, 0.62);
