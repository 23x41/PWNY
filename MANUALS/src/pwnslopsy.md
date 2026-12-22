# The plan for PwnSlopSy

PwnSlopSy is an operating system written in Pwny. It has only just begun. This chapter shows what works, and is the plan for the rest: what it should do, how, and in which order it will be built.

!!! planned "Nearly all of this is a plan"
    This is the only chapter that describes something you can't use. What is real has a section that starts with "What works". The small programs are real too and run today, on Linux.

## What works: the first PwnSlopSy

You can start it and type on it. It's in the folder `os`, in several files:

```pwny file=os/pwnslopsy.pwny bare noserial ready="pwny> " keys=h,e,l,p,ret,m,e,m,o,r,y,ret until="free of 128\npwny" shot=1 caption="PwnSlopSy, photographed while the build typed help and memory."
```

```sh norun
$ pwnyc --bare os/pwnslopsy.pwny -o pwnslopsy.img
$ qemu-system-x86_64 -cpu max -drive format=raw,file=pwnslopsy.img
```

- **Interrupts:** the keyboard and the timer call the processor. While nothing happens, it sleeps.
- **The crash screen:** `crash` shows it. It says what went wrong and where, instead of starting the PC again.
- **Memory:** the boards of free pages from further down in this chapter are real now, for up to 3 GiB.

This is how a page is taken off the board:

```pwny file=os/memory.pwny take=take_page
```

`docs/os.md` in the project explains each file.

## What it will be

{ix:PwnSlopSy}You start a virtual PC. A chessboard appears, with a line to type on. You start a few programs, and each one shows up as a piece on a square. The board is the system: one look tells you what's running.

It's meant for learning and for fun. It will be small enough to read completely, and everything in it will be written in Pwny with a little `asm`.

## Tasks are pieces on squares

{ix:tasks (planned)}A running program is a *task*. Every task sits on a square, so there can be up to 64, and its piece says how important it is.

```drawing tasks
How the board could look with the system and six tasks.
```

The processor can only do one thing at a time, so tasks take {ix:turns (planned)}turns. A timer ticks, and when a task's ticks are used up, the next one gets to play. More valuable pieces get longer turns, with the values every chess player knows:

```drawing turns
Turns go around the board. Nobody waits forever.
```

One `board` can hold "all the tasks that are ready to run", and then choosing the next one takes only a few steps. This program tries out the idea:

```pwny want="a1 d1 b2 a1 d1 b2"
// The next ready square after `last`, starting again at a1 when there is none.
play next_task(board ready, black pawn last) -> black pawn {
    board after = (~{} << last) & ~{last};
    check ((ready & after) != {}) { checkmate first(ready & after); }
    checkmate first(ready);
}

play print_square(black pawn square) {
    black pawn[3] name = ['a' + square % 8, '1' + square / 8, 0];
    print(&name[0]);
}

opening {
    board ready = {a1, d1, b2};
    black pawn now = h8;
    white rook turn = 0;
    perpetual (turn < 6) {
        now = next_task(ready, now);
        print_square(now);
        print(" ");
        turn = turn + 1;
    }
}
```

## Memory is boards, too

{ix:memory management (planned)}An operating system hands out memory in {ix:pages of memory (planned)}*pages* of 4 KiB and has to remember which ones are free. One square per page means that one `board` keeps track of 256 KiB, and an array of 512 boards is enough for 128 MiB.

Taking a page means taking a square off the board:

```pwny want="page 0, page 1, 62 left"
play take_page(queen<board> free) -> black pawn {
    check (*free == {}) { resign "out of memory"; }
    black pawn page = first(*free);
    *free = *free & ~{page};
    checkmate page;
}

opening {
    board free = ~{};                  // all 64 pages are free
    print("page ");
    print_int(promote take_page(&free) to white rook);
    print(", page ");
    print_int(promote take_page(&free) to white rook);
    print(", ");
    print_int(promote count(free) to white rook);
    print(" left");
}
```

## The shell

{ix:shell (planned)}You'll type commands on the screen. This is the planned first set:

| Command | What it will do |
|---|---|
| `help` | list the commands |
| `board` | show the board of tasks |
| `tasks` | list the tasks with their squares and pieces |
| `start` | start a program as a piece on a square |
| `capture` | end a task: its piece leaves the board |
| `memory` | show how much memory is used and free |
| `time` | show the time |
| `clear` | empty the screen |
| `restart` | restart the PC |

The move generator, the eight queens and the other examples should run as its first programs, followed by a chess game for two players.

## What has to come first

{ix:roadmap}The steps, in order. Each one gets tested, documented and added to this manual before the next one starts.

1. **Two additions to the language:** programs in several files, and global variables. An operating system needs both. **Done**: {ref:variables}.
2. **Screen and crashes:** text that scrolls, and a crash screen that says what went wrong. **Done.**
3. **Timer and keyboard:** hardware that can interrupt the program, a clock, and typing. **Done**, except for the time of day.
4. **Memory:** find out how much there is, then hand out pages and take them back. **Done.**
5. **Tasks:** start, switch, pause and end them, with turns by piece value.
6. **The shell.**
7. **Programs to run in it.**

If you've read {ref:hardware}, you have already seen simple versions of the second and third step.

## Later: a hypervisor for CATG64 and InvisOS

{ix:hypervisor (planned)}{ix:CATG64}{ix:InvisOS}A *hypervisor* is a system that runs other operating systems, each in its own virtual PC. After its first version, PwnSlopSy should run two finished ones side by side: CATG64, whose programs can be written as DNA, and InvisOS, whose source is invisible characters. Neither should need changes.

!!! planned "Partly built"
    PwnSlopSy runs CATG64 and InvisOS, unchanged and at the same time. The two other directions come next. The sections that start with "What works" are real.

### Why they fit

- **CATG64** runs directly on the processor with full control, and uses fixed addresses starting near 0. In a virtual PC it gets an address 0 of its own.
- **InvisOS** runs on a processor made of software, `invis-vm`. The program `invis-box` starts that on a PC without Linux, so to the hypervisor it's an ordinary PC program.
- **Pwny** has `asm` in NASM syntax, which knows the instructions this needs, such as `vmrun`.

Both expect nearly the same PC, so most of its imitated devices are written once:

| Device | CATG64 | InvisOS |
|---|---|---|
| Disk | IDE, by asking | the same, with `rep insw` and `rep outsw` |
| Network | Intel e1000 | the same family, 82540EM |
| Timer, interrupts | PIT and PIC | the same, 1000 ticks a second |
| Keyboard, mouse | PS/2 | PS/2 |
| Screen | VESA framebuffer | VirtualBox's adapter, ports `0x1ce` and `0x1cf` |
| Other | COM1, sound (can wait) | CMOS: clock and memory size |

### How it will work

This uses {ix:AMD-V (planned)}AMD-V, also called SVM. Intel's processors do the same with other instructions, which are not planned.

1. **Turn it on:** ask `cpuid` whether it's there, set bit 12 of the EFER register, and give the processor a page to save its own state in (`VM_HSAVE_PA`).
2. **Describe each virtual PC** in a page called a VMCB: the state of its processor, and what should stop it.
3. **Give it memory** with *nested page tables*, which put its address 0 somewhere else in real memory. CATG64 gets 512 MiB, because several windows need 354. InvisOS gets 128.
4. **Run it** with `vmrun` until something stops it, deal with that, and go on:

| Reason to stop | What the hypervisor does |
|---|---|
| a port is used | imitates the disk, timer, keyboard or screen |
| memory that isn't there | imitates the network card's registers, or ends the virtual PC |
| `hlt` | lets the other virtual PC run |
| a real interrupt | handles it, then chooses who runs next |
| `cpuid`, special registers | answers, or refuses |

CATG64's compiler always writes the same bytes for the two operations its network driver uses, `FETCH32` and `STORE32`. So only two instructions have to be understood there. `invis-box` needs a few more.

### The hard parts

- **BIOS:** both use it to start. Either a BIOS such as SeaBIOS runs in the virtual PC, or the hypervisor loads the system itself, fills in what the BIOS would have said, and starts it in 64-bit mode.
- **Devices that write to memory:** a real network card given to a virtual PC could write anywhere, unless the IOMMU stops it. So the card is always imitated.
- **Size:** a bare Pwny program can be 512 KiB at most today, and use one processor core.
- **Real PCs** need drivers for their own disk, network and USB. Until then this runs in QEMU.

### The steps

From step 4 on, these need the first four steps of the list above: several files and global variables, crashes, the timer and keyboard, and memory.

1. A tiny virtual PC that only runs `hlt`, and the hypervisor notices. **Done**, see below. It didn't need the other steps.
2. One that prints through an imitated COM1. **Done**, see below.
3. Nested page tables, and a test that a virtual PC can't reach the hypervisor's memory. **Done**, see below.
4. CATG64 up to its shell: PIC, PIT, disk and keyboard.
5. InvisOS up to its login: CMOS, `rep` on ports, and its screen.
6. Both at once, with a key to switch between them.
7. The network card and a virtual switch, so that they can ping each other.
8. Extras: saving and restoring a virtual PC, a core for each, and sound.

To develop it on an AMD PC with Linux, QEMU can pass AMD-V on, if nested virtualization is on:

```sh norun
$ qemu-system-x86_64 -enable-kvm -cpu host -m 2G \
    -drive format=raw,file=hv.img -serial stdio
```

### What works: a PC that only halts

`examples/15_hlt_guest.pwny` is step 1. It turns AMD-V on and starts a virtual PC, the *guest*, whose whole program is one byte: the instruction `hlt`. The guest stops, the processor comes back to Pwny, and the program says why:

```pwny file=examples/15_hlt_guest.pwny hide bare until="exit 0x78, hlt at 0x0"
```

`0x78` is AMD's number for "the guest ran `hlt`", and `0x0` is where in the guest that happened. This function fills in the VMCB:

```pwny file=examples/15_hlt_guest.pwny take=set_up
```

And this one hands the processor over:

```pwny file=examples/15_hlt_guest.pwny take=run
```

{ix:`vmrun`}`vmrun` returns when the guest stops, but most registers then still hold the guest's values. `asm` may not change `rbp`, so it's saved first.

QEMU can imitate AMD-V, so this runs on any PC, just slower:

```sh norun
$ pwnyc --bare examples/15_hlt_guest.pwny -o guest.img
$ qemu-system-x86_64 -cpu max -drive format=raw,file=guest.img -serial stdio
```

With `-enable-kvm -cpu host` in place of `-cpu max`, it uses the real one.

!!! blunder "This guest isn't locked in yet"
    Without nested page tables, it uses the same memory as the hypervisor and could overwrite it. The third example below changes that.

### What works: a PC that prints

In `examples/16_serial_guest.pwny`, the guest prints to {ix:COM1, imitated}COM1, the serial port, as it would on any PC. But there is no port. Every `in` and `out` stops the guest, and Pwny answers in its place:

```pwny file=examples/16_serial_guest.pwny hide bare until="stop number 91"
```

The two lines after `guest:` come from inside. They took 91 stops, because the guest asks before each letter whether the port is ready. This is how the hypervisor answers:

```pwny file=examples/16_serial_guest.pwny take=port_read
```

After the answer, the guest has to go on as if nothing had happened. So `run` now stores all of its registers after each stop and loads them again before the next start.

To watch every stop, set `LOG` to `true` at the top of the example. Each access gets a line of its own, like `out 0x3f8, 0x48`. What a guest can expect from its PC is written down in `docs/hypervisor.md`.

### What works: a PC that can't get out

In `examples/17_locked_guest.pwny`, the guest gets 2 MiB of memory of its own, and then attacks. It writes to `0xa00000`, where the hypervisor keeps the VMCB:

```pwny file=examples/17_locked_guest.pwny hide bare until="stop number 46"
```

{ix:nested page tables}The write never happens. The processor sends every address of the guest through the nested page tables, and those have just one entry:

```pwny file=examples/17_locked_guest.pwny take=set_up_memory
```

Page tables aren't enough, though. These would get around them, so they stop the guest too:

| The guest tries | Why it's a problem | What happens |
|---|---|---|
| `wrmsr` | changes the real processor's settings | refused, except for its own EFER |
| `vmsave` and the rest of AMD-V | writes to real memory, past the tables | refused |
| `invd` | throws away what the hypervisor just wrote | skipped |

One hole is left in this small program: a guest that runs in circles never stops. PwnSlopSy closes it with its timer.

### What works: a whole system as a guest

PwnSlopSy puts these pieces together. It gives a guest a PC with a BIOS, a timer, a keyboard, a mouse, disks and a screen. CATG64 and InvisOS start in it without any change, at the same time, each with its desktop. PwnSlopSy can even be its own guest:

```sh norun
$ python3 os/pack.py guests.img inner:64=pwnslopsy.img
$ qemu-system-x86_64 -enable-kvm -cpu host -m 2G \
    -drive format=raw,file=pwnslopsy.img -drive format=raw,file=guests.img
```

| At PwnSlopSy's prompt | What it does |
|---|---|
| `guests` | lists the virtual PCs on the packed disk |
| `start inner` | starts one and shows its screen |
| `show inner` | shows it again; so does Alt+F2, or Alt+F3 for a second one |
| `capture inner` | ends it and takes its memory back |
| `log` | prints everything the guests ask for, to the serial port |

Alt+F1 always leads back to PwnSlopSy. The keyboard's interrupt looks for it first, so no guest can prevent it.

A guest with graphics draws directly on the real card while it has the screen. When you switch away, its pixels move to a picture in memory. It goes on drawing there and doesn't notice, because only eight entries of its nested page tables change:

```pwny file=os/display.pwny take=hide_graphics
```

This is what happens during a guest's turn:

```pwny file=os/guests.pwny take=take_turn
```

The timer stops every guest 1000 times a second, even one that has turned interrupts off. After 4 of those, the next one gets the processor. `docs/hypervisor.md` lists everything a guest can expect.

## What the first version won't have

- **Protection between tasks.** A broken program will be able to crash the whole system.
- Files on disk, networking and sound.
- More than one processor core.
- Starting through UEFI, the newer replacement for BIOS.

These are left out to keep the first version small enough to finish. The README at `https://github.com/23x41/PWNY` always says which step the project is at.
