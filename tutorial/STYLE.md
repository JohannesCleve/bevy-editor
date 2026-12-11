# How the tutorial is written

This guide is for anyone who writes or changes a chapter, person or agent. It covers the voice, the shape of a chapter and the rules that keep every command, output and picture true. [README.md](README.md) says what each file is for, and [tools/README.md](tools/README.md) says how to check a chapter.

When this guide and a chapter disagree, the newest chapter shows the intent. Fix the guide.

## The reader

The reader has finished Plus Out in Bevy, or has read the guides [Rust for Bevy](https://johannescleve.com/guides/rust-for-bevy/) and [How Bevy thinks](https://johannescleve.com/guides/how-bevy-thinks/). They can read Rust, and they know what entities, components, resources, systems and plugins are. They have never built a tool like an editor. By the end of the series they should be able to build an editor for a game of their own. Each chapter teaches what its code needs, and no more.

An idea those guides cover gets one sentence of reminder and a link to the guide, not a full explanation. Save the explaining for what is new: how an editor is put together, and the parts of Bevy an editor leans on.

Keep the reader moving. Something visible happens every few minutes: a test passes, an error appears on purpose, the window changes. No stretch of the chapter is only words.

## Pip

Pip is the series' teacher, a plain rounded gold star with a face. He has no props and no pocket. He is "he". His personality shows in his moods and in what he says.

He speaks only in a blockquote that starts with his picture. The picture's file name is his mood:

```markdown
> ![Pip, curious](images/pip-curious.svg)
>
> **Pip:** Find out! In `main.rs`, change `Startup` to `Update`, and run the editor.
```

- A Pip line is one to three short sentences, spoken to "you". He is warm and a little excited, and he may use an exclamation mark.
- He reacts, asks the reader to try something, owns up to a mistake he once made, or teases what comes next. He never carries a step the prose needs. A reader who skips every blockquote can still follow the chapter.
- The prose around him is his voice too, but calm and exact. Jokes stay in the blockquotes.
- A chapter has four to seven asides. Put prose between any two.

His eight moods, each a picture in `images/`:

| Mood | Use it for |
| --- | --- |
| happy | the opening of every chapter, and moments of delight |
| curious | asking the reader to try or predict something |
| thinking | a picture for an idea that's hard to see |
| surprised | a result that looks like magic, or a striking number |
| proud | a milestone the reader just reached |
| oops | breaking something on purpose, or a mistake Pip made |
| calm | reassurance |
| wink | the teaser that ends a chapter |

The eight pictures are copies from the Plus Out in Bevy repository, where they are cut from one sheet in `tutorial/tools/pip/`. Only the eyes, the brows, the mouth and a slight tilt change between moods. To add a mood, draw it on that sheet first, then copy the new picture here.

## Voice and sentences

- Write to "you", in the present tense. "We" fits work done together ("before we write any code"), and "let's" belongs to Pip.
- Write short sentences with one idea each. A longer sentence is fine when it carries a fact with its reason.
- Use no em or en dashes. Use a full stop or a comma instead. Use no semicolons in prose.
- Contractions are welcome: "don't", "it's", "you'll".
- Be concrete. Name the file, the line and the number: "three panels down the left side", not "some panels".
- Never call a step simple, easy or obvious.
- Spell the British way, with -ize: colour, centre, licence (the noun), favourite, grey, maths, neighbour, but optimize and organize. Code, crate names and tool output keep their own spelling, such as `Color`, `JustifyContent::Center` and `[unoptimized + debuginfo]`.
- A `##` heading names a task or a thing, in a few words: "Add Bevy", "The editor's window", "A panel on the left". A `###` heading is a question the reader would ask: "Why a plugin?", "What if Bevy can't find the font?".

`tools/check_prose.py` finds dashes, American spellings and -ise forms. `tools/check.sh` runs it on every chapter.

## The shape of a chapter

Every chapter follows this order. Start a new chapter from a copy of the newest one.

1. The front matter. [README.md](README.md) lists its fields.
2. The title, as `# 1. A window`.
3. Pip, happy. In two or three sentences he recalls the last chapter and says what this one brings.
4. One paragraph on what the chapter builds, in the stages the reader will see. When the result can be seen, end it with "This is where the chapter ends:" and the final picture.
5. **You will end with** and the same words as `endsWith` in the front matter.
6. The task sections, each a `##`. Each one:
   - says which file to open and where the new code goes: "Open `Cargo.toml` and add this line below the one for Bevy:"
   - shows the code, a whole file when it's new and only the new lines when it grows, indented as they sit in the file
   - explains it in bullets that each start with the code they're about, one bullet per new idea
   - runs it and shows what happens, as output in a `text` block or as a picture, and says what to notice. A warning that a later step clears is shown and named: "Nothing reads the panel yet. The inspector will, so leave the warning for now."
7. The reader's questions, each a `###` right after the step it's about. The answer takes a few sentences, and the best answer is an experiment.
8. At least one experiment that breaks the code on purpose. Pip, oops or curious, says what to change. The chapter shows the real output, explains it and ends with "Put … back." Pick breakages that teach the reader to read an error they will meet on their own.
9. A Go deeper box, where more depth would slow the main path. It sits right after the step it deepens.
10. `## Tidy up`: `cargo fmt`, `cargo clippy`, the summary lines of `cargo test` once the project has tests, and a commit whose message is the chapter's title.
11. `## Make it yours`. It opens with "Two small challenges to try on your own. Chapter 2 works the same with or without them.", with the next chapter's number. The challenges are numbered, each with a bold title. The answers sit in `<details>` with the summary "Show the answers". When the next chapter's pictures depend on the code, a line after the answers tells the reader to put the changes back, where a reader who never opens the answers sees it too.
12. `## Recap`: one bullet per idea, in the words the chapter made bold.
13. The step link: "The finished code for this chapter is in [`steps/NN-name`](https://github.com/JohannesCleve/bevy-editor/tree/main/tutorial/steps/NN-name). If something behaves differently on your machine, compare your files with those."
14. Pip, wink: what is still missing, and what the next chapter makes of it.

A chapter takes a reader 25 to 60 minutes. Put your estimate in `minutes`, and keep it honest rather than trimming it to fit.

## Terms and depth

- A new term is bold where it's explained. It gets one short explanation, enough for the code in front of the reader.
- Every bold term has an entry in `glossary.yml` under its chapter, with its `kind` and what it `means`. The site's build fails when a chapter doesn't write one of its glossary terms in bold. A bold word missing from the glossary fails nothing, so add each one yourself.
- Teach each big idea once, in the chapter that first needs it. After that, point back to it: "like the window in chapter 1". An idea the reader already knows from Plus Out in Bevy or the guides gets a one-sentence reminder and a link instead.
- When the editor's code is an example of a general idea, name the idea once, such as a single source of truth or the command pattern. It gives the reader a word to search for.
- A line the reader must type but can't yet connect to anything gets a `###` question or a Go deeper box, not one sentence.
- Optional depth sits in `<details class="deeper">`, with a summary that starts "Go deeper:". The chapter makes sense to a reader who never opens one. Link out to official sources, such as the Rust book, Bevy's docs or MDN.
- The answer to a small puzzle sits in `<details>`, so the reader can think first.

## Code and output

- Every command and every output is real. It comes from the chapter's replay, which applies the chapter's code in order and runs its commands. Nothing is typed by hand.
- A `bash` block is what to type. A `text` block is output. A `rust` or `toml` block is code, and so is an `html` block, a page, and an `sh` block, a shell script file.
- A `text` block may leave lines out, and a line of three dots marks the gap. Every line it shows comes from a run. The replays write the work folder as `/path/to/bevy-editor`, so no output shows a real home folder.
- A test may be shown without its module's indentation. Any other block is shown as it sits in the file.
- Every snippet passes `cargo fmt --check`. Each step folder is a complete project that builds and passes its tests, and the replay writes it.
- Check every fact about Bevy, Rust or Cargo against the version the front matter names. Read the tagged examples and crate sources in `~/.cargo/registry/src/*/bevy-<version>/` and `bevy_*-<version>/`. Never write Bevy code from memory, because Bevy changes its API every few months.
- Links out of a chapter are full URLs. The site refuses a relative link.

## Pictures

- A picture of the editor is a native screenshot, saved as PNG during the replay at twice the window's size. Never use a browser screenshot or a JPEG, because both look soft on a high-density screen.
- A diagram is an SVG, drawn by the chapter's `tools/make_diagrams_NN.py`. All diagrams share one look:
  - a navy background `#0B1530`, raised panels `#16244A` and lines `#3D4F7F`
  - cream text `#F7ECD6` and dim captions `#9AA8CC`, in Fredoka at weight 600 (`Fredoka, ui-rounded, system-ui, sans-serif`)
  - lime `#C6FF2E` for what's new, or for what the reader's own code defines
  - at most 684 wide, with rounded corners
  - a `<title>`, and a `<desc>` that describes the whole picture in words.
- Every picture has alt text that says what it shows, with counts that are right: "Five panels surround the viewport, and three planets sit inside it". Count again after every change to the picture.
- A picture's file name starts with its chapter's number, such as `01-the-editor.svg`.

## Writing a chapter

1. Wait for the go-ahead. The first reader reads and tests each chapter before the next one is written, and a go-ahead names one chapter.
2. Read the previous chapter and its step folder. There is no finished program to read. The series and the editor grow together. The repository's root, `Cargo.toml` and `src/`, is the owner's own project, typed by hand from the chapters. An agent never edits it.
3. Write the chapter and its replay together. Every chapter has a replay, chapter 1 included. Move the chapter's entry out of `coming` in `series.yml`, and add its terms to `glossary.yml`.
4. Run the replay with `--write-step`, then `tools/check.sh NN` until it passes. Build the site, which checks links and the glossary.
5. Read the chapter once more as the reader, and compare every picture with its alt text.
6. Commit. A push needs the owner's yes, and so does a redeploy of the site.
