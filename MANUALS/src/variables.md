# Variables

A variable is a named place for a value. You make it once, and then read it and change it as often as you like.

## Making and changing

```pwny body want="39"
    white bishop score = 0;   // make it: type, name, first value
    score = 38;               // change it
    score = score + 1;        // read it and change it
    print_int(promote score to white rook);
```

There is always a {ix:variable}first value. A variable with nothing in it would hold whatever was in memory before, and that kind of bug is hard to find, so Pwny doesn't allow it.

To change a variable, leave out the type. Writing the type again would make a second variable.

## Choosing names

{ix:names}Names can have letters, digits and underscores, and can't start with a digit. Capitals matter: `Score` and `score` are different. Two kinds of names are taken:

- **Pwny's own words**, like `check`, `draw` and `board`. {ref:words} lists all of them.
- **The 64 squares**, `a1` to `h8`. They are values, like numbers.

!!! dubious "Short names can be squares"
    `a1`, `b2` and `h8` can't be variables, and neither can `c3` when you need a third counter. If you see "`c3` is a square", choose a longer name. `i9` and `x1` are fine, since the board has no such squares.

## Where a variable lives

A variable exists from the line that makes it to the end of its {ix:block}**block**, the nearest closing `}`. An inner block can see the variables around it. Nothing outside can see in.

```pwny body want="inside: 1 2\noutside: 1"
    white bishop outer = 1;
    check (outer == 1) {
        white bishop inner = 2;
        print("inside: ");
        print_int(promote outer to white rook);
        print(" ");
        print_int(promote inner to white rook);
        print("\n");
    }
    print("outside: ");
    print_int(promote outer to white rook);
```

You can't use the same name twice in one block, but an inner block may {ix:shadowing}reuse a name from outside. The inner variable hides the outer one until its block ends:

```pwny body want="2 1"
    white rook x = 1;
    check (true) {
        white rook x = 2;
        print_int(x);
        print(" ");
    }
    print_int(x);
```

That's allowed, but a different name is usually clearer.

## Swapping with castle

In chess, {ix:`castle`}castling moves the king and the rook in a single move. In Pwny, it swaps two values:

```pwny body want="5 3"
    white rook a = 3;
    white rook b = 5;
    castle(a, b);
    print_int(a);
    print(" ");
    print_int(b);
```

Both must have the same type. It works on anything that is stored somewhere: variables, places in an array, and fields of a piece.

## Variables you never read

If a variable is never read, `pwnyc` says so. It may be a misspelled name:

```pwny unread.pwny warn
opening {
    white bishop total = 10;
    white bishop bonus = 5;
    total = total + total;
    check (total == 20) { print("20\n"); }
}
```

This is a warning ({ix:warnings}`?!`, a dubious move), so the program is built. To keep it, write `_bonus`.

## There are no changing globals

A function can't see variables made in `opening` or in another function. What a function needs, you give it: as a parameter ({ref:functions}), or as a queen if the function should change it ({ref:queens}).

For values that never change, there is {ix:`book`}`book`. It goes outside of everything, and every function can read it:

```pwny want="64"
book white rook SQUARES = 8 * 8;

opening { print_int(SQUARES); }
```

```exercises
var-swap | Swap two variables without `castle`. How many more do you need?
var-three | Three variables hold 1, 2 and 3. `castle` twice, so that they hold 2, 3 and 1.
```
