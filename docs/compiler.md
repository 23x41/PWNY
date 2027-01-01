# How `pwnyc` works

A program passes through the three phases of a chess game.

1. **Opening: understand the text.** `src/lexer.rs` splits the source into tokens, then
   `src/parser.rs` builds a syntax tree.
2. **Middlegame: check and simplify.** `src/ir.rs` checks the tree and lowers each function to a flat
   list of simple instructions (the intermediate form, or IR).
3. **Endgame: produce a program.** `src/codegen.rs` turns the IR into NASM assembly.

`src/source.rs` reads the main file and everything it imports, and joins them into one text with one
list of tokens, so the phases see a single program. It also turns a span back into a file and line.

`src/lib.rs` runs the phases. `src/main.rs` is the `pwnyc` command: it reads the options, prints
messages, then calls `nasm` and `ld` in a temporary directory. `src/diag.rs` formats errors and warnings.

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
assembly routines for printing and resigning (`LINUX_RUNTIME` and `PRINTING` in `src/codegen.rs`) go
into every program.
Run `pwnyc FILE.pwny -S` to read the assembly for any program.

## Values and calls

This covers values that fit in one slot. Arrays and pieces are described under Memory below.

- Every variable and temporary has its own 8-byte slot on the stack. Temporaries are reused after
  each statement.
- A slot always holds its value extended to 64 bits, by sign for white and with zeros for black.
  That makes `promote` free. Math wraps its result back to the type's width.
- Callers push arguments right to left and remove them afterwards. Results come back in `rax`.
- Nothing is kept in registers between instructions. This is simple but not fast; an optimizer is
  outside the first version.

## Memory

- An array or piece takes as many slots as its size needs, laid out inside as in C. The IR handles
  it by address: `Load`, `Store` and `CopyMemory` do the work.
- `place` in `src/ir.rs` finds where a value is stored, for assignment, `castle` and `&`.
- `build` writes array and piece literals straight into their memory. Assignment builds the new
  value separately first, so `a = [a[1], a[0]]` is safe.
- A pointer to a small variable writes only that variable's bytes, leaving the rest of its slot
  stale. The parser records every variable `&` is used on, and reads of those extend the value again.
- `[value; N]` writes one element, then copies memory onto itself one element further along, so the
  first element spreads to the rest.
- Bounds, vacant queens and squares are checked while the program runs, unless the compiler can
  already tell. A known bad index or square is a blunder.

## Constants

`binary` in `src/ir.rs` works out operators on two known values right away, using `fold`, which must
agree with the generated code. The `math_*` tests check both. A `book` value is lowered like any
other expression and is valid if no instructions are left. For arrays and pieces, the leftover
writes are carried out by the compiler, giving the bytes to store in the program.

A global variable's starting value is worked out in the same way. It is then stored in `.data`, or in
`.bss` if it's all zeros. Bare-metal programs clear that part themselves, right after the program, so it takes no room in
the disk image.

## Bare metal

With `--bare`, `nasm` writes the disk image directly and `ld` isn't used. `src/codegen.rs` holds the
parts that differ from Linux:

- `BOOT_SECTOR`: 512 bytes that load the program, map memory and switch the CPU from 16-bit to
  64-bit mode. The BIOS only reaches the first MiB, so each piece of 32 KiB is copied up to its place after it is
  read. The program starts at its first byte, so the opening is generated first.
- `BARE_RUNTIME`: printing one byte at a time through `rt_put`, and stopping the machine. It takes the
  place of `LINUX_RUNTIME`; `PRINTING` is shared.

`--task` works the same with `TASK_HEADER` and `TASK_RUNTIME`, which prints and ends with system calls.

For `import "file.pwny" to NAME;`, `src/source.rs` keeps the path in `Source::programs` and puts a book value in place of the import. The assembly
includes each such program as a file, `program_0` and so on. `src/main.rs` compiles all of them at the same time and calls `nasm` for each before
the main program.

`%line` directives make `nasm` report mistakes inside `asm` at their line in the Pwny source.

`nasm` runs with `-O1`. Its default setting shortens more jumps but is over 30 times slower on huge
files. Data with the same eight bytes many times in a row becomes one line with `times`, so a program of 30 MiB with large tables takes 1.5 seconds and not 13.

The boot sector in `src/codegen.rs` loads a bare-metal program in pieces of 32 KiB. It counts sectors in 16 bits, so `MAX_BARE_SIZE` is one sector less than 32 MiB.

## Number types

A number has no type of its own. `natural` in `src/ir.rs` finds the type of the other side of an
operator, and failing that the type the context wants, so `x + 1` works for any integer `x`.

## Errors

Every token carries a span (its byte range in the source), so a message can point at the exact
place. Warnings are printed and the build continues.

The compiler carries on after a blunder to find the rest, taking care that one mistake doesn't cause
a pile of messages:

- The lexer skips a bad symbol. Grammar blunders on the same line are then dropped.
- The parser skips to the next statement (`skip_statement`), or the next `play`, `piece` or
  `opening`. It doesn't report twice from the same spot.
- `src/ir.rs` still declares a variable whose value was wrong, checks the blocks after a bad
  condition, and reports an unknown variable once per function.
- Grammar, then definitions, then code: each is only checked if the ones before it were clean.

Words from other languages, such as `if` and `return`, get their Pwny spelling as a hint. The list
is `translate` in `src/diag.rs`.

## Adding a feature

1. Describe it in `docs/spec.md`.
2. Add any new tokens, then the syntax, checks, IR and assembly, in that order.
3. Add tests to `tests/compile.rs` for programs that should work and programs that should fail.
   The tests build and run real programs. The `math_*` tests compare every operator with Rust on
   each type's edge values.
   `tests/bare.rs` starts programs on a virtual PC and reads the serial port. A few tests use the
   processor's real AMD-V through KVM and are skipped on PCs that can't do that.
   `tests/os.rs` starts PwnSlopSy and uses it, and `tests/guests.rs` runs other systems in it (`docs/os.md`).
   `tests/fuzz.rs` damages the examples at random and checks that the compiler never crashes and
   that `nasm` accepts its output. After a big change, try more programs:
   `PWNY_FUZZ_CASES=50000 cargo test --test fuzz`.
   `tests/manual.rs` runs every program in the manual. It fails if the manual doesn't explain a
   message, a reserved word or a word in `translate`, so a new one has to be added there too.
4. Update the docs as listed in `CLAUDE.md`.
