# The hypervisor contract

What every host promises its guests. PwnSlopSy, CATG64 and InvisOS will each implement it in their own
language, so it's written down once, here. The plan is in [PLANHYPER.md](../PLANHYPER.md).

**Only what a working program does today is in this file.** It grows with every step. So far that
program is `examples/17_locked_guest.pwny`.

## The guest's processor
- AMD-V with nested paging only, one processor for each guest.
- It starts in 16-bit mode with interrupts off. The program starts at `0x7c00`, and all
  general registers are 0.
- Its interrupt table is empty, so any fault is a crash.
- All registers survive a stop: `vmrun` takes care of `rax` and `rsp`, the host of the other 14.
- It turns only its own interrupts on and off. The host's are not affected. No interrupts reach it yet.

## Memory
- The guest has its own addresses from 0 up, 2 MiB for now, all 0 at the start except its program.
- Reaching for anything else ends it, and the host prints the address.

## Special registers (MSRs)
- All of them stop the guest. It has an `EFER` of its own, where it can set bits 0, 8 and 11 for `syscall`,
  64-bit mode and pages that can't run. AMD-V looks turned off there, and can't be turned on.
- Every other one is refused with error 13, as if the processor didn't have it.

## Why a guest stops

| Exit | Reason | What the host does |
|---|---|---|
| `0x78` | `hlt` | ends the guest |
| `0x7b` | `in` or `out`, on any port | imitates the device, then goes on after the instruction |
| `0x7c` | special register | answers for `EFER`, refuses the others |
| `0x76` | `invd` | skips it, since it would lose the host's own writes |
| `0x7a`, `0x80` to `0x86` | instructions of AMD-V | refuses with error 6: `vmsave` could write to the host |
| `0x8a` to `0x8c` | `monitor`, `mwait` | refuses with error 6 |
| `0x400` | memory that isn't the guest's | ends the guest and says which address |
| `0x7f` | crash (triple fault) | ends the guest and says where |
| any other | | ends the guest and prints the number |

`ins` and `outs`, also with `rep`, end the guest for now.

## Ports
- An access of 2 or 4 bytes is one byte for each of the ports in a row.
- Reading a port without a device gives all ones. Writing to it does nothing.
- As on every PC, a 1 or 2 byte `in` leaves the rest of `rax` alone, and a 4 byte one clears the upper half.

## COM1

| Port | Read | Write |
|---|---|---|
| `0x3f8` | 0: nothing is ever received | the next letter |
| `0x3f9` | what was written | kept, but no interrupts come |
| `0x3fa` | no interrupt waiting: `0x01`, or `0xc1` with the buffer on | bit 0 turns the buffer on |
| `0x3fb` | what was written | bit 7 shows the speed at `0x3f8` and `0x3f9` |
| `0x3fc` | what was written | kept |
| `0x3fd` | `0x60`: always ready | ignored |
| `0x3fe` | `0xb0`: connected | ignored |
| `0x3ff` | what was written | kept |

The host prints a guest's text line by line, as `guest: ` and the line. Lines longer than 80 letters
are split, and `\r` is left out.

## Log
With `LOG` set to `true`, the host prints every port and MSR access: `out 0x3f8, 0x48`. It's off by default.

## Not there yet
- A guest that never stops by itself keeps the processor forever. That needs the timer.
- `cpuid` goes to the real processor, so it also lists what the host refuses, such as AMD-V.
- `xsetbv` and the debug registers `dr0` to `dr3` go to the real processor. The host uses neither.

## QEMU's imitation of AMD-V
Under `-cpu max`, a guest that sets 64-bit mode in `EFER` before PAE in `cr4` breaks the host at its next stop.
The real AMD-V handles both orders, so develop with `-enable-kvm -cpu host`.

## Tests
`tests/bare.rs` has the guests that every host must pass: halting, crashing, printing, long lines,
all registers and port sizes, and attempts to reach the host.
