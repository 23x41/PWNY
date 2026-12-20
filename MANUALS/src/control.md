# Decisions and loops

Programs get interesting when they can choose and repeat. Pwny has one way to choose, `check`, and one way to repeat, `perpetual`.

## Choosing with check

```pwny body want="black is better"
    white bishop material = -3;
    check (material > 0) {
        print("white is better");
    } else check (material < 0) {
        print("black is better");
    } else {
        print("equal");
    }
```

- {ix:`check`}`check` runs its block if the condition is true.
- {ix:`else`}`else check` tries the next condition, but only if none before it was true.
- `else` runs if nothing above it was true.

You can have as many `else check` parts as you like, and you can leave out `else`. The condition always needs parentheses, and the block always needs braces, even for a single line.

## Repeating with perpetual

{ix:`perpetual`}`perpetual` repeats its block while the condition is true. It looks at the condition before every round, so if it starts out false, the block never runs.

```pwny body want="3 2 1 blitz!"
    white rook count = 3;
    perpetual (count > 0) {
        print_int(count);
        print(" ");
        count = count - 1;
    }
    print("blitz!");
```

{ix:counting loop}Most loops count. They have the same four parts every time:

```pwny body want="0 1 4 9 16"
    white rook i = 0;              // 1. start
    perpetual (i < 5) {            // 2. how long to go on
        print_int(i * i);          // 3. the work
        print(" ");
        i = i + 1;                 // 4. the next number
    }
```

!!! blunder "The loop that never ends"
    If you forget part 4, the condition stays true forever and the program hangs. Press Ctrl+C in the terminal to stop it.

## Leaving early: draw and tempo

```drawing loop
```

{ix:`draw`}**`draw;`** ends the loop right away, like agreeing to a draw. {ix:`tempo`}**`tempo;`** gives up the rest of this round and goes on with the next one, like losing a tempo.

This finds the first number above 1000 that 7 and 11 both divide:

```pwny body want="1001"
    white rook n = 1000;
    perpetual (true) {
        n = n + 1;
        check (n % 7 != 0) { tempo; }    // not this one, try the next
        check (n % 11 == 0) { draw; }    // found it
    }
    print_int(n);
```

`perpetual (true)` is a loop that only `draw` can end (or `checkmate`, which leaves the whole function).

!!! dubious "tempo skips part 4 too"
    In a counting loop, `tempo` jumps straight back to the condition. If `i = i + 1;` is at the bottom, it gets skipped, and the loop hangs. Count before you use `tempo`, as the example above does.

`draw` and `tempo` belong to the innermost loop around them. To leave two loops at once, put them in a function and use `checkmate`.

## Loops inside loops

The inner loop runs completely for each round of the outer one:

```pwny body
    white rook row = 1;
    perpetual (row <= 4) {
        white rook column = 1;
        perpetual (column <= row) {
            print("* ");
            column = column + 1;
        }
        print("\n");
        row = row + 1;
    }
```

Notice that `column` is made inside the outer loop. That way it starts again at 1 for each row.

## Code that can never run

The compiler warns you when it sees code that can't be reached:

```pwny never.pwny warn
opening {
    perpetual (true) {
        draw;
        print("hello?");
    }
}
```

```exercises
ctl-fizz | Print the numbers 1 to 15, but print `check` for multiples of 3, `mate` for multiples of 5, and `checkmate` for multiples of both.
ctl-grains | One grain of wheat on the first square of a chessboard, two on the second, four on the third, and so on. On which square does the total first pass one million?
ctl-primes | Print all prime numbers below 50.
```
