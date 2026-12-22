# The whole hypervisor plan: PwnSlopSy, CATG64, InvisOS

**Status:** steps 1 to 21 are done; only step 22 is left. `HYPER.md` is the short version.

**Goal:** nine systems at once, in three separate stacks. Each stack is a QEMU/KVM virtual PC on Linux, with one host and two guests.
- Stack A: PwnSlopSy runs CATG64 and InvisOS
- Stack B: CATG64 runs InvisOS and PwnSlopSy
- Stack C: InvisOS runs CATG64 and PwnSlopSy

No running copy can host its own host, so every stack uses its own copies and its own disk images.

## Where things stand
- **PwnSlopSy:** the Pwny compiler, bare-metal mode and `asm` work. The OS doesn't exist yet.
- **CATG64:** a finished OS in ring 0 that can already write MSRs. All 64 opcodes are taken.
- **InvisOS:** works, but its code runs on `invis-vm`, a software CPU. `invis-box` runs that on a bare PC.
- **This PC:** Ryzen 7 3700X with AMD-V and nested paging, 31 GB RAM, nested KVM on.

## Rules for all three hosts
- AMD-V only. Develop with `qemu-system-x86_64 -enable-kvm -cpu host`.
- Guests run unchanged, one virtual CPU each. CATG64 gets 512 MB, InvisOS 128 MB; PwnSlopSy's size is set once it exists.
- Each stack starts with 2 GB, so all three need about 6 GB.
- Write the shared contract once, in `docs/hypervisor.md`: memory layout, exit handling, device behaviour, tests.
- Log every guest exit to serial, with a switch to turn it off.

## What every host must provide
- **CPU:** set EFER.SVME and `VM_HSAVE_PA`, build a VMCB, loop on `vmrun`, save the registers the CPU doesn't.
- **Memory:** nested page tables per guest; nothing of the host is mapped.
- **Fake BIOS:** guests start in real mode at `0x7c00`. `int 10h`, `13h` and `15h` lead to `vmmcall`, and the host answers.
- **Devices for a first boot:** PIC, PIT, IDE disk, PS/2 keyboard, COM1, screen.
- **Also for InvisOS:** CMOS clock, `rep insw/outsw`, display ports `0x1ce/0x1cf`, RDRAND passed through.
- **Mouse and graphics:** done, for both.
- **Later:** sound. The e1000 network card with a virtual switch is done in PwnSlopSy.
- **Scheduling:** real timer interrupts stop a guest, so a busy one can't freeze the other. A hotkey switches screens.

## Phase 1: PwnSlopSy as host
1. **Proof:** one bare Pwny file runs a guest that only does `hlt` and reports the exit. *If this fails, stop and rethink.* **Done:** `examples/15_hlt_guest.pwny`.
2. A guest prints through an imitated COM1. **Done:** `examples/16_serial_guest.pwny`.
3. Nested paging. Test: a guest that touches host memory is stopped. **Done:** `examples/17_locked_guest.pwny`, which also blocks MSRs.
4. Language: programs in several files, and global variables. **Done.**
5. OS basics: crash screen, timer, keyboard, page allocator. **Done:** `os/`, see `docs/os.md`.
6. Fake BIOS and first-boot devices. Test: CATG64 reaches `catg>`, runs `ls`, and reads a file from disk. **Done:** all three work.
7. The InvisOS extras. Test: InvisOS reaches its login and accepts typing. **Done,** with graphics and the mouse for both guests.
8. Both together. Test: both respond while one runs a busy loop. **Done:** `tests/guests.rs`.
9. Finish enough of PwnSlopSy (tasks and shell) for it to be a useful guest in phases 2 and 3. **Done:** tasks, programs and a shell.

## Phase 2: CATG64 as host
10. Assemble a `vmrun` routine with NASM, bring it in with `.incbin`, and `CALL` it. No new opcode. **Done.**
11. Repeat the `hlt`, COM1 and memory-isolation tests. **Done.**
12. Reserve guest memory above what the kernel and desktop use. **Done:** from `0x18200000` up.
13. Write the devices in `.aa` from the shared contract. **Done.**
14. Test: InvisOS reaches its login, PwnSlopSy reaches its shell, then both together. **Done**, all three.

The code is in the CATG64 project, on its branch `hypervisor`: `lib/svm.*`, `lib/hv*.aa` and `tests/hvtest.py`.

## Phase 3: InvisOS as host
15. Define a "run VM" device in `docs/ISA.md`: create a guest, map its memory, run it, report the exit. **Done.**
16. Implement it in `invis-box`, which does the `vmrun`. Guest memory stays outside `invis-vm`'s own. **Done.**
17. Write the driver and VM manager in Veil. All device imitation lives there. **Done.**
18. Measure exits per second. If it's too slow, move only the timer and interrupt controller into `invis-box`. **Done.** It is fast enough, so nothing moved.
19. Test: CATG64 reaches `catg>`, PwnSlopSy reaches its shell, then both together. **Done**, all three, in its `scripts/systems_test.py`.

The code is in the InvisOS project, on its branch `hypervisor`: `crates/invis-box/src/guest.rs`, `modules/vessel.veil`, and `possess` with its three libraries.

The Rust part conflicts with InvisOS's goal that all code be invisible, so it's temporary, like the rest of the Rust there.

## Phase 4: all nine
20. A script starts the three stacks, each with its own images and serial log. **Done:** `os/nine.py`.
21. Test: all nine answer a command, and keep answering for 10 minutes. **Done:** `os/nine.py --test 10`.
22. Optional: network cards, so the nine can ping each other.

## Risks
- **Silent guest hangs** will probably cost the most time. Compare the exit log with the same guest in plain QEMU.
- **Three implementations** can drift apart. The same test guests must pass on every host.
- **512 KiB limit** on bare Pwny programs. Raise it if the host outgrows it.
- **Speed in stack C:** every device access passes through an interpreter.
- **VirtualBox and KVM** may compete for AMD-V. Close VirtualBox VMs while testing.

## Decisions for you
- Is Rust in `invis-box` acceptable for the `vmrun` part? The alternative, an x86 emulator in Veil, would be very slow.
- Should PwnSlopSy's shell come before the CATG64 host work, as planned here, or can a smaller PwnSlopSy be the guest at first?

## Start here
Phases 1 to 3 are done, and so are steps 20 and 21. Only step 22 is left, the network between all nine. PwnSlopSy's and CATG64's guests have a card already, InvisOS's don't. Each finished step gets tests, documentation and a log entry in the same commit, as `CLAUDE.md` asks.
