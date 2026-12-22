# Screen, keyboard, clock

Without an operating system, you talk to the hardware yourself. There are two ways: some devices look like memory, and others have numbered doors called ports.

## The text screen

{ix:screen}The PC starts with a screen of 25 rows with 80 letters each. It's simply a piece of memory at address `0xb8000`. Change the memory, and the screen changes.

Every place on the screen has two bytes:

```drawing cell
```

```drawing palette
The 16 colors. Use 0 to 7 as a background: on some screens, higher ones make the text blink.
```

In Pwny, that's an array of small pieces at a fixed address:

```pwny id=screen part
piece Cell { black pawn letter; black pawn color; }
book queen<Cell> SCREEN = underpromote 0xb8000 to queen<Cell>;

play put(white rook row, white rook column, black pawn letter, black pawn color) {
    SCREEN[row * 80 + column] = Cell { letter: letter, color: color };
}

play clear(black pawn color) {
    white rook i = 0;
    perpetual (i < 80 * 25) {
        SCREEN[i] = Cell { letter: ' ', color: color };
        i = i + 1;
    }
}
```

```pwny pre=screen bare noserial until="done" shot=1 caption="Letters and colors, written straight into memory."
opening {
    clear(1 * 16 + 15);                       // white on blue
    queen<black pawn> text = "White to play and win";
    white rook i = 0;
    perpetual (text[i] != 0) {
        put(11, 29 + i, text[i], 1 * 16 + 14);    // yellow on blue
        i = i + 1;
    }
    black pawn color = 0;
    perpetual (color < 16) {
        // Letter 0xdb is a full block.
        put(13, 32 + promote color to white rook, 0xdb, color);
        color = color + 1;
    }
    print("done");
}
```

!!! blunder "Nothing checks the row and column"
    `SCREEN` is a queen, so a row of 30 writes past the end of the screen without a word. Check your numbers in `put` if they come from somewhere else.

## Making print use the screen

{ix:`console`}If your program has a function `console` that takes one `black pawn`, `print` and `print_int` call it for every letter, and so does `resign`. So you decide what printing means.

{ix:`resigned`}In the same way, `resign` calls a function `resigned()` after its message, if your program has one. An operating system uses that to end only the task that resigned. When `resigned` returns, the PC stops.

This one keeps track of the cursor, starts new lines, and moves everything up when the screen is full:

```pwny id=console pre=screen part
piece Cursor { white rook row; white rook column; }
book queen<Cursor> CURSOR = underpromote 0x8000 to queen<Cursor>;

play console(black pawn letter) {
    check (letter == '\n') {
        CURSOR.row = CURSOR.row + 1;
        CURSOR.column = 0;
    } else {
        put(CURSOR.row, CURSOR.column, letter, 10);       // light green
        CURSOR.column = CURSOR.column + 1;
        check (CURSOR.column == 80) {
            CURSOR.row = CURSOR.row + 1;
            CURSOR.column = 0;
        }
    }
    check (CURSOR.row == 25) {
        // The screen is full: move every row up by one, then empty the last row.
        white rook i = 0;
        perpetual (i < 80 * 24) { SCREEN[i] = SCREEN[i + 80]; i = i + 1; }
        perpetual (i < 80 * 25) { put(24, i - 80 * 24, ' ', 10); i = i + 1; }
        CURSOR.row = 24;
    }
}

play start_screen() {
    clear(10);
    *CURSOR = Cursor { row: 0, column: 0 };
}
```

```pwny pre=console bare until="after move 30" shot=1 caption="Moves 1 to 5 have scrolled off the top."
opening {
    start_screen();
    white rook move = 1;
    perpetual (move <= 30) {
        print("after move ");
        print_int(move);
        check (move < 30) { print("\n"); }
        move = move + 1;
    }
}
```

## Ports

{ix:ports}Other devices have **ports**: numbered doors where you can send a byte or get one. Two short functions are all you need:

```pwny id=ports part
play send(black knight port, black pawn value) {
    asm("out dx, al", rdx: port, rax: value);
}

play receive(black knight port) -> black pawn {
    checkmate asm("in al, dx", rdx: port) to black pawn;
}
```

| Ports | Device | More in |
|---|---|---|
| `0x3f8` to `0x3ff` | the first serial port | `print` uses it for you |
| `0x60` and `0x64` | the keyboard | below |
| `0x70` and `0x71` | the clock | below |
| `0x3d4` and `0x3d5` | the screen's cursor | below |

On Linux these functions crash, because ordinary programs may not use ports.

## The blinking cursor

{ix:cursor, blinking}The screen has a blinking line that marks a place. You can move it or hide it:

```pwny id=cursor pre=ports part
play move_cursor(black knight row, black knight column) {
    black knight place = row * 80 + column;
    send(0x3d4, 14);
    send(0x3d5, underpromote place >> 8 to black pawn);
    send(0x3d4, 15);
    send(0x3d5, underpromote place to black pawn);
}

play hide_cursor() {
    send(0x3d4, 10);
    send(0x3d5, 32);
}
```

## The keyboard

{ix:keyboard, on bare metal}When a key goes down, port `0x64` says that something is waiting, and port `0x60` tells you which key it was. When the key comes up again, you get the same number plus 128.

The number isn't a letter. It's the key's position on the keyboard, more or less row by row, so you need a table. This one is for a US keyboard:

```pwny id=keys pre=console,ports part
book queen<black pawn> KEYS =
    "??1234567890-=??qwertyuiop[]\n?asdfghjkl;'`?\\zxcvbnm,./??? ";

// Waits for a key and gives back its letter. Keys without a letter give '?'.
play read_key() -> black pawn {
    perpetual (true) {
        check (receive(0x64) & 1 == 0) { tempo; }        // nothing there yet
        black pawn key = receive(0x60);
        check (key < 58) { checkmate KEYS[key]; }        // ignore all other numbers
    }
}
```

```pwny pre=keys bare ready="Your move: " keys=e,4,ret until="You played e4." shot=1 caption="The build pressed e, 4 and Enter on the virtual keyboard."
opening {
    start_screen();
    print("Your move: ");
    black pawn[40] line = [0; 40];
    white rook length = 0;
    perpetual (length < 39) {
        black pawn letter = read_key();
        check (letter == '\n') { draw; }
        line[length] = letter;
        length = length + 1;
        console(letter);                                 // show what was typed
    }
    print("\nYou played ");
    print(&line[0]);
    print(".");
}
```

It really waits: the loop in `read_key` asks the keyboard over and over until there's an answer. An operating system would let the keyboard interrupt it instead. That needs interrupt handlers, which are on the way ({ref:pwnslopsy}).

Shift, the arrow keys and Backspace don't work yet in this short version. Backspace is key 14, left Shift is 42, and each arrow key sends two numbers.

## The clock

{ix:clock}Every PC has a small clock with a battery, so it knows the time even after being unplugged. Send the number of the thing you want to port `0x70`, and read it from `0x71`:

```pwny pre=ports bare until=":37" qemu="-rtc base=2026-12-20T13:37:00"
// 0 seconds, 2 minutes, 4 hours, 7 day, 8 month, 9 year
play clock(black pawn what) -> white rook {
    perpetual (true) {
        send(0x70, 10);
        check (receive(0x71) < 128) { draw; }     // 128 or more: it's just changing
    }
    send(0x70, what);
    black pawn value = receive(0x71);
    // 37 is stored as 0x37, so take the two digits apart.
    checkmate promote value / 16 * 10 + value % 16 to white rook;
}

opening {
    print("It is ");
    print_int(clock(4));
    print(":");
    print_int(clock(2));
    print("\n");
}
```

The virtual PC for this picture was told that it's 13:37. Many PCs keep their clock in universal time, so it may be some hours off from yours.

## Turning it off

{ix:turning off the PC}{ix:restarting the PC}Two more things you'll want:

```pwny pre=ports bare stops until="Goodbye"
play restart() {
    send(0x64, 0xfe);           // asks the keyboard chip to press the reset button
}

play turn_off() {
    black knight value = 0x2000;
    black knight port = 0x604;
    asm("out dx, ax", rdx: port, rax: value);      // works in QEMU only
}

opening {
    print("Goodbye.\n");
    turn_off();
    restart();
}
```

Turning off a real PC takes much more work, since every model does it a little differently. Restarting works on nearly all of them.

```exercises
hw-center | Write a function that prints a string in the middle of a row on the screen.
hw-backspace | Add Backspace to the keyboard program. Key 14 should remove the last letter, from the array and from the screen.
hw-board | Use `put` to draw a `board` on the screen, with two letters for each square so that the squares look square.
```
