# Queens: pointers

A queen holds the *address* of a value: where it is in memory, not what it is. With a queen, a function can change your variables, reach into arrays, and link things together.

## Why a queen?

On a chessboard, a queen reaches far-away squares directly. In Pwny, a `queen` reaches far-away memory. Most languages call this a {ix:pointer}*pointer*.

Think of a value as a house and a queen as a note with its street address. You can copy the note as often as you like. There is still only one house, and everyone with the note can go there.

## Address and target

```drawing pointer
```

Two signs do all the work, and they are opposites:

{ix:`&` (address of)}`&score`
:   The address of `score`. Read it as "where score is".

{ix:`*` (follow a queen)}`*p`
:   What p points to. Read it as "go there". You can read it or assign to it.

The type {ix:`queen`}`queen<T>` is a queen that points to a T:

```pwny body want="41 42"
    white rook score = 41;
    queen<white rook> p = &score;
    print_int(*p);              // go there and read
    print(" ");
    *p = *p + 1;                // go there and change it
    print_int(score);
```

`score` changed, even though the last lines never mention it.

## Letting a function change something

A function gets copies, so it can't change your variables. Give it an address, and it can:

```pwny want="130"
play add_bonus(queen<white rook> score) {
    *score = *score + 30;
}

opening {
    white rook mine = 100;
    add_bonus(&mine);
    print_int(mine);
}
```

The `&` at the call is a useful sign to the reader: this function may change `mine`.

It's also how a function can give back {ix:several results}more than one result. Pass it a place for each of them:

```pwny want="2 hours, 17 minutes"
play split_time(white rook total,
                queen<white rook> hours, queen<white rook> minutes) {
    *hours = total / 60;
    *minutes = total % 60;
}

opening {
    white rook hours = 0;
    white rook minutes = 0;
    split_time(137, &hours, &minutes);
    print_int(hours);
    print(" hours, ");
    print_int(minutes);
    print(" minutes");
}
```

## Queens and pieces

When a queen points to a piece, the dot follows it by itself. `clock.seconds` means the same as `(*clock).seconds`:

```pwny want="599"
piece Clock { white rook seconds; }

play tick(queen<Clock> clock) { clock.seconds = clock.seconds - 1; }

opening {
    Clock c = Clock { seconds: 600 };
    tick(&c);
    print_int(c.seconds);
}
```

## Queens and arrays

Brackets follow a queen too. `p[0]` is the value it points to, `p[1]` is the next one in memory, and so on. That's why passing `&points[0]` gives a function the whole array.

{ix:moving a pointer}To move a queen along, take the address of a later place:

```pwny body want="3 5 9"
    white rook[4] points = [1, 3, 5, 9];
    queen<white rook> p = &points[1];    // points at the 3
    print_int(*p);
    print(" ");
    p = &p[1];                           // one further: the 5
    print_int(*p);
    print(" ");
    print_int(p[1]);                     // look one ahead: the 9
```

## The vacant queen

A queen that points nowhere is {ix:`vacant`}`vacant`. Use it for "there isn't one". If you follow a vacant queen, the program resigns:

```pwny vacant.pwny resign
opening {
    queen<white rook> best = vacant;
    check (best == vacant) { print("nothing yet\n"); }
    print_int(*best);
}
```

## Chains

A piece can hold a queen to another piece of its own kind. That makes a {ix:chain (linked list)}chain, which other languages call a *linked list*:

```drawing chain
```

```pwny want="1 3 5"
piece Link { white rook value; queen<Link> next; }

opening {
    Link c = Link { value: 5, next: vacant };
    Link b = Link { value: 3, next: &c };
    Link a = Link { value: 1, next: &b };

    queen<Link> at = &a;
    perpetual (at != vacant) {
        print_int(at.value);
        print(" ");
        at = at.next;
    }
}
```

## What can go wrong

{ix:dangers of pointers}Queens are the strongest piece in Pwny, and they can do the most damage. The compiler and the running program catch some mistakes, but not all:

<div class="wide" markdown="1">

| Mistake | Caught? |
|---|---|
| Following a vacant queen | yes, the program resigns |
| A queen of the wrong type | yes, when compiling |
| Returning the address of a local variable | a warning, if you write `checkmate &x` |
| Going past the end of an array through a queen | **no** |
| Keeping the address of a variable whose block has ended | **no** |
| Writing to a string or a `book` value | not by Pwny: on Linux the program crashes |

</div>

```pwny dangling.pwny warn
play broken() -> queen<white rook> {
    white rook local = 5;
    checkmate &local;           // local stops existing right here
}

opening {
    queen<white rook> p = broken();
    check (p != vacant) { print("p points to memory nobody owns any more\n"); }
}
```

!!! good "Two habits that prevent most trouble"
    Let the owner of a value outlive every queen to it: make variables in the outer function and pass their addresses inward. And pass an array's length together with its address.

## Addresses as numbers

{ix:addresses}`underpromote` turns a queen into a `black rook` with the address in it, and back. You need this for hardware, where things live at fixed addresses ({ref:hardware}):

```pwny body want="the second is 8 bytes further"
    white rook[2] pair = [10, 20];
    black rook first_address = underpromote &pair[0] to black rook;
    black rook second_address = underpromote &pair[1] to black rook;
    check (second_address - first_address == 8) {
        print("the second is 8 bytes further");
    }
```

It also changes what a queen points to. For example, `underpromote p to queen<black pawn>` lets you look at any value byte by byte.

```exercises
queen-swap | Write a function that swaps two `white rook` variables of its caller.
queen-minmax | Write one function that finds both the smallest and the largest value of an array.
queen-chain | Add up all the values in a chain of `Link` pieces, using recursion instead of a loop.
```
