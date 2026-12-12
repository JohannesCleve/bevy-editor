//! The edited scenes: the open ones, the one being edited, and a few sample shapes

use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.init_resource::<Scenes>()
        .add_systems(Startup, spawn_shapes)
        .add_systems(Update, show_current.run_if(resource_changed::<Scenes>));
}

/// The scenes open in the editor, in tab order, and the one being edited.
#[derive(Resource, Default)]
pub struct Scenes {
    roots: Vec<Entity>,
    current: usize,
}

impl Scenes {
    /// The root of every open scene, in tab order.
    pub fn roots(&self) -> &[Entity] {
        &self.roots
    }

    /// The root of the current scene, if any scene is open.
    pub fn current(&self) -> Option<Entity> {
        self.roots.get(self.current).copied()
    }

    /// Adds `root` after the last open scene and makes it current.
    pub fn open(&mut self, root: Entity) {
        self.roots.push(root);
        self.current = self.roots.len() - 1;
    }

    /// Makes the open scene with this root current. Does nothing for a root that
    /// is not open.
    pub fn show(&mut self, root: Entity) {
        if let Some(index) = self.roots.iter().position(|&r| r == root) {
            self.current = index;
        }
    }

    /// Removes the open scene with this root. The current scene stays current;
    /// when it is the one closed, its right neighbour becomes current, or its
    /// left one when it was the last. Does nothing for a root that is not open.
    pub fn close(&mut self, root: Entity) {
        let Some(index) = self.roots.iter().position(|&r| r == root) else {
            return;
        };
        self.roots.remove(index);
        if index < self.current || self.current == self.roots.len() {
            self.current = self.current.saturating_sub(1);
        }
    }
}

/// What every scene's root has. Its children inherit their place and
/// visibility from here.
pub fn root(name: impl Into<Name>) -> impl Bundle {
    (name.into(), Transform::default(), Visibility::default())
}

/// Shows the current scene and hides every other open one.
fn show_current(scenes: Res<Scenes>, mut roots: Query<&mut Visibility>) {
    for &root in scenes.roots() {
        // The editor owns a root's visibility for now.
        if let Ok(mut visibility) = roots.get_mut(root) {
            *visibility = if scenes.current() == Some(root) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
    }
}

/// Opens a scene named "Scene" with three shapes in a row, all inside
/// 600 x 400 world units around the origin.
fn spawn_shapes(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let scene = commands.spawn((
        root("Scene"),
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
    scenes.open(scene.id());
}

#[cfg(test)]
mod tests {
    use super::{Entity, Scenes, World};

    #[test]
    fn opening_adds_at_the_end_and_makes_current() {
        let mut world = World::new();
        let [a, b] = [(); 2].map(|_| world.spawn_empty().id());
        let mut scenes = Scenes::default();
        scenes.open(a);
        scenes.open(b);
        assert_eq!(scenes.roots(), [a, b]);
        assert_eq!(scenes.current(), Some(b));
    }

    #[test]
    fn showing_switches_to_an_open_scene_and_ignores_others() {
        let mut world = World::new();
        let [a, b, closed] = [(); 3].map(|_| world.spawn_empty().id());
        let mut scenes = Scenes::default();
        scenes.open(a);
        scenes.open(b);
        scenes.show(a);
        assert_eq!(scenes.current(), Some(a));
        scenes.show(closed);
        assert_eq!(scenes.current(), Some(a));
        assert_eq!(scenes.roots(), [a, b]);
    }

    /// Opens one scene per root, in order, and makes `current` current.
    fn scenes(roots: &[Entity], current: Entity) -> Scenes {
        let mut scenes = Scenes::default();
        for &root in roots {
            scenes.open(root);
        }
        scenes.show(current);
        scenes
    }

    #[test]
    fn closing_another_scene_keeps_the_current_one() {
        let mut world = World::new();
        let [a, b, c] = [(); 3].map(|_| world.spawn_empty().id());
        let mut scenes = scenes(&[a, b, c], b);
        scenes.close(a);
        assert_eq!(scenes.roots(), [b, c]);
        assert_eq!(scenes.current(), Some(b));
        scenes.close(c);
        assert_eq!(scenes.roots(), [b]);
        assert_eq!(scenes.current(), Some(b));
    }

    #[test]
    fn closing_the_current_scene_makes_its_right_neighbour_current() {
        let mut world = World::new();
        let [a, b, c] = [(); 3].map(|_| world.spawn_empty().id());
        let mut scenes = scenes(&[a, b, c], b);
        scenes.close(b);
        assert_eq!(scenes.roots(), [a, c]);
        assert_eq!(scenes.current(), Some(c));
    }

    #[test]
    fn closing_the_current_last_scene_makes_its_left_neighbour_current() {
        let mut world = World::new();
        let [a, b] = [(); 2].map(|_| world.spawn_empty().id());
        let mut scenes = scenes(&[a, b], b);
        scenes.close(b);
        assert_eq!(scenes.roots(), [a]);
        assert_eq!(scenes.current(), Some(a));
    }

    #[test]
    fn closing_the_only_scene_leaves_none_current() {
        let mut world = World::new();
        let a = world.spawn_empty().id();
        let mut scenes = scenes(&[a], a);
        scenes.close(a);
        assert!(scenes.roots().is_empty());
        assert_eq!(scenes.current(), None);
    }

    #[test]
    fn closing_a_scene_that_is_not_open_does_nothing() {
        let mut world = World::new();
        let [a, b, closed] = [(); 3].map(|_| world.spawn_empty().id());
        let mut scenes = scenes(&[a, b], a);
        scenes.close(closed);
        assert_eq!(scenes.roots(), [a, b]);
        assert_eq!(scenes.current(), Some(a));
    }

    #[test]
    fn no_scene_is_current_when_none_is_open() {
        assert_eq!(Scenes::default().current(), None);
    }
}
