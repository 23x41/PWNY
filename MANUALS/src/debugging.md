# When it goes wrong

Every programmer makes mistakes all day long. The good ones are quick at finding them, and that's a skill you can learn.

## It doesn't compile

Read the first message slowly, all five parts of it ({ref:first}). Then look it up in {ref:messages}, where every message has an explanation and a fix.

- If the marked place looks fine, look just *before* it. A missing `;` or `)` is often noticed a little later.
- `pwnyc` checks the grammar first. New messages after you've fixed the old ones are progress.
- `did you mean` is usually right.

## It compiles but does the wrong thing

{ix:debugging}**Print what you believe.** You think that `low` is 3 at this point? Print it. Nearly every bug is a place where something you were sure of isn't true.

**Set tripwires.** {ix:tripwires}If something must be true, check it, and resign if it isn't. The program then stops at the first sign of trouble, not a thousand lines later:

```pwny tripwire.pwny resign
play average(white rook total, white rook games) -> white rook {
    check (games <= 0) { resign "average: games must be above 0"; }
    checkmate total / games;
}

opening {
    print_int(average(90, 30));
    print("\n");
    print_int(average(90, -3));
}
```

**Look at your boards.** A wrong board is hard to spot as a number and easy to spot as a picture. Keep `show` from {ref:boards} at hand.

**Make it smaller.** Cut the program down until the bug is all that's left. Often you'll see it on the way.

## Symptoms and causes

<div class="wide" markdown="1">

| What you see | Likely cause |
|---|---|
| It never ends | A loop doesn't count, or `tempo` skips the line that counts ({ref:control}) |
| `Segmentation fault` | A recursion without an end, an index past the end through a queen, or writing to a string or a book value |
| A number is far too small, or negative | It wrapped around. Use a bigger type ({ref:numbers}) |
| Squares show up on the other side of the board | A sideways shift without removing a file ({ref:moving}) |
| Strange letters after your text | The zero at the end is missing ({ref:strings}) |
| Two equal strings aren't `==` | You compared addresses ({ref:strings}) |
| A variable didn't change after a call | The function changed its copy. Pass a queen ({ref:queens}) |
| The output stops in the middle | Look for a `resigns at` message in the terminal |
| The change you made has no effect | The last compile failed, so you ran the old program |

</div>

## Looking inside with gdb

{ix:gdb}`gdb` runs a program step by step. It doesn't know Pwny, but your functions have names there: `fn_` and the name you gave them.

```sh norun
$ gdb ./tripwire
```

| Type this | To do this |
|---|---|
| `break fn_average` | stop each time `average` starts |
| `run` | start the program |
| `x/gd $rbp+16` | show its first parameter |
| `x/gd $rbp+24` | show its second parameter |
| `backtrace` | show which function called which |
| `continue` | go on to the next stop |
| `quit` | leave |

After a crash, `backtrace` shows which function it happened in. That alone often solves the case.

## A bug hunt

This program should print the highest rating, 2400. It compiles without a word, and then:

```pwny want="1990"
opening {
    white rook[4] ratings = [2100, 1850, 2400, 1990];
    white rook best = 0;                    // the index of the best one so far
    white rook i = 1;
    perpetual (i < 4) {
        check (ratings[i] > best) { best = i; }
        i = i + 1;
    }
    print_int(ratings[best]);
}
```

Print what you believe. With `print_int(best); print(" ");` at the end of the loop, the program first shows this:

```pwny hide want="1 2 3"
opening {
    white rook[4] ratings = [2100, 1850, 2400, 1990];
    white rook best = 0;
    white rook i = 1;
    perpetual (i < 4) {
        check (ratings[i] > best) { best = i; }
        i = i + 1;
        print_int(best); print(" ");
    }
}
```

So every rating counted as the new best, even 1850. Now there is only one line left to suspect.

## Asking for help

If you think you've found a bug in `pwnyc` itself, open an issue at `https://github.com/23x41/PWNY/issues`. Include the smallest program that shows it, what you expected, and what happened. A message that says `pwnyc crashed: this is a bug`, or an error from `nasm` in a program without `asm`, is always worth reporting.

```exercises
hunt-best | Which line of the bug hunt is wrong, and what should it say?
hunt-zero | Someone keeps the highest value itself in `best`, not its index, and starts with `best = 0`. For which lists does that go wrong?
```
