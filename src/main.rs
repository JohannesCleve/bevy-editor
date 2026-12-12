use bevy::prelude::*;

mod inspector;
mod layout;
mod scene;
mod scene_tabs;
mod scene_tree;
mod selection;
mod theme;
mod viewport;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bevy Editor".into(),
                resolution: (1600, 900).into(),
                resize_constraints: WindowResizeConstraints {
                    min_width: 960.0,
                    min_height: 540.0,
                    ..default()
                },
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            inspector::plugin,
            layout::plugin,
            scene::plugin,
            scene_tabs::plugin,
            scene_tree::plugin,
            selection::plugin,
            viewport::plugin,
        ))
        .run();
}
