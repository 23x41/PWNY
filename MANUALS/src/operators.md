# Math and comparing

The operators are the ones you know from school and from other languages, with a few rules that are worth knowing before they bite.

## Arithmetic

```pwny body want="10 4 21 2 1"
    white rook a = 7;
    white rook b = 3;
    print_int(a + b);   print(" ");   // add
    print_int(a - b);   print(" ");   // subtract
    print_int(a * b);   print(" ");   // multiply
    print_int(a / b);   print(" ");   // divide: whole numbers only
    print_int(a % b);                 // what is left over
```

{ix:division}Division throws away the fraction, so `7 / 3` is 2. {ix:`%` (remainder)}`%` gives you what was left over. Together they take numbers apart, for example to find the file and rank of a square:

```pwny body want="file 4, rank 3"
    white rook square = 28;   // e4
    print("file ");
    print_int(square % 8);
    print(", rank ");
    print_int(square / 8);
```

With negative numbers, division rounds toward zero, and the remainder has the same sign as the left side:

```pwny body want="-2 -1"
    print_int(-7 / 3);
    print(" ");
    print_int(-7 % 3);
```

!!! blunder "Dividing by zero"
    There is no answer to give, so the program stops with a message. If the right side could be zero, `check` it first.

```pwny zero.pwny resign
opening {
    white rook players = 0;
    print_int(100 / players);
}
```

## Comparing

{ix:comparing}These give you a `king`:

| Operator | True when |
|---|---|
| `==` | both sides are equal |
| `!=` | they are different |
| `<` `<=` | the left side is smaller, or smaller or equal |
| `>` `>=` | the left side is bigger, or bigger or equal |
| `in` | the square on the left is in the board on the right |

Numbers can be compared in all of these ways. Kings, boards and queens can only be compared with `==` and `!=`.

!!! dubious "One `=` or two?"
    `=` stores a value and `==` compares two. If you mix them up in a condition, the compiler notices and tells you.

You can't {ix:chained comparisons}chain comparisons the way you would on paper. Use `&&`:

```pwny chain.pwny fail
opening {
    white rook rank = 5;
    check (0 <= rank < 8) { print("on the board"); }
}
```

## And, or, not

| Operator | Meaning | True when |
|---|---|---|
| {ix:`&&` (and)}`a && b` | and | both are true |
| {ix:`&#124;&#124;` (or)}<code>a &#124;&#124; b</code> | or | at least one is true |
| {ix:`!` (not)}`!a` | not | a is false |

`&&` and `||` stop as soon as they know the answer. That's useful, because the left side can protect the right:

```pwny body want="safe"
    white rook players = 0;
    check (players != 0 && 100 / players > 10) { print("big share"); }
    else { print("safe"); }
```

The division never happened, because the left side was already false.

## Working on bits

{ix:bits, operators on}These work on every bit of a number at the same time. On boards they are the main tools, and {ref:boards} explains them with pictures.

| Operator | Each bit of the result is 1 when |
|---|---|
| `a & b` | it is 1 in both |
| <code>a &#124; b</code> | it is 1 in at least one |
| `a ^ b` | it is 1 in exactly one |
| `~a` | it was 0 |
| {ix:shifting bits}`a << n` | it was 1 in the place n lower: everything moves up by n |
| `a >> n` | it was 1 in the place n higher: everything moves down by n |

```pwny body want="8 14 6 40 5"
    white rook a = 12;                  // in binary: 1100
    white rook b = 10;                  //            1010
    print_int(a & b);    print(" ");    //            1000
    print_int(a | b);    print(" ");    //            1110
    print_int(a ^ b);    print(" ");    //            0110
    print_int(5 << 3);   print(" ");    // 5 * 2 * 2 * 2
    print_int(40 >> 3);                 // 40 / 2 / 2 / 2
```

Shifting left by one doubles a number, and shifting right by one halves it. Shifting a negative white number right keeps it negative.

## Which goes first

{ix:precedence}Operators higher in this table are worked out first. On the same line, they go from left to right.

| First to last | Operators |
|---|---|
| 1 | `x[i]` `x.field` `f(x)` |
| 2 | `-x` `!x` `~x` `*x` `&x` |
| 3 | `*` `/` `%` |
| 4 | `+` `-` |
| 5 | `<<` `>>` |
| 6 | `&` |
| 7 | `^` |
| 8 | <code>&#124;</code> |
| 9 | `==` `!=` `<` `<=` `>` `>=` `in` |
| 10 | `&&` |
| 11 | <code>&#124;&#124;</code> |

`promote` and `underpromote` take everything up to their `to`.

!!! deep "If you know C"
    In C, `a & b == c` means `a & (b == c)`, which is almost never what anyone wants. Pwny works out `&`, `^` and `|` before comparing, so `a & b == c` means `(a & b) == c`.

When in doubt, add parentheses. They cost nothing, and the next reader will thank you.

## Both sides must match

{ix:types must match}An operator needs the same type on both sides, and the result has that type too. Plain numbers fit in with the other side by themselves:

```pwny mixed.pwny fail
opening {
    white rook total = 100;
    white bishop bonus = 5;
    total = total + 1;        // fine: 1 becomes a white rook
    total = total + bonus;    // not fine: rook plus bishop
    print_int(total);
}
```

The fix is on the last line of the message: `total + promote bonus to white rook`.

One exception: the number of places to shift a board is always a `black pawn`.

```exercises
op-minutes | A chess game lasted 137 minutes. Print it as hours and minutes.
op-even | Write a condition that is true when `n` is even. Can you find a second way that uses `&`?
op-order | What is `2 + 3 * 4 - 10 / 5`? Work it out by hand, then check.
```
