# No operating system

A program built with `--bare` starts a PC by itself. There's no Linux and no Windows: your `opening` is the first thing that runs, and the whole machine is yours.

## Your first boot

```pwny boot.pwny bare save until="alone"
opening {
    print("Hello. I am all alone.\n");
}
```

Build it with {ix:`--bare`}`--bare`. The result is a {ix:disk image}**disk image**: a copy of everything that would be on a disk, in a file. Start it with {ix:QEMU}QEMU, a PC made of software:

```sh norun
$ pwnyc --bare boot.pwny
$ qemu-system-x86_64 -cpu max -drive format=raw,file=boot.img -serial stdio
```

The message appears in your terminal, and a window with an empty screen opens. Close the window to stop the PC.

- **`-cpu max`** gives the virtual PC a modern processor. Boards need an instruction for counting that QEMU's default one doesn't have, but every real processor since about 2009 does.
- **`-serial stdio`** connects the PC's {ix:serial port}serial port to your terminal. That's where `print` goes when there is no operating system.

!!! dubious "Tested in QEMU only"
    Nobody has tried these images on a real computer yet. They start through BIOS, the older way, and many new PCs no longer offer it.

## What happens at power-on

{ix:booting}From the power button to your first line, six things happen:

```drawing startup
```

Steps 2 to 5 are the {ix:boot sector}boot sector. `pwnyc` writes it for you. It has to fit into 512 bytes, the size of one piece of an old disk.

## The same language, with a few differences

<div class="wide" markdown="1">

| | On Linux | With `--bare` |
|---|---|---|
| `print` goes to | the terminal | the serial port, or your own `console` |
| `resign` | prints the message and ends with status 1 | prints the message, calls your own `resigned` if there is one, and stops the PC |
| the end of `opening` | ends the program | stops the PC; the screen stays on |
| `asm("syscall", ...)` | asks Linux | crashes: there is nobody to ask |
| a wrong address | `Segmentation fault` | may work, may destroy something, may restart the PC |
| the largest program | no limit | almost 32 MiB |

</div>

Everything else is the same, so you can test most of a program on Linux first. It's faster, and the messages are better.

!!! blunder "When the PC keeps restarting"
    Linux catches a program that crashes. Here nobody does, so the processor gives up and the PC starts over. If your screen flickers, that's what is going on. Add `-no-reboot` to the QEMU command to make it stop instead, and use `print` to find out how far it got.

## Where things are

```drawing memorymap
The first part of memory while your program runs.
```

{ix:memory map}Every address means itself here, and nothing is protected. You can write to address 0, to `book` values, even over your own program. That's the freedom, and it's also the risk.

Your program starts at `0x900000`, and the global variables that start with 0 come right after it. The memory after those is free to use, up to however much the PC has (QEMU gives it 128 MiB unless you ask for more). Between `0x7e00` and `0x90000` there are another 545 KiB free.

## Variables at a fixed address

{ix:variables, at a fixed address}Global variables ({ref:variables}) work here too. But sometimes something has to be at a certain address, because the hardware or another program expects it there. A `book` queen does that:

```pwny bare until="3 moves"
piece Game { white rook moves; king white_to_play; }

book queen<Game> GAME = underpromote 0x8000 to queen<Game>;

play make_move() {
    GAME.moves = GAME.moves + 1;
    GAME.white_to_play = !GAME.white_to_play;
}

opening {
    *GAME = Game { moves: 0, white_to_play: true };  // until now: leftovers
    make_move();
    make_move();
    make_move();
    print_int(GAME.moves);
    print(" moves\n");
}
```

Every function can use `GAME`, and it can change. You must give it a first value yourself, and you must keep track of which addresses are taken.

## Seeing it on the screen

A PC has a screen too, of course. {ref:hardware} shows how to use it. Here is a first taste, from `examples/14_bare.pwny`:

```pwny file=examples/14_bare.pwny hide noserial bare shot=1 until="board drawn" caption="The example 14_bare.pwny, photographed in QEMU while this manual was built."
```

```sh norun
$ pwnyc --bare examples/14_bare.pwny -o board.img
$ qemu-system-x86_64 -cpu max -drive format=raw,file=board.img
```

## If it doesn't start

<div class="wide" markdown="1">

| What you see | What to do |
|---|---|
| The first messages appear over and over | The PC keeps restarting after a crash. Is `-cpu max` there? If it is, add `-no-reboot` and look at the last message |
| Nothing in the terminal | Add `-serial stdio`. If your program has its own `console`, look at the screen: {ref:hardware} |
| `Boot failed: not a bootable disk` | That file is a Linux program. Build it with `--bare` and start the `.img` |
| `Failed to get "write" lock` | Another QEMU still uses this image. Close its window |
| `Could not open 'boot.img'` | The file isn't in this folder |
| `Image format was not specified` | Harmless. Write `format=raw` to make it go away |

</div>

```exercises
bare-loop | What happens if a bare program reaches the end of `opening`? What would happen if the compiler did nothing there?
bare-free | How many `Game` pieces of 16 bytes would fit between `0x7e00` and `0x10000`?
```
