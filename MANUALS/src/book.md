# The book: values known in advance

Chess players learn openings from a book, so that they don't have to work them out during the game. A `book` value is worked out while compiling, so the program doesn't have to do it while running.

## Naming a value

{ix:`book`}`book` goes outside of `opening` and functions, and every function can use the name:

```pwny want="64 squares, 4096 moves at most"
book white rook FILES = 8;
book white rook RANKS = 8;
book white rook SQUARES = FILES * RANKS;

opening {
    print_int(SQUARES);
    print(" squares, ");
    print_int(SQUARES * SQUARES);
    print(" moves at most");
}
```

There are three good reasons to use one:

- **The name explains the number.** `KNIGHT` says more than `1`.
- **You change it in one place.**
- **It costs nothing.** The multiplication above happened in the compiler.

It's a custom to write these names in capitals. Other languages call them {ix:constants}*constants*.

## What can go in the book

Numbers, letters, squares, boards, kings, math on all of those, conversions, and book values defined *above* it:

```pwny want="28 squares on the edge"
book board RANK_1 = {a1, b1, c1, d1, e1, f1, g1, h1};
book board FILE_A = {a1, a2, a3, a4, a5, a6, a7, a8};
book board EDGE = RANK_1 | (RANK_1 << 56) | FILE_A | (FILE_A << 7);

opening {
    print_int(promote count(EDGE) to white rook);
    print(" squares on the edge");
}
```

Calling a function isn't possible there, not even `count`, since the program isn't running yet:

```pwny late.pwny fail
book board CENTER = {d4, e4, d5, e5};
book black pawn SIZE = count(CENTER);

opening { print_int(promote SIZE to white rook); }
```

## Tables

{ix:tables in the book}Arrays and pieces can be in the book too. They are stored once, inside the program, and are perfect for looking things up:

```pwny want="A queen is worth 9"
book white rook[6] WORTH = [1, 3, 3, 5, 9, 0];
book black pawn QUEEN = 4;

opening {
    print("A queen is worth ");
    print_int(WORTH[QUEEN]);
}
```

To pass a table to a function, pass the address of its first value, as with any array: `&WORTH[0]`.

A string can have a name in the book as well:

```pwny want="rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR"
book queen<black pawn> START = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";

opening { print(START); }
```

One thing doesn't work yet: strings *inside* a book array or a book piece. Make that array in `opening` instead.

## Never changing

Book values can't be changed, and the compiler checks that:

```pwny rules.pwny fail
book white rook PAWNS = 8;

opening {
    PAWNS = 9;
    print_int(PAWNS);
}
```

!!! dubious "Lengths must be plain numbers"
    `white rook[SQUARES]` doesn't work. The length of an array has to be written out: `white rook[64]`.

```exercises
book-days | Make a table with the number of days in each month, and print the number of days from January 1 to July 1 in a normal year.
book-light | Define a book value with all the light squares, starting from a board of the light squares on ranks 1 and 2, and using only shifts and <code>&#124;</code>.
```
