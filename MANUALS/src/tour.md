# The ten-minute tour

You're going to write a real program in five small steps. It shows how many moves a knight has from every square of the board.

Don't worry about understanding every detail. The chapters after this one explain each part properly.

## Step 1: a grid of dots

A board has 8 ranks (rows), each with 8 files (columns). So we need a loop inside a loop:

```pwny body
    white bishop rank = 7;
    perpetual (rank >= 0) {
        white bishop file = 0;
        perpetual (file < 8) {
            print(". ");
            file = file + 1;
        }
        print("\n");
        rank = rank - 1;
    }
```

- `white bishop rank = 7;` makes a {ix:variable}variable: a named place for a value. Its type is `white bishop`, a whole number that can be negative.
- `perpetual (rank >= 0) { ... }` repeats its block for as long as the condition is true. The name comes from perpetual check, where the same position keeps coming back.
- Ranks count down, because we want rank 8 at the top. In Pwny, ranks and files count from 0, so that's number 7.

## Step 2: is a square on the board?

A knight near the edge has fewer moves, because some would leave the board. A function answers that question:

```pwny id=onboard part
play on_board(white bishop rank, white bishop file) -> king {
    checkmate rank >= 0 && rank < 8 && file >= 0 && file < 8;
}
```

- `play` defines a {ix:function}function. This one takes two numbers.
- `-> king` says that it gives back a {ix:`king`}`king`, which is either `true` or `false`.
- `checkmate` ends the function and gives back the answer.
- `&&` means "and".

## Step 3: count the moves

A knight moves two squares one way and one square the other. That makes eight possible moves:

```pwny id=knightmoves pre=onboard part
play one(king yes) -> white rook {
    check (yes) { checkmate 1; }
    checkmate 0;
}

play knight_moves(white bishop r, white bishop f) -> white rook {
    checkmate one(on_board(r + 2, f + 1)) + one(on_board(r + 2, f - 1))
            + one(on_board(r - 2, f + 1)) + one(on_board(r - 2, f - 1))
            + one(on_board(r + 1, f + 2)) + one(on_board(r + 1, f - 2))
            + one(on_board(r - 1, f + 2)) + one(on_board(r - 1, f - 2));
}
```

{ix:`check`}`check (yes) { ... }` runs its block only if the condition is true. Here it turns a yes into a 1, so that we can add up the answers.

## Step 4: put it together

Replace the dot with the count:

```pwny pre=knightmoves
opening {
    white bishop rank = 7;
    perpetual (rank >= 0) {
        white bishop file = 0;
        perpetual (file < 8) {
            print_int(knight_moves(rank, file));
            print(" ");
            file = file + 1;
        }
        print("\n");
        rank = rank - 1;
    }
}
```

From the corner a knight has only 2 moves, and from the center it has 8. That's why chess teachers say "a knight on the rim is dim".

## Step 5: the same thing with a board

That worked, but it wasn't very Pwny. A {ix:`board`}`board` holds a whole set of squares, and moving a board moves every square in it at once:

```pwny id=knightattacks part
book board FILE_A = {a1, a2, a3, a4, a5, a6, a7, a8};
book board FILE_H = FILE_A << 7;

play knight_attacks(board from) -> board {
    board one_left = (from >> 1) & ~FILE_H;
    board one_right = (from << 1) & ~FILE_A;
    board two_left = (one_left >> 1) & ~FILE_H;
    board two_right = (one_right << 1) & ~FILE_A;
    board near = one_left | one_right;
    board far = two_left | two_right;
    checkmate (near << 16) | (near >> 16) | (far << 8) | (far >> 8);
}
```

```pwny pre=knightattacks
opening {
    black pawn square = 0;
    perpetual (square < 64) {
        board moves = knight_attacks({square});
        print_int(promote count(moves) to white rook);
        print(" ");
        check (square % 8 == 7) { print("\n"); }
        square = square + 1;
    }
}
```

It prints the same numbers, and it knows more: `moves` isn't only a count, it's the exact set of squares. This is what it looks like for three different knights:

```boards pre=knightattacks nocode
A knight on a1 | knight_attacks({a1})
A knight on d4 | knight_attacks({d4})
Two knights, on b1 and g8 | knight_attacks({b1, g8})
```

The last picture used a single call for two knights. {ref:moving} explains how it works.

```exercises
tour-king | Change step 3 to count the moves of a king, which steps one square in any direction. What do the corner and the center show?
tour-total | Add up the knight moves from all 64 squares and print the total.
```
