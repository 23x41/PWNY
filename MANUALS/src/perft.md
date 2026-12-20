# Walkthrough: the move generator

The biggest Pwny program so far knows every rule that decides which moves are legal in chess. It's also the toughest test the compiler has passed.

## What it does

{ix:perft}Chess programmers check their work by counting. From a position, play every legal move, then every reply, and so on to a certain depth, and count the positions at the end. This count is called **perft**. The correct numbers are well known, and a single wrong rule changes them.

```pwny file=examples/13_perft.pwny hide
```

The program compares every count with the published number and resigns if one is off. The positions with names were picked by chess programmers because they trip up mistakes with {ix:castling, the chess move}castling, {ix:en passant}en passant, promotion and pinned pieces.

All nine counts together take about a second. They cover over five million positions.

You can run it yourself:

```sh norun
$ pwnyc examples/13_perft.pwny -o perft
$ ./perft
```

## A position is ten boards and a number

```pwny file=examples/13_perft.pwny take=Position
```

- `colors` and `kinds` overlap on purpose. The white knights are `p.colors[WHITE] & p.kinds[KNIGHT]`.
- `castling` is the set of rooks that may still castle. If a rook moves or gets captured, its square drops out of the set, and the right is gone. No special cases.
- `passant` is the square that a pawn has just jumped over, or the empty board.

## Looking outward from the king

Is a square attacked? The slow way is to check every enemy piece. The fast way is to stand on the square and look outward. If a knight's move from here lands on an enemy knight, that knight attacks this square:

```pwny file=examples/13_perft.pwny take=is_attacked
```

The cheap tests come first, and the function leaves at the first yes.

## Trying a move

Making a move is easy. Taking it back correctly is where chess programs get their bugs. This one never takes anything back. It copies the position and plays on the copy:

```pwny file=examples/13_perft.pwny take=try_move
```

`Position next = *p;` copies the whole position, all 88 bytes of it. If the move leaves the player's own king attacked, it wasn't legal, and the count for it is 0.

## Counting

```pwny file=examples/13_perft.pwny take=perft
```

This has the two patterns you know from {ref:boards}: visit every piece in `movers`, and for each one visit every square in its `targets`. A pawn that reaches the last rank has four moves instead of one, because it can become a knight, a bishop, a rook or a queen.

`perft` calls `try_move`, and `try_move` calls `perft` with one less `depth`. At depth 0 there's one position: this one.

## Try it on your own position

{ix:FEN}`load` reads a position in FEN, the standard notation that every chess site can export. Add a line to `opening` with a name, the FEN, a depth and the count you expect:

```code
verify("mine", "8/8/8/8/8/8/8/K6k w - - 0 1", 2, 9);
```

If your number is wrong, the program prints the right one.

```exercises
perft-count | Two bare kings on a1 and h1. How many positions are there after one move by each side? Work it out by hand first.
```
