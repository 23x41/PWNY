# Answers to the exercises

There's usually more than one good answer. If yours does the job and you can explain it, it's right.

## First moves

{answer:first-three}

```pwny body
print("1. e4 e5\n2. Nf3 Nc6\n3. Bb5 a6\n");
```

{answer:first-status}

```pwny exit=7
opening { checkmate 7; }
```

{answer:first-break}

```pwny prnt.pwny fail
opening { prnt("1. e4\n"); }
```

{answer:tour-king}

Only the eight steps change. A king has 3 moves from the corner, 5 from the edge and 8 from the center:

```pwny pre=onboard
play one(king yes) -> white rook {
    check (yes) { checkmate 1; }
    checkmate 0;
}

play king_moves(white bishop r, white bishop f) -> white rook {
    checkmate one(on_board(r + 1, f - 1)) + one(on_board(r + 1, f))
            + one(on_board(r + 1, f + 1)) + one(on_board(r, f - 1))
            + one(on_board(r, f + 1)) + one(on_board(r - 1, f - 1))
            + one(on_board(r - 1, f)) + one(on_board(r - 1, f + 1));
}

opening {
    print_int(king_moves(0, 0));
    print(" ");
    print_int(king_moves(0, 4));
    print(" ");
    print_int(king_moves(3, 3));
}
```

{answer:tour-total}

```pwny pre=knightattacks
opening {
    white rook total = 0;
    black pawn square = 0;
    perpetual (square < 64) {
        total = total + promote count(knight_attacks({square})) to white rook;
        square = square + 1;
    }
    print_int(total);
}
```

## The language

{answer:num-wrap}

It becomes -128, the other end of the range:

```pwny body want="-128"
white pawn n = 127;
n = n + 1;
print_int(promote n to white rook);
```

{answer:num-convert}

A `black knight` has 16 bits, so it holds 0 to 65,535. What's left is 70,000 - 65,536:

```pwny body want="4464"
white rook n = 70000;
print_int(promote underpromote n to black knight to white rook);
```

{answer:num-type}

An age fits in a `black pawn`. There are over 8 billion people, so a `bishop` is too small and it takes a `white rook` or `black rook`. A bank balance can be negative and large: `white rook`. A letter is a `black pawn`. Using `white rook` for the age is fine too, since one variable hardly takes any room.

{answer:var-swap}

One. It keeps the first value safe while you overwrite it:

```pwny body want="5 3"
white rook a = 3;
white rook b = 5;
white rook old_a = a;
a = b;
b = old_a;
print_int(a);
print(" ");
print_int(b);
```

{answer:var-three}

```pwny body want="2 3 1"
white rook a = 1;
white rook b = 2;
white rook c = 3;
castle(a, b);           // 2 1 3
castle(b, c);           // 2 3 1
print_int(a);   print(" ");
print_int(b);   print(" ");
print_int(c);
```

{answer:op-minutes}

```pwny body want="2 h 17 min"
white rook minutes = 137;
print_int(minutes / 60);
print(" h ");
print_int(minutes % 60);
print(" min");
```

{answer:op-even}

`n % 2 == 0`. The second way is `n & 1 == 0`, because the lowest bit of an even number is 0. In Pwny it needs no parentheses.

{answer:op-order}

It's 12. First `3 * 4` is 12 and `10 / 5` is 2. Then `2 + 12 - 2`.

{answer:ctl-fizz}

Ask for both first. Otherwise the question for 3 would catch 15 before you get there:

```pwny body
white rook n = 1;
perpetual (n <= 15) {
    check (n % 15 == 0) { print("checkmate"); }
    else check (n % 3 == 0) { print("check"); }
    else check (n % 5 == 0) { print("mate"); }
    else { print_int(n); }
    print(" ");
    n = n + 1;
}
```

{answer:ctl-grains}

```pwny body want="square 20: 1048575 grains"
white rook square = 1;
white rook grains = 1;
white rook total = 1;
perpetual (total <= 1_000_000) {
    square = square + 1;
    grains = grains * 2;
    total = total + grains;
}
print("square ");
print_int(square);
print(": ");
print_int(total);
print(" grains");
```

{answer:ctl-primes}

A number is prime if no smaller number from 2 up divides it. It's enough to try until the divisor times itself is bigger than the number:

```pwny want="2 3 5 7 11 13 17 19 23 29 31 37 41 43 47"
play is_prime(white rook n) -> king {
    white rook d = 2;
    perpetual (d * d <= n) {
        check (n % d == 0) { checkmate false; }
        d = d + 1;
    }
    checkmate n >= 2;
}

opening {
    white rook n = 2;
    perpetual (n < 50) {
        check (is_prime(n)) { print_int(n); print(" "); }
        n = n + 1;
    }
}
```

{answer:fn-max}

```pwny want="9"
play max(white rook a, white rook b) -> white rook {
    check (a > b) { checkmate a; }
    checkmate b;
}

opening { print_int(max(max(3, 9), 5)); }
```

{answer:fn-power}

```pwny want="1024 1024"
play power(white rook base, white rook exponent) -> white rook {
    white rook result = 1;
    perpetual (exponent > 0) {
        result = result * base;
        exponent = exponent - 1;
    }
    checkmate result;
}

play power_again(white rook base, white rook exponent) -> white rook {
    check (exponent == 0) { checkmate 1; }
    checkmate base * power_again(base, exponent - 1);
}

opening {
    print_int(power(2, 10));
    print(" ");
    print_int(power_again(2, 10));
}
```

{answer:fn-digits}

```pwny want="14"
play digit_sum(white rook n) -> white rook {
    white rook sum = 0;
    perpetual (n > 0) {
        sum = sum + n % 10;       // the last digit
        n = n / 10;               // and the rest
    }
    checkmate sum;
}

opening { print_int(digit_sum(1337)); }
```

{answer:print-table}

The largest number has two digits, so a number below 10 gets an extra space:

```pwny body
white rook row = 1;
perpetual (row <= 5) {
    white rook column = 1;
    perpetual (column <= 5) {
        white rook n = row * column;
        check (n < 10) { print(" "); }
        print_int(n);
        print(" ");
        column = column + 1;
    }
    print("\n");
    row = row + 1;
}
```

{answer:print-hex}

See "Print in hexadecimal" in {ref:cookbook}. The last digit is `n % 16`, and the function calls itself with `n / 16` for the digits before it.

## Boards

{answer:board-edge}

```pwny want="28"
book board RANK_1 = {a1, b1, c1, d1, e1, f1, g1, h1};
book board FILE_A = {a1, a2, a3, a4, a5, a6, a7, a8};

opening {
    board edge = RANK_1 | (RANK_1 << 56) | FILE_A | (FILE_A << 7);
    print_int(promote count(edge) to white rook);
}
```

{answer:board-dark}

A square is dark when its file and rank add up to an even number, counting both from 0:

```pwny pre=showboard
opening {
    board dark = {};
    black pawn square = 0;
    perpetual (square < 64) {
        check ((square % 8 + square / 8) % 2 == 0) { dark = dark | {square}; }
        square = square + 1;
    }
    show(dark);
}
```

{answer:board-common}

d6 and g4:

```pwny id=crossing part
play cross(black pawn square) -> board {
    board file = underpromote 0x0101_0101_0101_0101 to board << square % 8;
    board rank = underpromote 0xff to board << square / 8 * 8;
    checkmate (file | rank) & ~{square};
}
```

```boards pre=crossing
Rook on d4 | cross(d4)
Rook on g6 | cross(g6)
Both | cross(d4) & cross(g6)
```

{answer:move-queen}

Up needs no mask, so it's even shorter than `slide_right`:

```pwny id=slideup part
play slide_up(board from, board empty) -> board {
    board reached = {};
    board next = from << 8;
    perpetual (next != {}) {
        reached = reached | next;
        next = (next & empty) << 8;
    }
    checkmate reached;
}
```

```boards pre=slideup
From d4, with a piece on d7 | slide_up({d4}, ~{d4, d7})
```

{answer:move-knights}

Pass the first result to the same function again. `knight_attacks` takes all those knights at once:

```boards pre=knightattacks
After one move | knight_attacks({b1})
After two moves | knight_attacks(knight_attacks({b1}))
```

b1 itself is in there: the knight can go back.

{answer:move-fill}

After 4 rounds the board is full, because from e4 a king gets to every square in at most 4 moves. Round 5 changes nothing:

```pwny pre=kingmoves want="9 25 49 64 64"
opening {
    board reached = {e4};
    board before = {};
    perpetual (reached != before) {
        before = reached;
        reached = reached | king_attacks(reached);
        print_int(promote count(reached) to white rook);
        print(" ");
    }
}
```

## Building with data

{answer:arr-average}

```pwny body want="16"
white rook[4] list = [12, 15, 20, 17];
white rook sum = 0;
white rook i = 0;
perpetual (i < 4) { sum = sum + list[i]; i = i + 1; }
print_int(sum / 4);
```

{answer:arr-sort}

This is the simplest sort there is: compare neighbors and swap them, until a whole round needs no swap. The cookbook ({ref:cookbook}) has a faster one.

```pwny body want="1 3 4 5 9"
white rook[5] list = [4, 1, 9, 3, 5];
king swapped = true;
perpetual (swapped) {
    swapped = false;
    white rook i = 0;
    perpetual (i < 4) {
        check (list[i] > list[i + 1]) {
            castle(list[i], list[i + 1]);
            swapped = true;
        }
        i = i + 1;
    }
}
white rook i = 0;
perpetual (i < 5) { print_int(list[i]); print(" "); i = i + 1; }
```

{answer:arr-count}

The value itself is the index of its counter:

```pwny body want="1 3 1 2 1"
white rook[8] list = [3, 1, 4, 1, 0, 2, 1, 3];
white rook[5] times = [0; 5];
white rook i = 0;
perpetual (i < 8) {
    times[list[i]] = times[list[i]] + 1;
    i = i + 1;
}
i = 0;
perpetual (i < 5) { print_int(times[i]); print(" "); i = i + 1; }
```

{answer:piece-rect}

```pwny want="24"
piece Rect { white rook width; white rook height; }

play area(queen<Rect> r) -> white rook { checkmate r.width * r.height; }

opening {
    Rect r = Rect { width: 6, height: 4 };
    print_int(area(&r));
}
```

{answer:piece-best}

```pwny want="Judit"
piece Player { queen<black pawn> name; white rook rating; }

opening {
    Player[3] players = [
        Player { name: "Boris", rating: 2690 },
        Player { name: "Judit", rating: 2735 },
        Player { name: "Paul", rating: 2600 },
    ];
    white rook best = 0;
    white rook i = 1;
    perpetual (i < 3) {
        check (players[i].rating > players[best].rating) { best = i; }
        i = i + 1;
    }
    print(players[best].name);
}
```

{answer:queen-swap}

`castle` works through queens as well:

```pwny want="2 1"
play swap_them(queen<white rook> a, queen<white rook> b) { castle(*a, *b); }

opening {
    white rook x = 1;
    white rook y = 2;
    swap_them(&x, &y);
    print_int(x);
    print(" ");
    print_int(y);
}
```

{answer:queen-minmax}

```pwny want="1 9"
play min_max(queen<white rook> list, white rook length,
             queen<white rook> low, queen<white rook> high) {
    *low = list[0];
    *high = list[0];
    white rook i = 1;
    perpetual (i < length) {
        check (list[i] < *low) { *low = list[i]; }
        check (list[i] > *high) { *high = list[i]; }
        i = i + 1;
    }
}

opening {
    white rook[5] points = [3, 1, 9, 5, 3];
    white rook low = 0;
    white rook high = 0;
    min_max(&points[0], 5, &low, &high);
    print_int(low);
    print(" ");
    print_int(high);
}
```

{answer:queen-chain}

The sum of a chain is its first value plus the sum of the rest. An empty chain adds up to 0:

```pwny want="9"
piece Link { white rook value; queen<Link> next; }

play sum(queen<Link> at) -> white rook {
    check (at == vacant) { checkmate 0; }
    checkmate at.value + sum(at.next);
}

opening {
    Link c = Link { value: 5, next: vacant };
    Link b = Link { value: 3, next: &c };
    Link a = Link { value: 1, next: &b };
    print_int(sum(&a));
}
```

{answer:str-upper}

```pwny want="KNIGHT F3"
play upper(queen<black pawn> text) {
    white rook i = 0;
    perpetual (text[i] != 0) {
        check (text[i] >= 'a' && text[i] <= 'z') { text[i] = text[i] - 32; }
        i = i + 1;
    }
}

opening {
    black pawn[10] text = ['k', 'n', 'i', 'g', 'h', 't', ' ', 'f', '3', 0];
    upper(&text[0]);
    print(&text[0]);
}
```

It can't work on a string in quotes, because those can't be changed.

{answer:str-reverse}

```pwny want="check and mate"
play print_backwards(queen<black pawn> text) {
    white rook i = 0;
    perpetual (text[i] != 0) { i = i + 1; }        // find the end
    perpetual (i > 0) {
        i = i - 1;
        black pawn[2] letter = [text[i], 0];
        print(&letter[0]);
    }
}

opening { print_backwards("etam dna kcehc"); }
```

{answer:str-square}

```pwny want="28 64"
play to_square(queen<black pawn> text) -> black pawn {
    check (text[0] < 'a' || text[0] > 'h') { checkmate 64; }
    check (text[1] < '1' || text[1] > '8') { checkmate 64; }
    checkmate (text[1] - '1') * 8 + text[0] - 'a';
}

opening {
    print_int(promote to_square("e4") to white rook);
    print(" ");
    print_int(promote to_square("z9") to white rook);
}
```

An empty string is safe, because the zero at its end isn't between `a` and `h`.

{answer:book-days}

```pwny want="181"
book white rook[12] DAYS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

opening {
    white rook days = 0;
    white rook month = 0;
    perpetual (month < 6) { days = days + DAYS[month]; month = month + 1; }
    print_int(days);
}
```

{answer:book-light}

Two ranks make the pattern, and the other three pairs are copies of it:

```pwny pre=showboard
book board TWO = {b1, d1, f1, h1, a2, c2, e2, g2};
book board LIGHT = TWO | (TWO << 16) | (TWO << 32) | (TWO << 48);

opening { show(LIGHT); }
```

## Real programs

{answer:eight-rooks}

A rook doesn't attack along diagonals, so `attacks_below` only goes straight down, one rank at a time. The answer is 8 × 7 × 6 × 5 × 4 × 3 × 2 × 1:

```pwny want="40320"
play attacks_below(white bishop square) -> board {
    board attacked = {};
    perpetual (square >= 8) {
        square = square - 8;
        attacked = attacked | {underpromote square to black pawn};
    }
    checkmate attacked;
}

play solve(white bishop rank, board rooks) -> white rook {
    check (rank == 8) { checkmate 1; }
    white rook found = 0;
    white bishop file = 0;
    perpetual (file < 8) {
        white bishop square = rank * 8 + file;
        check ((attacks_below(square) & rooks) == {}) {
            board more = rooks | {underpromote square to black pawn};
            found = found + solve(rank + 1, more);
        }
        file = file + 1;
    }
    checkmate found;
}

opening { print_int(solve(0, {})); }
```

This version gives its count back as a result. That works just as well as a counter behind a queen.

{answer:eight-small}

Only two numbers in `solve`: stop at `rank == 6`, and try only `file < 6`. `attacks_below` can stay as it is, because there are never queens on the other files. You'll get 4 solutions. The picture still shows 8 by 8 squares, with the last two ranks and files empty.

{answer:perft-count}

There are 9. The king on a1 can go to a2, b1 or b2, and for each of those the other king has three moves as well.

{answer:hunt-best}

The `check`. It compares a rating with `best`, but `best` is an index. It has to compare two ratings:

```pwny want="2400"
opening {
    white rook[4] ratings = [2100, 1850, 2400, 1990];
    white rook best = 0;
    white rook i = 1;
    perpetual (i < 4) {
        check (ratings[i] > ratings[best]) { best = i; }
        i = i + 1;
    }
    print_int(ratings[best]);
}
```

{answer:hunt-zero}

If every number in the list is below zero, none of them is bigger than the 0 it started with, and the answer is a 0 that isn't in the list. Start with the first value instead.

## The machine

{answer:asm-pid}

```pwny quiet
opening {
    print_int(asm("syscall", rax: 39) to white rook);
    print("\n");
}
```

{answer:asm-swap}

The 1 moves from the lowest byte to the highest, so you get 2 to the power of 56:

```pwny want="72057594037927936"
opening { print_int(asm("bswap rax", rax: 1) to white rook); }
```

{answer:bare-loop}

The compiler stops the processor there, so the last picture stays on the screen. Without that, the processor would go on with whatever comes next in memory, as if it were a program. Nobody can say what would happen then.

{answer:bare-free}

2,080. From `0x7e00` to `0x10000` it's 33,280 bytes, and each takes 16.

{answer:hw-center}

```pwny pre=screen bare noserial until="White wins" shot=1
play print_center(white rook row, queen<black pawn> text, black pawn color) {
    white rook length = 0;
    perpetual (text[length] != 0) { length = length + 1; }
    white rook i = 0;
    perpetual (i < length) {
        put(row, (80 - length) / 2 + i, text[i], color);
        i = i + 1;
    }
}

opening {
    clear(2 * 16);
    print_center(11, "Checkmate", 2 * 16 + 14);
    print_center(13, "White wins", 2 * 16 + 15);
}
```

{answer:hw-backspace}

Put a letter for "Backspace" into the table, at place 14. The number 8 is the usual one, but a string can't contain it, so check the key before looking it up:

```pwny pre=console,ports bare ready="Your move: " keys=e,5,backspace,4,ret until="You played e4." noserial
book queen<black pawn> KEYS =
    "??1234567890-=??qwertyuiop[]\n?asdfghjkl;'`?\\zxcvbnm,./??? ";

play read_key() -> black pawn {
    perpetual (true) {
        check (receive(0x64) & 1 == 0) { tempo; }
        black pawn key = receive(0x60);
        check (key == 14) { checkmate 8; }
        check (key < 58) { checkmate KEYS[key]; }
    }
}

opening {
    start_screen();
    print("Your move: ");
    black pawn[40] line = [0; 40];
    white rook length = 0;
    perpetual (length < 39) {
        black pawn letter = read_key();
        check (letter == '\n') { draw; }
        check (letter == 8) {
            check (length > 0) {
                length = length - 1;
                line[length] = 0;
                CURSOR.column = CURSOR.column - 1;
                put(CURSOR.row, CURSOR.column, ' ', 10);
            }
            tempo;
        }
        line[length] = letter;
        length = length + 1;
        console(letter);
    }
    print("\nYou played ");
    print(&line[0]);
    print(".");
}
```

The build typed e, 5, Backspace, 4 and Enter, and the program answered "You played e4."

{answer:hw-board}

```pwny pre=screen bare noserial until="done" shot=1
play draw_board(board b, white rook top, white rook left) {
    black pawn square = 0;
    perpetual (square < 64) {
        white rook row = top + 7 - promote square / 8 to white rook;
        white rook column = left + promote square % 8 to white rook * 2;
        black pawn color = 2 * 16;                                     // green
        check ((square / 8 + square % 8) % 2 == 1) { color = 7 * 16; } // light gray
        check (square in b) { color = 5 * 16; }                        // magenta
        put(row, column, ' ', color);
        put(row, column + 1, ' ', color);
        square = square + 1;
    }
}

opening {
    clear(0);
    draw_board({c3, d5, e4, f6}, 8, 32);
    print("done");
}
```
