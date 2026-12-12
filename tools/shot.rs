//! Takes one picture of the editor. `tools/shoot.sh` builds it into a copy of
//! the editor: after 5 s (or SHOT_AT) it logs the screen's scale and the size of
//! every named node in logical pixels, saves a screenshot to the path in
//! SHOT_PATH, and quits 2 s later (or at SHOT_END).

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
    let seconds = |var, default| std::env::var(var).map_or(default, |s: String| s.parse().unwrap());
    let shot_at = seconds("SHOT_AT", 5.0);
    if !*shot && t > shot_at {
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
    if t > seconds("SHOT_END", shot_at + 2.0) {
        exit.write(AppExit::Success);
    }
}
