# PWNY

The project is PWNY, the language is Pwny, the compiler is `pwnyc`, and the operating system is PwnSlopSy.

## Documentation
Documentation matters in this project. Every step must, in the same commit as its code:
- update `README.md`: status, checklist, and anything that changed for users
- update `docs/spec.md`, including the **[works]** marks
- update `docs/compiler.md` if the compiler's structure changed
- update the manual (`MANUALS/src`, see `MANUALS/README.md`), including its table of changes, the edition and
  date in `MANUALS/build.py`, and chapter 25 when a planned part of PwnSlopSy becomes real. Then build the PDF
  with `cargo build && python3 MANUALS/build.py`, and look at the changed pages
- add an entry to `docs/log.md`: what was added, and why it was done that way

Run the commands shown in the README before committing, and only describe what works as working.

## Checks
`cargo test` must pass.
