# The plan for PwnSlopSy

PwnSlopSy will be an operating system written in Pwny. This chapter is its design: what it should do, how, and in which order it will be built.

!!! planned "None of this exists yet"
    This is the only chapter that describes something you can't use. As parts get built, they get their own tested chapters, and this one gets shorter. The small programs in it are real and do run today, on Linux.

## What it will be

{ix:PwnSlopSy}You start a virtual PC. A chessboard appears, with a line to type on. You start a few programs, and each one shows up as a piece on a square. The board is the system: one look tells you what's running.

It's meant for learning and for fun. It will be small enough to read completely, and everything in it will be written in Pwny with a little `asm`.

## Tasks are pieces on squares

{ix:tasks (planned)}A running program is a *task*. Every task sits on a square, so there can be up to 64, and its piece says how important it is.

```drawing tasks
How the board could look with the system and six tasks.
```

The processor can only do one thing at a time, so tasks take {ix:turns (planned)}turns. A timer ticks, and when a task's ticks are used up, the next one gets to play. More valuable pieces get longer turns, with the values every chess player knows:

```drawing turns
Turns go around the board. Nobody waits forever.
```

One `board` can hold "all the tasks that are ready to run", and then choosing the next one takes only a few steps. This program tries out the idea:

```pwny want="a1 d1 b2 a1 d1 b2"
// The next ready square after `last`, starting again at a1 when there is none.
play next_task(board ready, black pawn last) -> black pawn {
    board after = (~{} << last) & ~{last};
    check ((ready & after) != {}) { checkmate first(ready & after); }
    checkmate first(ready);
}

play print_square(black pawn square) {
    black pawn[3] name = ['a' + square % 8, '1' + square / 8, 0];
    print(&name[0]);
}

opening {
    board ready = {a1, d1, b2};
    black pawn now = h8;
    white rook turn = 0;
    perpetual (turn < 6) {
        now = next_task(ready, now);
        print_square(now);
        print(" ");
        turn = turn + 1;
    }
}
```

## Memory is boards, too

{ix:memory management (planned)}An operating system hands out memory in {ix:pages of memory (planned)}*pages* of 4 KiB and has to remember which ones are free. One square per page means that one `board` keeps track of 256 KiB, and an array of 512 boards is enough for 128 MiB.

Taking a page means taking a square off the board:

```pwny want="page 0, page 1, 62 left"
play take_page(queen<board> free) -> black pawn {
    check (*free == {}) { resign "out of memory"; }
    black pawn page = first(*free);
    *free = *free & ~{page};
    checkmate page;
}

opening {
    board free = ~{};                  // all 64 pages are free
    print("page ");
    print_int(promote take_page(&free) to white rook);
    print(", page ");
    print_int(promote take_page(&free) to white rook);
    print(", ");
    print_int(promote count(free) to white rook);
    print(" left");
}
```

## The shell

{ix:shell (planned)}You'll type commands on the screen. This is the planned first set:

| Command | What it will do |
|---|---|
| `help` | list the commands |
| `board` | show the board of tasks |
| `tasks` | list the tasks with their squares and pieces |
| `start` | start a program as a piece on a square |
| `capture` | end a task: its piece leaves the board |
| `memory` | show how much memory is used and free |
| `time` | show the time |
| `clear` | empty the screen |
| `restart` | restart the PC |

The move generator, the eight queens and the other examples should run as its first programs, followed by a chess game for two players.

## What has to come first

{ix:roadmap}The steps, in order. Each one gets tested, documented and added to this manual before the next one starts.

1. **Two additions to the language:** programs in several files, and global variables. An operating system needs both.
2. **Screen and crashes:** text that scrolls, and a crash screen that says what went wrong, where today the PC just restarts.
3. **Timer and keyboard:** hardware that can interrupt the program, a clock, and typing.
4. **Memory:** find out how much there is, then hand out pages and take them back.
5. **Tasks:** start, switch, pause and end them, with turns by piece value.
6. **The shell.**
7. **Programs to run in it.**

If you've read {ref:hardware}, you have already seen simple versions of the second and third step.

## What the first version won't have

- **Protection between tasks.** A broken program will be able to crash the whole system.
- Files on disk, networking, sound and a mouse.
- More than one processor core.
- Starting through UEFI, the newer replacement for BIOS.

These are left out to keep the first version small enough to finish. The README at `https://github.com/23x41/PWNY` always says which step the project is at.
