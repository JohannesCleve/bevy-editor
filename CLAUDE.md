# A game editor in Bevy

A game editor built with Bevy, shaped like Godot's, and a tutorial series that teaches how to build it. Later the series makes a small game with the editor.

- `Cargo.toml` and `src/` are the owner's own copy of the editor. The owner types it by hand from the chapters, as the series' first reader. Never edit these files. Explain what to change and let the owner type it.
- `tutorial/` is the series: one Markdown chapter per file, the reader's project after each chapter in `tutorial/steps/`, and the tools that check it all. The site johannescleve.com reads the chapters from this folder.

There is no finished editor ahead of the chapters. The owner names each next piece, and the series and the editor grow together. Do not plan chapters the owner has not asked for.

## Writing the tutorial

Read these before you write or change a chapter:

- [tutorial/STYLE.md](tutorial/STYLE.md) covers Pip's voice, the shape of a chapter, terms, code, pictures and the steps to write one.
- [tutorial/tools/README.md](tutorial/tools/README.md) covers the replays and checks. `tutorial/tools/check.sh` must pass before a chapter is done.
- [tutorial/README.md](tutorial/README.md) covers the files, the front matter and where the code lives.

Then read the newest chapter in full. Its voice is the one to match.

## Rules

- Never write Bevy code from memory. Bevy changes its API every few months. Check every name against the version in use, in the tagged examples and crate sources under `~/.cargo/registry/src/*/bevy-<version>/` and `bevy_*-<version>/`. The same goes for Rust and Cargo.
- Write one tutorial chapter per go-ahead. The owner reads each chapter and types its code before the next one is written.
- Commit locally when the work is done. A push needs the owner's yes every time, and so does a redeploy of the site.
- Ask before downloading anything. The replays run Cargo offline.
- Commits use Conventional Commits, such as `docs(tutorial): add chapter 1, where the reader opens the editor's window`, with a body that says why. The author of a tutorial commit is the GitHub noreply address the existing tutorial commits use.
- Keep personal details out of every file: no email addresses and no home folder paths. Outputs in chapters show the work folder as `/path/to/bevy-editor`.
