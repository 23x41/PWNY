# Project log

Newest step last.

## Step 1: language spec and examples

Added `docs/spec.md` and 10 programs in `examples/`.

- Pwny is a usable language with a chess design. Programs written as literal chess games were
  ruled out because an operating system couldn't be written that way.
- Numbers never change type on their own; `promote` and `underpromote` make it visible.
- Files use `.pwny` because the existing Pawn language already uses `.pwn`.

## Step 2: smallest program through every stage

`opening { checkmate 42; }` compiles to a Linux program that exits with 42.

- The compiler is written in Rust and generates its own assembly instead of using LLVM, so every
  layer is ours to see and change.
- Messages use chess annotations and point at the source.
- 6 tests cover valid programs, warnings, errors, and refusing to overwrite the source file.
