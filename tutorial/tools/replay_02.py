"""Replays tutorial chapter 2 from chapter 1's step folder, in the chapter's order.

Every snippet the chapter shows is applied here as an edit, every command the
chapter runs is run here, and its output is saved to OUT/NN-name.txt, with the
work folder's path written as /path/to/bevy-editor. The editor is run for a few
seconds at a time, so windows open and close on the screen while it replays.

Pictures come from shot.rs, which a run of the editor gets for one build. It
also logs the size of every named node, and the replay checks those sizes
against the ones the chapter quotes.

Cargo works offline. The build folder is kept in the repo's
target/tutorial-replay between runs, linked in as the work folder's target/, so
Bevy compiles once.

With --write-step, the reader's finished project is copied to
steps/02-the-panels. Without it, the reader's files must equal that folder's.

Usage: python3 -I replay_02.py REPO OUT [--write-step]
"""
import os
import pathlib
import re
import shutil
import subprocess
import sys
import time

REPO = pathlib.Path(sys.argv[1])
OUT = pathlib.Path(sys.argv[2])
WRITE_STEP = "--write-step" in sys.argv
WORK = OUT / "bevy-editor"
STEP = REPO / "tutorial/steps/02-the-panels"
TARGET = REPO / "target/tutorial-replay"  # shared with the other replays
SHOT_RS = pathlib.Path(__file__).resolve().parent / "shot.rs"
shutil.rmtree(OUT, ignore_errors=True)
# shutil.copy gives every file a new timestamp. The build folder is shared, so a
# file that kept its old one could look older than another chapter's build of
# the same crate, and Cargo would run that build instead of this chapter's code.
shutil.copytree(REPO / "tutorial/steps/01-a-window", WORK, copy_function=shutil.copy)
TARGET.mkdir(parents=True, exist_ok=True)
os.symlink(TARGET, WORK / "target")
subprocess.run(["git", "init", "-q"], cwd=WORK, check=True)
SRC = WORK / "src"
MAIN, LAYOUT = SRC / "main.rs", SRC / "layout.rs"
EDITOR = WORK / "target/debug/bevy-editor"
ENV = dict(os.environ, CARGO_NET_OFFLINE="true")
runs = 0


def save(name, text):
    global runs
    runs += 1
    text = re.sub(r"\x1b\[[0-9;]*m", "", text)  # Bevy colours its log lines
    (OUT / f"{runs:02d}-{name}.txt").write_text(text.replace(str(WORK), "/path/to/bevy-editor"))


def edit(path, anchor, new, before=False):
    text = path.read_text()
    assert text.count(anchor) == 1, f"anchor not unique in {path.name}: {anchor!r}"
    path.write_text(text.replace(anchor, new + anchor if before else anchor + new))


def replace(path, old, new):
    text = path.read_text()
    assert text.count(old) == 1, f"not unique in {path.name}: {old!r}"
    path.write_text(text.replace(old, new))


def run(name, *command):
    start = time.monotonic()
    done = subprocess.run(command, cwd=WORK, capture_output=True, text=True, env=ENV)
    save(name, done.stdout + done.stderr + f"\n[replay: exit {done.returncode}, {time.monotonic() - start:.1f} s]\n")
    return done.returncode


def passes(name, *command):
    """Runs a command that the chapter says ends well, without a warning."""
    assert run(name, *command) == 0, f"{name} failed"
    assert "warning" not in (OUT / f"{runs:02d}-{name}.txt").read_text(), f"{name} warned"


def shoot(name):
    """Builds the editor as it stands and saves a native screenshot of it to OUT/name.png.

    Returns the size of every named node, in logical pixels. The build must end
    without a warning, because the chapter runs the editor at each of these
    moments. main.rs is put back afterwards.
    """
    passes(f"build-{name}", "cargo", "build")
    kept = MAIN.read_text()
    shutil.copy(SHOT_RS, SRC / "shot.rs")
    edit(MAIN, "use bevy::prelude::*;\n", "\nmod shot;\n")
    edit(MAIN, "        .run();\n", "        .add_plugins(shot::plugin)\n", before=True)
    try:
        assert subprocess.run(["cargo", "build", "-q"], cwd=WORK, env=ENV).returncode == 0, f"{name} did not build"
        path = (OUT / f"{name}.png").resolve()
        done = subprocess.run([EDITOR], cwd=WORK, env=dict(ENV, SHOT_PATH=str(path)),
                              capture_output=True, text=True, timeout=60)
        save(f"shot-{name}", done.stdout + done.stderr + f"\n[replay: exit {done.returncode}]\n")
        assert path.exists(), f"no screenshot at {path}"
        sizes = {node: (float(width), float(height))
                 for node, width, height in re.findall(r"NODE (\w+) ([\d.]+)x([\d.]+)", done.stdout + done.stderr)}
        print(f"{name}: {sizes}")
        return sizes
    finally:
        MAIN.write_text(kept)
        (SRC / "shot.rs").unlink()


LAYOUT_FIRST = """//! The editor's layout: one box that fills the window, divided into panels.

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
"""
MOD = """
mod layout;
"""
ADD_PLUGIN = """        .add_plugins(layout::plugin)
"""
ROOT_COLOUR = """// The layout's colours.
const BACKGROUND: Color = Color::srgb(0.08, 0.08, 0.09);

"""
ROOT_ENTRY = """        --
        @root()
"""
ROOT = """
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
"""
GRID = """            display: Display::Grid,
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
"""
BAR_COLOUR = """const BAR: Color = Color::srgb(0.2, 0.21, 0.24);
"""
TOP_BAR = """        Children [
            #TopBar
            Node {
                grid_column: GridPlacement::start_span(1, 3),
                grid_row: GridPlacement::start(1),
            }
            BackgroundColor(BAR)
        ]
"""
PANEL_COLOURS = """const DOCK: Color = Color::srgb(0.16, 0.17, 0.2);
const VIEWPORT: Color = Color::srgb(0.11, 0.12, 0.14);
"""
PANELS = """            --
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
"""
STATUS_TRACK = """                GridTrack::px(24.0),
"""
STATUS_BAR = """            --
            #StatusBar
            Node {
                grid_column: GridPlacement::start_span(1, 3),
                grid_row: GridPlacement::start(4),
            }
            BackgroundColor(BAR)
"""
DOCK_ROW = """                grid_row: GridPlacement::start(2),
"""
WIDE_BOTTOM = """                grid_column: GridPlacement::start_span(1, 3),
                grid_row: GridPlacement::start(3),
"""

# A module for the layout.
LAYOUT.write_text(LAYOUT_FIRST)
edit(MAIN, "use bevy::prelude::*;\n", MOD)
edit(MAIN, "        }))\n", ADD_PLUGIN)
assert shoot("x-camera") == {}

# A box that fills the window.
edit(LAYOUT, "pub fn plugin(app: &mut App) {\n", ROOT_COLOUR, before=True)
edit(LAYOUT, "        Camera2d\n", ROOT_ENTRY)
LAYOUT.write_text(LAYOUT.read_text() + ROOT)
assert shoot("x-root") == {"Root": (1280, 720)}
replace(LAYOUT, "height: percent(100),", "height: percent(50),")
assert shoot("02-half-height") == {"Root": (1280, 360)}
replace(LAYOUT, "height: percent(50),", "height: percent(100),")

# The grid, and the top bar in it.
edit(LAYOUT, "            height: percent(100),\n", GRID)
edit(LAYOUT, "const BACKGROUND: Color = Color::srgb(0.08, 0.08, 0.09);\n", BAR_COLOUR)
edit(LAYOUT, "        BackgroundColor(BACKGROUND)\n", TOP_BAR)
assert shoot("02-top-bar") == {"Root": (1280, 720), "TopBar": (1280, 40)}

# Counting from 0: the editor builds, then stops as it starts.
replace(LAYOUT, "grid_row: GridPlacement::start(1),", "grid_row: GridPlacement::start(0),")
passes("build-line-zero", "cargo", "build")
done = subprocess.run([EDITOR], cwd=WORK, env=ENV, capture_output=True, text=True, timeout=30)
save("run-line-zero", done.stdout + done.stderr + f"\n[replay: exit {done.returncode}]\n")
assert done.returncode == 101, "line 0 did not panic"
replace(LAYOUT, "grid_row: GridPlacement::start(0),", "grid_row: GridPlacement::start(1),")

# The other four panels.
edit(LAYOUT, "const BAR: Color = Color::srgb(0.2, 0.21, 0.24);\n", PANEL_COLOURS)
edit(LAYOUT, "            BackgroundColor(BAR)\n", PANELS)
PANEL_SIZES = {
    "Root": (1280, 720),
    "TopBar": (1280, 40),
    "LeftDock": (260, 678),
    "Viewport": (696, 476),
    "BottomPanel": (696, 200),
    "RightDock": (320, 678),
}
assert shoot("02-panels") == PANEL_SIZES
finished = LAYOUT.read_text()

# A window of another size: the fixed tracks keep their size, and the viewport gets the rest.
kept_main = MAIN.read_text()
edit(MAIN, '                title: "Bevy Editor".into(),\n', "                resolution: (1000, 600).into(),\n")
assert shoot("x-smaller-window") == {
    "Root": (1000, 600),
    "TopBar": (1000, 40),
    "LeftDock": (260, 558),
    "Viewport": (416, 356),
    "BottomPanel": (416, 200),
    "RightDock": (320, 558),
}
MAIN.write_text(kept_main)

# No camera: the root has no window to fill, so it shrinks to its fixed tracks. The picture is black.
replace(LAYOUT, "        Camera2d\n        --\n", "")
assert shoot("x-no-camera")["Root"] == (260 + 2 + 2 + 320, 40 + 2 + 2 + 200)
LAYOUT.write_text(finished)

# A missing separator: two panels become one, without a warning.
replace(LAYOUT, "            BackgroundColor(VIEWPORT)\n            --\n", "            BackgroundColor(VIEWPORT)\n")
assert shoot("02-no-separator") == {name: size for name, size in PANEL_SIZES.items() if name != "Viewport"}
LAYOUT.write_text(finished)

# Tidy up. rustfmt doesn't know BSN: a line that's out of step inside bsn! passes its check.
replace(LAYOUT, "            #Viewport\n", "      #Viewport\n")
passes("fmt-check-out-of-step", "cargo", "fmt", "--check")
LAYOUT.write_text(finished)
passes("fmt-check", "cargo", "fmt", "--check")
passes("clippy", "cargo", "clippy")

if WRITE_STEP:
    shutil.rmtree(STEP, ignore_errors=True)
    shutil.copytree(WORK, STEP, ignore=shutil.ignore_patterns("target", ".git"), symlinks=True)
    print("wrote", STEP)
for name in [".gitignore", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "src/main.rs", "src/layout.rs"]:
    print(name, "matches the step folder:", (WORK / name).read_text() == (STEP / name).read_text())

# Make it yours, answer 1: a status bar.
edit(LAYOUT, "                GridTrack::px(200.0),\n", STATUS_TRACK)
LAYOUT.write_text(LAYOUT.read_text().replace("            BackgroundColor(DOCK)\n        ]\n",
                                             "            BackgroundColor(DOCK)\n" + STATUS_BAR + "        ]\n"))
sizes = shoot("x-status-bar")
assert sizes["StatusBar"] == (1280, 24) and sizes["LeftDock"] == (260, 652) and sizes["Viewport"] == (696, 450), sizes
LAYOUT.write_text(finished)

# Make it yours, answer 2: the bottom panel across the whole window.
text = LAYOUT.read_text()
assert text.count("                grid_row: GridPlacement::start_span(2, 2),\n") == 2
text = text.replace("                grid_row: GridPlacement::start_span(2, 2),\n", DOCK_ROW)
bottom = "                grid_column: GridPlacement::start(2),\n                grid_row: GridPlacement::start(3),\n"
assert text.count(bottom) == 1
LAYOUT.write_text(text.replace(bottom, WIDE_BOTTOM))
sizes = shoot("x-wide-bottom")
assert sizes["BottomPanel"] == (1280, 200) and sizes["LeftDock"] == (260, 476) and sizes["RightDock"] == (320, 476), sizes
LAYOUT.write_text(finished)
