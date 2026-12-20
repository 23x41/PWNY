# Limits and what's missing

What Pwny can't do, all in one place. Anything with "yet" may come later.

## Limits

{ix:limits}Most programs never come near these:

| What | How much |
|---|---|
| The largest number | 18,446,744,073,709,551,615 (`black rook`) |
| Squares in a board | 64 |
| Size of one array or piece | 1 MiB (1,048,576 bytes) |
| All variables together on Linux | 8 MiB, the usual size of the {ix:stack}stack |
| All variables together with `--bare` | 8 MiB |
| A program for `--bare` | 512 KiB |
| Blocks and parentheses inside each other | 1,000 |
| Blunders shown at once | 20 |
| Exit status | 0 to 255 |

## Not there yet

- Programs in more than one file
- Global variables that change
- A built-in way to read input or files ({ref:cookbook} has recipes for both)
- Memory you can ask for while the program runs
- An optimizer
- Array lengths from a `book` value
- Strings inside a `book` array or piece
- Interrupt handlers for bare-metal programs
- Starting through UEFI, and tests on real PCs
- Highlighting for text editors

## Not planned for now

- Numbers with decimals. You can count in hundredths instead, like cents in a price.
- Other processors, such as ARM, and other systems, such as Windows and macOS.

## What isn't checked

Pwny checks array indexes, division, vacant queens and squares while the program runs. It doesn't check:

- indexes through a queen,
- queens to variables that no longer exist,
- numbers that wrap around,
- anything inside an `asm`.
