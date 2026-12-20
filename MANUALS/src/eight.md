# Walkthrough: eight queens

Put eight queens on a chessboard so that none attacks another. The puzzle is from 1848, and solving it is a classic first "real" program. With boards it takes about 60 lines.

The complete program is `examples/12_queens.pwny`. Here is what it prints:

```pwny file=examples/12_queens.pwny hide
```

It shows the first solution it finds, then counts them all.

## The idea

{ix:backtracking}No two queens can share a rank, so every rank has exactly one queen. That turns the puzzle into eight small choices: which file on rank 1, which on rank 2, and so on.

On each rank, try all eight files. If the square isn't attacked by the queens already placed, put a queen there and go on to the next rank. When every file has been tried, go back one rank and try the next file there. This method is called **backtracking**.

## Which squares matter?

We fill the board from the bottom up, so a new queen only has to look *down*. This function gives all the squares below that she attacks: straight down, and along both diagonals.

```pwny file=examples/12_queens.pwny take=attacks_below
```

```boards pre=eightqueens
Below d4 | attacks_below(27)
Below h8 | attacks_below(63)
Below a6 | attacks_below(40)
```

- `step` is how many ranks down we are looking.
- `{underpromote ... to black pawn}` makes a board with one square. The math is done with `white bishop`, because it can go below zero, and a square is a `black pawn`.
- The two checks stop the diagonals at the edges of the board.

```pwny file=examples/12_queens.pwny take=attacks_below id=eightqueens hide
```

## Solving it

```pwny file=examples/12_queens.pwny take=solve
```

This one function is the whole search. Take it one piece at a time:

- **`rank == 8`**: all eight ranks have a queen. Show the first solution, and count every one.
- **The loop** tries every file on this rank.
- **`attacks_below(square) & queens`** is the set of queens that this square attacks. If it's empty, the square is safe. One `&` checks all the queens at once.
- **`queens | {...}`** is a new board with the extra queen. The old board isn't changed, so there is nothing to undo when the function comes back. That's the beauty of it.
- **`solutions`** is a queen (the pointer kind), so all the calls add to the same counter.

## Starting it

```pwny part
opening {
    white rook solutions = 0;
    solve(0, {}, &solutions);      // rank 0, no queens yet, where to count
    print_int(solutions);
    print(" solutions\n");
}
```

```exercises
eight-rooks | Change the program to place eight rooks that don't attack each other. How many ways are there?
eight-small | What has to change for six queens on a 6 by 6 board?
```
