# The hypervisor contract

What every host promises its guests. PwnSlopSy, CATG64 and InvisOS each implement it in their own
language, so it's written down once, here. The plan is in [PLANHYPER.md](../PLANHYPER.md).

**Only what works today is in this file.** Three hosts do it: PwnSlopSy, in `os/`, CATG64, in
`lib/hv*.aa` of its project, and InvisOS, in `possess`. [Below](#where-the-hosts-differ) is where they differ. The small
programs `examples/15_hlt_guest.pwny` to `17_locked_guest.pwny` show the first pieces of it on their own.

A guest gets an ordinary PC with a BIOS. It doesn't have to know that there is a host.

## The processor
- AMD-V with nested paging only, one processor for each guest.
- It starts in 16-bit mode at `0x7c00` with the first sector of its first disk, `0x80` in `dl`, and
  interrupts on, as after a BIOS.
- All registers survive a stop, also those for vectors, `fs`, `gs` and `syscall`.
- `cpuid` tells the truth except for what a guest can't have: AMD-V, `monitor`, `xsave` and with it AVX,
  the local interrupt controller, and what depends on those. Leaves for virtual PCs are empty.
- An unknown special register (MSR) is refused with error 13. The guest has `EFER` and the page
  attributes of its own, and can use those for `syscall`, `sysenter`, `fs` and `gs` freely.
- The time-stamp counter is the real one.

## Memory
- One block from address 0 up, all zeros at the start. The BIOS says how large it is.
- Reaching for anything else ends the guest, and the host prints the address.

## The BIOS
Interrupts of 16-bit mode lead to `0xf0000`, where each has a `vmmcall` and an `iret`.

| Interrupt | Calls |
|---|---|
| `0x10` screen | set mode, cursor, print a letter, where the font is, and graphics (`0x4f00` to `0x4f02`): 640 x 480 to 1920 x 1080, 32 bits for each pixel |
| `0x11`, `0x12` | equipment, memory below 640 KiB |
| `0x13` disk | reset, read and write by track or by number (`0x42`, `0x43`), size, "extensions are there" |
| `0x15` system | memory map (`0xe820`, `0xe801`, `0x88`), address line 20 |
| `0x1a` | ticks since the start |

The place of interrupt `0x43` holds the address of the 256 letters, 8 x 16 dots each, as in a real PC. PwnSlopSy has
that, and needs it for its own desktop as a guest. Without it, PwnSlopSy stays with text.

## Devices

| Ports | Device |
|---|---|
| `0x20`, `0xa0` | two interrupt controllers |
| `0x40` to `0x43`, `0x61` | timer: the first counter rings on line 0, the third can be measured |
| `0x60`, `0x64` | keyboard on line 1, and a mouse with a wheel on line 12 |
| `0x70` | clock: the real time, and the size of the memory |
| `0x1f0`, `0x170` | four IDE disks on lines 14 and 15, by port, with 28-bit and 48-bit numbers |
| `0x3d4`, `0x3da` | cursor of the text screen at `0xb8000` |
| `0x1ce`, `0x1cf` | graphics: the registers of Bochs, QEMU and VirtualBox, with 16 MiB for pixels |
| `0xcf8`, `0xcfc` | PCI. Card 2 is graphics. It says that it is VirtualBox's, and its pixels are at `0xe0000000`. Card 3 is the network, with its registers at `0xf0000000` |
| `0x3f8` | serial port, without interrupts |
| `0x92`, or `0xfe` to `0x64` | restart |
| `0x4004`, `0x604` | `0x3400` and `0x2000` turn the PC off, as in VirtualBox and QEMU |

Everything else reads as ones, and writing to it does nothing. `rdrand` goes to the real processor. `ins` and `outs` with `rep` work on all of them.

The host prints a guest's serial text line by line, as `[name] ` and the line. Lines longer than 80
letters are split, `\r` is left out, and a line without an end appears after a tenth of a second.

## The network card
An Intel 82540EM, as QEMU and VirtualBox have. Its registers are memory. The host looks at them when the guest
stops, so at least 1000 times a second while it runs, and at every port it uses.

- **Works:** reset, the address in the first receive address, both rings, and turning each direction on and off.
  Buffers of every size, and frames of 14 to 1514 bytes with the checksum left out or as four zeros.
- **Doesn't:** interrupts, the EEPROM, the registers of the cable's chip, frames in several entries, and counters.
  The card always listens to its own address and to what is for all, whatever its filters say.
- A driver has to look for frames by itself, and wait for the bit in the entry that says a frame was sent. Those
  of CATG64, InvisOS and PwnSlopSy do. Linux's needs the EEPROM and interrupts.
- All guests and the host are in one network, together with what the real card is connected to. Each has its own
  address, so DHCP gives each its own IP address too.
- A frame for a full ring waits until there is room. After 1023 of them, more are lost. An entry that makes no sense is skipped, and a ring that makes none stands still.

## Taking turns
- The host's own timer stops a guest 1000 times a second, even one that has turned interrupts off.
  A turn is 4 ms.
- With two guests, each gets at least half of the processor while both are busy.
- A guest that sleeps with `hlt` gets no turns until one of its interrupts comes.
- `hlt` with interrupts off ends it. So does a crash (a "triple fault").

## The screen
- One guest, or the host, has the real screen, the keyboard and the mouse. Everyone else goes on running.
- On PwnSlopSy's desktop, a guest can have a window instead. It gets keys while that is in front, and the mouse after a
  click into it, until Alt+F1. The guest can't tell the difference.
- Text is copied to the real screen 50 times a second.
- Graphics are drawn directly: the guest's pixels are those of the real card. When it loses the screen, they
  are copied to a picture in memory, and it draws there. It doesn't notice.
- If the real card has other registers, guests get no graphics card and stay with text.

## Log
`log` in PwnSlopSy's shell prints every port, special register and BIOS call to the serial port.

## Where the hosts differ

| | PwnSlopSy | CATG64 |
|---|---|---|
| When guests run | always | while its kernel waits for a key, and while its desktop is open. A program that computes holds them up |
| While a guest has the screen | everything goes on | the kernel and its windows wait, the other guest goes on |
| A guest in text mode | on the real text screen | drawn with the console's font, at 640 x 400 |
| When a guest ends | says so on the screen and the serial port | on the serial port, and in the list of `vm` |
| A frame for a guest whose ring is full | waits, up to 1023 of them | is lost |
| Size of a guest's buffers for frames | every size | taken to be 2048 bytes, whatever the guest has set |
| Frames shorter than 60 bytes, and the four bytes of the checksum | filled up with zeros | not filled up. The four bytes are counted, but hold whatever was in the buffer |
| Reaching guests from the host's own shell | `ping` works | `ping` doesn't, since guests wait while a command runs |
| Its own clock | 1000 a second | 1000 a second while there are guests, and it still counts 100 |
| Commands | `guests` `start` `show` `capture` `log` | `vm` `vm start` `vm show` `vm stop` `vm log` |
| Memory of the host | a few MiB, page by page | the first 386 MiB, for its desktop and browser |

All read the same packed disk, made by `os/pack.py`.

InvisOS differs more, because its programs run on a processor made of software. Only the `vmrun` is real code, in
its `invis-box`; the devices and the BIOS are a program, `possess`:

- Guests run while `possess` does. When it ends, so do they, and nothing of them stays.
- The guest with the screen draws in memory, and `possess` copies that to the real screen. A picture smaller than
  the screen is in the middle, and no larger sizes are offered.
- The network card is the same, and looked at 1000 times a second. The switch is in the kernel's driver for guests. Up to
  127 frames wait for a guest that is busy, and more are lost.
- `run ping 10.0.2.16` at the prompt of `possess` runs a program of InvisOS while the guests go on, so it reaches them.
- Alt+F2 and Alt+F3 only work while a guest has the screen. At the prompt, `show` does it.
- The commands are `guests`, `start`, `show`, `end`, `count`, `run` and `leave`.
- A stop costs 7 to 8 microseconds with QEMU between. CATG64 shows its prompt after 3 seconds instead of 1.9.

## Known gaps
- The debug registers `dr0` to `dr3` are shared by everyone. The host doesn't use them.
- A disk is read while everyone else waits.
- Under QEMU's `-cpu max`, a guest that turns on 64-bit mode in `EFER` before PAE in `cr4` breaks the host at
  its next stop. The real AMD-V handles both orders, so use `-enable-kvm -cpu host`.

## Tests
`os/nine.py --test 10` runs all three hosts at once, each with the other two as guests, and asks all nine for answers for
10 minutes. The three PCs are in one network. Before and after that, every system pings the other eight, except that CATG64 as
the host can't ping its own two guests, which wait while its command runs. They do ping their host.

`tests/guests.rs` runs PwnSlopSy inside PwnSlopSy, a guest that never rests, one that leaves its memory,
one that draws, one that fills its network card's rings with nonsense, a download by CATG64, and CATG64 and InvisOS, also both at once and online, if `guests.img` is there. `tests/bare.rs` has the small guests for the examples.

CATG64's `tests/hvtest.py` does the same for the other host, with small guests of its own, also for the network card. PwnSlopSy and InvisOS
are added if `HV_GUESTS` names a packed disk that has them.

InvisOS's `scripts/guest_test.py` has small guests too, and `scripts/systems_test.py` runs CATG64 and PwnSlopSy, if
`INVISOS_GUESTS` names a packed disk that has them.
