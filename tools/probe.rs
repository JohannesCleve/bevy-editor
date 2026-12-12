//! Plays one run of made-up input through Bevy's own picking and focus
//! systems: it clicks and drags rows of the scene tree, shapes in the viewport
//! and fields in the inspector, types keys, and logs what each step changed.
//! `tools/shoot.sh NAME RUN` wires it in next to `shot.rs` (see
//! `tools/README.md`). The runs, picked with PROBE:
//! plain (no clicks), select (click the Rectangle row), move (Rectangle row, then
//! Circle row), clear (Rectangle row, then the dock's empty area), rename
//! (Rectangle row, then rename Circle), nudge (Rectangle row, then move it to
//! x 12.5, y -40.333), root (click the Scene row), scale (Rectangle row, then
//! set its scale to 1.5 x 0.5), wide (Rectangle row, then move it to x -1234.56,
//! y -1234.56), select-circle (click the Circle row), select-triangle (click the
//! Triangle row),
//! shape (click the Circle in the viewport), shape-move (Circle, then Triangle),
//! shape-clear (Triangle, then the viewport's empty space), shape-miss
//! (Rectangle, then inside the Triangle's bounding box but outside its outline,
//! then Rectangle, then just outside the Circle's edge on a diagonal),
//! shape-inside (just inside the Circle's edge on a diagonal), row-then-shape
//! (Rectangle row, then the Circle), phantom (log the hover map at the window's
//! centre and over the viewport's empty space, clicking each), resize (resize
//! the window to 1200 x 800, then click the Circle), bars (Rectangle row, then
//! the left dock's bar, then the viewport's bar). A bar is clicked at the centre
//! of its title.
//! The scene tabs: tab-add ("+", near its lower right corner), tab-back ("+",
//! then the Scene tab), tab-hidden-pick ("+", then where the first scene's Circle
//! sits), tab-clears (Rectangle row, "+", the Scene tab), tab-same (Rectangle row,
//! then the Scene tab, already current), tab-new-root ("+", then the Scene 2 row),
//! tab-three ("+" twice, then the Scene 2 tab), tab-pick-after ("+", the Scene
//! tab, then the Triangle). A tab is clicked at the centre of its name. Each log
//! also lists the tabs as shown, with the current one in brackets, the scene
//! tree's rows, and how many entities carry a `Mesh2d`.
//! Closing tabs, where a close button is clicked at its centre:
//! close-current-last ("+", then close Scene 2), close-current-middle ("+" twice,
//! the Scene 2 tab, close Scene 2), close-before ("+" twice, close Scene),
//! close-after ("+" twice, the Scene tab, close Scene 3), close-keeps-selection
//! ("+", the Scene tab, the Rectangle row, close Scene 2), close-clears-selection
//! (the Rectangle row, close Scene), close-all (close Scene, wait past the
//! screenshot, then "+"), close-name ("+", close Scene, "+"), close-not-tab ("+",
//! the Scene tab, close Scene 2). Every step of a click's way up through the tab
//! strip is logged with the current scene at that moment.
//! Renaming in the scene tree, where a double-click is two presses and releases
//! 0.2 s apart (Bevy counts a press within 500 ms of the last click as the next
//! click) and keys go in as `KeyboardInput` messages, as a real keyboard's do, one
//! key per step with Shift around a capital: rename-start (double-click Circle),
//! rename-typed (Circle, type Ball, for a picture of the caret),
//! rename-enter (Circle, type Ball, Enter), rename-root (Scene, type Level, Enter),
//! rename-escape (Circle, type Ball, Escape, then wait about a second),
//! rename-blur-row (Circle, type Ball, click the Triangle row), rename-blur-view
//! (Circle, type Ball, click the viewport's empty space), rename-empty (Circle,
//! Backspace, Enter), rename-single (one click on Circle), rename-twice (Circle to
//! Ball, then Ball to Sun), rename-close ("+", the Scene tab, double-click the
//! Scene row, type Gone, close Scene), rename-new-scene ("+", Scene 2 to Menu,
//! "+"), rename-click-inside (Circle, type Ball, click inside the field, type
//! s, Enter), rename-double-inside (Circle, type Ball, double-click inside the
//! field, Enter). The rows log shows a field as `[text|selected text]` and the log
//! says which entity has input focus.
//! Editing the position in the inspector, where a field is clicked at its centre
//! and `Inspector(index)` counts the fields in reading order (x, y, w, h): pos-enter (Circle, x, type -300, Enter),
//! pos-x-then-y (Circle, x, type -300, y, type 50, Enter), pos-focus (Circle, x),
//! pos-escape (Circle, x, type 999, Escape, then wait about a second),
//! pos-blur-row (Circle, x, type -300, the Triangle row), pos-blur-view (Circle,
//! y, type 40, the viewport's empty space), pos-comma (Circle, x, type 12,5,
//! Enter), pos-invalid (Circle, x, type abc, Enter, then x, Backspace, Enter),
//! pos-untouched (Rectangle row, move it to x 12.3456 from the probe, x, Enter),
//! pos-root (Scene row, x, type 100, Enter, then the Circle's new place at world
//! x -100), pos-close ("+", the Scene tab, Circle, x, type 5, close Scene),
//! pos-rename-then-field (double-click Circle, type Ball, x). The log lists the
//! inspector's texts, a field as `[text|selected text]`, each text's box in
//! logical pixels, every named entity's translation and every named entity's
//! scale.
//! Editing the size: size-enter (Rectangle, w, type 240, Enter), size-height
//! (Circle, h, type 80, Enter), size-negative (Rectangle, w, type -50, Enter),
//! size-zero (Rectangle, w, type 0, Enter, wait past the picture, w, type 100,
//! Enter), size-flipped (scale the Rectangle to -1 x 1 from the probe, the
//! Rectangle row, w, type 320, Enter), size-untouched (scale the Rectangle to
//! 1.23456 x 1 from the probe, the Rectangle row, w, Enter), size-escape
//! (Rectangle, w, type 999, Escape, then wait about a second), size-then-pos
//! (Rectangle, w, type 240, x, type 50, Enter).
//! The Tab key, where Shift+Tab holds Shift down for one step around the Tab:
//! key-tab-all (Circle, x, type -300, Tab, type 50, Tab, type 100, Tab, type 60,
//! Tab; the picture comes after the second Tab), key-tab-back (Circle, y,
//! Shift+Tab, Shift+Tab), key-tab-root (Scene row, x, Tab, Tab), key-tab-rename
//! (double-click Circle, type Ball, Tab), key-tab-nothing (Tab twice with
//! nothing selected, then the Circle and Tab), key-tab-enter (Circle, x, type 10,
//! Tab, type 20, Enter). The focus log names an inspector field by its letter.
//! Dragging a number, where a drag presses the primary button on a field's
//! centre, moves in steps to the given distances right of the press (negative
//! is left), logging after each step the window's cursor, the inspector's texts, which field has the
//! `SELECTED` border, the focus and every named entity's translation and scale
//! (`PROBE step`), then releases and logs: drag-x (Circle, drag x through 1, 2,
//! 3, 10, 20, 35, 53; the picture comes before the release at SHOT_AT=5.4),
//! drag-left (Circle, x through -1, -2, -3, -30, -80, -123), drag-click (Circle,
//! press and release on x), drag-jitter (Circle, x through 2), drag-no-jump
//! (Circle, x through 3, 4, 10), drag-fraction (Rectangle row, move it to x
//! 12.3456 from the probe, x through 3, 13), drag-width (Rectangle, w through 3,
//! 40, 83), drag-width-zero (Rectangle, w through -3, -100, -300, -200, -103),
//! drag-flipped (scale the Rectangle to -1 x 1 from the probe, the Rectangle
//! row, w through 3, 83), drag-out (Circle, x through -3, -100, -400, which is
//! over the viewport's empty space), drag-while-editing (Circle, y, type 50, x
//! through 3, 33), drag-focused (Circle, x, then x through 10, 30, then Enter),
//! drag-then-type (Circle, x through 3, 53, then x, type -300, Enter),
//! drag-after-tab (Circle, x, Tab, x through 3, 53), drag-root (Scene row, x
//! through 3, 103), drag-secondary (Circle, x with the secondary button through
//! 3, 50).
//! Enter on a selection, each logging the rows (a field as `[text|selected]`):
//! enter-row (click the Circle row, Enter, type Ball, Enter), enter-root (the
//! Scene row, Enter, type Level, Enter), enter-shape (click the Circle in the
//! viewport, Enter), enter-nothing (Enter with nothing selected, then after a
//! click on the dock's empty area), enter-escape (Circle row, Enter, type Ball,
//! Escape), enter-field (Circle, x, type -300, Enter: no rename may start).
//!
//! The cursor over a number, each logging `PROBE step` lines with the window's
//! cursor: cursor-hover (Circle, then the pointer on x, the window's centre, w
//! and the Triangle row), cursor-focused (Circle, click x and stay, then
//! Enter), cursor-drag-out (Circle, x through -3, -100, -400, release, wait),
//! cursor-click-row (Circle, the pointer on x, click the Scene row, back on x).
//!
//! Dragging rows of the scene tree, where a tree drag presses the primary button
//! on a row's centre, moves 1 pixel right, then moves to each target in turn with
//! the button held and releases there, and a target is a row at a height inside
//! it: its top quarter (an eighth of the way down), its middle, or its bottom
//! quarter (seven eighths down). After each move and after the release it logs
//! `PROBE tree`: the rows with their depth as indented (a row the drop outline
//! rings marked OUTLINED), the drop line's and the drop shade's boxes in logical
//! pixels or hidden, the selection, how often the tree's children were
//! replaced, and every named entity's local and global translation and scale.
//! Each drag over a row also logs `PROBE drag over` with the hit's position next
//! to the pointer's height in the hit node measured from the layout.
//! tree-up (Triangle into the top quarter of Circle), tree-up-picture (the
//! same, holding 15 steps before the
//! release for a picture at SHOT_AT=4), tree-down (Circle into the bottom quarter
//! of Triangle), tree-same (Circle into the top quarter of Rectangle), tree-group
//! (Triangle onto the middle of Circle, wait, click the Circle row, drag x
//! through 3, 53; the picture at 5 s falls between the drop and the x drag),
//! tree-group-picture (Triangle onto the middle of Circle, holding 15 steps, for
//! a picture at SHOT_AT=4), tree-group-scaled (scale the Rectangle to 2 x 1 from
//! the probe, then Circle onto the middle of Rectangle), tree-ungroup-above
//! (group as in tree-group, then Triangle into the top quarter of Rectangle),
//! tree-ungroup-root (group, then Triangle onto the middle of Scene),
//! tree-into-self (group, then Circle through the middle, top quarter and bottom
//! quarter of Triangle and then of Circle), tree-root (press Scene, then the
//! middle of Circle and of Rectangle), tree-below-group (group, then Rectangle
//! into the bottom quarter of Circle, holding 15 steps, for a picture at
//! SHOT_AT=5.5 and SHOT_END=10), tree-click (press Rectangle, move 2 pixels,
//! release, then double-click Circle), tree-out (Circle, the middle of Rectangle,
//! then release over the Triangle in the viewport), tree-renaming (double-click
//! Circle, type Ball, then Rectangle into the top quarter of the Ball row).
//! Below the last row of a group, 10 logical pixels from the row's left end
//! (left of the inner level's names) or 60 (right of them): tree-out-own
//! (group, then Triangle into its own bottom quarter at 10), tree-stay-own (the
//! same at 60), tree-out-last (Rectangle onto the middle of Triangle, then
//! Rectangle into its own bottom quarter at 10, holding 15 steps, for a picture
//! at SHOT_AT=5.5 and SHOT_END=10), tree-out-other (group, then Rectangle into
//! the bottom quarter of Triangle at 10).
//!
//! Runs longer than the harness's 7 s need SHOT_END, and SHOT_AT moves the
//! picture; both are seconds.
//! A viewport target is a point in world units, placed on screen from the
//! viewport node's computed layout: one world unit is one logical pixel and the
//! scene camera looks at the origin.
//! It also logs each new pair of pointer and camera that a backend reports a
//! hit on a 2D mesh for, and every time the scene tree's, the inspector's or the
//! scene tabs' children are replaced.

use bevy::asset::uuid::Uuid;
use bevy::camera::RenderTarget;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::InputFocus;
use bevy::picking::pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::window::{CursorIcon, PrimaryWindow, WindowRef};

use bevy::picking::hover::HoverMap;

use crate::inspector::Inspector;
use crate::scene::Scenes;
use crate::scene_tabs::SceneTabs;
use crate::scene_tree::SceneTree;
use crate::selection::Selection;
use crate::theme::{DROP_SHADE, SELECTED, VIEWPORT};
use crate::viewport::SceneView;

const POINTER: PointerId = PointerId::Custom(Uuid::from_u128(0x5eed));

pub fn plugin(app: &mut App) {
    app.add_observer(log_tab_clicks)
        .add_observer(log_drag_over)
        .init_resource::<Rebuilds>()
        .init_resource::<PeekTree>()
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(POINTER);
        })
        .add_systems(
            Update,
            (
                (drive, peek_tree).chain(),
                count_rebuilds::<SceneTree>,
                count_rebuilds::<Inspector>,
                count_rebuilds::<SceneTabs>,
                log_mesh_hits,
            ),
        );
}

/// How often each owned node's children were replaced, by the owner's marker.
#[derive(Resource, Default)]
struct Rebuilds(Vec<(&'static str, usize)>);

/// Set by `Op::TreePeek` for `peek_tree` to log the scene tree this frame.
#[derive(Resource, Default)]
struct PeekTree(bool);

/// The name a scene tree row shows: its text, or its rename field's text.
fn row_name(
    row: Entity,
    texts: &Query<(Entity, &Text)>,
    children: &Query<&Children>,
    fields: &Query<(Entity, &EditableText)>,
) -> Option<String> {
    texts
        .get(row)
        .ok()
        .map(|(_, text)| text.0.clone())
        .or_else(|| {
            let field = children.get(row).ok()?[0];
            fields.get(field).ok().map(|(_, f)| f.value().to_string())
        })
}

/// Logs the scene tree in one line. See `Op::TreePeek`.
#[allow(clippy::too_many_arguments)]
fn peek_tree(
    mut peek: ResMut<PeekTree>,
    tree: Single<&Children, With<SceneTree>>,
    rows: Query<(&ComputedNode, Has<Text>, Option<&Outline>)>,
    texts: Query<(Entity, &Text)>,
    children: Query<&Children>,
    fields: Query<(Entity, &EditableText)>,
    lines: Query<(&Node, &ComputedNode, &UiGlobalTransform, &BackgroundColor), Without<ChildOf>>,
    places: Query<(&Name, &Transform, &GlobalTransform)>,
    selection: Res<Selection>,
    rebuilds: Res<Rebuilds>,
) {
    if !std::mem::take(&mut peek.0) {
        return;
    }
    let shown: Vec<String> = tree
        .iter()
        .filter_map(|row| {
            let name = row_name(row, &texts, &children, &fields)?;
            let (node, text, outline) = rows.get(row).ok()?;
            // A row's text sits 4 logical pixels in, plus 16 per level. A field's
            // row pads by the levels alone.
            let pad = node.padding.min_inset.x * node.inverse_scale_factor();
            let depth = (pad - if text { 4.0 } else { 0.0 }) / 16.0;
            let lit = outline.is_some_and(|o| o.color == SELECTED);
            Some(format!(
                "{name}/{depth}{}",
                if lit { " OUTLINED" } else { "" }
            ))
        })
        .collect();
    // The boxes of the floating nodes with this background.
    let boxes = |color: Color| -> Vec<String> {
        lines
            .iter()
            .filter(|(.., background)| background.0 == color)
            .map(|(node, computed, transform, _)| {
                if node.display == Display::None {
                    return "hidden".to_string();
                }
                let scale = computed.inverse_scale_factor();
                let size = computed.size() * scale;
                let min = transform.translation * scale - size / 2.0;
                format!("{}x{} at ({}, {})", size.x, size.y, min.x, min.y)
            })
            .collect()
    };
    let (line, shade) = (boxes(SELECTED), boxes(DROP_SHADE));
    let selected = selection
        .0
        .and_then(|e| places.get(e).ok())
        .map(|(n, ..)| n.to_string());
    let tree_rebuilds = rebuilds
        .0
        .iter()
        .find(|(m, _)| *m == "SceneTree")
        .map_or(0, |(_, n)| *n);
    let mut places: Vec<String> = places
        .iter()
        .map(|(name, local, global)| {
            let (scale, _, translation) = global.to_scale_rotation_translation();
            format!(
                "{name} local ({}, {}) scale ({}, {}) global ({}, {}) scale ({}, {})",
                local.translation.x,
                local.translation.y,
                local.scale.x,
                local.scale.y,
                translation.x,
                translation.y,
                scale.x,
                scale.y
            )
        })
        .collect();
    places.sort();
    info!(
        "PROBE tree rows {shown:?}, line {line:?}, shade {shade:?}, selection {selected:?}, tree replaced {tree_rebuilds} times; {}",
        places.join("; ")
    );
}

/// Logs the hit of each drag over a scene tree row where the event starts, next
/// to the height of the pointer in the hit node measured from the layout, from
/// -0.5 at its top to 0.5 at its bottom.
fn log_drag_over(
    over: On<PointerDragOver>,
    nodes: Query<(&ComputedNode, &UiGlobalTransform)>,
    texts: Query<(Entity, &Text)>,
    children: Query<&Children>,
    fields: Query<(Entity, &EditableText)>,
    parents: Query<&ChildOf>,
) {
    if over.event_target() != over.original_event_target() {
        return;
    }
    let target = over.event_target();
    // A rename field's row is its parent.
    let name = row_name(target, &texts, &children, &fields).or_else(|| {
        let row = parents.get(target).ok()?.parent();
        row_name(row, &texts, &children, &fields).map(|n| format!("{n} (field)"))
    });
    let measured = nodes.get(target).ok().map(|(node, transform)| {
        let scale = node.inverse_scale_factor();
        let size = node.size() * scale;
        let centre = transform.translation * scale;
        (over.pointer.location().position - centre) / size
    });
    info!(
        "PROBE drag over {target} {name:?}: hit position {:?}, measured from layout {measured:?}",
        over.hit.position
    );
}

#[derive(Clone, Copy, Debug)]
enum Target {
    Row(&'static str),
    /// The scene tree's row with this name, or whose rename field holds it, at
    /// this fraction of its height from its top, at its horizontal centre.
    RowAt(&'static str, f32),
    /// The same, but this many logical pixels right of the row's left end.
    RowAtX(&'static str, f32, f32),
    /// The bar of the panel with this title.
    Bar(&'static str),
    DockEmpty,
    /// The name of the scene tab with this name.
    Tab(&'static str),
    /// The rename field, near its right end.
    Field,
    /// The inspector's field with this index from the left, at its centre.
    Inspector(usize),
    /// The close button of the scene tab with this name.
    Close(&'static str),
    /// The "+" after the tabs, offset in logical pixels from its centre.
    Open(Vec2),
    /// A point in world units, relative to the named shape's place.
    Shape(&'static str, Vec2),
    /// A point in world units.
    World(Vec2),
    WindowCentre,
}

#[derive(Clone, Copy, Debug)]
enum Op {
    Move(Target),
    Press,
    Release,
    /// Presses or releases this button where the pointer is.
    Button(PointerButton, ButtonState),
    /// Moves the pointer to this many logical pixels right of the last press.
    Step(f32),
    /// Logs the state a drag changes, in one line.
    Peek,
    /// Logs the scene tree in one line: its rows with their depth, the outlined
    /// row, the drop line, the selection, how often the tree's children were
    /// replaced, and every named entity's local and global translation and scale.
    TreePeek,
    Log,
    Rename(&'static str, &'static str),
    Nudge(&'static str, Vec2),
    Scale(&'static str, Vec3),
    Hover,
    Resize(Vec2),
    /// Does nothing for one step.
    Wait,
    /// Presses and releases a key in one step.
    Key(Press),
    /// Presses or releases the left Shift key alone, so that a key in a later
    /// step finds it held.
    Shift(ButtonState),
}

#[derive(Clone, Copy, Debug)]
enum Press {
    Char(char),
    Enter,
    Escape,
    Backspace,
    Tab,
}

fn double_click(target: Target) -> Vec<Op> {
    vec![
        Op::Move(target),
        Op::Press,
        Op::Release,
        Op::Press,
        Op::Release,
        Op::Log,
    ]
}

fn typed(text: &'static str) -> Vec<Op> {
    text.chars().map(|c| Op::Key(Press::Char(c))).collect()
}

/// The messages a real keyboard sends for `press`, down then up.
fn key_messages(press: Press, window: Entity) -> Vec<KeyboardInput> {
    let (key_code, logical_key, text) = match press {
        Press::Char(c) => {
            let code = match c.to_ascii_lowercase() {
                'a' => KeyCode::KeyA,
                'b' => KeyCode::KeyB,
                'c' => KeyCode::KeyC,
                'e' => KeyCode::KeyE,
                '-' => KeyCode::Minus,
                ',' => KeyCode::Comma,
                '.' => KeyCode::Period,
                d @ '0'..='9' => [
                    KeyCode::Digit0,
                    KeyCode::Digit1,
                    KeyCode::Digit2,
                    KeyCode::Digit3,
                    KeyCode::Digit4,
                    KeyCode::Digit5,
                    KeyCode::Digit6,
                    KeyCode::Digit7,
                    KeyCode::Digit8,
                    KeyCode::Digit9,
                ][d as usize - '0' as usize],
                'g' => KeyCode::KeyG,
                'l' => KeyCode::KeyL,
                'm' => KeyCode::KeyM,
                'n' => KeyCode::KeyN,
                'o' => KeyCode::KeyO,
                's' => KeyCode::KeyS,
                'u' => KeyCode::KeyU,
                'v' => KeyCode::KeyV,
                ' ' => KeyCode::Space,
                other => panic!("no key code for {other:?}"),
            };
            let logical = if c == ' ' {
                Key::Space
            } else {
                Key::Character(c.to_string().into())
            };
            (code, logical, Some(c.to_string().into()))
        }
        Press::Enter => (KeyCode::Enter, Key::Enter, Some("\r".into())),
        Press::Escape => (KeyCode::Escape, Key::Escape, None),
        Press::Backspace => (KeyCode::Backspace, Key::Backspace, None),
        Press::Tab => (KeyCode::Tab, Key::Tab, Some("\t".into())),
    };
    let message = |key_code, logical_key: Key, state, text| KeyboardInput {
        key_code,
        logical_key,
        state,
        text,
        repeat: false,
        window,
    };
    let shift = matches!(press, Press::Char(c) if c.is_ascii_uppercase());
    let mut messages = Vec::new();
    if shift {
        messages.push(message(
            KeyCode::ShiftLeft,
            Key::Shift,
            ButtonState::Pressed,
            None,
        ));
    }
    messages.push(message(
        key_code,
        logical_key.clone(),
        ButtonState::Pressed,
        text,
    ));
    messages.push(message(key_code, logical_key, ButtonState::Released, None));
    if shift {
        messages.push(message(
            KeyCode::ShiftLeft,
            Key::Shift,
            ButtonState::Released,
            None,
        ));
    }
    messages
}

/// Presses `button` on `target`, steps through `path` with a `Peek` after each
/// step, and releases.
fn drag_with(button: PointerButton, target: Target, path: &[f32]) -> Vec<Op> {
    let mut ops = vec![Op::Move(target), Op::Button(button, ButtonState::Pressed)];
    for &dx in path {
        ops.extend([Op::Step(dx), Op::Peek]);
    }
    ops.extend([Op::Button(button, ButtonState::Released), Op::Wait, Op::Log]);
    ops
}

fn drag(target: Target, path: &[f32]) -> Vec<Op> {
    drag_with(PointerButton::Primary, target, path)
}

/// Presses the primary button on the row named `from`, moves 1 pixel right,
/// then to each target in turn, holds for `hold` steps and releases, with a
/// `TreePeek` after each move and after the release.
fn tree_drag_hold(from: &'static str, path: &[Target], hold: usize) -> Vec<Op> {
    let mut ops = vec![
        Op::Move(Target::Row(from)),
        Op::Button(PointerButton::Primary, ButtonState::Pressed),
        Op::Step(1.0),
        Op::TreePeek,
    ];
    for &target in path {
        ops.extend([Op::Move(target), Op::TreePeek]);
    }
    ops.extend(vec![Op::Wait; hold]);
    ops.extend([
        Op::Button(PointerButton::Primary, ButtonState::Released),
        Op::Wait,
        Op::TreePeek,
    ]);
    ops
}

fn tree_drag(from: &'static str, path: &[Target]) -> Vec<Op> {
    tree_drag_hold(from, path, 0)
}

fn click(target: Target) -> [Op; 4] {
    // Each op waits 0.2 s, so the pointer rests a few frames before the press.
    [Op::Move(target), Op::Press, Op::Release, Op::Log]
}

fn plan() -> Vec<Op> {
    let run = std::env::var("PROBE").unwrap_or_else(|_| "select".into());
    if run == "plain" {
        return vec![Op::Log];
    }
    let shape = |name| click(Target::Shape(name, Vec2::ZERO));
    let empty = Target::World(Vec2::new(0.0, 160.0));
    let open = click(Target::Open(Vec2::ZERO));
    let tab = |name| click(Target::Tab(name));
    let close = |name| click(Target::Close(name));
    let circle = || double_click(Target::Row("Circle"));
    let key = |press| vec![Op::Key(press), Op::Log];
    let enter = || key(Press::Enter);
    let circle_shape = || shape("Circle").to_vec();
    let x_field = || click(Target::Inspector(0)).to_vec();
    let y_field = || click(Target::Inspector(1)).to_vec();
    let w_field = || click(Target::Inspector(2)).to_vec();
    let h_field = || click(Target::Inspector(3)).to_vec();
    let rectangle_shape = || shape("Rectangle").to_vec();
    let rectangle_row = || click(Target::Row("Rectangle")).to_vec();
    let tab_key = || key(Press::Tab);
    let shift_tab = || {
        vec![
            Op::Shift(ButtonState::Pressed),
            Op::Key(Press::Tab),
            Op::Shift(ButtonState::Released),
            Op::Log,
        ]
    };
    let x = Target::Inspector(0);
    let w = Target::Inspector(2);
    // Fractions of a row's height from its top: inside its top quarter, its
    // middle half and its bottom quarter.
    const TOP: f32 = 0.125;
    const MIDDLE: f32 = 0.5;
    const BOTTOM: f32 = 0.875;
    let at = |name, fraction| Target::RowAt(name, fraction);
    // The Triangle dropped on the middle of the Circle row.
    let group = || tree_drag("Triangle", &[at("Circle", MIDDLE)]);
    let shape_runs: Vec<Op> = match run.as_str() {
        "drag-x" => [
            circle_shape(),
            drag(x, &[1.0, 2.0, 3.0, 10.0, 20.0, 35.0, 53.0]),
        ]
        .concat(),
        "drag-left" => [
            circle_shape(),
            drag(x, &[-1.0, -2.0, -3.0, -30.0, -80.0, -123.0]),
        ]
        .concat(),
        "drag-click" => [circle_shape(), x_field(), vec![Op::Wait, Op::Log]].concat(),
        "drag-jitter" => [circle_shape(), drag(x, &[2.0])].concat(),
        "drag-no-jump" => [circle_shape(), drag(x, &[3.0, 4.0, 10.0])].concat(),
        "drag-fraction" => [
            rectangle_row(),
            vec![Op::Nudge("Rectangle", Vec2::new(12.3456, 0.0)), Op::Log],
            drag(x, &[3.0, 13.0]),
        ]
        .concat(),
        "drag-width" => [rectangle_shape(), drag(w, &[3.0, 40.0, 83.0])].concat(),
        "drag-width-zero" => [
            rectangle_shape(),
            drag(w, &[-3.0, -100.0, -300.0, -200.0, -103.0]),
        ]
        .concat(),
        "drag-flipped" => [
            vec![Op::Scale("Rectangle", Vec3::new(-1.0, 1.0, 1.0))],
            rectangle_row(),
            drag(w, &[3.0, 83.0]),
        ]
        .concat(),
        "drag-out" => [circle_shape(), drag(x, &[-3.0, -100.0, -400.0])].concat(),
        "cursor-hover" => [
            circle_shape(),
            vec![
                Op::Peek,
                Op::Move(x),
                Op::Peek,
                Op::Move(Target::WindowCentre),
                Op::Peek,
            ],
            vec![
                Op::Move(w),
                Op::Peek,
                Op::Move(Target::Row("Triangle")),
                Op::Peek,
            ],
        ]
        .concat(),
        "cursor-focused" => [
            circle_shape(),
            x_field(),
            vec![Op::Wait, Op::Peek],
            enter(),
            vec![Op::Wait, Op::Peek],
        ]
        .concat(),
        "cursor-drag-out" => [
            circle_shape(),
            drag(x, &[-3.0, -100.0, -400.0]),
            vec![Op::Wait, Op::Peek],
        ]
        .concat(),
        "cursor-click-row" => [
            circle_shape(),
            vec![Op::Move(x), Op::Peek],
            click(Target::Row("Scene")).to_vec(),
            vec![Op::Peek, Op::Move(x), Op::Peek],
        ]
        .concat(),
        "drag-while-editing" => [
            circle_shape(),
            y_field(),
            typed("50"),
            vec![Op::Log],
            drag(x, &[3.0, 33.0]),
        ]
        .concat(),
        "drag-focused" => [circle_shape(), x_field(), drag(x, &[10.0, 30.0]), enter()].concat(),
        "drag-then-type" => [
            circle_shape(),
            drag(x, &[3.0, 53.0]),
            x_field(),
            typed("-300"),
            enter(),
        ]
        .concat(),
        "drag-after-tab" => [circle_shape(), x_field(), tab_key(), drag(x, &[3.0, 53.0])].concat(),
        "drag-root" => [click(Target::Row("Scene")).to_vec(), drag(x, &[3.0, 103.0])].concat(),
        "drag-secondary" => [
            circle_shape(),
            drag_with(PointerButton::Secondary, x, &[3.0, 50.0]),
        ]
        .concat(),
        "rename-start" => circle(),
        // The last key goes in just before the picture, while the caret shows.
        "rename-typed" => [circle(), vec![Op::Wait; 8], typed("Ball"), vec![Op::Log]].concat(),
        "rename-enter" => [
            circle(),
            typed("Ball"),
            vec![Op::Log],
            enter(),
            vec![Op::Log],
        ]
        .concat(),
        "enter-row" => [
            click(Target::Row("Circle")).to_vec(),
            enter(),
            vec![Op::Wait; 3],
            typed("Ball"),
            vec![Op::Log],
            enter(),
            vec![Op::Wait; 3],
            vec![Op::Log],
        ]
        .concat(),
        "enter-root" => [
            click(Target::Row("Scene")).to_vec(),
            enter(),
            vec![Op::Wait; 3],
            typed("Level"),
            enter(),
            vec![Op::Wait, Op::Log],
        ]
        .concat(),
        "enter-shape" => [circle_shape(), enter(), vec![Op::Wait, Op::Log]].concat(),
        "enter-nothing" => [
            enter(),
            vec![Op::Wait, Op::Log],
            click(Target::DockEmpty).to_vec(),
            enter(),
            vec![Op::Wait, Op::Log],
        ]
        .concat(),
        "enter-escape" => [
            click(Target::Row("Circle")).to_vec(),
            enter(),
            vec![Op::Wait; 3],
            typed("Ball"),
            key(Press::Escape),
            vec![Op::Wait, Op::Log],
        ]
        .concat(),
        "enter-field" => [
            circle_shape(),
            x_field(),
            typed("-300"),
            enter(),
            vec![Op::Wait; 3],
            vec![Op::Log],
        ]
        .concat(),
        "rename-root" => [double_click(Target::Row("Scene")), typed("Level"), enter()].concat(),
        "rename-escape" => [
            circle(),
            typed("Ball"),
            vec![Op::Log],
            key(Press::Escape),
            vec![Op::Wait; 5],
            vec![Op::Log],
        ]
        .concat(),
        "rename-blur-row" => [
            circle(),
            typed("Ball"),
            vec![Op::Log],
            click(Target::Row("Triangle")).to_vec(),
            vec![Op::Log],
        ]
        .concat(),
        "rename-blur-view" => [
            circle(),
            typed("Ball"),
            vec![Op::Log],
            click(empty).to_vec(),
            vec![Op::Log],
        ]
        .concat(),
        "rename-empty" => [circle(), key(Press::Backspace), enter()].concat(),
        "rename-single" => [
            click(Target::Row("Circle")).to_vec(),
            vec![Op::Wait, Op::Log],
        ]
        .concat(),
        "rename-twice" => [
            circle(),
            typed("Ball"),
            enter(),
            double_click(Target::Row("Ball")),
            typed("Sun"),
            enter(),
        ]
        .concat(),
        "rename-close" => [
            open.to_vec(),
            tab("Scene").to_vec(),
            double_click(Target::Row("Scene")),
            typed("Gone"),
            close("Scene").to_vec(),
            vec![Op::Log],
        ]
        .concat(),
        "rename-new-scene" => [
            open.to_vec(),
            double_click(Target::Row("Scene 2")),
            typed("Menu"),
            enter(),
            open.to_vec(),
        ]
        .concat(),
        "rename-double-inside" => [
            circle(),
            typed("Ball"),
            double_click(Target::Field),
            enter(),
        ]
        .concat(),
        "rename-click-inside" => [
            circle(),
            typed("Ball"),
            click(Target::Field).to_vec(),
            typed("s"),
            vec![Op::Log],
            enter(),
        ]
        .concat(),
        "pos-enter" => [circle_shape(), x_field(), typed("-300"), enter()].concat(),
        "pos-x-then-y" => [
            circle_shape(),
            x_field(),
            typed("-300"),
            vec![Op::Log],
            y_field(),
            typed("50"),
            enter(),
        ]
        .concat(),
        "pos-focus" => [circle_shape(), x_field()].concat(),
        "pos-escape" => [
            circle_shape(),
            x_field(),
            typed("999"),
            vec![Op::Log],
            key(Press::Escape),
            vec![Op::Wait; 5],
            vec![Op::Log],
        ]
        .concat(),
        "pos-blur-row" => [
            circle_shape(),
            x_field(),
            typed("-300"),
            click(Target::Row("Triangle")).to_vec(),
        ]
        .concat(),
        "pos-blur-view" => [
            circle_shape(),
            y_field(),
            typed("40"),
            click(empty).to_vec(),
        ]
        .concat(),
        "pos-comma" => [circle_shape(), x_field(), typed("12,5"), enter()].concat(),
        "pos-invalid" => [
            circle_shape(),
            x_field(),
            typed("abc"),
            vec![Op::Log],
            enter(),
            x_field(),
            key(Press::Backspace),
            enter(),
        ]
        .concat(),
        "pos-untouched" => [
            click(Target::Row("Rectangle")).to_vec(),
            vec![Op::Nudge("Rectangle", Vec2::new(12.3456, 0.0)), Op::Log],
            x_field(),
            enter(),
        ]
        .concat(),
        "pos-root" => [
            click(Target::Row("Scene")).to_vec(),
            x_field(),
            typed("100"),
            enter(),
            click(Target::World(Vec2::new(-100.0, 0.0))).to_vec(),
        ]
        .concat(),
        "pos-close" => [
            open.to_vec(),
            tab("Scene").to_vec(),
            circle_shape(),
            x_field(),
            typed("5"),
            vec![Op::Log],
            close("Scene").to_vec(),
            vec![Op::Wait, Op::Log],
        ]
        .concat(),
        "pos-rename-then-field" => {
            [circle(), typed("Ball"), x_field(), vec![Op::Wait, Op::Log]].concat()
        }
        "size-enter" => [rectangle_shape(), w_field(), typed("240"), enter()].concat(),
        "size-height" => [circle_shape(), h_field(), typed("80"), enter()].concat(),
        "size-negative" => [rectangle_shape(), w_field(), typed("-50"), enter()].concat(),
        "size-zero" => [
            rectangle_shape(),
            w_field(),
            typed("0"),
            enter(),
            vec![Op::Wait; 7],
            w_field(),
            typed("100"),
            enter(),
        ]
        .concat(),
        "size-flipped" => [
            vec![Op::Scale("Rectangle", Vec3::new(-1.0, 1.0, 1.0))],
            rectangle_row(),
            w_field(),
            typed("320"),
            enter(),
        ]
        .concat(),
        "size-untouched" => [
            vec![Op::Scale("Rectangle", Vec3::new(1.23456, 1.0, 1.0))],
            rectangle_row(),
            w_field(),
            enter(),
        ]
        .concat(),
        "size-escape" => [
            rectangle_shape(),
            w_field(),
            typed("999"),
            vec![Op::Log],
            key(Press::Escape),
            vec![Op::Wait; 5],
            vec![Op::Log],
        ]
        .concat(),
        "size-then-pos" => [
            rectangle_shape(),
            w_field(),
            typed("240"),
            x_field(),
            typed("50"),
            vec![Op::Log],
            enter(),
        ]
        .concat(),
        "key-tab-all" => [
            circle_shape(),
            x_field(),
            typed("-300"),
            tab_key(),
            typed("50"),
            tab_key(),
            typed("100"),
            tab_key(),
            typed("60"),
            tab_key(),
        ]
        .concat(),
        "key-tab-back" => [circle_shape(), y_field(), shift_tab(), shift_tab()].concat(),
        "key-tab-root" => [
            click(Target::Row("Scene")).to_vec(),
            x_field(),
            tab_key(),
            tab_key(),
        ]
        .concat(),
        "key-tab-rename" => [circle(), typed("Ball"), tab_key(), vec![Op::Wait, Op::Log]].concat(),
        "key-tab-nothing" => [
            vec![Op::Log],
            tab_key(),
            tab_key(),
            circle_shape(),
            tab_key(),
        ]
        .concat(),
        "key-tab-enter" => [
            circle_shape(),
            x_field(),
            typed("10"),
            tab_key(),
            typed("20"),
            enter(),
        ]
        .concat(),
        "shape" => shape("Circle").to_vec(),
        "shape-move" => [shape("Circle"), shape("Triangle")].concat(),
        "shape-clear" => [shape("Triangle"), click(empty)].concat(),
        "shape-miss" => [
            shape("Rectangle"),
            click(Target::Shape("Triangle", Vec2::new(-70.0, 70.0))),
            shape("Rectangle"),
            click(Target::Shape("Circle", Vec2::new(59.0, 59.0))),
        ]
        .concat(),
        "shape-inside" => click(Target::Shape("Circle", Vec2::new(54.0, 54.0))).to_vec(),
        "root" => click(Target::Row("Scene")).to_vec(),
        "select-circle" => click(Target::Row("Circle")).to_vec(),
        "select-triangle" => click(Target::Row("Triangle")).to_vec(),
        "tree-up" => tree_drag("Triangle", &[at("Circle", TOP)]),
        "tree-up-picture" => tree_drag_hold("Triangle", &[at("Circle", TOP)], 15),
        "tree-down" => tree_drag("Circle", &[at("Triangle", BOTTOM)]),
        "tree-same" => tree_drag("Circle", &[at("Rectangle", TOP)]),
        "tree-group" => [
            group(),
            vec![Op::Wait; 8],
            click(Target::Row("Circle")).to_vec(),
            drag(x, &[3.0, 53.0]),
            vec![Op::TreePeek],
        ]
        .concat(),
        "tree-group-picture" => tree_drag_hold("Triangle", &[at("Circle", MIDDLE)], 15),
        "tree-group-scaled" => [
            vec![
                Op::Scale("Rectangle", Vec3::new(2.0, 1.0, 1.0)),
                Op::Wait,
                Op::TreePeek,
            ],
            tree_drag("Circle", &[at("Rectangle", MIDDLE)]),
        ]
        .concat(),
        "tree-ungroup-above" => [group(), tree_drag("Triangle", &[at("Rectangle", TOP)])].concat(),
        "tree-ungroup-root" => [group(), tree_drag("Triangle", &[at("Scene", MIDDLE)])].concat(),
        "tree-into-self" => [
            group(),
            tree_drag(
                "Circle",
                &[
                    at("Triangle", MIDDLE),
                    at("Triangle", TOP),
                    at("Triangle", BOTTOM),
                    at("Circle", MIDDLE),
                    at("Circle", TOP),
                    at("Circle", BOTTOM),
                ],
            ),
        ]
        .concat(),
        "tree-root" => tree_drag("Scene", &[at("Circle", MIDDLE), at("Rectangle", MIDDLE)]),
        "tree-out-own" => [
            group(),
            tree_drag("Triangle", &[Target::RowAtX("Triangle", BOTTOM, 10.0)]),
        ]
        .concat(),
        "tree-stay-own" => [
            group(),
            tree_drag("Triangle", &[Target::RowAtX("Triangle", BOTTOM, 60.0)]),
        ]
        .concat(),
        "tree-out-last" => [
            tree_drag("Rectangle", &[at("Triangle", MIDDLE)]),
            tree_drag_hold("Rectangle", &[Target::RowAtX("Rectangle", BOTTOM, 10.0)], 15),
        ]
        .concat(),
        "tree-out-other" => [
            group(),
            tree_drag("Rectangle", &[Target::RowAtX("Triangle", BOTTOM, 10.0)]),
        ]
        .concat(),
        "tree-below-group" => [
            group(),
            tree_drag_hold("Rectangle", &[at("Circle", BOTTOM)], 15),
        ]
        .concat(),
        "tree-click" => [
            vec![
                Op::Move(Target::Row("Rectangle")),
                Op::Button(PointerButton::Primary, ButtonState::Pressed),
                Op::Step(2.0),
                Op::TreePeek,
                Op::Button(PointerButton::Primary, ButtonState::Released),
                Op::Wait,
                Op::TreePeek,
            ],
            double_click(Target::Row("Circle")),
            vec![Op::TreePeek],
        ]
        .concat(),
        "tree-out" => tree_drag(
            "Circle",
            &[
                at("Rectangle", MIDDLE),
                Target::Shape("Triangle", Vec2::ZERO),
            ],
        ),
        "tree-renaming" => [
            circle(),
            typed("Ball"),
            vec![Op::Log],
            tree_drag("Rectangle", &[at("Ball", TOP)]),
            vec![Op::Wait, Op::Log],
        ]
        .concat(),
        "row-then-shape" => [click(Target::Row("Rectangle")), shape("Circle")].concat(),
        "phantom" => [
            vec![Op::Move(Target::WindowCentre), Op::Log, Op::Hover],
            click(Target::WindowCentre).to_vec(),
            vec![Op::Move(empty), Op::Log, Op::Hover],
            click(empty).to_vec(),
        ]
        .concat(),
        "tab-add" => click(Target::Open(Vec2::new(11.0, 11.0))).to_vec(),
        "tab-back" => [open, tab("Scene")].concat(),
        "tab-hidden-pick" => [open, shape("Circle")].concat(),
        "tab-clears" => [click(Target::Row("Rectangle")), open, tab("Scene")].concat(),
        "tab-same" => [click(Target::Row("Rectangle")), tab("Scene")].concat(),
        "tab-new-root" => [open, click(Target::Row("Scene 2"))].concat(),
        "tab-three" => [open, open, tab("Scene 2")].concat(),
        "tab-pick-after" => [open, tab("Scene"), shape("Triangle")].concat(),
        "close-current-last" => [open, close("Scene 2")].concat(),
        "close-current-middle" => [open, open, tab("Scene 2"), close("Scene 2")].concat(),
        "close-before" => [open, open, close("Scene")].concat(),
        "close-after" => [open, open, tab("Scene"), close("Scene 3")].concat(),
        "close-keeps-selection" => [
            open,
            tab("Scene"),
            click(Target::Row("Rectangle")),
            close("Scene 2"),
        ]
        .concat(),
        "close-clears-selection" => [click(Target::Row("Rectangle")), close("Scene")].concat(),
        // The screenshot at 5 s shows no scene. The "+" comes after it.
        "close-all" => [
            vec![Op::Log],
            close("Scene").to_vec(),
            vec![Op::Wait; 14],
            open.to_vec(),
        ]
        .concat(),
        "close-name" => [open, close("Scene"), open].concat(),
        "close-not-tab" => [open, tab("Scene"), close("Scene 2")].concat(),
        "resize" => [
            vec![Op::Resize(Vec2::new(1200.0, 800.0)), Op::Log, Op::Log],
            shape("Circle").to_vec(),
        ]
        .concat(),
        _ => Vec::new(),
    };
    if !shape_runs.is_empty() {
        return shape_runs;
    }
    let mut ops = click(Target::Row("Rectangle")).to_vec();
    match run.as_str() {
        "select" => {}
        "bars" => {
            ops.extend([click(Target::Bar("Scene")), click(Target::Bar("Viewport"))].concat())
        }
        "move" => ops.extend(click(Target::Row("Circle"))),
        "clear" => ops.extend(click(Target::DockEmpty)),
        "rename" => ops.extend([Op::Rename("Circle", "Circle 2"), Op::Log, Op::Log]),
        "nudge" => ops.extend([Op::Nudge("Rectangle", Vec2::new(12.5, -40.333)), Op::Log]),
        "wide" => ops.extend([
            Op::Nudge("Rectangle", Vec2::new(-1234.56, -1234.56)),
            Op::Log,
        ]),
        "scale" => ops.extend([
            Op::Scale("Rectangle", Vec3::new(1.5, 0.5, 1.0)),
            Op::Log,
            Op::Log,
        ]),
        other => panic!("unknown PROBE {other}"),
    }
    ops
}

#[allow(clippy::too_many_arguments)]
fn drive(
    time: Res<Time>,
    window: Single<(Entity, &mut Window), With<PrimaryWindow>>,
    views: Query<(&UiGlobalTransform, &ComputedNode, &PointerId), With<SceneView>>,
    hover_map: Res<HoverMap>,
    rows: Query<(&Text, &UiGlobalTransform, &ComputedNode)>,
    trees: Query<(&UiGlobalTransform, &ComputedNode), With<SceneTree>>,
    strip: Single<&Children, With<SceneTabs>>,
    ui: (
        Query<&Children>,
        Query<(&UiGlobalTransform, &ComputedNode)>,
        Query<&BackgroundColor>,
        Query<(Entity, &Text)>,
        Query<(), With<Mesh2d>>,
        Query<Entity, With<SceneTree>>,
        Query<Entity, With<Inspector>>,
    ),
    mut names: Query<(&mut Name, Option<&mut Transform>)>,
    selection: Res<Selection>,
    (fields, focus, mut keys): (
        Query<(Entity, &EditableText)>,
        Res<InputFocus>,
        MessageWriter<KeyboardInput>,
    ),
    mut inputs: MessageWriter<PointerInput>,
    mut ops: Local<Option<Vec<Op>>>,
    mut next: Local<usize>,
    mut at: Local<Vec2>,
    (mut pressed_at, borders, cursors, mut peek): (
        Local<Vec2>,
        Query<&BorderColor>,
        Query<&CursorIcon>,
        ResMut<PeekTree>,
    ),
) {
    let (children, nodes, backgrounds, texts, meshes, tree, inspectors) = ui;
    // Every child of the strip but the last is a tab, with its name and then its
    // close button as its children.
    let (open_button, tab_nodes) = strip.split_last().expect("open button");
    let labels: Vec<Entity> = tab_nodes
        .iter()
        .map(|&tab| children.get(tab).expect("label")[0])
        .collect();
    let tabs: Vec<(Entity, String, bool)> = tab_nodes
        .iter()
        .zip(&labels)
        .map(|(&tab, &label)| {
            let name = texts.get(label).expect("text").1.0.clone();
            let current = backgrounds.get(tab).is_ok_and(|b| b.0 == VIEWPORT);
            (tab, name, current)
        })
        .collect();
    // The inspector's fields in reading order, and the one field elsewhere.
    let inspector = inspectors.single().expect("inspector");
    let inspector_fields: Vec<Entity> = children
        .iter_descendants_depth_first(inspector)
        .filter(|&e| fields.contains(e))
        .collect();
    let ops = ops.get_or_insert_with(plan);
    let t = time.elapsed_secs();
    let Some(&op) = ops.get(*next) else { return };
    if t < 1.5 + 0.2 * *next as f32 {
        return;
    }
    *next += 1;
    let (window, mut window_size) = window.into_inner();
    let window = &window;
    let location = |position: Vec2| Location {
        target: RenderTarget::Window(WindowRef::Entity(*window))
            .normalize(Some(*window))
            .unwrap(),
        position,
    };
    match op {
        Op::Move(target) => {
            let (transform, node) = match target {
                // The bar above the root row is also named Scene.
                Target::Row(name) => rows
                    .iter()
                    .filter(|(text, ..)| text.0 == name)
                    .max_by(|a, b| a.1.translation.y.total_cmp(&b.1.translation.y))
                    .map(|(_, t, n)| (t, n))
                    .expect("row"),
                Target::RowAt(name, _) | Target::RowAtX(name, ..) => {
                    let row = tree
                        .iter()
                        .filter_map(|t| children.get(t).ok())
                        .flatten()
                        .copied()
                        .find(|&row| {
                            row_name(row, &texts, &children, &fields).as_deref() == Some(name)
                        })
                        .expect("row at");
                    nodes.get(row).expect("row at node")
                }
                // The root row is also named Scene. The bar's title is above it.
                // So is the Scene tab, which is not a title.
                Target::Bar(title) => texts
                    .iter()
                    .filter(|(entity, text)| text.0 == title && !labels.contains(entity))
                    .filter_map(|(entity, _)| nodes.get(entity).ok())
                    .min_by(|a, b| a.0.translation.y.total_cmp(&b.0.translation.y))
                    .expect("bar"),
                Target::DockEmpty => trees.single().expect("tree"),
                Target::Tab(name) | Target::Close(name) => {
                    let (tab, ..) = tabs.iter().find(|(_, n, _)| n == name).expect("tab");
                    let index = if matches!(target, Target::Tab(_)) {
                        0
                    } else {
                        1
                    };
                    let part = children.get(*tab).expect("tab children")[index];
                    nodes.get(part).expect("tab part node")
                }
                Target::Open(_) => nodes.get(*open_button).expect("open node"),
                Target::Field => {
                    let field = fields
                        .iter()
                        .map(|(e, _)| e)
                        .find(|e| !inspector_fields.contains(e))
                        .expect("field");
                    nodes.get(field).expect("field node")
                }
                Target::Inspector(index) => nodes
                    .get(inspector_fields[index])
                    .expect("inspector field node"),
                Target::Shape(..) | Target::World(_) | Target::WindowCentre => {
                    let (t, n, _) = views.single().expect("view");
                    (t, n)
                }
            };
            let scale = node.inverse_scale_factor();
            let mut position = transform.translation * scale;
            let world = match target {
                Target::Shape(name, offset) => {
                    let (_, place) = names
                        .iter()
                        .find(|(n, _)| n.as_str() == name)
                        .expect("shape");
                    Some(place.expect("transform").translation.truncate() + offset)
                }
                Target::World(point) => Some(point),
                _ => None,
            };
            match target {
                Target::DockEmpty => position.y += node.size().y * scale / 2.0 - 40.0,
                Target::RowAt(_, fraction) => {
                    position.y += (fraction - 0.5) * node.size().y * scale
                }
                Target::RowAtX(_, fraction, x) => {
                    position.y += (fraction - 0.5) * node.size().y * scale;
                    position.x += x - node.size().x * scale / 2.0;
                }
                Target::Field => position.x += node.size().x * scale / 2.0 - 12.0,
                Target::Close(_) => info!("PROBE close button is {}", node.size() * scale),
                Target::Open(offset) => {
                    info!("PROBE open button is {}", node.size() * scale);
                    position += offset
                }
                Target::WindowCentre => {
                    position = Vec2::new(window_size.width(), window_size.height()) / 2.0
                }
                _ => {}
            }
            if let Some(world) = world {
                // World y points up, screen y points down.
                position += Vec2::new(world.x, -world.y);
                info!(
                    "PROBE world {world} on a viewport of {} centred at {}",
                    node.size() * scale,
                    transform.translation * scale
                );
            }
            info!("PROBE move to {target:?} at {position}");
            inputs.write(PointerInput::new(
                POINTER,
                location(position),
                PointerAction::Move {
                    delta: position - *at,
                },
            ));
            *at = position;
        }
        Op::Button(button, state) => {
            let action = match state {
                ButtonState::Pressed => PointerAction::Press(button),
                ButtonState::Released => PointerAction::Release(button),
            };
            info!("PROBE {button:?} {state:?} at {}", *at);
            inputs.write(PointerInput::new(POINTER, location(*at), action));
            if state == ButtonState::Pressed {
                *pressed_at = *at;
            }
        }
        Op::Step(dx) => {
            let position = *pressed_at + Vec2::new(dx, 0.0);
            inputs.write(PointerInput::new(
                POINTER,
                location(position),
                PointerAction::Move {
                    delta: position - *at,
                },
            ));
            *at = position;
        }
        Op::TreePeek => peek.0 = true,
        Op::Peek => {
            let dx = at.x - pressed_at.x;
            let texts: Vec<String> = inspector_fields
                .iter()
                .filter_map(|&e| fields.get(e).ok())
                .map(|(_, field)| field.value().to_string())
                .collect();
            let lit: Vec<&str> = inspector_fields
                .iter()
                .zip(["x", "y", "w", "h"])
                .filter(|(e, _)| borders.get(**e).is_ok_and(|b| b.top == SELECTED))
                .map(|(_, letter)| letter)
                .collect();
            let focused = focus
                .get()
                .and_then(|e| inspector_fields.iter().position(|&f| f == e));
            let places: Vec<String> = names
                .iter()
                .filter_map(|(name, transform)| {
                    let t = transform?;
                    Some(format!(
                        "{name} ({}, {}) scale ({}, {})",
                        t.translation.x, t.translation.y, t.scale.x, t.scale.y
                    ))
                })
                .collect();
            info!(
                "PROBE step {dx}: cursor {:?}, fields {texts:?}, lit {lit:?}, focus {:?}, {}",
                cursors.iter().next(),
                focused.map(|i| ["x", "y", "w", "h"][i]),
                places.join(", ")
            );
        }
        Op::Press => {
            inputs.write(PointerInput::new(
                POINTER,
                location(*at),
                PointerAction::Press(PointerButton::Primary),
            ));
        }
        Op::Release => {
            inputs.write(PointerInput::new(
                POINTER,
                location(*at),
                PointerAction::Release(PointerButton::Primary),
            ));
        }
        Op::Log => {
            let name = selection
                .0
                .and_then(|e| names.get(e).ok())
                .map(|(n, _)| n.to_string());
            info!(
                "PROBE selection {:?} named {name:?} (window {}x{})",
                selection.0,
                window_size.width(),
                window_size.height()
            );
            let shown: Vec<String> = tabs
                .iter()
                .map(|(_, n, current)| {
                    if *current {
                        format!("[{n}]")
                    } else {
                        n.clone()
                    }
                })
                .collect();
            info!("PROBE tabs {}", shown.join(" "));
            let field_text = |entity: Entity| {
                fields.get(entity).ok().map(|(_, field)| {
                    let selected = field.editor().selected_text().unwrap_or("");
                    format!("[{}|{selected}]", field.value())
                })
            };
            let rows: Vec<String> = tree
                .iter()
                .filter_map(|t| children.get(t).ok())
                .flatten()
                .filter_map(|&row| {
                    texts
                        .get(row)
                        .ok()
                        .map(|(_, text)| text.0.clone())
                        .or_else(|| children.get(row).ok().and_then(|c| field_text(c[0])))
                })
                .collect();
            info!("PROBE rows {rows:?}, {} meshes", meshes.iter().count());
            let focused = focus.get().map(|e| {
                let kind = match inspector_fields.iter().position(|&f| f == e) {
                    Some(index) => format!("inspector field {}", ["x", "y", "w", "h"][index]),
                    None if fields.contains(e) => "the rename field".to_string(),
                    None => "not a field".to_string(),
                };
                let text = field_text(e).unwrap_or_default();
                format!("{e} ({kind}) {text}")
            });
            info!("PROBE focus {focused:?}, {} fields", fields.iter().count());
            let shown: Vec<String> = children
                .iter_descendants_depth_first(inspector)
                .filter_map(|e| {
                    texts
                        .get(e)
                        .ok()
                        .map(|(_, text)| text.0.clone())
                        .or_else(|| field_text(e))
                })
                .collect();
            info!("PROBE inspector {shown:?}");
            let boxes: Vec<String> = children
                .iter_descendants_depth_first(inspector)
                .filter(|&e| texts.contains(e) || fields.contains(e))
                .filter_map(|e| {
                    let (t, n) = nodes.get(e).ok()?;
                    let scale = n.inverse_scale_factor();
                    let size = n.size() * scale;
                    let min = t.translation * scale - size / 2.0;
                    Some(format!("{}x{} at ({}, {})", size.x, size.y, min.x, min.y))
                })
                .collect();
            info!("PROBE inspector boxes {}", boxes.join(", "));
            let places: Vec<String> = names
                .iter()
                .filter_map(|(name, transform)| {
                    let t = transform?.translation;
                    Some(format!("{name} ({}, {}, {})", t.x, t.y, t.z))
                })
                .collect();
            info!("PROBE positions {}", places.join(", "));
            let scales: Vec<String> = names
                .iter()
                .filter_map(|(name, transform)| {
                    let s = transform?.scale;
                    Some(format!("{name} ({}, {}, {})", s.x, s.y, s.z))
                })
                .collect();
            info!("PROBE scales {}", scales.join(", "));
        }
        Op::Rename(from, to) => {
            for (mut name, _) in &mut names {
                if name.as_str() == from {
                    name.set(to);
                    info!("PROBE renamed {from} to {to}");
                }
            }
        }
        Op::Hover => {
            let (.., view_pointer) = views.single().expect("view");
            for (label, pointer) in [("probe", POINTER), ("viewport", *view_pointer)] {
                let hits: Vec<String> = hover_map
                    .get(&pointer)
                    .into_iter()
                    .flatten()
                    .map(|(entity, hit)| {
                        let name = names.get(*entity).ok().map(|(n, _)| n.to_string());
                        format!(
                            "{entity} {name:?} camera {} depth {}",
                            hit.camera, hit.depth
                        )
                    })
                    .collect();
                info!("PROBE hover {label} pointer: {hits:?}");
            }
        }
        Op::Wait => {}
        Op::Key(press) => {
            info!("PROBE key {press:?}");
            keys.write_batch(key_messages(press, *window));
        }
        Op::Shift(state) => {
            info!("PROBE Shift {state:?}");
            keys.write(KeyboardInput {
                key_code: KeyCode::ShiftLeft,
                logical_key: Key::Shift,
                state,
                text: None,
                repeat: false,
                window: *window,
            });
        }
        Op::Resize(size) => {
            window_size.resolution.set(size.x, size.y);
            info!("PROBE resized the window to {size}");
        }
        Op::Nudge(which, to) => {
            for (name, transform) in &mut names {
                if let Some(mut transform) = transform
                    && name.as_str() == which
                {
                    transform.translation = to.extend(transform.translation.z);
                    info!("PROBE moved {which} to {to}");
                }
            }
        }
        Op::Scale(which, to) => {
            for (name, transform) in &mut names {
                if let Some(mut transform) = transform
                    && name.as_str() == which
                {
                    transform.scale = to;
                    info!("PROBE scaled {which} to {to}");
                }
            }
        }
    }
}

/// Logs each entity in the tab strip that a click reaches on its way up, with its
/// text (or its first child's) and the current scene before its own observers run.
fn log_tab_clicks(
    click: On<PointerClick>,
    strip: Single<Entity, With<SceneTabs>>,
    parents: Query<&ChildOf>,
    children: Query<&Children>,
    texts: Query<&Text>,
    names: Query<&Name>,
    scenes: Res<Scenes>,
) {
    let entity = click.event_target();
    let mut depth = 0;
    let mut at = entity;
    while at != *strip {
        let Ok(parent) = parents.get(at) else { return };
        at = parent.parent();
        depth += 1;
    }
    let text = texts
        .get(entity)
        .ok()
        .or_else(|| children.get(entity).ok().and_then(|c| texts.get(c[0]).ok()))
        .map(|t| t.0.clone());
    let current = scenes
        .current()
        .and_then(|r| names.get(r).ok())
        .map(Name::as_str);
    info!(
        "PROBE click reached {entity} at depth {depth} in the strip, text {text:?}, current {current:?}"
    );
}

fn count_rebuilds<M: Component>(
    nodes: Query<&Children, With<M>>,
    mut last: Local<Vec<Entity>>,
    mut count: Local<usize>,
    mut rebuilds: ResMut<Rebuilds>,
) {
    let Ok(children) = nodes.single() else { return };
    let now: Vec<Entity> = children.iter().collect();
    if now != *last && !now.is_empty() {
        *count += 1;
        let marker = std::any::type_name::<M>().rsplit("::").next().unwrap();
        info!("PROBE {marker} children replaced, {} times so far", *count);
        rebuilds.0.retain(|(m, _)| *m != marker);
        rebuilds.0.push((marker, *count));
    }
    *last = now;
}

fn log_mesh_hits(
    mut hits: MessageReader<bevy::picking::backend::PointerHits>,
    meshes: Query<&Name, With<Mesh2d>>,
    mut seen: Local<Vec<(PointerId, Entity)>>,
) {
    for hit in hits.read() {
        for (entity, data) in &hit.picks {
            let Ok(name) = meshes.get(*entity) else {
                continue;
            };
            let pair = (hit.pointer, data.camera);
            if !seen.contains(&pair) {
                seen.push(pair);
                info!(
                    "PROBE mesh hit {name} by {:?} through camera {}",
                    hit.pointer, data.camera
                );
            }
        }
    }
}
