# Pwny language spec (draft 6)

Source files end in `.pwny` and are UTF-8. `//` starts a comment that runs to the end of the line.
Sections marked **[works]** are implemented in `pwnyc`; everything else is design.

## Program **[works]**
A program has exactly one `opening { ... }`, where it starts. `checkmate N;` inside it ends the
program with exit status N (a `white bishop`; Linux keeps only the low 8 bits). Reaching the end of
`opening` exits with 0.

## Several files **[works]**
`import "lib/score.pwny";` brings in another file. Imports come before everything else in a file, and
their paths start at that file's folder. All files share one set of names, and only one of them has the
`opening`. Each file is used once, however often it is imported, and files may import each other.
Imported files count as standing above the file that imports them, which matters for book values.

`import "count.pwny" to COUNT;` is different: it compiles the file as a program of its own for PwnSlopSy, as with `--task`, and
puts the result into this one. `COUNT` is then a book value of the type `queen<black pawn>`, the address of its first byte. The two
share no names. Such a program can't carry others itself.

## Types **[works]**

| Type | Meaning |
|---|---|
| `pawn` `knight` `bishop` `rook` | 8, 16, 32, 64-bit integers |
| `white T` / `black T` | signed / unsigned; the color is required on integers |
| `king` | `true` or `false` |
| `queen<T>` | 64-bit pointer to T; `vacant` is the null pointer |
| `board` | set of squares in 64 bits; `a1` is bit 0, `b1` bit 1, `h8` bit 63 |
| `T[N]` | array of N values |
| `piece Name { T field; ... }` | struct |

`T[2][3]` is 2 rows of 3, so `x[1][2]` is its last value. Arrays and pieces can be at most 1 MiB.
Pieces are laid out in memory as in C: fields in order, each aligned to its size. A piece can't
contain itself, but can hold a `queen` to its own type.

Square names `a1` to `h8` are reserved. A square is a `black pawn` from 0 to 63.

## Literals
Integers are decimal or `0x` hex, with optional `_` between digits **[works]**. An integer literal
takes the type its context needs and must fit it; with no context it is a `white rook` **[works]**.
Letters like `'a'` are a `black pawn` holding the ASCII code, with the same escapes as strings and `\'`
**[works]**. Strings are `"..."` with `\n \t \\ \" \' \0`, of type
`queen<black pawn>`, zero-terminated **[works]**.
They can't be written to. `resign` only takes a string in quotes. Boards are `{e4, d5}`; `{}` is the empty board. Any
`black pawn` can be a square there, as in `{e4, s}`; a value above 63 resigns.

Arrays are `[1, 2, 3]`, or `[0; 64]` for 64 copies of one value. Pieces are
`Move { from: e2, to: e4 }`, with every field set, in any order. **[works]**

## Variables and conversion **[works]**
`white bishop x = 5;` declares; an initial value is required. `x = 6;` assigns.
A variable lasts until its block ends. An inner block may reuse an outer name.
There are no implicit conversions. `promote x to white rook` widens and keeps the value,
so white can't become black this way;
`underpromote x to black pawn` drops high bits, and also changes color at the same size.
It also turns a `board` into a `black rook` with the same bits, and back. Both take everything up to `to`
as their operand, so `promote a + b to white rook` converts the sum. `castle(a, b);` swaps two stored values of one type:
variables, array elements, fields or pointer targets. Assigning an array or piece copies all of it.

`underpromote` also turns a `queen` into a `black rook` holding its address, a `black rook` into a
`queen`, and one kind of `queen` into another. So `underpromote 0xb8000 to queen<black knight>` points at that address.

## Global variables **[works]**
`white rook moves = 0;` outside any function declares a variable that every function can use, and that
lasts as long as the program. Its starting value must be known while compiling, like a book value's,
and can't use other variables. A variable inside a function may have the same name and then hides it.

## Book values **[works]**
`book board FILE_A = {a1, a2, a3, a4, a5, a6, a7, a8};` outside any function names a value that is
worked out while compiling, like an opening learned from a book. It can use numbers, squares,
letters, operators, conversions and book values above it, but not function calls.
A book value can be any type: arrays and pieces are stored once in the program, and a string can be
named by itself but not inside an array or piece. Book values never change. Elements of a book
array have addresses, so `&TABLE[0]` can be passed to a function; writing through it is an error
the compiler can't catch. Array lengths in types must still be plain numbers.

## Expressions
Everything here **[works]**.

From loosest to tightest: `||`, `&&`, `== != < <= > >= in`, `|`, `^`, `&`, `<< >>`, `+ -`,
`* / %`, unary `- ! ~ * &`, then call, index and field access.
Integer overflow wraps. Division by zero resigns. Comparisons do not chain.
`&&` and `||` skip the right side when the left decides. `/` rounds toward zero and `%` takes the
sign of the left side. Shift counts wrap at the type's width, and `>>` keeps the sign of white
values. `-x` needs a white value. Both sides of an operator must have the same type.
On boards, `|` is union, `&` intersection, `~` complement, and `square in board` tests membership.
`board << n` and `board >> n` move every square by n, dropping those that leave the board; n is a
`black pawn`. Add 8 to move up a rank. Boards, kings and queens compare with `==` and `!=` only.

`&x` is the address of x and `*p` is what p points to. `p.field` and `p[i]` follow a pointer
automatically, and `&p[i]` is the way to move a pointer along. An index can be any integer type.
An index outside an array resigns, as does following a `vacant` queen. Indexes through a pointer
are not checked, and neither is a pointer to a variable that no longer exists.

## Statements **[works]**
- `check (c) { } else check (d) { } else { }`: if
- `perpetual (c) { }`: while; `draw;` leaves the loop, `tempo;` skips to its next turn
- `checkmate value;`: return; `checkmate;` in a function with no result
- `resign "why";`: print the file, line and reason to stderr, then exit with status 1

## Functions **[works]**
`play name(white bishop a, board b) -> white rook { ... }`. Leave out `-> T` for no result.
Functions take and return any type except whole arrays and pieces, which are passed by `queen`.
Functions may be used before they are defined. If there is a result, every path must reach a
`checkmate value;`. Parameters are copies and can be changed. Recursion that runs out of stack crashes.

## Built-ins
All of these **[works]**. Printing doesn't add a new line.

`print(string)`, `print_int(white rook)`, `count(board)` (squares in the set, a
`black pawn`), `first(board)` (lowest square; resigns on an empty board).

## Messages **[works]**
`??` blunder: an error, nothing is built. `?!` dubious: a warning. `!` suggests a fix.
All blunders are reported together, except that mistakes in the grammar are reported first and
meaning is only checked once the grammar is right. Dubious: code that never runs, a variable that is
never read (start its name with `_` if that is on purpose), an exit status above 255, and returning
the address of a local variable.

## Assembly **[works]**
`asm("out dx, al", rdx: port, rax: value);` sets the named registers, then runs the code, in NASM
syntax. Several strings in a row are several lines. `asm("in al, dx", rdx: port) to black pawn` is
an expression that reads its result from `rax`, cut to that type.

The code may change every register except `rbp` and `rsp`, and must leave the direction flag clear.
`bits 16` switches to 16-bit code, for example for a virtual PC; `bits 64` must come before the end.
A label is at its place in the program, so 16-bit code that gets copied has to work out its own addresses.
Its own labels should start with a dot and not with `.L`, `.D` or `.E`. A function `name` is
`fn_name` in assembly; arguments are pushed right to left, 8 bytes each, and the result is in `rax`.

## Hardware memory **[works]**
Every read and write through a `queen` happens exactly once, in the order written, at the size of
its type. Device memory can therefore be used through an ordinary `queen`. Copying a whole array or
piece happens byte by byte.

## Bare metal **[works]**
`pwnyc --bare` makes a disk image that starts a PC through its BIOS, with no operating system.
The program runs in 64-bit mode with full control of the machine, on one CPU, with interrupts off
and no interrupt handlers: a CPU fault restarts the machine.

- `print` and `print_int` call `play console(black pawn letter)` for each byte if the program
  defines it, and otherwise send to the first serial port.
- `resign` prints its message and stops the machine. If the program defines `play resigned()`, it is called
  after the message, and the machine stops when it returns. If printing the message resigns too, the second
  message is left out. `checkmate`, and the end of `opening`, stop it
  without a message.

| Address | Use |
|---|---|
| `0x1000` to `0x7000` | page tables: the first 4 GiB, each address mapped to itself |
| `0x7c00` to `0x7e00` | boot sector, including the segment table |
| `0x10000` to `0x18000` | each piece of the program on its way up; free afterwards |
| `0xb8000` | text screen, 80 by 25 |
| `0x100000` to `0x900000` | stack, growing down |
| `0x900000` and up | the program, at most 512 bytes less than 32 MiB |
| after that | global variables that start as all zeros; the label `zeros_end` in `asm` is their end |
| after that | free, as far as the PC has memory |

Memory is all writable, including the program, book values and address 0.

## Programs for PwnSlopSy **[works]**
`pwnyc --task` makes a file for PwnSlopSy's `start_task`. The program runs at `0x8000000000` in memory of its own, outside the
system's ring. `print`, `resign` and the end of `opening` are system calls (`int 48`), listed in `os/calls.pwny`. The exit status is
ignored. The file starts with the 8 letters `PWNYTASK` and four numbers of 8 bytes: the address of the opening, and counted from the start
of the file where the variables begin (on a page of their own), where the file ends, and where the variables that start as
zeros end. The system only lets a program change its variables, and only run what comes before them.
