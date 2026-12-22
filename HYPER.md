# Hypervisor plan: three hosts, nine systems

**Status:** PwnSlopSy runs CATG64 and InvisOS at the same time (`os/`, see `docs/hypervisor.md`), CATG64 runs InvisOS and PwnSlopSy, and InvisOS runs CATG64 and PwnSlopSy (its branch `hypervisor`). `os/nine.py` starts all nine. PLANHYPER.md says which step is next. It builds on chapter 25 of the manual (`MANUALS/src/pwnslopsy.md`).

**Goal:** three separate stacks under Linux/KVM, each one a host with two guests. No running copy hosts its own host.
- PwnSlopSy runs CATG64 and InvisOS
- CATG64 runs InvisOS and PwnSlopSy
- InvisOS runs CATG64 and PwnSlopSy

## Proposed decisions
- **AMD-V only**, developed in QEMU with `-enable-kvm -cpu host`.
- **Guests stay unchanged.** CATG64 calls the BIOS from real mode, so the host supplies a small fake BIOS: each `int 10h/13h/15h` handler is a `vmmcall` that the host answers.
- **One shared contract:** VM layout, exits, devices and test guests are specified once in `~/Chess/docs/`, then implemented in each language.
- **InvisOS gets help:** `invis-box` (Rust) gains a "run VM" device that does `vmrun`; the rest is Veil. An x86 emulator in Veil would be too slow.

## Phase 1: PwnSlopSy as host
1. **Proof:** one bare Pwny file turns on SVM, runs a guest that only does `hlt`, and prints the exit code. *Go/no-go for everything below.* **Done.**
2. Serial output from a guest, then nested paging. Test: a guest can't reach host memory. **Done.**
3. Language and OS basics: multiple files, globals, crash screen, timer, keyboard, page allocator.
4. Fake BIOS, PIC, PIT, IDE disk, PS/2, screen. Test: CATG64 (512 MB) reaches `catg>` and runs `ls`.
5. Add CMOS, `rep` port I/O, the `0x1ce` display and RDRAND. Test: InvisOS (128 MB) reaches its login.
6. Both at once, with a hotkey to switch. Test: a busy guest can't freeze the other.

## Phase 2: CATG64 as host
7. Assemble the `vmrun` routine with NASM, include it with `.incbin`, and `CALL` it. No new opcode is needed.
8. Port the devices to `.aa`. Test: InvisOS and PwnSlopSy both boot.

## Phase 3: InvisOS as host
9. Add the `invis-box` device, its kernel driver and a Veil VM manager. Test: CATG64 and PwnSlopSy both boot.

## Phase 4: all nine
10. A script starts the three stacks. Test: all nine respond at the same time for 10 minutes.

## Main risks
- Silent guest hangs: log every exit to serial from step 1, and compare with the same guest in plain QEMU.
- Bare Pwny programs are limited to 512 KiB, which the host may outgrow.
- InvisOS is itself interpreted, so its guests' device access will be the slowest.
