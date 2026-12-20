# Pwny language spec (draft 1)

Source files end in `.pwny` and are UTF-8. `//` starts a comment that runs to the end of the line.
Sections marked **[works]** are implemented in `pwnyc`; everything else is design.

## Program **[works]**
A program has exactly one `opening { ... }`, where it starts. `checkmate N;` inside it ends the
program with exit status N (a `white bishop`; Linux keeps only the low 8 bits). Reaching the end of
`opening` exits with 0.

## Types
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
takes the type its context needs and must fit it. Strings are `"..."` with `\n \t \\ \" \0`, of type
`queen<black pawn>`, zero-terminated. Boards are `{e4, d5}`; `{}` is the empty board.

## Variables and conversion
`white bishop x = 5;` declares; an initial value is required. `x = 6;` assigns.
There are no implicit conversions. `promote x to white rook` widens and keeps the value;
`underpromote x to black pawn` drops high bits. Both take everything up to `to`
as their operand, so `promote a + b to white rook` converts the sum. `castle(a, b);` swaps two variables of one type.

## Expressions
From loosest to tightest: `||`, `&&`, `== != < <= > >= in`, `|`, `^`, `&`, `<< >>`, `+ -`,
`* / %`, unary `- ! ~ * &`, then call, index and field access.
Integer overflow wraps. Division by zero resigns. Comparisons do not chain.
On boards, `|` is union, `&` intersection, `~` complement, and `square in board` tests membership.

## Statements
- `check (c) { } else check (d) { } else { }`: if
- `perpetual (c) { }`: while; `draw;` leaves the loop, `tempo;` skips to its next turn
- `checkmate value;`: return; `checkmate;` in a function with no result
- `resign "why";`: print the reason to stderr and exit with status 1

## Functions
`play name(white bishop a, board b) -> white rook { ... }`. Leave out `-> T` for no result.
Functions may be used before they are defined.

## Built-ins
`print(string)`, `print_int(white rook)`, `count(board)` (squares in the set, a
`black pawn`), `first(board)` (lowest square; resigns on an empty board).

## Messages **[works]**
`??` blunder: an error, nothing is built. `?!` dubious: a warning. `!` suggests a fix.

## Planned for bare metal
Inline assembly, volatile memory access, and building without the Linux runtime.
