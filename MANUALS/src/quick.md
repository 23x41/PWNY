# Quick reference

The whole language on two pages. Print them and keep them next to your keyboard.

<div class="cards" markdown="1">

<div class="card" markdown="1">
### A program

```pwny quiet
// a comment
book white rook SIZE = 8;

piece Move {
    black pawn from;
    black pawn to;
}

play area(white rook n) -> white rook {
    checkmate n * n;
}

opening {
    print_int(area(SIZE));
}
```
</div>

<div class="card" markdown="1">
### Types

| Type | Values |
|---|---|
| `white pawn` | -128 to 127 |
| `black pawn` | 0 to 255, letters, squares |
| `white knight`, `black knight` | 16 bits |
| `white bishop`, `black bishop` | 32 bits |
| `white rook`, `black rook` | 64 bits |
| `king` | `true` or `false` |
| `board` | a set of squares |
| `queen<T>` | the address of a T |
| `T[N]` | N values in a row |
| `Move` | a piece you described |

</div>

<div class="card" markdown="1">
### Values

| Write | It is |
|---|---|
| `42` `1_000` `0xff` | a number |
| `'a'` `'\n'` | a letter |
| `"text\n"` | a string |
| `e4` | a square, 28 |
| `{e4, d5}` `{}` | a board |
| `[1, 2, 3]` `[0; 64]` | an array |
| `Move { from: e2, to: e4 }` | a piece |
| `true` `false` `vacant` | king, king, queen |

</div>

<div class="card" markdown="1">
### Variables

```pwny body quiet loose
white rook n = 5;       // make
n = n + 1;              // change
white rook m = 2;
castle(n, m);           // swap
white rook[3] list = [0; 3];
list[0] = 7;
```
</div>

<div class="card" markdown="1">
### Decide and repeat

```pwny body quiet loose
white rook n = 0;
check (n > 9) {
    print("big");
} else check (n < 0) {
    print("negative");
} else {
    print("small");
}

perpetual (n < 5) {
    n = n + 1;
    check (n == 2) { tempo; }  // next round
    check (n == 4) { draw; }   // leave
}
```
</div>

<div class="card" markdown="1">
### Functions

```pwny quiet
play bigger(white rook a, white rook b)
        -> white rook {
    check (a > b) { checkmate a; }
    checkmate b;
}

play add_one(queen<white rook> n) {
    *n = *n + 1;
}

opening {
    white rook x = bigger(3, 7);
    add_one(&x);
}
```
</div>

<div class="card" markdown="1">
### Operators, first to last

| | |
|---|---|
| `x[i]` `x.f` `f(x)` | place, field, call |
| `-x` `!x` `~x` `*x` `&x` | signs in front |
| `*` `/` `%` | multiply, divide, rest |
| `+` `-` | add, subtract |
| `<<` `>>` | shift |
| `&`, then `^`, then <code>&#124;</code> | bits |
| `==` `!=` `<` `<=` `>` `>=` `in` | compare |
| `&&`, then <code>&#124;&#124;</code> | and, or |

</div>

<div class="card" markdown="1">
### Boards

| Write | To |
|---|---|
| <code>b &#124; {e4}</code> | add a square |
| `b & ~{e4}` | remove a square |
| `e4 in b` | ask for a square |
| `a & b` | keep what's in both |
| `~b` | take all other squares |
| `count(b)` | count them |
| `first(b)` | get the lowest one |
| `b << 8` `b >> 8` | move up, down |
| `(b << 1) & ~FILE_A` | move right |
| `(b >> 1) & ~FILE_H` | move left |

```pwny body quiet loose
board rest = {c3, f6};
perpetual (rest != {}) {
    black pawn square = first(rest);
    rest = rest & ~{square};
}
```
</div>

<div class="card" markdown="1">
### Queens

| Write | To |
|---|---|
| `&x` | get the address of x |
| `*p` | follow p |
| `p.field` | follow p to a field |
| `p[i]` | reach i places further |
| `&p[1]` | move on by one place |
| `p == vacant` | ask if it points nowhere |

</div>

<div class="card" markdown="1">
### Convert

| Write | To |
|---|---|
| `promote x to white rook` | go bigger, always safe |
| `underpromote x to black pawn` | go smaller, or change color |
| `c - '0'` | turn a digit into a number |
| `underpromote b to black rook` | see a board as a number |

</div>

<div class="card" markdown="1">
### Print and stop

| Write | To |
|---|---|
| `print("text\n");` | print text |
| `print_int(n);` | print a `white rook` |
| `checkmate 3;` | end a function, or the program |
| `resign "why";` | stop with a message |

</div>

<div class="card" markdown="1">
### Assembly

```pwny body quiet loose
white rook ticks = asm(
    "rdtsc"
    "shl rdx, 32"
    "or rax, rdx") to white rook;
asm("syscall", rax: 1, rdi: 1,
    rsi: "hi\n", rdx: 3);
```
</div>

<div class="card" markdown="1">
### Command line

| Type | To get |
|---|---|
| `pwnyc game.pwny` | a Linux program, `game` |
| `pwnyc game.pwny -o chess` | the same, named `chess` |
| `pwnyc game.pwny -S` | assembly, `game.asm` |
| `pwnyc --bare game.pwny` | a disk image, `game.img` |

</div>

</div>
