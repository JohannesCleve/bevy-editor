//! The view into the edited scene: a camera that draws into a UI panel

use bevy::camera::RenderTarget;
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::ui::widget::ViewportNode;
use bevy::window::PrimaryWindow;

use crate::selection::Selection;

pub fn plugin(app: &mut App) {
    app.add_plugins(MeshPickingPlugin)
        .add_observer(add_scene_camera)
        .add_systems(Update, match_window_scale);
}

/// Marks a UI node that shows the edited scene.
#[derive(Component, Default, Clone)]
pub struct SceneView;

/// The camera that draws the edited scene into a `SceneView`.
#[derive(Component)]
struct SceneCamera;

/// Gives each new `SceneView` a camera of its own.
fn add_scene_camera(
    add: On<Add<SceneView>>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
) {
    // Bevy resizes the image to the node's size once the layout has run.
    let image = Image::new_target_texture(0, 0, TextureFormat::Bgra8UnormSrgb, None);
    let camera = commands
        .spawn((
            SceneCamera,
            Camera2d,
            Camera {
                order: -1,
                // The panel's own background shows through.
                clear_color: ClearColorConfig::Custom(Color::NONE),
                ..default()
            },
            RenderTarget::Image(images.add(image).into()),
        ))
        .id();
    commands
        .entity(add.entity)
        .insert(ViewportNode::new(camera))
        .observe(select_on_click);
}

/// Selects the nearest shape under a `SceneView`'s own pointer when the primary
/// button clicks the view, or clears the selection when that pointer hovers none.
fn select_on_click(
    click: On<PointerClick>,
    pointers: Query<&PointerId>,
    hover_map: Res<HoverMap>,
    mut selection: ResMut<Selection>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    // The mouse clicks the panel. The node's own pointer is the one on the scene.
    let Ok(pointer) = pointers.get(click.event_target()) else {
        return;
    };
    selection.0 = hover_map
        .get(pointer)
        .and_then(|hits| hits.iter().min_by(|a, b| a.1.depth.total_cmp(&b.1.depth)))
        .map(|(&entity, _)| entity);
}

/// Keeps one world unit at one logical pixel, as on the window, on any screen.
fn match_window_scale(
    window: Single<&Window, With<PrimaryWindow>>,
    mut projections: Query<&mut Projection, With<SceneCamera>>,
) {
    // Bevy's viewport picking expects the image to keep a scale factor of 1,
    // so the projection does the scaling.
    let scale = 1.0 / window.scale_factor();
    for mut projection in &mut projections {
        if let Projection::Orthographic(orthographic) = projection.bypass_change_detection()
            && orthographic.scale != scale
        {
            orthographic.scale = scale;
            projection.set_changed();
        }
    }
}
