//! The selection: the entity of the current scene that the editor works on

use bevy::prelude::*;

use crate::scene::Scenes;

pub fn plugin(app: &mut App) {
    app.init_resource::<Selection>()
        .add_systems(Update, clear.run_if(resource_changed::<Scenes>));
}

/// The selected entity of the current scene, if any.
#[derive(Resource, Default)]
pub struct Selection(pub Option<Entity>);

/// Clears the selection when another scene becomes current.
fn clear(scenes: Res<Scenes>, mut selection: ResMut<Selection>, mut last: Local<Option<Entity>>) {
    if scenes.current() != *last {
        *last = scenes.current();
        selection.0 = None;
    }
}
