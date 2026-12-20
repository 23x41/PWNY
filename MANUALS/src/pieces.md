# Pieces: your own types

When several values belong together, put them in a piece. A move has a square it starts from and a square it goes to, and it makes sense to keep them in one place.

## Describing a piece

{ix:`piece`}`piece` describes a new type. It goes outside of `opening`, and its parts are called {ix:field}**fields**:

```pwny want="16"
piece Move {
    black pawn from;
    black pawn to;
}

opening {
    Move m = Move { from: e2, to: e4 };
    print_int(promote m.to - m.from to white rook);
}
```

- To make one, write its name and a value for **every** field, in any order.
- To use a field, write a dot and its name: `m.to`.
- To change a field, assign to it: `m.to = e3;`.

It's a custom to start the names of pieces with a capital letter, so you can tell types from variables at a glance.

Other languages call this a *struct* or a *record*.

## Pieces inside pieces

A field can have any type, even an array or another piece:

```pwny want="Black, 600 seconds, last move to e5"
piece Move { black pawn from; black pawn to; }

piece Player {
    queen<black pawn> name;
    white rook seconds;
    Move last;
}

opening {
    Player p = Player {
        name: "Black",
        seconds: 600,
        last: Move { from: e7, to: e5 },
    };
    print(p.name);
    print(", ");
    print_int(p.seconds);
    print(" seconds, last move to ");
    check (p.last.to == e5) { print("e5"); }
}
```

A piece can't contain itself, since it would never end. It can hold a queen that points to another one of its kind, and {ref:queens} uses that to build a chain.

## Copying and comparing

Assigning a piece copies all its fields, just like an array:

```pwny want="e2 stays"
piece Move { black pawn from; black pawn to; }

opening {
    Move a = Move { from: e2, to: e4 };
    Move b = a;
    b.from = d2;
    check (a.from == e2) { print("e2 stays"); }
}
```

You can't compare two pieces with `==`. Compare the fields you care about.

## Pieces and functions

As with arrays, a function takes a queen to a piece, not the piece itself. The dot follows the queen for you, so `clock.seconds` works for both:

```pwny want="595"
piece Clock { white rook seconds; king running; }

play tick(queen<Clock> clock, white rook amount) {
    check (clock.running) { clock.seconds = clock.seconds - amount; }
}

opening {
    Clock white_clock = Clock { seconds: 600, running: true };
    tick(&white_clock, 5);
    print_int(white_clock.seconds);
}
```

`tick` changed the real clock and not a copy, because it got the address.

## How a piece looks in memory

{ix:memory layout of a piece}Fields are stored in the order you write them. Each one starts at a multiple of its own size, because processors work best that way. That can leave small gaps:

```pwny id=entry part
piece Entry {
    king used;
    white bishop score;
    black pawn kind;
    black knight age;
    board squares;
}
```

```layout pre=entry piece=Entry value="Entry { used: true, score: 1, kind: 2, age: 3, squares: {a1} }" caption="Where each field of Entry is stored, as reported by a running program. Light boxes are gaps."
used 1 1 byte
score 4 starts at a multiple of 4
kind 1 1 byte
age 2 starts at a multiple of 2
squares 8 starts at a multiple of 8
```

You only need to care about this when you have a great many of them, or when hardware expects an exact shape. To save room, put the big fields first. C has the same rules.

```exercises
piece-rect | Describe a piece `Rect` with a width and a height, and write a function that gives back its area.
piece-best | Make an array of three players, each with a name and a rating, and print the name of the one with the highest rating.
```
