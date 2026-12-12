//! The scene tabs: one tab per open scene with a button that closes it, and a
//! button that opens a new one

use bevy::prelude::*;

use crate::scene::{self, Scenes};
use crate::theme::{TEXT, TEXT_MUTED, VIEWPORT, text};

pub fn plugin(app: &mut App) {
    app.add_systems(Update, list_tabs);
}

/// Marks a UI node that shows the open scenes as tabs. This module owns its children.
#[derive(Component, Default, Clone)]
pub struct SceneTabs;

/// Names the scene root that a tab stands for.
#[derive(Component, FromTemplate, Clone, Copy)]
struct TabFor(Entity);

/// Names the scene root that a tab's close button closes.
#[derive(Component, FromTemplate, Clone, Copy)]
struct CloseFor(Entity);

/// One tab: which scene's root it stands for, its name, and whether it is current.
#[derive(PartialEq)]
struct Tab {
    root: Entity,
    name: String,
    current: bool,
}

/// Rebuilds each `SceneTabs`' children when the tabs change.
fn list_tabs(
    mut commands: Commands,
    scenes: Res<Scenes>,
    names: Query<&Name>,
    strips: Query<Entity, With<SceneTabs>>,
    added: Query<(), Added<SceneTabs>>,
    mut last: Local<Vec<Tab>>,
) {
    let tabs: Vec<Tab> = scenes
        .roots()
        .iter()
        .map(|&root| Tab {
            root,
            name: names
                .get(root)
                .map_or("(unnamed)", Name::as_str)
                .to_string(),
            current: scenes.current() == Some(root),
        })
        .collect();
    if tabs == *last && added.is_empty() {
        return;
    }
    for strip in &strips {
        let tab_scenes: Vec<_> = tabs.iter().map(tab).collect();
        commands
            .entity(strip)
            .despawn_children()
            .queue_spawn_related_scenes::<Children>(bsn_list! {
                {tab_scenes}
                --
                @open_button()
            });
    }
    *last = tabs;
}

/// One tab with its close button. The current one has the viewport's colour,
/// so it joins the view below.
fn tab(tab: &Tab) -> impl Scene {
    let root = tab.root;
    let name = tab.name.clone();
    let (background, color) = if tab.current {
        (VIEWPORT, TEXT)
    } else {
        (Color::NONE, TEXT_MUTED)
    };
    bsn! {
        TabFor(root)
        Node {
            align_items: AlignItems::Center,
            column_gap: px(4),
            // The close button's own width pads the right.
            padding: UiRect::new(px(12), px(4), px(0), px(0)),
        }
        BackgroundColor(background)
        on(show_tab)
        Children [
            @text(name, 13.0, color)
            --
            Node {
                width: px(20),
                align_self: AlignSelf::Stretch,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
            }
            CloseFor(root)
            on(close_tab)
            Children [ @text("x", 13.0, TEXT_MUTED) ]
        ]
    }
}

/// The "+" after the last tab, as wide as the bar is high.
fn open_button() -> impl Scene {
    bsn! {
        Node {
            width: px(28),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        on(open_scene)
        Children [ @text("+", 20.0, TEXT_MUTED) ]
    }
}

/// Makes a tab's scene current when the primary button clicks it.
fn show_tab(click: On<PointerClick>, tabs: Query<&TabFor>, mut scenes: ResMut<Scenes>) {
    if click.button != PointerButton::Primary {
        return;
    }
    // Reading first leaves `Scenes` unchanged when the tab is already current.
    if let Ok(&TabFor(root)) = tabs.get(click.event_target())
        && scenes.current() != Some(root)
    {
        scenes.show(root);
    }
}

/// Closes a scene and despawns its entities when the primary button clicks
/// its tab's close button.
fn close_tab(
    mut click: On<PointerClick>,
    buttons: Query<&CloseFor>,
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    if let Ok(&CloseFor(root)) = buttons.get(click.event_target()) {
        scenes.close(root);
        commands.entity(root).despawn();
        // A click on the close button is not a click on its tab.
        click.propagate(false);
    }
}

/// Opens a new empty scene with the first name no open scene has.
fn open_scene(
    click: On<PointerClick>,
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    names: Query<&Name>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    let taken: Vec<&str> = scenes
        .roots()
        .iter()
        .filter_map(|&root| names.get(root).ok())
        .map(Name::as_str)
        .collect();
    let root = commands.spawn(scene::root(free_name(&taken))).id();
    scenes.open(root);
}

/// The first of "Scene", "Scene 2", "Scene 3", ... that is not in `taken`.
fn free_name(taken: &[&str]) -> String {
    (1..)
        .map(|n| match n {
            1 => "Scene".to_string(),
            n => format!("Scene {n}"),
        })
        .find(|name| !taken.contains(&name.as_str()))
        .expect("finitely many names leave one of endlessly many free")
}

#[cfg(test)]
mod tests {
    use super::free_name;

    #[test]
    fn a_new_scene_gets_the_first_free_name() {
        assert_eq!(free_name(&[]), "Scene");
        assert_eq!(free_name(&["Scene"]), "Scene 2");
        assert_eq!(free_name(&["Scene", "Scene 3"]), "Scene 2");
        assert_eq!(free_name(&["Scene 2"]), "Scene");
    }
}
