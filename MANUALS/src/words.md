# Every word

These 29 words, and the names of the 64 squares, belong to Pwny. You can't use them as names. Everything else is yours.

## The parts of a program

| Word | What it does | In chess |
|---|---|---|
| {ix:`opening`}`opening` | Holds the code that runs first. There is exactly one. | The start of the game |
| `play` | Defines a function: `play name(...) { }` | To play a move |
| `piece` | Describes a type with several fields | What you move |
| `book` | Names a value that never changes | Openings learned by heart |
| `import` | Brings in another file: `import "lib/score.pwny";` | |
| `asm` | Puts assembly into the program | |

## Deciding and moving on

| Word | What it does | In chess |
|---|---|---|
| `check` | Runs a block if a condition is true | The king is being tested |
| `else` | Runs a block if the `check` before it was false | |
| `perpetual` | Repeats a block while a condition is true | Check after check, without end |
| `draw` | Leaves the loop | The game ends without a winner |
| `tempo` | Skips to the next round of the loop | A lost tempo is a wasted move |
| `checkmate` | Ends a function, with or without a result | The end of the game |
| `resign` | Stops the program with a message | Giving up |
| `castle` | Swaps two values: `castle(a, b);` | King and rook move together |

## Types

| Word | What it is |
|---|---|
| `white` | A number that can be negative |
| `black` | A number that can't be negative |
| `pawn` | 8 bits, always with a color |
| `knight` | 16 bits, always with a color |
| `bishop` | 32 bits, always with a color |
| `rook` | 64 bits, always with a color |
| `queen` | The address of a value: `queen<white rook>` |
| `king` | `true` or `false` |
| `board` | A set of squares |

## Values and conversions

| Word | What it is |
|---|---|
| `true` `false` | The two values of a `king` |
| `vacant` | A queen that points nowhere |
| `in` | Asks if a square is in a board: `e4 in b` |
| `promote` | Converts to a bigger type, and always keeps the number |
| `underpromote` | Converts to a smaller type or another color |
| `a1` to `h8` | The squares, numbered 0 to 63 |

## The four built-in functions

These aren't reserved words, but their names are taken as well:

| Function | Takes | Gives back |
|---|---|---|
| `print(text)` | a string, `queen<black pawn>` | nothing |
| `print_int(n)` | a `white rook` | nothing |
| {ix:`count`}`count(b)` | a `board` | how many squares, as a `black pawn` |
| {ix:`first`}`first(b)` | a `board` | the lowest square, as a `black pawn` |

You can use `to` as a name, and `console` and `resigned` too, but with `--bare`, `print` and `resign` call functions with those names.
