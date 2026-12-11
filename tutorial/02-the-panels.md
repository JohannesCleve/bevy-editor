---
title: The panels
chapter: 2
part: An empty editor
description: Divide the window into a top bar, two docks, a bottom panel and the viewport.
endsWith: An editor window divided into a top bar, two docks, a bottom panel and the viewport
minutes: 45
rust: 1.100.1
bevy: 0.20.1
checked: 2026-12-11
step: steps/02-the-panels
---

# 2. The panels

> ![Pip, happy](images/pip-happy.svg)
>
> **Pip:** Last time you opened the editor's window and gave it a name. This time we divide it into the five panels from the sketch. They stay empty for now, but each one gets its place!

In this chapter the window gets its layout. You write the layout as a scene, in Bevy's own notation for scenes, and you see it grow in four stages. First comes a camera, so the window can show anything at all. Then comes one box that fills the window. That box becomes a grid with the top bar in it, and last the other four panels join the bar. This is where the chapter ends:

![The editor's window, divided into five empty panels in shades of dark grey. A lighter bar runs across the top. Below it, a tall panel stands on the left and a wider tall panel on the right. Between them sits a darker panel, the viewport, with a lower panel under it. Thin, almost black lines separate the panels.](images/02-panels.png)

The tall panels on the left and the right are **docks**. A dock is a fixed place at the side of an editor's window that holds a panel. The scene tree from chapter 1's sketch will sit in the left dock, the inspector in the right dock, and the files panel in the bottom panel.

**You will end with** an editor window divided into a top bar, two docks, a bottom panel and the viewport.

## A module for the layout

The layout gets a file of its own. Create `src/layout.rs`:

```rust
//! The editor's layout: one box that fills the window, divided into panels.

use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, scene.spawn());
}

/// Everything the layout spawns, one entity per entry.
fn scene() -> impl SceneList {
    bsn_list! {
        Camera2d
    }
}
```

Then open `src/main.rs`. Add this line below the `use` line, with an empty line between the two:

```rust
mod layout;
```

And add this line above `.run();`:

```rust
        .add_plugins(layout::plugin)
```

- `mod layout;` tells Rust to read `src/layout.rs` as a module called `layout`. Rust for Bevy explains modules, and the plugins that go with them, under [Modules and plugins](https://johannescleve.com/guides/rust-for-bevy/#modules-and-plugins).
- `pub fn plugin(app: &mut App)` is the layout's plugin. Any function that takes `&mut App` is a plugin, so `main` adds it by its name, `layout::plugin`. The guide writes a plugin as a struct. A function is the shorter form of the same thing.
- `fn scene() -> impl SceneList` returns a list of **scenes**. A scene is a description of an entity to spawn, with its components and its children. Nothing is spawned when the function returns. It only hands back the description. `impl SceneList` stands for some type that is a list of scenes. The macro builds that type, and you never need to write its name.
- `bsn_list! { ... }` writes the list in **BSN**, which is short for Bevy Scene Notation. BSN is a small notation of its own inside a macro. You list what each entity is made of, and the macro turns the list into Rust. Rust for Bevy explains [macros](https://johannescleve.com/guides/rust-for-bevy/#macros).
- `Camera2d` is the only entry so far: one entity with a `Camera2d` component. A camera is what shows the app in the window.
- `scene.spawn()` makes a system that spawns the list, and `add_systems(Startup, ...)` runs that system once, when the app starts. Look at what isn't there: no parentheses follow `scene`. You hand over the function itself, and the system calls it.

Run it:

```bash
cargo run
```

In chapter 1 the window showed nothing, because the app had no camera. Now the whole window is dark grey. That grey is the camera at work. Before each frame it clears the window to Bevy's background colour, and then it draws what it sees on top. So far it sees nothing.

<details class="deeper">
<summary>Go deeper: how can a function have a method?</summary>

`scene.spawn()` looks odd, because `scene` is a function and `.spawn()` is a method called on it. In Rust, a trait can be implemented for any type, and a function has a type too. Rust for Bevy introduces traits under [Traits, derive and macros](https://johannescleve.com/guides/rust-for-bevy/#traits-derive-and-macros).

Bevy has a trait called `SpawnListSystem` with one method, `spawn`. Bevy implements it for every function that takes no arguments and returns a list of scenes, and `scene` is such a function. The method returns a closure that takes the world, calls your function and spawns the list it gets back. That closure is the system `add_systems` receives.

A twin trait, `SpawnSystem`, does the same for a function that returns one scene. Bevy's docs say both belong in a schedule that runs once, such as `Startup`. In `Update` they would spawn the scene again on every frame.

</details>

## A box that fills the window

Every panel will sit inside one box that fills the window. It's the root of the layout, the way the root of a tree holds every branch. In `layout.rs`, add these lines above `pub fn plugin`, with an empty line below them:

```rust
// The layout's colours.
const BACKGROUND: Color = Color::srgb(0.08, 0.08, 0.09);
```

Add two lines to the list in `scene`, below `Camera2d`:

```rust
        --
        @root()
```

And add this function at the end of the file:

```rust
/// The box that fills the window and holds every panel.
fn root() -> impl Scene {
    bsn! {
        #Root
        Node {
            width: percent(100),
            height: percent(100),
        }
        BackgroundColor(BACKGROUND)
    }
}
```

- `--` separates the entities of a list. The camera is above it and the root is below it, so `scene` now spawns two entities.
- `@root()` includes the scene that the function `root` returns. A scene can be made of other scenes this way, and each function stays short.
- `bsn! { ... }` describes one entity, where `bsn_list!` describes a list of them. That's why `root` returns `impl Scene`.
- `#Root` gives the entity a name. It becomes a `Name` component with the text `Root`. A name does nothing by itself. It's there for you, to tell the entities apart once the editor has many.
- `Node { ... }` makes the entity a box of the user interface. A `Node` holds the size of a box and how it arranges its children, as How Bevy thinks shows under [The user interface](https://johannescleve.com/guides/how-bevy-thinks/#the-user-interface). A width and a height of `percent(100)` make this box as large as the window.
- `BackgroundColor(BACKGROUND)` fills the box with a colour. `Color::srgb` takes red, green and blue, each from 0 to 1, so `BACKGROUND` is almost black.

BSN leaves out two things that Rust asks for elsewhere. Components are separated by a new line or a space, not by a comma. And the `Node` has no `..default()`, because in BSN it's a **patch**. A patch sets the fields you name, and every other field keeps the value it had. Here that value is the field's default.

Run the editor again. The window turns from dark grey to almost black.

> ![Pip, curious](images/pip-curious.svg)
>
> **Pip:** Is that the root, or did the window just get darker? Find out! Change the root's `height` to `percent(50)`, and run the editor.

![The window in two halves. The top half is almost black, and the bottom half is dark grey.](images/02-half-height.png)

The root now ends halfway down the window, and below it you see the camera's grey again. Bevy draws the user interface on top of whatever the camera shows. Put `percent(100)` back.

### Why a scene, and not commands.spawn?

If you finished Plus Out in Bevy, you spawned entities with `commands.spawn` and a tuple of components. That still works, and the two ways can sit side by side in one app. The editor uses scenes because a scene is a value. A function returns it, another scene includes it, and it can be spawned as often as it's needed. An editor is full of things that come back again and again, such as panels, buttons and the rows of a list, and each of them can be a function that returns a scene. Bevy's own widgets for editors, in its `bevy_feathers` crate, are written this way too.

## The grid

The root is one box, and the editor needs five panels inside it. Bevy lays out its user interface with the layout rules of CSS, the language that styles web pages. The rule for dividing a box into columns and rows is the **grid**:

- Each column and each row is a **track**.
- The edges of the tracks are the **grid lines**. They're numbered from 1. The lines of the columns count from left to right, and the lines of the rows count from top to bottom. Three columns have four lines.
- A child of the grid says at which line it starts and how many tracks it spans, once for the columns and once for the rows.

This is the grid the editor gets:

![A grid of three columns and three rows that divides the editor's window into five panels. Four vertical grid lines and four horizontal grid lines run along the edges of the tracks, each with its number in lime, 1 to 4. The columns are labelled 260 px, the rest and 320 px. The rows are labelled 40 px, the rest and 200 px. The top bar fills row 1 across all three columns. The left dock fills column 1 over rows 2 and 3. The viewport sits in column 2, row 2, with the bottom panel under it in column 2, row 3. The right dock fills column 3 over rows 2 and 3.](images/02-the-grid.svg)

The left column is for the left dock and the right column is for the right dock, and both have a fixed width. The middle column takes the rest of the window's width. The rows work the same way. The top bar and the bottom panel each get a row with a fixed height, and the row between them takes the rest.

In `root`, add these lines to the `Node`, below `height`:

```rust
            display: Display::Grid,
            grid_template_columns: vec![
                GridTrack::px(260.0),
                GridTrack::flex(1.0),
                GridTrack::px(320.0),
            ],
            grid_template_rows: vec![
                GridTrack::px(40.0),
                GridTrack::flex(1.0),
                GridTrack::px(200.0),
            ],
            row_gap: px(2),
            column_gap: px(2),
```

- `display: Display::Grid` makes the root a grid. Without it, a node arranges its children as a flexbox, the other layout rule that Bevy takes from CSS.
- `grid_template_columns` lists the column tracks from left to right, and `grid_template_rows` lists the row tracks from top to bottom.
- `GridTrack::px(260.0)` is a track with a fixed size, in pixels.
- `GridTrack::flex(1.0)` is a track that takes a share of the space the fixed tracks leave over. The number is the size of its share. Here each list has one flex track, so that track gets everything that's left.
- `row_gap: px(2)` and `column_gap: px(2)` keep the tracks 2 pixels apart. The root's own colour shows in the gaps, as thin lines between the panels.

Nothing sits in the grid yet, so there's nothing new to see. Give it its first panel, the top bar. Add this line below the one for `BACKGROUND`:

```rust
const BAR: Color = Color::srgb(0.2, 0.21, 0.24);
```

Then, in `root`, add these lines below `BackgroundColor(BACKGROUND)`:

```rust
        Children [
            #TopBar
            Node {
                grid_column: GridPlacement::start_span(1, 3),
                grid_row: GridPlacement::start(1),
            }
            BackgroundColor(BAR)
        ]
```

- `Children [ ... ]` lists the root's children. Between the brackets you write entities the way you do in `bsn_list!`, and each one is spawned as a child of the root.
- `#TopBar`, with its `Node` and its `BackgroundColor`, is the first child. It's written like the root, because it's the same kind of thing: a box with a name and a colour.
- `grid_column: GridPlacement::start_span(1, 3)` places the bar from left to right. It starts at line 1 and spans 3 tracks, which is every column.
- `grid_row: GridPlacement::start(1)` places it from top to bottom. It starts at line 1 and spans one track, the row of 40 pixels.

The bar has no `width` and no `height`. A child of a grid stretches to fill the tracks it's placed in. Run the editor:

![A lighter grey bar runs across the top of the window. The rest of the window is almost black.](images/02-top-bar.png)

The bar is 40 pixels tall and as wide as the window. The other two rows are still empty, so below the bar you see the root.

### What if I count from 0?

> ![Pip, oops](images/pip-oops.svg)
>
> **Pip:** I count from 0 all day, so the first time I placed a panel I wrote `GridPlacement::start(0)`. Try it on the top bar's `grid_row`, and run the editor.

The editor builds without a complaint. Then, as it starts, it stops with a panic. One of the lines it leaves in the terminal is this:

```text
Invalid start value of 0.: InvalidZeroIndex
```

The compiler couldn't warn you. `start` takes a plain number, and it only looks at that number when the program runs. The line above the message says where the program stopped. It names a file inside Bevy, because that's where the number is checked. Grid lines are numbered from 1, in Bevy as in CSS, so there is no line 0. Put the `1` back.

## The other four panels

Add two more colours below the one for `BAR`:

```rust
const DOCK: Color = Color::srgb(0.16, 0.17, 0.2);
const VIEWPORT: Color = Color::srgb(0.11, 0.12, 0.14);
```

Then add the four panels inside the brackets of `Children`, below the top bar's `BackgroundColor(BAR)`:

```rust
            --
            #LeftDock
            Node {
                grid_column: GridPlacement::start(1),
                grid_row: GridPlacement::start_span(2, 2),
            }
            BackgroundColor(DOCK)
            --
            #Viewport
            Node {
                grid_column: GridPlacement::start(2),
                grid_row: GridPlacement::start(2),
            }
            BackgroundColor(VIEWPORT)
            --
            #BottomPanel
            Node {
                grid_column: GridPlacement::start(2),
                grid_row: GridPlacement::start(3),
            }
            BackgroundColor(DOCK)
            --
            #RightDock
            Node {
                grid_column: GridPlacement::start(3),
                grid_row: GridPlacement::start_span(2, 2),
            }
            BackgroundColor(DOCK)
```

Every panel begins with `--`, which ends the entity above it. Find each panel in the drawing of the grid as you read its two lines:

- `#LeftDock` starts at column line 1. `start_span(2, 2)` starts it at row line 2 and runs it down over two tracks, to the bottom of the window.
- `#Viewport` takes the cell in the middle, at column line 2 and row line 2.
- `#BottomPanel` sits under the viewport, in the same column and one row further down.
- `#RightDock` is the left dock's twin, in the third column.

The docks and the bottom panel share one colour, `DOCK`. The viewport is darker than the panels around it, so the eye goes to where the level will be. Run the editor:

![The editor's window, divided into five empty panels in shades of dark grey. A lighter bar runs across the top. Below it, a tall panel stands on the left and a wider tall panel on the right. Between them sits a darker panel, the viewport, with a lower panel under it. Thin, almost black lines separate the panels.](images/02-panels.png)

> ![Pip, proud](images/pip-proud.svg)
>
> **Pip:** Five panels! Squint a little and it's an editor already. An empty one, but an editor.

### How big is each panel?

Bevy works out every size from the tracks. My window is 1280 wide and 720 tall. The fixed columns take 260 and 320 of the width, and the two gaps take 2 each. The flex column gets what's left, which is `1280 - 260 - 320 - 4 = 696`. The rows go the same way, with `720 - 40 - 200 - 4 = 476`. So the viewport is 696 wide and 476 tall.

Now drag a corner of the window. The docks keep their width, and the top bar and the bottom panel keep their height. Everything the window gains or loses goes to the viewport. If your window opens at another size, such as the 1600 by 900 from chapter 1's first challenge, the same holds. Your docks are as wide as mine, and your viewport is larger.

### What happens without the two dashes?

> ![Pip, oops](images/pip-oops.svg)
>
> **Pip:** Those two dashes are small, and I've lost a panel to them more than once. Delete the `--` line above `#BottomPanel`, and run the editor.

![The window with four panels: the bar across the top, the two tall docks and the bottom panel. Where the viewport was, the space is almost black.](images/02-no-separator.png)

The editor builds without a warning, and the viewport is gone. Where it was, you look straight at the root.

Without the separator, the lines of the viewport and the lines of the bottom panel describe one entity. BSN doesn't mind that a component is written twice, because that's what a patch is for. The second `Node` changes the fields it names in the first one, so the row becomes 3. The second name and the second colour replace the first ones. One entity is left where there were two. It's the bottom panel, and nothing sits in the viewport's cell.

When a panel goes missing, look for a missing `--` first. Put the `--` back.

## Tidy up

Run the two tools that keep the code neat:

```bash
cargo fmt
cargo clippy
```

`cargo fmt` has less to do than you might expect. It formats Rust, and it doesn't know BSN. A line that's out of step between the braces of `bsn!` stays out of step, so the indentation in there is yours to keep. `cargo clippy` ends without a warning:

```text
    Checking bevy-editor v0.1.0 (/path/to/bevy-editor)
    Finished `dev` profile [optimized + debuginfo] target(s) in 1.13s
```

Then commit your work:

```bash
git add .
git commit -m "Divide the window into panels"
```

## Make it yours

Two small challenges to try on your own. Chapter 3 works the same with or without them. Both change `root` in `layout.rs`.

1. **A status bar.** Many editors keep a thin bar along the bottom edge for messages. Give the grid a fourth row of 24 pixels, and add a sixth panel named `StatusBar` that fills that row from the left edge to the right.
2. **A bottom panel across the window.** Let the bottom panel run under both docks, from the left edge to the right. The docks have to end one row earlier to make room.

<details>
<summary>Show the answers</summary>

1. In `grid_template_rows`, add a track below the one of 200 pixels:

   ```rust
                   GridTrack::px(24.0),
   ```

   Then add the panel at the end of the children, below the right dock's `BackgroundColor(DOCK)`:

   ```rust
               --
               #StatusBar
               Node {
                   grid_column: GridPlacement::start_span(1, 3),
                   grid_row: GridPlacement::start(4),
               }
               BackgroundColor(BAR)
   ```

   The docks still span two tracks from row line 2, so they end above the new bar.

2. Give both docks this row, in place of their `start_span(2, 2)`:

   ```rust
                   grid_row: GridPlacement::start(2),
   ```

   And give the bottom panel these two lines, in place of its own:

   ```rust
                   grid_column: GridPlacement::start_span(1, 3),
                   grid_row: GridPlacement::start(3),
   ```

</details>

The pictures in the chapters to come show the layout as this chapter leaves it. When you've seen your changes work, put the file back as it was in your last commit:

```bash
git restore src/layout.rs
```

## Recap

- The editor's window has a top bar, two docks, a bottom panel and the viewport. A dock is a place at the side of the window that holds a panel.
- The layout lives in its own module, `layout`, and a function is its plugin.
- A scene describes an entity to spawn, and BSN is the notation it's written in. `bsn!` describes one entity and `bsn_list!` a list of them, with `--` between two entities, `#Name` for a name, `Children [ ... ]` for children and `@function()` to include another scene.
- A component in BSN is a patch. It sets the fields it names and leaves the rest alone, so it needs no `..default()`.
- `scene.spawn()` makes a system that spawns what the function returns, and `Startup` runs it once.
- The user interface needs a camera, and Bevy draws it on top of what the camera shows.
- A grid divides a box into tracks. A fixed track keeps its size, and a flex track takes what's left. A child is placed by grid lines, which are numbered from 1.

The finished code for this chapter is in [`steps/02-the-panels`](https://github.com/JohannesCleve/bevy-editor/tree/main/tutorial/steps/02-the-panels). If something behaves differently on your machine, compare your files with those.

> ![Pip, wink](images/pip-wink.svg)
>
> **Pip:** Five panels, and not a thing in any of them. That's about to change, one panel at a time.
