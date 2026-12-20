# Meet the pieces

Pwny is a small language for writing fast programs, with chess in its bones. This chapter explains what the parts are and why they fit together.

## Three things with similar names

```drawing stack
Solid boxes work today. The dashed box is planned.
```

**PWNY** is the whole project. **Pwny** is the language you write. **`pwnyc`** is the {ix:compiler}compiler: the tool that reads your text and makes a program the computer can run. Say it "pony" and "pony-see".

**PwnSlopSy** will be an operating system written in Pwny. An operating system is the program that starts first and runs all the others, like Linux or Windows.

## Why chess?

The main reason is a lucky match. A chessboard has 64 {ix:square}squares, and a modern processor works on numbers with 64 {ix:bit}bits. A bit is a single yes or no. So one number can answer a yes-or-no question about every square at once:

```boards nocode size=124
Which squares are in the center? | {d4, e4, d5, e5}
Where can a knight on c3 go? | {a2, a4, b1, b5, d1, d5, e2, e4}
Which squares does White start on? | {a1, b1, c1, d1, e1, f1, g1, h1, a2, b2, c2, d2, e2, f2, g2, h2}
```

Strong chess programs have worked this way for decades. Pwny makes it part of the language, with a type called {ix:`board`}`board`. It's useful far beyond chess: any set of up to 64 things fits, such as free blocks of memory, running tasks, or days with a meeting.

The rest of the theme helps you remember things. {ix:pawn}Pawns are small numbers and {ix:rook}rooks are big ones. To `check` is to test something. A `checkmate` ends a function. A {ix:queen}queen can reach anywhere, so queens are pointers.

## What Pwny is good at

- **Small, fast programs.** There is nothing between your code and the processor: no interpreter and no hidden runtime.
- **Work on sets of things**, thanks to `board`.
- **Talking to hardware.** Pwny programs can run on a computer with no operating system.
- **Learning how computers work.** The whole compiler is small enough to read in an afternoon.

## What it isn't good at yet

Pwny is young, and it's better to know this now than to find out later.

- A program can't be split over several files, and has no global variables that change.
- There are no numbers with decimals.
- There is no library for files or networks.
- Programs run on 64-bit Intel and AMD processors only.

{ref:limits} has the complete list.

```pwny sample body
    board center = {d4, e4, d5, e5};
    check (e4 in center) { print("e4 is in the center\n"); }
```
