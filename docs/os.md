# How PwnSlopSy works

PwnSlopSy is in `os/`. It is one bare-metal Pwny program in several files; `os/pwnslopsy.pwny` imports the rest.

```
cargo run -- --bare os/pwnslopsy.pwny -o pwnslopsy.img
qemu-system-x86_64 -cpu max -m 256M -drive format=raw,file=pwnslopsy.img -serial stdio
```

You can type in the window or in the terminal. Everything it prints appears in both.

| File | What it does |
|---|---|
| `hardware.pwny` | ports, special registers, copying and filling memory |
| `screen.pwny` | the text screen and `console`, which `print` calls |
| `interrupts.pwny` | interrupts, the crash screen and the timer |
| `keyboard.pwny` | keys, and what they mean |
| `memory.pwny` | hands out memory |
| `disk.pwny` | the real IDE disks, and the packed one with all guests |
| `vm.pwny` | what a virtual PC consists of, and running its processor |
| `devices.pwny` | its devices |
| `bios.pwny` | its BIOS |
| `guests.pwny` | why it stopped, whose turn it is, and who has the screen |
| `pack.py` | packs the guests' disks into one image |
| `shell.pwny` | the prompt and its commands |

## Interrupts
`interrupt_entries` has one short entry for each of 48 interrupts. They save all registers as a `Frame`
on the stack and call `interrupt`, which gives back the frame to go on with. The labels are of the form
`..@name`, since any other label would break the ones the compiler makes.

- 0 to 31 are mistakes that the processor found. They end on the crash screen.
- 32 is the timer, 1000 times a second. It counts `ticks`.
- 33 is the keyboard. The key's number goes into a line of waiting keys.

A program that has nothing to do calls `nap`, which sleeps until the next interrupt.

## Memory
Every page of 4 KiB is a square, and one `board` holds 64 of them. A square on the board is a free page.
The clock's chip says how much memory there is, and at most 3 GiB are used, because devices are above
that. `take_big_pages` finds 2 MiB pages in a row, which virtual PCs need.

| Address | Use |
|---|---|
| `0x10000` | PwnSlopSy itself |
| `0x100000` to `0x900000` | its stack |
| `0x900000` | global variables that start with zeros |
| after that | free pages |

## Tests
`tests/os.rs` starts it, types on its keyboard and serial port, and reads both screen and serial port.
`tests/pc/mod.rs` has the virtual PC for that. `tests/guests.rs` runs guests.
