//! The selection: the entity of the edited scene that the editor works on

use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.init_resource::<Selection>();
}

/// The selected entity of the edited scene, if any.
#[derive(Resource, Default)]
pub struct Selection(pub Option<Entity>);
