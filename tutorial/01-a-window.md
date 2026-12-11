---
title: A window
chapter: 1
part: An empty editor
description: Make the project, add Bevy and open the editor's window.
endsWith: A Bevy project that opens an empty window called Bevy Editor
minutes: 30
rust: 1.100.1
bevy: 0.20.1
checked: 2026-12-11
step: steps/01-a-window
---

# 1. A window

> ![Pip, happy](images/pip-happy.svg)
>
> **Pip:** Hi! I'm Pip, and I'm your teacher for this series. This time we build the tool that games are made in, and then we make a game with it. I'm in that game, so I'm a little excited!

Over this series we build a game editor with the Bevy game engine. An **editor** is a program for putting a game together by hand. You place things in a level, change their values and press play to try the result. Ours takes its shape from the editor of [Godot](https://godotengine.org), a free game engine. When our editor can do enough, we use it to make a small game about a star who hops from planet to planet. This is where we're heading:

![A sketch of the editor as one window with the title Bevy Editor. Inside it are five panels: a top bar with a play button, a scene tree on the left, a viewport in the centre, a files panel under the viewport and an inspector on the right. The viewport shows a level with three planets and one star, which stands on the largest planet. The window's frame and title bar are lime, because they are what this chapter builds.](images/01-the-editor.svg)

The editor is one window with five panels:

- The top bar runs across the window. Its play button starts the game.
- The scene tree, on the left, lists everything in the level.
- The viewport, in the centre, shows the level. It's where you move things around.
- The inspector, on the right, shows the values of the thing you selected, ready to change.
- The files panel, under the viewport, shows the files the game is made of.

The picture is a sketch. The series grows one piece at a time, and each piece gets its details in its own chapter. This first chapter makes the project, adds Bevy and opens the window that everything else will sit in.

**You will end with** a Bevy project that opens an empty window called Bevy Editor.

## Before you start

You need three things for this series:

- Rust on your machine. Chapter 1 of Plus Out in Bevy shows how to [install Rust](https://johannescleve.com/tutorials/plus-out/01-set-up/#install-rust).
- Enough Rust to read structs, enums, traits and closures.
- The ideas Bevy is built on: entities, components, resources, systems and plugins.

If you finished [Plus Out in Bevy](https://johannescleve.com/tutorials/plus-out/), you have all three. If you didn't, read the guides [Rust for Bevy](https://johannescleve.com/guides/rust-for-bevy/) and [How Bevy thinks](https://johannescleve.com/guides/how-bevy-thinks/) first. Together they take a little over an hour. When a chapter uses one of their ideas, I remind you of it in a sentence and link to the place that explains it.

On Linux, Bevy needs a few system packages before it can build, such as the files for building against X11 and udev. Bevy's [list of Linux dependencies](https://github.com/bevyengine/bevy/blob/v0.20.1/docs/linux_dependencies.md) has the command for each distribution. On macOS and Windows, a working Rust is enough.

> ![Pip, calm](images/pip-calm.svg)
>
> **Pip:** Never used an editor like Godot's? That's fine. I'll say what each panel is for when we build it.

## Make the project

Go to the folder where you keep your projects, and let `cargo` make a new one:

```bash
cargo new bevy-editor
cd bevy-editor
```

```text
    Creating binary (application) `bevy-editor` package
note: see more `Cargo.toml` keys and their definitions at https://doc.rust-lang.org/cargo/reference/manifest.html
```

`cargo new` makes a folder with a small program in it:

```text
bevy-editor/
├── Cargo.toml
└── src/
    └── main.rs
```

It also starts a Git repository in the folder, with a `.gitignore` that leaves out `target`, the folder where `cargo` keeps everything it builds.

Next, pin the Rust version, so that your compiler says exactly what mine says. Create a file called `rust-toolchain.toml` in the `bevy-editor` folder:

```toml
[toolchain]
channel = "1.100.1"
components = ["rustfmt", "clippy"]
```

`rustup` reads this file every time you run `cargo` in this folder. `channel` names the **toolchain** to use, which is one release of Rust's tools. If Rust 1.100.1 isn't on your machine yet, `rustup` downloads it first, together with `rustfmt`, which formats code, and `clippy`, which points out mistakes. Check that the pin works:

```bash
cargo --version
```

```text
cargo 1.100.1 (3acc79c0c 2026-11-05)
```

Now run the program that `cargo new` wrote:

```bash
cargo run
```

```text
   Compiling bevy-editor v0.1.0 (/path/to/bevy-editor)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.82s
     Running `target/debug/bevy-editor`
Hello, world!
```

It builds and it runs, so your tools work. From here on, the chapter is about Bevy.

## Add Bevy

Open `Cargo.toml` and add this line under `[dependencies]`:

```toml
bevy = "0.20.1"
```

Then add these lines at the end of the file:

```toml
[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

- `bevy = "0.20.1"` asks for the Bevy release this series is written for, with its default **features**. A feature is an optional part of a crate. Bevy's default features are 2D, 3D, user interfaces and audio. Plus Out in Bevy switched most of them off, because a small game knows what it needs. This series keeps them all. The editor's panels need the user interface, the game needs 2D, and I'd rather have the rest at hand than stop a later chapter to switch a feature on. The price is a longer first build.
- A **profile** is a set of build settings. `[profile.dev]` gives your own code a little optimization, so it still compiles fast. `[profile.dev.package."*"]` gives every dependency, Bevy included, as much as the compiler can do, so the editor runs smoothly. Rust for Bevy explains both under [Cargo and crates](https://johannescleve.com/guides/rust-for-bevy/#cargo-and-crates).

Now build:

```bash
cargo build
```

The first build takes a while. `cargo` downloads Bevy and every crate that Bevy uses, then compiles all of them. On my laptop it compiled 380 crates in a little over six minutes. It ends with a warning:

```text
warning: unused dependency `bevy`
 --> Cargo.toml:7:1
  |
7 | bevy = "0.20.1"
  | ^^^^^^^^^^^^^^^
```

`cargo` noticed that `Cargo.toml` asks for Bevy, but `main.rs` doesn't use it yet. The warning goes away in the next section.

`cargo` keeps everything it compiled in the `target` folder, so the long wait happens once. From now on a build compiles only your own crate. On my laptop that takes between one and three seconds.

## Open the window

Replace everything in `src/main.rs` with this:

```rust
use bevy::prelude::*;

fn main() {
    App::new().add_plugins(DefaultPlugins).run();
}
```

- `App::new()` makes an empty app, and `.run()` starts it.
- `.add_plugins(DefaultPlugins)` fills the app. A **plugin** is a piece of setup for an app, and `DefaultPlugins` is a whole group of them. One opens the window, one reads the keyboard and the mouse, one draws, and there are many more. Rust for Bevy shows how to write your own under [Modules and plugins](https://johannescleve.com/guides/rust-for-bevy/#modules-and-plugins).

Run it:

```bash
cargo run
```

A window opens, and the terminal shows Bevy's log, with a line like this one:

```text
2026-12-11T14:34:48.154065Z  INFO bevy_winit::system: Creating new window bevy-editor (67v0)
```

A few more lines describe your computer and its graphics card. Nothing draws in the window yet, because the app has nothing to show and no camera to show it with. The window's title is `bevy-editor`, the name of the program, because you haven't given it one. Close the window to end the program.

## Name the window

Replace `main.rs` again, with this:

```rust
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bevy Editor".into(),
                ..default()
            }),
            ..default()
        }))
        .run();
}
```

- `DefaultPlugins.set(...)` changes the settings of one plugin in the group. Here that's `WindowPlugin`, which opens the window.
- `primary_window` is the app's main window. It's an `Option`, because a Bevy app can also run without a window. `Some(Window { ... })` asks for one, with these settings.
- `title: "Bevy Editor".into()` is the name in the window's title bar.
- `..default()` fills in every field you didn't name with its default value. It's there twice, once for the `Window` and once for the `WindowPlugin`. Rust for Bevy explains it under [Default, and ..default()](https://johannescleve.com/guides/rust-for-bevy/#default-and-default).

Run `cargo run` again. The window has its name now, and the log says so too:

```text
2026-12-11T14:35:02.020260Z  INFO bevy_winit::system: Creating new window Bevy Editor (67v0)
```

Look at the end of that line. `67v0` is the ID of an entity. Bevy keeps the window the way it keeps everything else in an app, as an entity with components. The `Window` you wrote is one of those components, and when it changes while the app runs, the real window follows.

Keep that in mind, because the editor is built on it. In Bevy, a game is data: entities, and the components on them. An editor shows that data and lets you change it. The scene tree will list the entities, and the inspector will show their components. How Bevy thinks explains the idea under [Entities, components and systems](https://johannescleve.com/guides/how-bevy-thinks/#entities-components-and-systems).

> ![Pip, proud](images/pip-proud.svg)
>
> **Pip:** The editor has a window, and the window has a name! It's empty, but everything we build from here goes inside it.

### Why .into()?

> ![Pip, curious](images/pip-curious.svg)
>
> **Pip:** Try it without. Change the line to `title: "Bevy Editor",` and run `cargo build`.

```text
error[E0308]: mismatched types
 --> src/main.rs:7:24
  |
7 |                 title: "Bevy Editor",
  |                        ^^^^^^^^^^^^^ expected `String`, found `&str`
  |
help: try using a conversion method
  |
7 |                 title: "Bevy Editor".to_string(),
  |                                     ++++++++++++
```

Rust has two types for text. `"Bevy Editor"` is a `&str`, text that sits inside the program and can only be borrowed. The `title` field is a `String`, text that its owner can change and grow. The window owns its title, so the title can change while the app runs. `.into()` turns a value into the type that's needed where it goes, and here that's a `String`. The compiler's own suggestion, `.to_string()`, works just as well. It names the type it makes, where `.into()` reads the type from the field. Put the `.into()` back.

<details class="deeper">
<summary>Go deeper: how does the real window follow the component?</summary>

Two of the plugins in `DefaultPlugins` share the work:

- `WindowPlugin` spawns an entity with the `Window` you wrote, and marks it with a second component, `PrimaryWindow`.
- `WinitPlugin` talks to your operating system, through a crate called winit. It finds each new `Window` and creates a real window for it, which is when the `Creating new window` line appears in your log. One of its systems then looks at every `Window` that changed since it last ran. It compares the component with a copy it kept, and passes each difference on. When the titles differ, for example, it gives the real window the new title.

So no code of yours calls the operating system. You change a component, and a system makes it true. That pattern is all over Bevy, and the editor will use it too.

</details>

## Tidy up

Run the two tools that keep the code neat:

```bash
cargo fmt
cargo clippy
```

The first `cargo clippy` checks Bevy as well, so it takes about a minute. After that it only checks your own crate. It ends without a warning:

```text
    Checking bevy-editor v0.1.0 (/path/to/bevy-editor)
    Finished `dev` profile [optimized + debuginfo] target(s) in 1m 12s
```

Then commit your work:

```bash
git add .
git commit -m "Open the editor's window"
```

## Make it yours

Two small challenges to try on your own. Chapter 2 works the same with or without them. Both change the `Window` in `main.rs`, and Bevy's documentation lists [every field of `Window`](https://docs.rs/bevy/0.20.1/bevy/window/struct.Window.html).

1. **A bigger window.** The window opens 1280 wide and 720 tall, and an editor likes room. Make it open at 1600 by 900. `Window` has a field called `resolution`, and `.into()` turns a pair of whole numbers into its type.
2. **Never too small.** Stop the window from being made smaller than 960 by 540. `Window` has a field called `resize_constraints`, of the type `WindowResizeConstraints`.

<details>
<summary>Show the answers</summary>

1. Add this line below the one for the title:

   ```rust
                   resolution: (1600, 900).into(),
   ```

   The field's type is `WindowResolution`, and `.into()` builds one from the pair.

2. Add these lines below the one for the title:

   ```rust
                   resize_constraints: WindowResizeConstraints {
                       min_width: 960.0,
                       min_height: 540.0,
                       ..default()
                   },
   ```

   `..default()` leaves the other two fields, `max_width` and `max_height`, at their default, which is no limit at all. Drag a corner of the window to try it.

</details>

## Recap

- An editor is a program for putting a game together by hand. Ours will have a top bar, a scene tree, a viewport, an inspector and a files panel.
- `cargo new` made the project, and `rust-toolchain.toml` pins its toolchain.
- Bevy is a dependency with all of its default features, and the `dev` profiles optimize it, so the editor runs smoothly while your own code still compiles fast.
- An app is built from plugins. `DefaultPlugins` brings the window, input, drawing and much more, and `.set` changes one plugin's settings.
- The window is an entity with a `Window` component. A Bevy app is data, and an editor shows that data and lets you change it.

The finished code for this chapter is in [`steps/01-a-window`](https://github.com/JohannesCleve/bevy-editor/tree/main/tutorial/steps/01-a-window). If something behaves differently on your machine, compare your files with those.

> ![Pip, wink](images/pip-wink.svg)
>
> **Pip:** One window, one name, and nothing inside. In the next chapter we divide it into the editor's five panels.
