use bevy::prelude::*;

mod layout;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bevy Editor".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(layout::plugin)
        .run();
}
