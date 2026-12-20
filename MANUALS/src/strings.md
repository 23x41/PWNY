# Strings and letters

A string is a row of letters in memory with a zero at the end. Pwny has no special string type, so everything you know about arrays and queens works on text.

## What a string is

```drawing text_bytes
```

Text in double quotes gives you a `queen<black pawn>`: the address of the first {ix:string}letter. The last letter is followed by a {ix:zero byte}zero byte, and that's how a program knows where the text ends.

```pwny body want="Knight\nnight\nK"
    queen<black pawn> word = "Knight";
    print(word);
    print("\n");
    print(&word[1]);                        // start at the second letter
    print("\n");
    black pawn[2] only = [word[0], 0];      // one letter and the zero
    print(&only[0]);
```

That also explains how to print one letter: make an array with the letter and a zero, and print that.

## Reading a string

Go from letter to letter until you reach the zero. This finds the length:

```pwny id=length part
play length(queen<black pawn> text) -> white rook {
    white rook n = 0;
    perpetual (text[n] != 0) { n = n + 1; }
    checkmate n;
}
```

```pwny pre=length want="8"
opening {
    print_int(length("checkers"));
}
```

## Comparing strings

`==` on two strings compares their *addresses*, which is almost never what you want. {ix:string, comparing}Compare the letters instead:

```pwny id=same part
play same(queen<black pawn> a, queen<black pawn> b) -> king {
    white rook i = 0;
    perpetual (a[i] == b[i]) {
        check (a[i] == 0) { checkmate true; }    // both ended at the same time
        i = i + 1;
    }
    checkmate false;
}
```

```pwny pre=same want="yes no"
opening {
    check (same("rook", "rook")) { print("yes "); }
    check (!same("rook", "rookie")) { print("no"); }
}
```

## Building a string

Text in quotes can't be changed. {ix:string, building}To build text, make an array of `black pawn`, write letters into it, and end it with a zero:

```pwny want="queen e2 to h5"
// Writes the name of a square into `out`, which needs room for 3 letters.
play name_square(black pawn square, queen<black pawn> out) {
    out[0] = 'a' + square % 8;
    out[1] = '1' + square / 8;
    out[2] = 0;
}

opening {
    black pawn[3] from = [0; 3];
    black pawn[3] to_square = [0; 3];
    name_square(e2, &from[0]);
    name_square(h5, &to_square[0]);
    print("queen ");
    print(&from[0]);
    print(" to ");
    print(&to_square[0]);
}
```

!!! blunder "Always leave room for the zero"
    A word of 5 letters needs an array of 6. Without the zero, `print` keeps going through memory until it happens to find one.

## Letters and numbers

{ix:letters, doing math with}Letters are numbers in the ASCII table, and the table is in a helpful order: the digits are next to each other, and so are the letters.

| To do this | Write |
|---|---|
| turn the digit `'7'` into the number 7 | `c - '0'` |
| turn the number 7 into the digit `'7'` | `n + '0'` |
| turn a small letter into a capital | `c - 32` |
| check for a digit | `c >= '0' && c <= '9'` |
| check for a small letter | `c >= 'a' && c <= 'z'` |

```pwny want="1337"
play to_number(queen<black pawn> text) -> white rook {
    white rook n = 0;
    white rook i = 0;
    perpetual (text[i] >= '0' && text[i] <= '9') {
        n = n * 10 + promote text[i] - '0' to white rook;
        i = i + 1;
    }
    checkmate n;
}

opening {
    print_int(to_number("1337"));
}
```

## Other languages and symbols

Source files are {ix:UTF-8}UTF-8, so any text can go between double quotes, even `"♞ Größe"`. Letters outside the English alphabet take more than one byte, though. Printing them works. Counting or cutting them letter by letter doesn't, and single quotes accept only plain ASCII.

```exercises
str-upper | Write a function that changes all small letters in an array to capitals.
str-reverse | Print a string backwards.
str-square | Turn text like `"e4"` into a square number. Give back 64 if it isn't a square.
```
