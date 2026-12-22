# Inside the compiler

The whole compiler is a few thousand lines of Rust that use no other libraries. This is a map of it for the curious.

## Three stages, like a game

```drawing pipeline
```

**The opening** reads your text. `lexer.rs` cuts it into words, numbers and signs. `parser.rs` puts those together into a *syntax tree*, which knows, for instance, that a multiplication belongs inside an addition. Grammar mistakes are found here.

**The middlegame** finds out what the program means. `ir.rs` looks up every name, checks every type, and turns the tree into a list of simple steps, each doing a single thing. Nearly all other mistakes are found here.

**The endgame** writes assembly. `codegen.rs` turns every step into a few instructions for the processor. {ix:`nasm`}`nasm` then makes machine code from those, and {ix:`ld`}`ld` makes a Linux program of that. For `--bare`, `nasm` writes the whole disk image.

`source.rs` reads the files and joins them, `diag.rs` prints the messages, and knows the words of other languages.

## The steps in the middle

This line

```code
total = total + points[i] * 2;
```

becomes steps like these:

```code
check that i is inside the array
address  =  start of points  +  i * 8
t1       =  read 8 bytes at address
t2       =  t1 * 2
total    =  total + t2
```

Every name on the left is a place in the function's memory. That's simple and reliable, but it also means that the program goes to memory more often than it has to. An optimizer that fixes this is on the list for later.

## How it's tested

- **Example programs** are compiled and run, and their output is compared.
- **Every math operator** on every type is tried with difficult numbers, and the results are compared with Rust's.
- **Bare-metal programs** start in QEMU, and their screen is checked.
- **Random programs** by the thousands try to crash the compiler.
- **The move generator** has to count over five million chess positions correctly.
- **This manual**: every program in it has to work, or the tests fail.

`cargo test` runs them all.

## Reading the source

Start with `docs/compiler.md` in the project, which goes through each file. `docs/log.md` tells what was built in which order, and why it was done that way.
