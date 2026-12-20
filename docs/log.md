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

## Step 3: variables, math, conditions, loops, functions, printing

Examples 02 to 07 now compile, along with the new `11_1337.pwny` demo.

- `promote` and `underpromote` came early because without implicit conversions, programs that mix
  number types need them.
- Every function is lowered to a flat instruction list with stack slots: the simplest form that is
  easy to check, and one an optimizer could work on later.
- Dividing by zero resigns with the file and line. The lowest number divided by -1 wraps; the CPU
  would crash on it.
- Misspelled variables and functions get a "did you mean" suggestion.
- Operators are tested against Rust's results on the edge values of all 8 integer types. As one big
  program this took over 3 minutes, nearly all of it in `nasm`, so there is now one test per type.
