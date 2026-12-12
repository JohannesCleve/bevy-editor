//! The editor's layout: one box that fills the window, divided into panels

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

use crate::inspector::Inspector;
use crate::scene_tabs::SceneTabs;
use crate::scene_tree::SceneTree;
use crate::theme::{BACKGROUND, BAR, DOCK, PANEL_BAR, TEXT, VIEWPORT, text};
use crate::viewport::SceneView;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, scene.spawn());
}

/// Everything the layout spawns, one entity per entry.
fn scene() -> impl SceneList {
    bsn_list! {
        // Draws only the UI. The scene has its own camera in the viewport.
        Camera2d
        IsDefaultUiCamera
        RenderLayers::none()
        --
        @root()
    }
}

/// The box that fills the window and holds every panel.
fn root() -> impl Scene {
    let tree = bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            // The rows pad themselves, so a highlight leaves room around its text.
            padding: UiRect::all(px(4)),
        }
        SceneTree
    };
    let view = bsn! {
        BackgroundColor(VIEWPORT)
        SceneView
    };
    let inspector = bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
            // The same inset as the text of the left dock's rows.
            padding: UiRect::all(px(8)),
        }
        Inspector
    };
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
            @panel("Scene", bsn! { Node }, tree)
            Node {
                grid_column: GridPlacement::start(1),
                grid_row: GridPlacement::start_span(2, 2),
            }
            --
            #Viewport
            @panel("Viewport", bsn! { SceneTabs }, view)
            Node {
                grid_column: GridPlacement::start(2),
                grid_row: GridPlacement::start(2),
            }
            --
            #BottomPanel
            @panel("Output", bsn! { Node }, bsn! { Node })
            Node {
                grid_column: GridPlacement::start(2),
                grid_row: GridPlacement::start(3),
            }
            --
            #RightDock
            @panel("Inspector", bsn! { Node }, inspector)
            Node {
                grid_column: GridPlacement::start(3),
                grid_row: GridPlacement::start_span(2, 2),
            }
        ]
    }
}

/// A panel: a bar along the top with the panel's title, then `bar` in the rest
/// of the bar's width and its full height, and `body` filling the rest of the panel.
fn panel(title: &'static str, bar: impl Scene, body: impl Scene) -> impl Scene {
    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
        }
        BackgroundColor(DOCK)
        Children [
            Node {
                height: px(28),
                align_items: AlignItems::Center,
                column_gap: px(12),
                // The same inset as the text of the content below.
                padding: UiRect::horizontal(px(8)),
            }
            BackgroundColor(PANEL_BAR)
            Children [
                @text(title, 13.0, TEXT)
                --
                Node {
                    flex_grow: 1.0,
                    align_self: AlignSelf::Stretch,
                }
                @{bar}
            ]
            --
            Node {
                flex_grow: 1.0,
            }
            @{body}
        ]
    }
}
