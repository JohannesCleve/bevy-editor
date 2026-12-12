//! The edited scene: a few shapes the viewport shows

use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_shapes);
}

/// Marks the one entity at the top of the edited scene.
#[derive(Component)]
pub struct SceneRoot;

/// Three shapes in a row, all inside 600 x 400 world units around the origin.
fn spawn_shapes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        SceneRoot,
        Name::new("Scene"),
        // The shapes inherit their place and visibility from here.
        Transform::default(),
        Visibility::default(),
        children![
            (
                Name::new("Circle"),
                // The default 32 corners show at this size.
                Mesh2d(meshes.add(Circle::new(80.0).mesh().resolution(128).build())),
                MeshMaterial2d(materials.add(Color::srgb(0.95, 0.45, 0.35))),
                Transform::from_xyz(-200.0, 0.0, 0.0),
            ),
            (
                Name::new("Rectangle"),
                Mesh2d(meshes.add(Rectangle::new(160.0, 120.0))),
                MeshMaterial2d(materials.add(Color::srgb(0.4, 0.8, 0.45))),
                Transform::from_xyz(0.0, 0.0, 0.0),
            ),
            (
                Name::new("Triangle"),
                Mesh2d(meshes.add(Triangle2d::new(
                    Vec2::new(0.0, 80.0),
                    Vec2::new(-80.0, -70.0),
                    Vec2::new(80.0, -70.0),
                ))),
                MeshMaterial2d(materials.add(Color::srgb(0.4, 0.6, 1.0))),
                Transform::from_xyz(200.0, 0.0, 0.0),
            ),
        ],
    ));
}
