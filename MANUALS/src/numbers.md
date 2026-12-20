# Numbers, letters and yes-or-no

Every value in Pwny has a type, and the type says how much room it takes and what you can do with it. Four chess pieces and two colors cover all the whole numbers.

## Four sizes, two colors

The piece says how big the number can get. The {ix:colors (`white`, `black`)}color says whether it can be negative:

- **White** numbers can be negative. Programmers call them *signed*.
- **Black** numbers can't. They are *unsigned*, and they reach twice as high.

<div class="wide" markdown="1">

| Type | Bits | Smallest | Largest |
|---|---|---|---|
| {ix:`pawn`}`white pawn` | 8 | -128 | 127 |
| `black pawn` | 8 | 0 | 255 |
| {ix:`knight`}`white knight` | 16 | -32,768 | 32,767 |
| `black knight` | 16 | 0 | 65,535 |
| {ix:`bishop`}`white bishop` | 32 | -2,147,483,648 | 2,147,483,647 |
| `black bishop` | 32 | 0 | 4,294,967,295 |
| {ix:`rook`}`white rook` | 64 | -9,223,372,036,854,775,808 | 9,223,372,036,854,775,807 |
| `black rook` | 64 | 0 | 18,446,744,073,709,551,615 |

</div>

The color is part of the type, so you always write both words. `bishop` alone is an error.

!!! good "Which one should I use?"
    Use `white bishop` for everyday counting and `white rook` for anything that could get big. Use `black pawn` for letters and squares, because that's what they are in Pwny. Use the others when you have a reason, such as saving room in a large array.

## Writing numbers

You can write numbers the ordinary way, or in {ix:hexadecimal}hexadecimal with `0x` in front. Underscores between digits make long numbers easier to read:

```pwny body want="1000000\n255"
    print_int(1_000_000);
    print("\n");
    print_int(0xff);
```

A written number has no size of its own. It becomes whatever type is needed where you use it, and the compiler checks that it fits:

```pwny fits.pwny fail
opening {
    black pawn small = 300;
    print_int(promote small to white rook);
}
```

If nothing around it says what's needed, a number is a `white rook`.

## When a number gets too big

A pawn that holds 255 has no room for 256. The result {ix:overflow}**wraps around** to the other end, like the mileage counter of an old car:

```pwny body want="4"
    black pawn counter = 250;
    counter = counter + 10;
    print_int(promote counter to white rook);
```

This isn't an error, and nothing warns you while the program runs. If a result looks strangely small, or negative, think of this first.

## Changing size and color

Pwny never changes a type behind your back. Adding a pawn to a rook is an error until you say what you want. You have two words for it, and both come from pawns reaching the last rank.

```drawing ladder
```

{ix:`promote`}`promote value to type`
:   Moves to a bigger size. The number always stays the same, so this is safe.

{ix:`underpromote`}`underpromote value to type`
:   Moves to a smaller size, or to the other color at the same size. Bits that don't fit are dropped, so the number may change.

```pwny body want="200\n44\n-56"
    black pawn small = 200;
    white rook big = promote small to white rook;
    print_int(big);
    print("\n");

    // 300 doesn't fit in 8 bits.
    black pawn cut = underpromote big + 100 to black pawn;
    print_int(promote cut to white rook);
    print("\n");

    // The same 8 bits, read as a signed number.
    white pawn same_bits = underpromote small to white pawn;
    print_int(promote same_bits to white rook);
```

Both words apply to everything up to `to`. So `underpromote big + 100 to black pawn` converts the sum, and you don't need parentheses.

{ix:converting between types}Which conversions can `promote` do? These, and no others:

| From | To |
|---|---|
| white | any bigger white type |
| black | any bigger type of either color |

White to bigger black isn't allowed, since a negative number has no black form. If you are sure the number isn't negative, do it in two steps:

```pwny body want="7"
    white bishop score = 7;
    white rook wide = promote score to white rook;
    black rook result = underpromote wide to black rook;
    check (result == 7) { print_int(underpromote result to white rook); }
```

## Yes or no

A {ix:`king`}`king` is either {ix:`true`}`true` or {ix:`false`}`false`. The whole game depends on it, and there's nothing in between. Comparisons give you a king, and `check` needs one:

```pwny body want="winning"
    white bishop material = 3;
    king winning = material > 0;
    check (winning) { print("winning"); }
```

Numbers are not kings. In some languages `check (material)` would mean "if it isn't zero". Here you write what you mean: `check (material != 0)`.

## Letters

A {ix:letters}letter in single quotes is a `black pawn` holding the letter's number in the ASCII table ({ref:tables} has all of them). So you can do math with letters:

```pwny body want="101"
    black pawn file = 'a' + 4;
    check (file == 'e') { print_int(promote file to white rook); }
```

{ix:escapes}Some characters need a backslash:

| You write | It means |
|---|---|
| `'\n'` | new line |
| `'\t'` | tab |
| `'\0'` | the zero byte that ends a string |
| `'\\'` | a backslash |
| `'\''` | a single quote |
| `'\"'` | a double quote; a plain `'"'` works too |

Double quotes are for strings of any length, and those are something else. {ref:strings} covers them.

## All the types at a glance

<div class="wide" markdown="1">

| Type | Holds | Size in bytes | More in |
|---|---|---|---|
| `white pawn` to `black rook` | a whole number | 1, 2, 4 or 8 | this chapter |
| `king` | `true` or `false` | 1 | this chapter |
| `board` | a set of squares | 8 | {ref:boards} |
| `queen<T>` | the address of a T | 8 | {ref:queens} |
| `T[N]` | N values of type T | N times the size of T | {ref:arrays} |
| a name you choose | several named values | depends on its fields | {ref:pieces} |

</div>

```exercises
num-wrap | What does a `white pawn` holding 127 become when you add 1? Guess first, then try it.
num-convert | A `white rook` holds 70000. What is left after `underpromote` to a `black knight`? Why that number?
num-type | Which type would you pick for a person's age, the number of people on Earth, a bank balance in cents, and one letter?
```
