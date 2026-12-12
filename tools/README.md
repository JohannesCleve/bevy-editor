# Tools for checking the editor

These tools run the editor once with a screenshot and, if asked, with made-up
mouse and keyboard input, so a change can be checked in the running editor
before it is handed over. They are not part of the editor.

## Files

- `shoot.sh NAME [RUN]` builds a copy of the editor with `shot.rs` and, when
  `RUN` is given, `probe.rs`, runs it once, and writes `NAME.png`,
  `NAME-dock.png` (the right dock) and `NAME.log` to `target/shots`. It prints
  the log's `PROBE` lines and any warning.
- `shot.rs` logs the screen's scale factor and the size of every named node in
  logical pixels, saves a screenshot after 5 seconds, and quits 2 seconds later.
- `probe.rs` plays one run of input through Bevy's own picking and focus
  systems: clicks, double-clicks, drags in steps, keys, Tab and Shift. It logs
  what each step changed: the selection, the scene tree's rows, the focus, the
  inspector's texts and boxes, the place and scale of every named entity, the
  window's cursor, and how often a panel rebuilt its children. Its top comment
  lists the runs.

## Settings

Set these in the environment of `shoot.sh`:

- `SHOT_AT` and `SHOT_END` move the screenshot and the end of a run, in seconds.
  A run longer than about 7 seconds needs a later `SHOT_END`.
- `OUT` writes the files to another folder.
- `SRC` builds the sources of another folder, such as an export of `master`, to
  compare a change with the code before it.

## Things to know

- The copy lives in `target/editor-shot` and has its own package name,
  `editor-shot`. With the editor's own name, its build would stand in for the
  editor's in `target/`, and Cargo would not notice.
- The window opens on the screen for a few seconds. A hidden window, one
  without the focus, or a locked screen gives a black screenshot while the log
  still looks right.
- A screenshot does not show the mouse cursor. `probe.rs` logs the window's
  cursor instead.
- Stop a run only through its own process. `cargo run` starts the editor under
  the same path, so stopping by name, as `pkill` or `killall` does, also closes
  an editor someone has open.
- The log is coloured. Remove the colour codes before searching it, for example
  with `sed $'s/\x1b\\[[0-9;]*m//g'`.
- The run always logs one `Skipped event Destroyed` warning as it quits.
