//! The editor's layout: one box that fills the window, divided into panels

use bevy::prelude::*;

// The layout's colours.
const BACKGROUND: Color = Color::srgb(0.08, 0.08, 0.09);
const BAR: Color = Color::srgb(0.2, 0.21, 0.24);
const DOCK: Color = Color::srgb(0.16, 0.17, 0.2);
const VIEWPORT: Color = Color::srgb(0.11, 0.12, 0.14);

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, scene.spawn());
}

/// Everything the layout spawns, one entity per entry.
fn scene() -> impl SceneList {
    bsn_list! {
        Camera2d
        --
        @root()
    }
}

/// The box that fills the window and holds every panel.
fn root() -> impl Scene {
    bsn! {
        #Root
        Node {
            width: percent(100),
            height: percent(100),
            display: Display::Grid,
            grid_template_columns: vec![
                GridTrack::px(260.0),
                GridTrack::flex(1.0),
                GridTrack::px(320.0),
            ],
            grid_template_rows: vec![
                GridTrack::px(40.0),
                GridTrack::flex(1.0),
                GridTrack::px(200.0),
                GridTrack::px(24.0),
            ],
            row_gap: px(2),
            column_gap: px(2),
        }
        BackgroundColor(BACKGROUND)
        Children [
            #TopBar
            Node {
                grid_column: GridPlacement::start_span(1, 3),
                grid_row: GridPlacement::start(1),
            }
            BackgroundColor(BAR)
            --
            #LeftDock
            Node {
                grid_column: GridPlacement::start(1),
                grid_row: GridPlacement::start_span(2, 2),
            }
            BackgroundColor(DOCK)
            --
            #Viewport
            Node {
                grid_column: GridPlacement::start(2),
                grid_row: GridPlacement::start(2),
            }
            BackgroundColor(VIEWPORT)
            --
            #BottomPanel
            Node {
                grid_column: GridPlacement::start(2),
                grid_row: GridPlacement::start(3),
            }
            BackgroundColor(DOCK)
            --
            #RightDock
            Node {
                grid_column: GridPlacement::start(3),
                grid_row: GridPlacement::start_span(2, 2),
            }
            BackgroundColor(DOCK)
            --
            #StatusBar
            Node {
                grid_column: GridPlacement::start(1),
                grid_row: GridPlacement::start(4)
            }
            BackgroundColor(DOCK)
        ]
    }
}
