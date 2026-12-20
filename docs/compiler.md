# How `pwnyc` works

A program passes through the three phases of a chess game.

1. **Opening: understand the text.** `src/lexer.rs` splits the source into tokens, then
   `src/parser.rs` builds a syntax tree.
2. **Middlegame: check and simplify.** `src/ir.rs` checks the tree and lowers it to a short list of
   simple instructions (the intermediate form, or IR).
3. **Endgame: produce a program.** `src/codegen.rs` turns the IR into NASM assembly.

`src/main.rs` reads the options, runs the phases, then calls `nasm` and `ld` in a temporary
directory. `src/diag.rs` formats errors and warnings.

## Example

`opening { checkmate 42; }` becomes the IR `Exit(42)`, then:

```
_start:
    mov edi, 42
    mov eax, 60 ; exit
    syscall
```

There is no runtime or C library: the program starts at `_start` and talks to Linux directly.

## Errors

Every token carries a span (its byte range in the source), so a message can point at the exact
place. The first blunder stops compilation. Warnings are printed and the build continues.

## Adding a feature

1. Describe it in `docs/spec.md`.
2. Add any new tokens, then the syntax, checks, IR and assembly, in that order.
3. Add tests to `tests/compile.rs` for programs that should work and programs that should fail.
   The tests build and run real programs.
4. Update the docs as listed in `CLAUDE.md`.
