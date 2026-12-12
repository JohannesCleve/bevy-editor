//! The view into the edited scene: a camera that draws into a UI panel

use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::ui::widget::ViewportNode;
use bevy::window::PrimaryWindow;

pub fn plugin(app: &mut App) {
    app.add_observer(add_scene_camera)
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
        .insert(ViewportNode::new(camera));
}

/// Keeps one world unit at one logical pixel, as on the window, on any screen.
fn match_window_scale(
    window: Single<&Window, With<PrimaryWindow>>,
    mut targets: Query<&mut RenderTarget, With<SceneCamera>>,
) {
    let scale = window.scale_factor();
    for mut target in &mut targets {
        if let RenderTarget::Image(ImageRenderTarget { scale_factor, .. }) =
            target.bypass_change_detection()
            && *scale_factor != scale
        {
            *scale_factor = scale;
            target.set_changed();
        }
    }
}
