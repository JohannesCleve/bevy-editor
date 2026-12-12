//! The scene tabs: one tab per open scene, and a button that opens a new one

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

/// One tab. The current one has the viewport's colour, so it joins the view below.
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
            padding: UiRect::horizontal(px(12)),
        }
        BackgroundColor(background)
        on(show_tab)
        Children [ @text(name, 13.0, color) ]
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

/// Opens a new empty scene, named after how many scenes are then open.
fn open_scene(click: On<PointerClick>, mut commands: Commands, mut scenes: ResMut<Scenes>) {
    if click.button != PointerButton::Primary {
        return;
    }
    let name = format!("Scene {}", scenes.roots().len() + 1);
    let root = commands.spawn(scene::root(name)).id();
    scenes.open(root);
}
