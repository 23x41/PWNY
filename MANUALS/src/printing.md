# Printing and stopping

Pwny can print two things: text and whole numbers. This chapter shows how to build everything else from them, and the three ways a program can end.

## Text and numbers

{ix:`print`}`print` takes text and {ix:`print_int`}`print_int` takes a `white rook`. Neither adds a space or a new line, so you're in control of both:

```pwny body want="Mate in 3 moves."
    white rook moves = 3;
    print("Mate in ");
    print_int(moves);
    print(" moves.\n");
```

## Printing smaller numbers

`print_int` only takes a `white rook`, so other numbers need a `promote`. If you print a lot of them, write a helper once:

```pwny want="e4 is square 28"
play print_pawn(black pawn n) {
    print_int(promote n to white rook);
}

opening {
    print("e4 is square ");
    print_pawn(e4);
}
```

A `black rook` doesn't fit in a `white rook`, because half of its numbers are too big. Below 9 quintillion, `underpromote n to white rook` is fine. For the full range, use the recipe in {ref:cookbook}.

## Printing a single letter

{ix:printing a letter}`print` needs a string, not a letter. A two-part array makes a string out of one:

```pwny id=letter part
play print_letter(black pawn letter) {
    black pawn[2] text = [letter, 0];     // the zero ends the string
    print(&text[0]);
}
```

```pwny pre=letter want="h8"
play print_square(black pawn square) {
    print_letter('a' + square % 8);
    print_letter('1' + square / 8);
}

opening {
    print_square(63);
}
```

{ref:strings} explains why this works.

## Printing true or false

```pwny want="true"
play print_king(king k) {
    check (k) { print("true"); } else { print("false"); }
}

opening {
    print_king(e4 in {d4, e4, d5, e5});
}
```

## Three ways to stop

<div class="wide" markdown="1">

| In `opening` | What happens | {ix:exit status}Exit status |
|---|---|---|
| reach the closing `}` | a normal end | 0 |
| `checkmate 5;` | a normal end, with a number you choose | 5 |
| `resign "why";` | prints the reason and stops | 1 |

</div>

{ix:`resign`}**`resign`** is for when there's no point in playing on. It works anywhere, not just in `opening`, and it tells you where it happened:

```pwny resign.pwny resign
play ratio(white rook wins, white rook games) -> white rook {
    check (games < wins) { resign "more wins than games"; }
    checkmate wins * 100 / games;
}

opening {
    print_int(ratio(5, 10));
    print("%\n");
    print_int(ratio(5, 2));
}
```

The message goes to {ix:standard error}*standard error*, which is separate from normal output. So if you save the output of a program to a file, you still see the message on your screen.

Pwny itself resigns for you when something can't go on: dividing by zero, an index outside an array, following a vacant queen, or using a square that doesn't exist. {ref:messages} lists all of them.

!!! dubious "Exit statuses stop at 255"
    Linux keeps only the lowest 8 bits. `checkmate 256;` in `opening` gives 0, which looks like success. `pwnyc` warns you if it can see the number.

```exercises
print-table | Print the multiplication table from 1 to 5, with the columns lined up.
print-hex | Print a number in hexadecimal. Hint: the last digit is `n % 16`.
```
