# Pwny language spec (draft 2)

Source files end in `.pwny` and are UTF-8. `//` starts a comment that runs to the end of the line.
Sections marked **[works]** are implemented in `pwnyc`; everything else is design.

## Program **[works]**
A program has exactly one `opening { ... }`, where it starts. `checkmate N;` inside it ends the
program with exit status N (a `white bishop`; Linux keeps only the low 8 bits). Reaching the end of
`opening` exits with 0.

## Types
The integer types and `king` **[works]**. The rest are design.

| Type | Meaning |
|---|---|
| `pawn` `knight` `bishop` `rook` | 8, 16, 32, 64-bit integers |
| `white T` / `black T` | signed / unsigned; the color is required on integers |
| `king` | `true` or `false` |
| `queen<T>` | 64-bit pointer to T; `vacant` is the null pointer |
| `board` | set of squares in 64 bits; `a1` is bit 0, `b1` bit 1, `h8` bit 63 |
| `T[N]` | array of N values |
| `piece Name { T field; ... }` | struct |

Square names `a1` to `h8` are reserved. A square is a `black pawn` from 0 to 63.

## Literals
Integers are decimal or `0x` hex, with optional `_` between digits **[works]**. An integer literal
takes the type its context needs and must fit it; with no context it is a `white rook` **[works]**. Strings are `"..."` with `\n \t \\ \" \0`, of type
`queen<black pawn>`, zero-terminated. So far they only work
directly inside `print` and `resign`. Boards are `{e4, d5}`; `{}` is the empty board.

## Variables and conversion **[works]**
`white bishop x = 5;` declares; an initial value is required. `x = 6;` assigns.
A variable lasts until its block ends. An inner block may reuse an outer name.
There are no implicit conversions. `promote x to white rook` widens and keeps the value,
so white can't become black this way;
`underpromote x to black pawn` drops high bits, and also changes color at the same size. Both take everything up to `to`
as their operand, so `promote a + b to white rook` converts the sum. `castle(a, b);` swaps two variables of one type.

## Expressions
Everything here **[works]** except `in`, pointers (`*x`, `&x`), indexing, fields and boards.

From loosest to tightest: `||`, `&&`, `== != < <= > >= in`, `|`, `^`, `&`, `<< >>`, `+ -`,
`* / %`, unary `- ! ~ * &`, then call, index and field access.
Integer overflow wraps. Division by zero resigns. Comparisons do not chain.
`&&` and `||` skip the right side when the left decides. `/` rounds toward zero and `%` takes the
sign of the left side. Shift counts wrap at the type's width, and `>>` keeps the sign of white
values. `-x` needs a white value. Both sides of an operator must have the same type.
On boards, `|` is union, `&` intersection, `~` complement, and `square in board` tests membership.

## Statements **[works]**
- `check (c) { } else check (d) { } else { }`: if
- `perpetual (c) { }`: while; `draw;` leaves the loop, `tempo;` skips to its next turn
- `checkmate value;`: return; `checkmate;` in a function with no result
- `resign "why";`: print the file, line and reason to stderr, then exit with status 1

## Functions **[works]**
`play name(white bishop a, board b) -> white rook { ... }`. Leave out `-> T` for no result.
Functions may be used before they are defined. If there is a result, every path must reach a
`checkmate value;`. Parameters are copies and can be changed. Recursion that runs out of stack crashes.

## Built-ins
`print` and `print_int` **[works]**; neither adds a new line.

`print(string)`, `print_int(white rook)`, `count(board)` (squares in the set, a
`black pawn`), `first(board)` (lowest square; resigns on an empty board).

## Messages **[works]**
`??` blunder: an error, nothing is built. `?!` dubious: a warning. `!` suggests a fix.

## Planned for bare metal
Inline assembly, volatile memory access, and building without the Linux runtime.
