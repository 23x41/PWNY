# The manual

**[Read it: PwnSlopSy-Manual.pdf](PwnSlopSy-Manual.pdf)**

It teaches Pwny from the first program to starting a PC with no operating system, and has a
reference with every word and every message. Chapter 25 is the plan for PwnSlopSy, the operating
system, which doesn't exist yet.

## Changing it

The chapters are Markdown files in `src/`. After a change, build the PDF again:

```
cargo build
python3 MANUALS/build.py
```

That runs every program in the manual first and puts its real output on the page. If a program
doesn't do what the text says, or a message or word of the compiler is missing, nothing is built.
`cargo test` does the same check, without the PDF.

While writing, build only some chapters. Page numbers of the others stay empty:

```
python3 MANUALS/build.py --only 5,6 -o /tmp/draft.pdf
```

## What it needs

Checking needs Python 3, `nasm`, `ld` and `qemu-system-x86_64`. Building the PDF also needs these
packages (names from Debian, Ubuntu and Kali):

```
sudo apt install python3-markdown weasyprint python3-pil fonts-lato fonts-firacode fonts-dejavu
```

## What is where

| File | What it does |
|---|---|
| `src/*.md` | the chapters |
| `src/preface.html` | the first two pages |
| `build.py` | the list of chapters, the edition and date, and running the programs |
| `render.py` | turning chapters into pages, contents, index and cover |
| `drawings.py` | chessboards and diagrams |
| `style.css` | colors, fonts and layout |

## Writing a program into a chapter

The line that starts a code block says what should happen:

| Example | Meaning |
|---|---|
| ` ```pwny ` | a complete program; its output is printed below it |
| ` ```pwny want="42" ` | the same, and it must print exactly this |
| ` ```pwny body ` | only the inside of `opening` |
| ` ```pwny fail ` | must not compile; shows what `pwnyc` says |
| ` ```pwny warn ` | must give a warning |
| ` ```pwny resign ` | must stop with a message |
| ` ```pwny id=show part ` | a part that other blocks can use with `pre=show` |
| ` ```pwny bare shot=1 until="done" ` | starts a virtual PC and photographs its screen |
| ` ```boards ` | draws chessboards that a Pwny program worked out |
| ` ```exercises ` | the exercises; each needs an `{answer:...}` in `answers.md` |
