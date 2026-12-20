# Moving whole boards

Shifting moves every square of a board at the same time. One operation can move eight pawns, and that is why strong chess programs are built on boards.

## Shifting

{ix:shifting boards}`board << n` adds n to the number of every square in the set, and `board >> n` subtracts it. One rank is 8, so this moves all the pawns up by one or two ranks:

```pwny id=pawns part hide
book board pawns = {a2, b2, c2, d2, e2, f2, g2, h2};
```

```boards pre=pawns
pawns | pawns
One rank up | pawns << 8
Two ranks up | pawns << 16
```

| Direction | Shift | Direction | Shift |
|---|---|---|---|
| up | `<< 8` | down | `>> 8` |
| right | `<< 1` | left | `>> 1` |
| up and right | `<< 9` | down and left | `>> 9` |
| up and left | `<< 7` | down and right | `>> 7` |

Squares that go past a8 to h8, or below a1 to h1, simply fall off.

## The edge trap

{ix:edge of the board}Sideways moves have a catch. The square after h4 is a5, so a piece that leaves on the right comes back on the left, one rank higher:

```boards
Three pieces | {b2, h4, d6}
One to the right: wrong! | {b2, h4, d6} << 1
```

h4 turned into a5. The fix is to remove the {ix:file}file where wrapped squares land. After a step to the right, nothing can really be on the a-file, so anything there is a mistake:

```pwny id=files part
book board FILE_A = {a1, a2, a3, a4, a5, a6, a7, a8};
book board FILE_H = FILE_A << 7;
```

```boards pre=files
One to the right: correct | ({b2, h4, d6} << 1) & ~FILE_A
One to the left: correct | ({b2, a4, d6} >> 1) & ~FILE_H
```

**Moving right? Remove the a-file. Moving left? Remove the h-file.** Straight up and down need nothing.

!!! good "Two files for a knight"
    A knight moves up to two files. You can step twice and clean up after each step, as the tour in {ref:tour} did. Then you never need a mask for two files.

## A king's moves

{ix:king's moves}A king attacks the squares around it. First spread it left and right to make a row of three. Then copy that row up and down, and take out the king itself:

```pwny id=kingmoves pre=files part
play king_attacks(board from) -> board {
    board row = from | ((from << 1) & ~FILE_A) | ((from >> 1) & ~FILE_H);
    checkmate (row | (row << 8) | (row >> 8)) & ~from;
}
```

```boards pre=kingmoves
A king on e4 | king_attacks({e4})
A king on h1 | king_attacks({h1})
```

There was no special case for the corner. The squares that don't exist fell off or were removed.

## Sliding until something is in the way

Rooks, bishops and queens {ix:sliding pieces}slide. To slide, take one step, remember the square, and go on only from empty squares:

```pwny id=slide pre=files part
// Everything a rook reaches going right from `from`.
// `empty` is the set of all empty squares.
play slide_right(board from, board empty) -> board {
    board reached = {};
    board next = (from << 1) & ~FILE_A;
    perpetual (next != {}) {
        reached = reached | next;
        next = ((next & empty) << 1) & ~FILE_A;    // stop after hitting something
    }
    checkmate reached;
}
```

```boards pre=slide size=122
Nothing in the way | slide_right({b4}, ~{b4})
A piece on f4 | slide_right({b4}, ~{b4, f4})
Two rooks at once | slide_right({a2, c5}, ~{a2, c5})
```

The slide includes the first piece it hits, because a rook can capture it. To find out if it may, remove your own pieces from the result with `& ~mine`.

The other seven directions only need another shift and another file to remove. They are all in `examples/13_perft.pwny` ({ref:perft}).

## All the pawns in one go

Which squares do all the white pawns attack together? Pawns capture diagonally: up-left is 7 more, and up-right is 9 more. No loop needed:

```pwny id=pawnattacks pre=files part
play white_pawn_attacks(board pawns) -> board {
    checkmate ((pawns << 7) & ~FILE_H) | ((pawns << 9) & ~FILE_A);
}
```

```boards pre=pawnattacks size=122
Pawns | {a2, d4, h3}
What they attack | white_pawn_attacks({a2, d4, h3})
```

```exercises
move-queen | Write `slide_up(from, empty)`. Which squares does a rook on d4 reach going up if there is a piece on d7?
move-knights | Which squares could a knight on b1 reach in exactly two moves? Use `knight_attacks` from {ref:tour} twice.
move-fill | Start with the board `{e4}` and replace it with its king moves plus itself, over and over, until it stops growing. How many rounds does it take?
```
