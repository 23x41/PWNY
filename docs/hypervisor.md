# The hypervisor contract

What every host promises its guests. PwnSlopSy, CATG64 and InvisOS will each implement it in their own
language, so it's written down once, here. The plan is in [PLANHYPER.md](../PLANHYPER.md).

**Only what a working program does today is in this file.** It grows with every step. So far that
program is `examples/16_serial_guest.pwny`.

## The guest's processor
- AMD-V only, one processor for each guest.
- It starts in 16-bit mode with interrupts off. All registers are 0, except what `cs` points to.
- Its interrupt table is empty, so any fault is a crash.
- All registers survive a stop: `vmrun` takes care of `rax` and `rsp`, the host of the other 14.

## Why a guest stops

| Exit | Reason | What the host does |
|---|---|---|
| `0x78` | `hlt` | ends the guest |
| `0x7b` | `in` or `out`, on any port | imitates the device, then goes on after the instruction |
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
With `LOG` set to `true`, the host prints every port access: `out 0x3f8, 0x48`. It's off by default.

## Not there yet
- **Memory isn't separate.** A guest can read and overwrite the host until nested paging comes in step 3.
- A guest that never stops by itself, or turns interrupts on, isn't handled.
- `cpuid` and special registers (MSRs) go to the real processor.

## Tests
`tests/bare.rs` has the guests that every host must pass: halting, crashing, printing, long lines, and
all registers and port sizes.
