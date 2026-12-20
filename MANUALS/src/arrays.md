# Arrays

An array is a row of values of the same type, numbered from 0. Use one when you have a list of things and want to pick them by number.

## Making one

{ix:array}The type is the type of one value, followed by how many there are in brackets:

```pwny body want="1 3 3 5 9"
    white rook[5] points = [1, 3, 3, 5, 9];
    white rook i = 0;
    perpetual (i < 5) {
        print_int(points[i]);
        print(" ");
        i = i + 1;
    }
```

Counting starts at 0, so an array of 5 has the places 0, 1, 2, 3 and 4.

{ix:array, filling}To fill an array with copies of one value, write the value, a semicolon, and the length:

```pwny body want="0 7"
    white rook[1000] scores = [0; 1000];
    scores[999] = 7;
    print_int(scores[0]);
    print(" ");
    print_int(scores[999]);
```

The length is part of the type, and it has to be a plain number. A variable or a `book` value won't do there.

## Staying inside

{ix:index}An index can have any whole-number type. If it's outside the array, the program resigns, so you never read or change the wrong memory by accident:

```pwny outside.pwny resign
opening {
    white rook[5] points = [1, 3, 3, 5, 9];
    white rook i = 5;
    print_int(points[i]);
}
```

When the compiler can already see the mistake, it doesn't even build the program:

```pwny known.pwny fail
opening {
    white rook[5] points = [1, 3, 3, 5, 9];
    print_int(points[5]);
}
```

!!! dubious "The most common array mistake"
    `i <= 5` goes one too far. For an array of length 5, loop while `i < 5`.

## Copying

Assigning an array {ix:array, copying}copies all of it. Afterwards the two have nothing to do with each other:

```pwny body want="1 100"
    white rook[3] a = [1, 2, 3];
    white rook[3] b = a;
    b[0] = 100;
    print_int(a[0]);
    print(" ");
    print_int(b[0]);
```

You can't compare two arrays with `==`. Compare their values in a loop.

`castle` works on places in an array, and that makes turning one around easy:

```pwny body want="5 4 3 2 1"
    white rook[5] a = [1, 2, 3, 4, 5];
    white rook low = 0;
    white rook high = 4;
    perpetual (low < high) {
        castle(a[low], a[high]);
        low = low + 1;
        high = high - 1;
    }
    white rook i = 0;
    perpetual (i < 5) { print_int(a[i]); print(" "); i = i + 1; }
```

## Arrays of arrays

{ix:array, two-dimensional}For a table, give two lengths. `white rook[2][3]` is 2 rows of 3:

```pwny body want="6"
    white rook[2][3] table = [[1, 2, 3],
                              [4, 5, 6]];
    print_int(table[1][2]);      // row 1, column 2: the last one
```

Rows first, then columns, both when you make it and when you use it.

## Arrays and functions

A function can't take a whole array. Pass the address of its first value, and the length:

```pwny want="9"
play largest(queen<white rook> values, white rook length) -> white rook {
    white rook best = values[0];
    white rook i = 1;
    perpetual (i < length) {
        check (values[i] > best) { best = values[i]; }
        i = i + 1;
    }
    checkmate best;
}

opening {
    white rook[5] points = [1, 3, 9, 5, 3];
    print_int(largest(&points[0], 5));
}
```

!!! blunder "No safety net through a queen"
    `values[i]` inside the function isn't checked, because a queen doesn't know how long the array is. If you pass the wrong length, the function reads or changes memory that isn't yours. Keep the length right next to the array.

## How big can it be?

{ix:limits, of an array}One array can take up to 1 MiB (1,048,576 bytes). Arrays live on the stack with all other variables, and Linux normally allows 8 MiB for everything together.

```exercises
arr-average | Find the average of `[12, 15, 20, 17]`.
arr-sort | Sort an array of five numbers from small to large. `castle` helps.
arr-count | Count how often each of the numbers 0 to 4 appears in `[3, 1, 4, 1, 0, 2, 1, 3]`, using a second array.
```
