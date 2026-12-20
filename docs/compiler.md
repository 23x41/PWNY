# How `pwnyc` works

A program passes through the three phases of a chess game.

1. **Opening: understand the text.** `src/lexer.rs` splits the source into tokens, then
   `src/parser.rs` builds a syntax tree.
2. **Middlegame: check and simplify.** `src/ir.rs` checks the tree and lowers each function to a flat
   list of simple instructions (the intermediate form, or IR).
3. **Endgame: produce a program.** `src/codegen.rs` turns the IR into NASM assembly.

`src/main.rs` reads the options, runs the phases, then calls `nasm` and `ld` in a temporary
directory. `src/diag.rs` formats errors and warnings.

## Example

`opening { checkmate 42; }` becomes the IR `Exit(42)`, then (shortened):

```
_start:
    mov rbp, rsp
    mov rdi, 42
    mov eax, 60 ; exit
    syscall
```

There is no C library: the program starts at `_start` and talks to Linux directly. A few short
assembly routines for printing and resigning (`RUNTIME` in `src/codegen.rs`) go into every program.
Run `pwnyc FILE.pwny -S` to read the assembly for any program.

## Values and calls

- Every variable and temporary has its own 8-byte slot on the stack. Temporaries are reused after
  each statement.
- A slot always holds its value extended to 64 bits, by sign for white and with zeros for black.
  That makes `promote` free. Math wraps its result back to the type's width.
- Callers push arguments right to left and remove them afterwards. Results come back in `rax`.
- Nothing is kept in registers between instructions. This is simple but not fast; an optimizer is
  outside the first version.

## Number types

A number has no type of its own. `natural` in `src/ir.rs` finds the type of the other side of an
operator, and failing that the type the context wants, so `x + 1` works for any integer `x`.

## Errors

Every token carries a span (its byte range in the source), so a message can point at the exact
place. The first blunder stops compilation. Warnings are printed and the build continues.

## Adding a feature

1. Describe it in `docs/spec.md`.
2. Add any new tokens, then the syntax, checks, IR and assembly, in that order.
3. Add tests to `tests/compile.rs` for programs that should work and programs that should fail.
   The tests build and run real programs. The `math_*` tests compare every operator with Rust on
   each type's edge values. Keep generated test programs small: `nasm` gets very slow on huge files.
4. Update the docs as listed in `CLAUDE.md`.
