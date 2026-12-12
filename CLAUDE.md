# A game editor in Bevy

A game editor built with Bevy, shaped like Godot's. The owner builds it for fun. The fun is in designing the editor and using it, not in typing code.

- `Cargo.toml` and `src/` are the editor. The agent writes and tests this code.
- `tutorial/` is a tutorial series that teaches how to build the editor. It has been paused at chapter 2 since 2026-12-12, and its chapters and step folders describe the editor as it was then. Do not write or change chapters until the owner asks for the series to resume. The site johannescleve.com reads the chapters from this folder.

## How the editor grows

The editor grows one small piece at a time:

1. The owner says what they want next.
2. The agent builds that piece and nothing more.
3. The owner tests it in the editor.
4. The owner says what they want next. The agent may suggest a next feature, and the owner decides.

There is no roadmap. Do not build pieces the owner has not asked for.

Before you hand a piece over, run the editor and look at the result. A build that passes is not enough. Say what you checked and what you did not. `tools/shoot.sh` takes a picture of the editor and can click, drag and type in it first, see [tools/README.md](tools/README.md).

## Rules

- Never write Bevy code from memory. Bevy changes its API every few months. Check every name against the version in use, in the tagged examples and crate sources under `~/.cargo/registry/src/*/bevy-<version>/` and `bevy_*-<version>/`. The same goes for Rust and Cargo.
- Commit when a piece is done, then push it to `origin` (github.com/JohannesCleve/bevy-editor, a public repo). The owner said yes to every push of this repo on 2026-12-12. Never force-push. A redeploy of the site still needs the owner's yes every time.
- Ask before downloading anything, new crates included.
- Commits use Conventional Commits, such as `feat(editor): list the scene's entities in the left panel`, with a body that says why. The author of a commit the agent makes is the GitHub noreply address the existing commits use, never a work address. Check the address before every push.
- Keep personal details out of every file: no email addresses and no home folder paths.

## If the series resumes

Read these before you write or change a chapter:

- [tutorial/STYLE.md](tutorial/STYLE.md) covers Pip's voice, the shape of a chapter, terms, code, pictures and the steps to write one.
- [tutorial/tools/README.md](tutorial/tools/README.md) covers the replays and checks. `tutorial/tools/check.sh` must pass before a chapter is done.
- [tutorial/README.md](tutorial/README.md) covers the files, the front matter and where the code lives.

Then read the newest chapter in full. Its voice is the one to match. Outputs in chapters show the work folder as `/path/to/bevy-editor`.
