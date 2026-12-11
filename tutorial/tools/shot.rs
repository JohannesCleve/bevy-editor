//! For the replays' pictures. A replay copies this into the reader's editor for
//! one run: after 5 s it logs the size of every named node and saves one
//! screenshot to the path in SHOT_PATH, then it quits. Never part of a step
//! folder.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::PrimaryWindow;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, shoot);
}

fn shoot(
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    nodes: Query<(&Name, &ComputedNode)>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
    mut shot: Local<bool>,
) {
    let t = time.elapsed_secs();
    if !*shot && t > 5.0 {
        *shot = true;
        info!(
            "SHOT scale {} physical {}x{}",
            window.scale_factor(),
            window.physical_width(),
            window.physical_height()
        );
        // Sizes in logical pixels, so a replay can check them on any screen.
        for (name, node) in &nodes {
            let size = node.size() * node.inverse_scale_factor();
            info!("NODE {name} {}x{}", size.x, size.y);
        }
        let path = std::env::var("SHOT_PATH").expect("SHOT_PATH");
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
    if t > 7.0 {
        exit.write(AppExit::Success);
    }
}
