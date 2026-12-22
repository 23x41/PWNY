# The hypervisor contract

What every host promises its guests. PwnSlopSy, CATG64 and InvisOS will each implement it in their own
language, so it's written down once, here. The plan is in [PLANHYPER.md](../PLANHYPER.md).

**Only what works today is in this file.** The host that does all of it is PwnSlopSy, in `os/`. The small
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
| `0x10` screen | set mode (always text of 80 x 25), cursor, print a letter; graphics are "not there" |
| `0x11`, `0x12` | equipment, memory below 640 KiB |
| `0x13` disk | reset, read and write by track or by number (`0x42`, `0x43`), size, "extensions are there" |
| `0x15` system | memory map (`0xe820`, `0xe801`, `0x88`), address line 20 |
| `0x1a` | ticks since the start |

## Devices

| Ports | Device |
|---|---|
| `0x20`, `0xa0` | two interrupt controllers |
| `0x40` to `0x43`, `0x61` | timer: the first counter rings on line 0, the third can be measured |
| `0x60`, `0x64` | keyboard on line 1, and a mouse on line 12 that never moves |
| `0x70` | clock: the real time, and the size of the memory |
| `0x1f0`, `0x170` | four IDE disks on lines 14 and 15, by port, with 28-bit and 48-bit numbers |
| `0x3d4`, `0x3da` | cursor of the text screen at `0xb8000` |
| `0x3f8` | serial port, without interrupts |
| `0x92`, or `0xfe` to `0x64` | restart |

Everything else reads as ones, and writing to it does nothing. That includes PCI, so there are no cards.
`ins` and `outs` with `rep` work on all of them.

The host prints a guest's serial text line by line, as `[name] ` and the line. Lines longer than 80
letters are split, `\r` is left out, and a line without an end appears after a tenth of a second.

## Taking turns
- The host's own timer stops a guest 1000 times a second, even one that has turned interrupts off.
  A turn is 4 ms.
- A guest that sleeps with `hlt` gets no turns until one of its interrupts comes.
- `hlt` with interrupts off ends it. So does a crash (a "triple fault").

## Log
`log` in PwnSlopSy's shell prints every port, special register and BIOS call to the serial port.

## Known gaps
- The debug registers `dr0` to `dr3` are shared by everyone. The host doesn't use them.
- A disk is read while everyone else waits.
- Under QEMU's `-cpu max`, a guest that turns on 64-bit mode in `EFER` before PAE in `cr4` breaks the host at
  its next stop. The real AMD-V handles both orders, so use `-enable-kvm -cpu host`.

## Tests
`tests/guests.rs` runs PwnSlopSy inside PwnSlopSy, a guest that never rests, one that leaves its memory,
and CATG64 if `guests.img` is there. `tests/bare.rs` has the small guests for the examples.
