"""Replays tutorial chapter 1 from an empty folder, in the chapter's order.

Every snippet the chapter shows is applied here as an edit, every command the
chapter runs is run here, and its output is saved to OUT/NN-name.txt, with the
work folder's path written as /path/to/bevy-editor. The editor is run for a few
seconds at a time, so windows open and close on the screen while it replays.

Cargo works offline, and Bevy is added with the repo's Cargo.lock, so nothing
is downloaded and the versions are the ones the owner's project was built with.
The build folder is kept in the repo's target/tutorial-replay between runs,
linked in as the work folder's target/, so Bevy compiles once. Delete that
folder to time a first build.

With --write-step, the reader's finished project is copied to
steps/01-a-window. Without it, the reader's files must equal that folder's.

Usage: python3 -I replay_01.py REPO OUT [--write-step]
"""
import os
import pathlib
import re
import shutil
import signal
import subprocess
import sys
import time

REPO = pathlib.Path(sys.argv[1])
OUT = pathlib.Path(sys.argv[2])
WRITE_STEP = "--write-step" in sys.argv
WORK = OUT / "bevy-editor"
STEP = REPO / "tutorial/steps/01-a-window"
TARGET = REPO / "target/tutorial-replay"  # shared with later replays
shutil.rmtree(OUT, ignore_errors=True)
OUT.mkdir(parents=True)
TARGET.mkdir(parents=True, exist_ok=True)
CARGO, TOOLCHAIN, MAIN = WORK / "Cargo.toml", WORK / "rust-toolchain.toml", WORK / "src/main.rs"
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


def touch(path):
    """Gives the file a newer time, so cargo builds the editor's crate again."""
    path.write_text(path.read_text())


def run(name, *command, cwd=WORK):
    start = time.monotonic()
    done = subprocess.run(command, cwd=cwd, capture_output=True, text=True, env=ENV)
    save(name, done.stdout + done.stderr + f"\n[replay: exit {done.returncode}, {time.monotonic() - start:.1f} s]\n")
    return done.returncode


def passes(name, *command):
    """Runs a command that the chapter says ends well, without a warning."""
    assert run(name, *command) == 0, f"{name} failed"
    assert "warning" not in (OUT / f"{runs:02d}-{name}.txt").read_text(), f"{name} warned"


def play(name, seconds=8):
    """Runs the built editor for a while, then stops it, and saves what it printed."""
    editor = subprocess.Popen([WORK / "target/debug/bevy-editor"], cwd=WORK, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True, env=ENV)
    time.sleep(seconds)
    editor.send_signal(signal.SIGINT)
    try:
        output, _ = editor.communicate(timeout=10)
    except subprocess.TimeoutExpired:
        editor.kill()
        output, _ = editor.communicate()
    save(name, output + f"\n[replay: exit {editor.returncode}]\n")


PIN = """[toolchain]
channel = "1.100.1"
components = ["rustfmt", "clippy"]
"""
BEVY = 'bevy = "0.20.1"\n'
PROFILES = """
[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
"""
MAIN_FIRST = """use bevy::prelude::*;

fn main() {
    App::new().add_plugins(DefaultPlugins).run();
}
"""
MAIN_FINAL = """use bevy::prelude::*;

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
"""
TITLE = '                title: "Bevy Editor".into(),\n'
BIGGER = "                resolution: (1600, 900).into(),\n"
SMALLEST = """                resize_constraints: WindowResizeConstraints {
                    min_width: 960.0,
                    min_height: 540.0,
                    ..default()
                },
"""

# Make the project.
run("new", "cargo", "new", "bevy-editor", cwd=OUT)
os.symlink(TARGET, WORK / "target")
assert (WORK / ".git").is_dir(), "the chapter says that cargo new starts a Git repository"
TOOLCHAIN.write_text(PIN)
run("cargo-version", "cargo", "--version")
run("run-hello", "cargo", "run")

# Add Bevy.
edit(CARGO, "[dependencies]\n", BEVY)
CARGO.write_text(CARGO.read_text() + PROFILES)
shutil.copy(REPO / "Cargo.lock", WORK / "Cargo.lock")  # the versions the owner's project was built with
run("build-bevy", "cargo", "build")
touch(MAIN)
run("rebuild", "cargo", "build")

# Open the window.
MAIN.write_text(MAIN_FIRST)
passes("build-first-window", "cargo", "build")
play("play-first-window")

# Name the window.
MAIN.write_text(MAIN_FINAL)
passes("build-window", "cargo", "build")
play("play-window")
replace(MAIN, 'title: "Bevy Editor".into(),', 'title: "Bevy Editor",')
assert run("build-no-into", "cargo", "build") == 101, "the chapter shows a compile error here"
replace(MAIN, 'title: "Bevy Editor",', 'title: "Bevy Editor".into(),')

# Tidy up.
passes("fmt-check", "cargo", "fmt", "--check")
passes("clippy", "cargo", "clippy")

if WRITE_STEP:
    shutil.rmtree(STEP, ignore_errors=True)
    shutil.copytree(WORK, STEP, ignore=shutil.ignore_patterns("target", ".git"), symlinks=True)
    print("wrote", STEP)
for name in [".gitignore", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "src/main.rs"]:
    print(name, "matches the step folder:", (WORK / name).read_text() == (STEP / name).read_text())

# Make it yours, both answers, then put the file back.
kept = MAIN.read_text()
edit(MAIN, TITLE, BIGGER)
passes("challenge-bigger-fmt", "cargo", "fmt", "--check")
passes("challenge-bigger-clippy", "cargo", "clippy")
passes("challenge-bigger-build", "cargo", "build")
play("challenge-bigger-play", seconds=4)
MAIN.write_text(kept)
edit(MAIN, TITLE, SMALLEST)
passes("challenge-smallest-fmt", "cargo", "fmt", "--check")
passes("challenge-smallest-clippy", "cargo", "clippy")
passes("challenge-smallest-build", "cargo", "build")
play("challenge-smallest-play", seconds=4)
MAIN.write_text(kept)
