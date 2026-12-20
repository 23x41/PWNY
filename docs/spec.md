# Pwny language spec (draft 4)

Source files end in `.pwny` and are UTF-8. `//` starts a comment that runs to the end of the line.
Sections marked **[works]** are implemented in `pwnyc`; everything else is design.

## Program **[works]**
A program has exactly one `opening { ... }`, where it starts. `checkmate N;` inside it ends the
program with exit status N (a `white bishop`; Linux keeps only the low 8 bits). Reaching the end of
`opening` exits with 0.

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
takes the type its context needs and must fit it; with no context it is a `white rook` **[works]**. Strings are `"..."` with `\n \t \\ \" \0`, of type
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

## Planned for bare metal
Inline assembly, volatile memory access, and building without the Linux runtime.
