# The cookbook

Short, tested recipes for jobs that come up all the time. Copy them, change them, and build on them.

## Numbers

### Print any black number

{ix:print a black rook}`print_int` stops at the largest white rook. This one prints every `black rook`, and `promote` gets smaller black numbers into it:

```pwny want="18446744073709551615"
play print_black(black rook n) {
    check (n >= 10) { print_black(n / 10); }     // all the digits before the last
    black pawn[2] digit = [underpromote n % 10 to black pawn + '0', 0];
    print(&digit[0]);
}

opening {
    print_black(0xffff_ffff_ffff_ffff);
}
```

### Print in hexadecimal

{ix:hexadecimal, printing}Each hexadecimal digit is 4 bits, so a table of 16 letters does the job:

```pwny want="0x539"
play print_hex(black rook n) {
    queen<black pawn> digits = "0123456789abcdef";
    check (n >= 16) { print_hex(n / 16); }
    black pawn[2] digit = [digits[n % 16], 0];
    print(&digit[0]);
}

opening {
    print("0x");
    print_hex(1337);
}
```

### Line up columns

{ix:columns, lining up}Print spaces first, then the number:

```pwny want="1\n   42\n 1337"
play print_wide(white rook n, white rook width) {
    white rook digits = 1;
    white rook rest = n / 10;
    perpetual (rest != 0) { digits = digits + 1; rest = rest / 10; }
    check (n < 0) { digits = digits + 1; }            // the minus sign
    perpetual (digits < width) { print(" "); digits = digits + 1; }
    print_int(n);
}

opening {
    print_wide(1, 5);     print("\n");
    print_wide(42, 5);    print("\n");
    print_wide(1337, 5);
}
```

### Smallest, largest, absolute value

```pwny want="3 9 4"
play min(white rook a, white rook b) -> white rook {
    check (a < b) { checkmate a; }
    checkmate b;
}

play max(white rook a, white rook b) -> white rook {
    check (a > b) { checkmate a; }
    checkmate b;
}

play abs(white rook n) -> white rook {
    check (n < 0) { checkmate -n; }
    checkmate n;
}

opening {
    print_int(min(3, 9));  print(" ");
    print_int(max(3, 9));  print(" ");
    print_int(abs(-4));
}
```

### Greatest common divisor

{ix:greatest common divisor}Euclid's method is over 2,000 years old and still the best short one:

```pwny want="7"
play gcd(white rook a, white rook b) -> white rook {
    perpetual (b != 0) {
        white rook rest = a % b;
        a = b;
        b = rest;
    }
    checkmate a;
}

opening { print_int(gcd(1337, 42)); }
```

### Square root

{ix:square root}This gives the whole part of the square root, by halving the range until one number is left:

```pwny want="36"
play square_root(white rook n) -> white rook {
    white rook low = 0;
    white rook high = 3037000499;              // the largest root that fits
    perpetual (low < high) {
        white rook middle = (low + high + 1) / 2;
        check (middle * middle <= n) { low = middle; } else { high = middle - 1; }
    }
    checkmate low;
}

opening { print_int(square_root(1337)); }
```

### Random numbers

{ix:random numbers}A computer can't roll dice, but mixing bits looks random enough for games. The state must never be zero. The same start always gives the same numbers, which helps while testing:

```pwny id=random part
// Changes the state. Gives back a number from 0 to limit - 1.
play random(queen<black rook> state, black rook limit) -> black rook {
    black rook x = *state;
    x = x ^ (x << 13);
    x = x ^ (x >> 7);
    x = x ^ (x << 17);
    *state = x;
    checkmate (x >> 11) % limit;
}
```

```pwny pre=random
opening {
    black rook state = 1337;
    white rook i = 0;
    perpetual (i < 10) {
        print_int(underpromote random(&state, 6) + 1 to white rook);    // a die
        print(" ");
        i = i + 1;
    }
}
```

For different numbers each time, start with the processor's counter: `asm("rdtsc") to black rook` ({ref:assembly}).

!!! blunder "Not for secrets"
    Anyone who sees a few of these numbers can work out the rest. Never use them for passwords or keys.

## Lists

### Sort

{ix:sorting}Insertion sort takes each value and moves it left until it's in place. It's short, and fast enough for a few thousand values:

```pwny want="1 3 3 5 9"
play sort(queen<white rook> values, white rook length) {
    white rook i = 1;
    perpetual (i < length) {
        white rook j = i;
        perpetual (j > 0 && values[j - 1] > values[j]) {
            castle(values[j - 1], values[j]);
            j = j - 1;
        }
        i = i + 1;
    }
}

opening {
    white rook[5] points = [9, 3, 1, 5, 3];
    sort(&points[0], 5);
    white rook i = 0;
    perpetual (i < 5) { print_int(points[i]); print(" "); i = i + 1; }
}
```

### Search a sorted list

{ix:searching}Look in the middle, and throw away the half that can't contain it. A million values take only 20 looks:

```pwny want="3 -1"
// Gives back the place of `wanted`, or -1 if it isn't there.
play find(queen<white rook> sorted, white rook length, white rook wanted)
        -> white rook {
    white rook low = 0;
    white rook high = length - 1;
    perpetual (low <= high) {
        white rook middle = (low + high) / 2;
        check (sorted[middle] == wanted) { checkmate middle; }
        check (sorted[middle] < wanted) { low = middle + 1; }
        else { high = middle - 1; }
    }
    checkmate -1;
}

opening {
    white rook[6] ratings = [1200, 1500, 1800, 2100, 2400, 2700];
    print_int(find(&ratings[0], 6, 2100));
    print(" ");
    print_int(find(&ratings[0], 6, 2000));
}
```

### Shuffle

{ix:shuffling}Walk from the end and swap each value with a random earlier one. Every order is equally likely:

```pwny pre=random
opening {
    black rook state = 64;
    black pawn[8] back_rank = ['R', 'N', 'B', 'Q', 'K', 'B', 'N', 'R'];
    black rook i = 7;
    perpetual (i > 0) {
        castle(back_rank[i], back_rank[random(&state, i + 1)]);
        i = i - 1;
    }
    black pawn[9] text = [0; 9];
    perpetual (i < 8) { text[i] = back_rank[i]; i = i + 1; }
    print(&text[0]);
}
```

(For real Chess960 the bishops must be on different colors and the king between the rooks. That makes a good exercise.)

### A stack

{ix:stack, as a data structure}Last in, first out: ideal for "undo". The piece holds the values and how many there are:

```pwny want="e5 e4"
piece Stack { white rook size; black pawn[100] items; }

play push(queen<Stack> s, black pawn item) {
    check (s.size == 100) { resign "the stack is full"; }
    s.items[s.size] = item;
    s.size = s.size + 1;
}

play pop(queen<Stack> s) -> black pawn {
    check (s.size == 0) { resign "the stack is empty"; }
    s.size = s.size - 1;
    checkmate s.items[s.size];
}

play print_square(black pawn square) {
    black pawn[3] name = ['a' + square % 8, '1' + square / 8, 0];
    print(&name[0]);
}

opening {
    Stack undo = Stack { size: 0, items: [0; 100] };
    push(&undo, e4);
    push(&undo, e5);
    print_square(pop(&undo));
    print(" ");
    print_square(pop(&undo));
}
```

## Talking to the outside (Linux)

Pwny has no built-in way to read input yet. These recipes ask Linux directly, with a little assembly that you can copy without understanding it. {ref:assembly} explains how it works.

### Read a line from the keyboard

{ix:keyboard, on Linux}{ix:input, reading}This waits until someone types a line and presses Enter:

```pwny id=readline part
// Reads up to `room - 1` letters into `text` and ends them with a zero.
// Gives back the length, or -1 at the end of the input.
play read_line(queen<black pawn> text, white rook room) -> white rook {
    white rook length =
        asm("syscall", rax: 0, rdi: 0, rsi: text, rdx: room - 1) to white rook;
    check (length <= 0) { text[0] = 0; checkmate -1; }
    check (text[length - 1] == '\n') { length = length - 1; }
    text[length] = 0;
    checkmate length;
}
```

```pwny pre=readline stdin="Magnus\n" want="Your name? Hello, Magnus!"
opening {
    black pawn[100] name = [0; 100];
    print("Your name? ");
    check (read_line(&name[0], 100) >= 0) {
        print("Hello, ");
        print(&name[0]);
        print("!\n");
    }
}
```

This run had "Magnus" typed in. To get a number, pass the text to `to_number` from {ref:strings}.

!!! deep "Keyboard and files behave a little differently"
    At the keyboard, each call gives you one line. If the input comes from a file or another program, one call can return several lines at once.

### Command-line arguments

{ix:command-line arguments}When Linux starts a program, it leaves the arguments in memory, right where `opening` begins. This works in `opening` only:

```pwny args="e2 e4" want="./game\ne2\ne4"
opening {
    white rook count = asm("mov rax, [rbp]") to white rook;
    queen<queen<black pawn>> words =
        asm("lea rax, [rbp + 8]") to queen<queen<black pawn>>;
    white rook i = 0;
    perpetual (i < count) {
        print(words[i]);
        print("\n");
        i = i + 1;
    }
}
```

It was started with `./game e2 e4`. The first word is always the program's own name.

### Show a file

{ix:files, reading}Open it, read a part at a time, and write each part out:

```pwny args="game.pwny" id=showfile quiet
opening {
    queen<queen<black pawn>> words =
        asm("lea rax, [rbp + 8]") to queen<queen<black pawn>>;
    check (words[1] == vacant) { resign "give me a file name"; }

    // Open the file. Linux gives it a number, or a negative one if that failed.
    white rook file =
        asm("syscall", rax: 2, rdi: words[1], rsi: 0, rdx: 0) to white rook;
    check (file < 0) { resign "can't open that file"; }

    black pawn[4096] part = [0; 4096];
    perpetual (true) {
        // Read up to 4096 bytes. At the end of the file, the size is 0.
        white rook size = asm("syscall", rax: 0, rdi: file,
                              rsi: &part[0], rdx: 4096) to white rook;
        check (size <= 0) { draw; }
        // Write them to the screen.
        asm("syscall", rax: 1, rdi: 1, rsi: &part[0], rdx: size);
    }
}
```

### Wait

{ix:waiting}Linux can put your program to sleep. The time is given in seconds and billionths of a second:

```pwny want="tick tock"
play wait(white rook milliseconds) {
    white rook[2] time = [milliseconds / 1000, milliseconds % 1000 * 1000000];
    asm("syscall", rax: 35, rdi: &time[0], rsi: 0);
}

opening {
    print("tick ");
    wait(100);
    print("tock");
}
```

### Measure time

{ix:time, measuring}Read the clock before and after, and subtract:

```pwny quiet
play now() -> white rook {                         // in milliseconds
    white rook[2] time = [0, 0];
    asm("syscall", rax: 228, rdi: 1, rsi: &time[0]);
    checkmate time[0] * 1000 + time[1] / 1000000;
}

opening {
    white rook start = now();
    white rook sum = 0;
    white rook i = 0;
    perpetual (i < 10000000) { sum = sum + i; i = i + 1; }
    check (sum == 49999995000000 && now() >= start) {
        print_int(now() - start);
        print(" ms\n");
    }
}
```

### Color

{ix:color, in the terminal}Terminals change color when they get a special code, which starts with letter number 27. Pwny strings can't contain that letter, so an array does it:

```pwny quiet
// 31 red, 32 green, 33 yellow, 34 blue, 35 magenta, 36 cyan, 0 back to normal
play color(black pawn code) {
    black pawn[6] text = [27, '[', '0' + code / 10, '0' + code % 10, 'm', 0];
    print(&text[0]);
}

opening {
    color(32);
    print("a good move\n");
    color(31);
    print("a blunder\n");
    color(0);
}
```
