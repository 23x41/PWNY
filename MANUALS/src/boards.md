# Boards: sets of squares

A `board` is a set of squares. Any square is either in it or not, and the whole set is a single 64-bit number, so most work on boards takes the processor one step.

## Squares are numbers

Every {ix:square}square has a number from 0 to 63, and its type is `black pawn`. The names `a1` to `h8` stand for those numbers.

```drawing numbering
```

Since squares are numbers, you can do math with them:

```pwny body want="yes"
    black pawn square = e2;
    square = square + 16;            // two ranks up
    check (square == e4) { print("yes"); }
```

!!! dubious "The board has edges, but numbers don't"
    `h4 + 1` is 32, and that's `a5`: one file right of the edge lands on the other side, a rank higher. Check the file before you step sideways. {ref:moving} shows the trick for doing this with whole boards.

## Making a board

{ix:`board`}Write the squares in braces, in any order. Two empty braces are the {ix:empty board}empty board:

```pwny body
    board corners = {a1, a8, h1, h8};
    board nothing = {};
    black pawn square = e4;
    board one = {square};            // a variable works too
    board shifted = {square + 8};    // and so does math
    check (corners != nothing && one != shifted) {
        print("four different boards");
    }
```

```boards nocode
corners | {a1, a8, h1, h8}
nothing | {}
one | {e4}
```

If a number in the braces is above 63, it isn't a square, and the program resigns.

## Asking questions

Three things tell you what is in a board:

{ix:`in`}`square in board`
:   Is this square in the set? The answer is a `king`.

{ix:`count`}`count(board)`
:   How many squares are in the set? The answer is a `black pawn`, from 0 to 64.

{ix:`first`}`first(board)`
:   The lowest-numbered square in the set: the first one, counting from a1. On an empty board there isn't one, and the program resigns.

```pwny body want="4 squares, d4 comes first, e5 is in it"
    board center = {d4, e4, d5, e5};
    print_int(promote count(center) to white rook);
    print(" squares, ");
    check (first(center) == d4) { print("d4 comes first, "); }
    check (e5 in center) { print("e5 is in it"); }
```

To ask whether a board has anything in it at all, compare it with the empty board: `center != {}`.

## Combining boards

{ix:boards, combining}Take two boards: rank 4, and the e-file.

```boards nocode
fourth | {a4, b4, c4, d4, e4, f4, g4, h4}
e_file | {e1, e2, e3, e4, e5, e6, e7, e8}
```

Four operators combine them. They are the bit operators from {ref:operators}, and on boards they have a simple meaning:

```pwny id=twolines part hide
book board fourth = {a4, b4, c4, d4, e4, f4, g4, h4};
book board e_file = {e1, e2, e3, e4, e5, e6, e7, e8};
```

```boards pre=twolines
In both | fourth & e_file
In either one | fourth | e_file
In exactly one | fourth ^ e_file
Not in it | ~fourth
In one but not the other | fourth & ~e_file
```

{ix:removing squares}The last one is worth learning by heart, because there is no minus for boards. **"a and not b"** removes all of b's squares from a.

Here are the everyday jobs:

| To do this | Write |
|---|---|
| add a square | <code>b = b &#124; {e4};</code> |
| remove a square | `b = b & ~{e4};` |
| flip a square | `b = b ^ {e4};` |
| do two boards share a square? | `(a & b) != {}` |
| is everything in a also in b? | `(a & ~b) == {}` |

## Visiting every square

{ix:looping over a board}To do something with each square in a board, take the first one, remove it, and go on until nothing is left:

```pwny want="c3 f3 c6 f6"
play print_square(black pawn square) {
    black pawn[3] name = ['a' + square % 8, '1' + square / 8, 0];
    print(&name[0]);
}

opening {
    board knights = {c3, f6, f3, c6};
    board rest = knights;
    perpetual (rest != {}) {
        black pawn square = first(rest);
        rest = rest & ~{square};

        print_square(square);          // the work goes here
        print(" ");
    }
}
```

The squares come out in number order, whatever order you wrote them in. A set doesn't remember order.

This is faster than trying all 64 squares when the board has only a few. `knights` itself didn't change, because the loop used up a copy.

## Drawing a board

There is no built-in way to print a board, but this function is all you need. You'll use it a lot while testing:

```pwny id=showboard part
play show(board b) {
    white bishop rank = 7;
    perpetual (rank >= 0) {
        white bishop file = 0;
        perpetual (file < 8) {
            black pawn square = underpromote rank * 8 + file to black pawn;
            check (square in b) { print("# "); } else { print(". "); }
            file = file + 1;
        }
        print("\n");
        rank = rank - 1;
    }
}
```

```pwny pre=showboard
opening {
    show({a1, b2, c3, d4, e5, f6, g7, h8});
}
```

## A board is also a number

{ix:board, as a number}`underpromote` turns a board into a `black rook` with the same 64 bits, and back. Nothing is lost either way:

```pwny body want="513"
    board b = {a1, b2};
    black rook bits = underpromote b to black rook;      // bit 0 and bit 9
    print_int(underpromote bits to white rook);
```

The bit for a1 is worth 1, for b1 it's 2, for c1 it's 4, and so on, doubling each time. Here that makes 1 + 512.

## Boards without chess

Nothing about a board has to be chess. Any set of up to 64 numbered things will do. Here it's the days of a month:

```pwny want="3 meetings\nfree on the 7th"
opening {
    board meetings = {3, 14, 15};
    board holidays = {24, 25, 26};
    board busy = meetings | holidays;

    print_int(promote count(meetings) to white rook);
    print(" meetings\n");
    check (!(7 in busy)) { print("free on the 7th\n"); }
}
```

PwnSlopSy plans to use the same idea for memory and for running programs ({ref:pwnslopsy}).

```exercises
board-edge | Make a board of all the squares on the edge of the chessboard. How many are there?
board-dark | Use a loop to make a board of all the dark squares. a1 is dark.
board-common | A rook on d4 and a rook on g6 each attack their rank and their file. Which squares do both attack? Use `&`.
```
