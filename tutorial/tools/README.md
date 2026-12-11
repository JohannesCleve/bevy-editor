# Tools that check the tutorial

These scripts make sure every command, output, step folder and picture in a chapter comes from a real run. They need Python 3 and the Rust toolchain that the step folders' `rust-toolchain.toml` names, and nothing else. Run them from the repository's root.

## Check chapters

```bash
tutorial/tools/check.sh
```

`check.sh` checks every chapter. Give it chapter numbers, such as `tutorial/tools/check.sh 03`, to check only those. For each chapter it:

1. checks the prose with `check_prose.py`
2. redraws the chapter's diagrams and compares them with `tutorial/images/`
3. replays the chapter, and fails when the reader's files differ from the step folder
4. checks the chapter's code blocks and outputs with `check_chapter.py`
5. compares the replay's pictures with `tutorial/images/`. A difference is only reported, because a screen with another scale factor draws other pixels. A picture that comes out all black means the editor's window drew no frames at that moment, for example while it was hidden. Run the check again.

Every chapter has a replay, chapter 1 included. A chapter without one fails.

Replays run the editor for a few seconds at a time, so windows open and close on the screen. Everything runs with Cargo offline, so the crates must already be in Cargo's cache. Outputs go to `target/tutorial-out/NN/`. Bevy's build for the replays is kept in `target/tutorial-replay/`, so Bevy compiles only once. That first replay compiles all of Bevy and checks it with clippy, which took about eight minutes on an M1 Pro. After it, checking chapter 1 takes under a minute. Each replay copies the previous step folder with new timestamps, so Cargo always rebuilds the reader's own crate, and never runs another chapter's build of it by mistake. Delete `target/tutorial-replay/` to time a reader's first build.

## What each file does

- `replay_NN.py REPO OUT [--write-step]` replays chapter NN. Chapter 1's replay starts from an empty folder at `OUT/bevy-editor`. Every later replay copies the previous chapter's step folder there. It applies every snippet of the chapter in order, and runs every command the chapter runs. Each command's output goes to `OUT/NN-name.txt`, with the work folder written as `/path/to/bevy-editor`. A replay may also keep the source files of each stage in `OUT/snapshots/`. With `--write-step` it writes the finished project to the chapter's step folder. Without it, it prints a line `<file> matches the step folder: True` or `False` for each file it compares, and `check.sh` fails on any `False`.
- `check_chapter.py CHAPTER REPLAY OUT STEP [--allow FIRST_LINE ...]` checks that every `rust`, `toml`, `wgsl`, `html` and `sh` block of a chapter appears in one of the replay's strings, the step folder or a snapshot, that every line of a `text` block appears in an output, and that every `json` block holds the same data as one line of an output, however it's laid out. It treats timings, thread numbers and log times as equal. `--allow` skips blocks no replay can produce, such as a folder tree, by their first line. `check.sh` lists each chapter's allowed blocks.
- `check_prose.py CHAPTER ...` finds em and en dashes, American spellings and -ise forms in the prose, outside code and links.
- `shot.rs` takes the pictures. A replay copies it into the reader's editor for one build. After five seconds it logs the size of every named node, saves a native screenshot to the path in `SHOT_PATH`, and quits. It is never part of a step folder.
- `make_diagrams_NN.py OUT_DIR` draws chapter NN's diagrams as SVG. The palette and fonts are in [STYLE.md](../STYLE.md). Two runs give the same bytes, so `check.sh` can compare them with `tutorial/images/`.

Pip's eight pictures, `tutorial/images/pip-<mood>.svg`, are copies from the Plus Out in Bevy repository, where they are cut from one sheet. A new mood is drawn there first, then copied here.

## Write the replay for a new chapter

Copy the newest replay and keep its helpers:

- `edit(path, anchor, new)` puts new code after an anchor that occurs exactly once, or before it with `before=True`. `replace(path, old, new)` swaps text that occurs exactly once. Both stop the replay when the text isn't there, so a snippet that no longer fits fails loudly.
- `run(name, *command)` runs a command in the work folder and saves its output.
- `passes(name, *command)` does the same, and stops the replay when the command fails or prints a warning. Use it where the chapter says a command ends well.
- `play(name, seconds)` runs the built editor for a few seconds, stops it, and saves its log.
- `shoot(name)` builds the editor as it stands, which must end without a warning, then runs it with `shot.rs` and saves `OUT/name.png`. It returns the size of every named node in logical pixels, so the replay can check the sizes a chapter quotes. Name a picture the chapter shows `NN-name`, and one that is only for you to look at `x-name`.
- `touch(path)` gives a file a newer time, so Cargo builds the reader's crate again. Use it before a build whose time the chapter quotes.

Then write the chapter's steps as edits, in the chapter's order:

1. Keep each snippet as a string in the replay, written exactly as the chapter shows it, so `check_chapter.py` finds it.
2. Run what the chapter runs, right where the chapter runs it. Use the saved outputs in the chapter.
3. Replay each break-it-on-purpose experiment and each Make it yours answer too, and put the files back afterwards.
4. Name every picture `NN-name.png`, so `check.sh` compares it with `tutorial/images/`. Copy a new picture into `tutorial/images/` by hand.
5. Add the chapter's allowed blocks to `allowed()` in `check.sh`, if it has any.

Run the replay with `--write-step` once the chapter is done, and then `check.sh NN`. Run it twice to be sure the pictures don't change between runs.
