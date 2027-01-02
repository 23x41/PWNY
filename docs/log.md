# Project log

Newest step last.

## Step 1: language spec and examples

Added `docs/spec.md` and 10 programs in `examples/`.

- Pwny is a usable language with a chess design. Programs written as literal chess games were
  ruled out because an operating system couldn't be written that way.
- Numbers never change type on their own; `promote` and `underpromote` make it visible.
- Files use `.pwny` because the existing Pawn language already uses `.pwn`.

## Step 2: smallest program through every stage

`opening { checkmate 42; }` compiles to a Linux program that exits with 42.

- The compiler is written in Rust and generates its own assembly instead of using LLVM, so every
  layer is ours to see and change.
- Messages use chess annotations and point at the source.
- 6 tests cover valid programs, warnings, errors, and refusing to overwrite the source file.

## Step 3: variables, math, conditions, loops, functions, printing

Examples 02 to 07 now compile, along with the new `11_1337.pwny` demo.

- `promote` and `underpromote` came early because without implicit conversions, programs that mix
  number types need them.
- Every function is lowered to a flat instruction list with stack slots: the simplest form that is
  easy to check, and one an optimizer could work on later.
- Dividing by zero resigns with the file and line. The lowest number divided by -1 wraps; the CPU
  would crash on it.
- Misspelled variables and functions get a "did you mean" suggestion.
- Operators are tested against Rust's results on the edge values of all 8 integer types. As one big
  program this took over 3 minutes, nearly all of it in `nasm`, so there is now one test per type.

## Step 4: pointers, arrays, structs, strings, boards

All 10 original examples now compile, along with the new `12_queens.pwny` demo.

- Mistakes with memory resign with the file and line where they can be caught cheaply: array
  indexes, vacant queens and squares off the board. Pointers are otherwise unchecked, because an
  operating system needs to reach any address.
- Pieces use C's memory layout, which hardware structures in step 8 will need.
- Functions pass arrays and pieces by pointer, which keeps calls simple.
- `castle` grew to swap any two stored values, such as `castle(a[i], a[j])`.
- Additions to the first spec: `[value; N]`, shifting boards, and converting a board to its bits.
- `count` uses the CPU's `popcnt` instruction, so programs need a CPU from about 2009 or later.
- The queens demo finds 92 solutions, the known answer.

## Step 5: better messages, more tests

- `pwnyc` reports every blunder it can find instead of stopping at the first, and shows at most 20.
- New hints: Pwny spellings for words from other languages, `==` for `=` in a condition, and the
  line where something was first defined. A missing `;` is shown where it belongs.
- New warning for variables that are never read.
- The compiler is now a library with a small command around it, so tests can call it directly.
- Random testing compiles 20,000 damaged programs on every test run. It found no crashes, including
  in a one-time run of 200,000.

## Step 6: chess move generator

`examples/13_perft.pwny` knows every rule that decides which moves are legal, including castling, en
passant and promotion. It counts positions from the start (4,865,609 at depth 5) and from four
well-known positions picked to expose mistakes. All nine counts match the published numbers.

- It needed no changes to the compiler or the language.
- A position is a piece made of `board` fields. A move copies the position, so nothing is undone.
- Castling rights are stored as the set of rooks that may still castle, so any move from or to a
  rook's square removes the right with one operation.
- Speed: all nine counts took 1.6 seconds in total, without an optimizer.
- A test breaks the en passant rule on purpose and checks that the counts notice.
- Writing it showed what the language lacks: named constants (the sets for the a and h files are
  repeated), character literals (letters in FEN are written as numbers), and reading input or
  command-line arguments.

## Step 7: bare metal, constants, letters

`pwnyc --bare` turns a Pwny program into a disk image that starts a PC by itself. The new
`14_bare.pwny` draws a chessboard, and the move generator from step 6 runs unchanged with every
count right.

- The boot sector is our own instead of GRUB, so nothing else is needed to make an image and every
  layer stays visible. It uses the older BIOS way of starting, which virtual PCs support. Newer real
  PCs may only have UEFI.
- `print` still works without Linux. A program can take it over by defining `console`.
- `asm` names the registers it sets, so there is no need to know where variables are kept.
- Constants are called `book`, after book moves: worked out in advance.
- The compiler now does arithmetic on known values itself. With constants, that cut the move
  generator's time from 1.6 to about 1 second.
- Only tested with QEMU, not on a real PC.
- `nasm` now runs with `-O1`. That cut its time on a 55,000-line file from 14 seconds to 0.4, and the
  slowest test suite from 20 seconds to 2, with no change in the speed of the programs.

## The manual

`MANUALS/PwnSlopSy-Manual.pdf` teaches the language, the compiler and bare-metal programming, with
exercises and their answers, and a reference for every word and message. The operating system got its
name, PwnSlopSy; the manual has its plan in one chapter that is clearly marked as not built yet.

- Building the manual compiles and runs all its programs and prints their real output. The boards are
  drawn from bits that a Pwny program worked out, and the pictures of the PC's screen come from QEMU.
  A page can't claim something that doesn't work.
- `tests/manual.rs` does that check with `cargo test`. It also fails if a message, a reserved word or
  a word from another language is missing from the manual.
- The text is Markdown, and WeasyPrint makes the PDF. Both are easy to change and need no TeX.
- The PDF itself is in the repository, so reading it needs no tools.
- The help text of `--bare` now says what the option makes: a disk image.

## Plan: a hypervisor

Chapter 25 of the manual now also plans what comes after the first PwnSlopSy: running CATG64 and
InvisOS side by side in virtual PCs. This is only a design; nothing of it is built.

- PwnSlopSy is the hypervisor and the other two run in it. They are finished and expect nearly the
  same PC, so most imitated devices are needed only once.
- It uses AMD-V only, to keep it small.
- It comes after the steps for several files, crashes, the timer, the keyboard and memory, because
  it needs all of them.

## Hypervisor step 1: a guest that halts

`examples/15_hlt_guest.pwny` turns on AMD-V, runs a virtual PC whose only instruction is `hlt`, and
prints why it stopped: exit `0x78`. This was the test of whether the whole plan can work, and it does,
both with QEMU's imitation of AMD-V and with the real one through KVM.

- The compiler needed no changes. Bare mode and `asm` were enough.
- The guest starts in 16-bit mode, since CATG64 and InvisOS will have to start that way too.
- After `vmrun` most registers hold the guest's values, so `run` saves `rbp` itself.
- The guest's interrupt table is empty on purpose. At first it was at address 0, and a broken guest
  then used the BIOS's own table there and hung, where it should have been reported as crashed.
- The tests also run a guest that does something before halting, one that crashes, and a processor
  without AMD-V. Most use QEMU's imitation, so they work on any PC. One uses KVM and is skipped
  where that isn't possible.
- The guest still shares memory with the hypervisor. Nested page tables come in step 3.

## Hypervisor step 2: a guest that prints

In `examples/16_serial_guest.pwny`, a guest sets up COM1, waits until it's ready and prints two lines.
Every port access stops it, the hypervisor answers, and the guest goes on. All later devices will work
through the same loop.

- All ports stop the guest, not only known ones. It can't reach real hardware through a port.
- The guest's text is collected into lines that start with `guest: `, so it can't be confused with the
  hypervisor's own.
- The guest is written as 16-bit assembly inside an `asm` and copied to its place. That is easier to
  read and change than numbers.
- `LOG` prints every access. It's off by default because each letter takes two stops.
- `docs/hypervisor.md` starts the contract that all three hosts will follow. It only lists what works.
- The compiler needed no changes. The example repeats parts of `15_hlt_guest.pwny`, because programs
  can't have several files until step 4.
- The tests check all of the guest's general registers, 1, 2 and 4 byte accesses, long lines, and that
  port instructions the hypervisor doesn't know end the guest with a message.

## Hypervisor step 3: a guest that can't get out

`examples/17_locked_guest.pwny` gives its guest 2 MiB of its own with nested paging. The guest writes to
the address where the hypervisor describes it, and is stopped before anything changes.

- One entry of 2 MiB is enough for now. Larger guests need more of the same entries.
- The special registers (MSRs) are blocked too, which wasn't in the plan: a guest could otherwise change
  the host's settings. It gets its own `EFER`, since it needs that for 64-bit mode.
- Page tables don't cover everything. `vmsave` writes to real addresses and `invd` drops the host's
  unsaved writes, so all AMD-V instructions are refused and `invd` is skipped.
- A guest's interrupt switch no longer affects the real one.
- The guest now starts at `0x7c00`, where a BIOS would start it.
- The tests attack: past the end of its memory, across it, far away, and with each AMD-V instruction.
  Each protection was also switched off once, to see that a test then fails.
- QEMU's imitation of AMD-V breaks the host if a guest asks for 64-bit mode before PAE. The real one
  doesn't. `docs/hypervisor.md` has the details.
- Still open: a guest in an endless loop keeps the processor. That needs the timer.

## Step 4 of the hypervisor plan: several files and global variables

`import "file.pwny";` and variables outside of functions. The operating system needs both: it will be
too big for one file, and its parts share state that doesn't belong to any function.

- Imported files share all names. There are no namespaces, which keeps the language small.
- The compiler joins all files into one text. Checks and code generation didn't have to change for that,
  and messages work out the file from the position.
- A global looks like any other variable. Its starting value has to be known while compiling, so there is
  no hidden code that runs before the `opening`.
- Globals that start with zeros take no room in a bare-metal image. They are above the stack, at 9 MiB.
- `import` is a new reserved word, so programs can't use it as a name any more.

## Step 5 of the hypervisor plan: the base of PwnSlopSy

`os/` has the first real part of the operating system: text screen, interrupts, crash screen, timer,
keyboard, memory, and a prompt with a few commands. `docs/os.md` describes the files.

- All 48 interrupts share one path that saves every register. The handler gives back the frame to go on
  with, so switching tasks will later need no new assembly.
- Free memory is kept in boards: a square is a page. Pages of 2 MiB can be taken in a row, for guests.
- The size of memory comes from the clock's chip instead of the BIOS, so the boot sector stays as it was.
- Everything printed also goes to the serial port, and text from there counts as typed. That makes tests
  and work in a terminal easy.
- There is no guard below the stack. It has 8 MiB, and running out of it still destroys what's below.

## Step 6 of the hypervisor plan: CATG64 runs

PwnSlopSy starts CATG64 from copies of its own images. It reaches `catg>`, runs `ls` and prints a file.

- The BIOS is one `vmmcall` for each interrupt. All of its work is in Pwny, so there is almost no 16-bit code.
- All guests' disks are packed into one image with a table in front. A PC has only four IDE places, and two
  guests with two disks each plus our own would need five. Packing also keeps the originals safe.
- The guest's screen is copied, not mapped. That leaves PwnSlopSy free to show its own at any time.
- Guests run while the shell waits for a key. That was enough for fair turns, without tasks.
- The processor holds one guest's extra registers (`vmload`, `fxrstor`) until another one runs. Most stops
  return to the same guest, so they stay cheap.
- `cpuid` hides `xsave` and AVX, because saving those registers for each guest isn't done.
- Reading the code as a guest that wants out found two holes before the commit: the BIOS could write one
  byte past the guest's memory, and `xsetbv` reached the real processor. Both are closed.
- PwnSlopSy as its own guest tests BIOS, disk, timer, keyboard and memory without files of other projects.

## Steps 7 and 8 of the hypervisor plan: InvisOS, and both at once

InvisOS starts from copies of its own images, and runs next to CATG64. Alt with F1, F2 and F3 switches. Step 8
needed no code of its own, only tests, so both are in one commit.

- The display is QEMU's and VirtualBox's: a few registers and plain memory. InvisOS looks for VirtualBox's card
  by its PCI number, so the guests' card has that. CATG64 asks the BIOS, which uses the same registers.
- A guest with the screen draws on the real card without being stopped. Copying 8 MB 50 times a second
  would have cost far more than moving the pixels once at each switch.
- The text screen shares its memory with the pixels. Its 256 KiB, with the font, are saved at the start and
  put back when text returns.
- The mouse was planned for later, but a desktop without one isn't much use. The guest gets the real mouse's moves.
- Checked by hand on a fresh InvisOS disk: first setup, login, desktop, and the account was still there
  after ending the guest and starting it again.
- The test with a drawn picture and a mouse move found that an interrupt left over from setting the mouse up
  shifted all moves by one byte. The handler now looks whether there is a byte at all.
- Sound and networking are still missing. Both guests start without them.

## Step 9 of the hypervisor plan: tasks and a shell

PwnSlopSy runs programs as pieces on squares, with turns by the value of the piece, and has the commands that
chapter 25 of the manual planned. This finishes phase 1.

- Switching tasks needed no new assembly: the interrupt handler gives back another task's frame.
- Virtual PCs are not tasks of their own. The king runs them one after the other, so the code around `vmrun`
  and the disks needs no locks. They stand on the board as queens so that it shows everything that runs.
- Tasks don't print directly. Their lines wait until the system has time, and appear above the prompt with their
  square. Mixed output of several tasks was unreadable, and this way only one task uses the screen.
- `resign` stopped the whole PC, even for a division by zero in one task. The language got a second hook next to
  `console`: a bare-metal program can define `resigned`, which is called after the message.
- The programs are functions in the system. Loading them from a disk would need a format, an address of their
  own and a way to call the system, and nothing here depends on that yet.
- Not done: the move generator as a program, and the chess game.

## Steps 10 to 14 of the hypervisor plan: CATG64 as the host

CATG64 runs InvisOS and PwnSlopSy, also both at once. The code is in the CATG64 project, on the branch `hypervisor`,
with one commit for each step. Here only the documents changed: the plan, and a table in `docs/hypervisor.md` of
where the two hosts differ.

- `os/` served as the pattern. Writing the contract down first paid off: the guests needed no changes, and the same
  packed disk works for both hosts.
- `vmrun` is a routine of machine code that is called, because all 64 opcodes are taken.
- Guests live above `0x18000000`, since CATG64's desktop, browser and editor use fixed addresses up to there.
- CATG64 has no tasks that could be interrupted at any time. Guests get their turns when the kernel waits, so
  nothing in it needed a lock.
- CATG64's own screen has pixels, not letters. A guest's text is drawn with its font, and its picture is kept in
  memory while a guest has the screen.
- Its timer runs 10 times as fast while there are guests, or they would only be stopped 100 times a second.

## Networking, step 1: the real card

PwnSlopSy finds an Intel 82540EM, turns it on, and takes in frames. `net` shows the card and counts them.

- This card, because QEMU and VirtualBox both have it, and CATG64 and InvisOS already have drivers for it. The
  same registers will be those of the guests' cards.
- No interrupts. The system already looks after its guests all the time, and one more thing to look at
  costs one read of memory. An interrupt could come while a frame is being handled.
- The driver waits until the card says that its reset is done, instead of a fixed time. A card that
  another PwnSlopSy imitates needs up to a millisecond for that.
- The tests hold the other end of the cable: QEMU sends each frame as a message on a socket. So they need no
  internet, and can send broken frames later.
- `PWNY_GUESTS` names the packed disk for the tests. QEMU locks a disk that a running PC writes to, so
  `cargo test` failed whenever somebody was using `guests.img`.

## Networking, step 2: an address, pings and names

PwnSlopSy gets an address by DHCP, answers pings, and has the commands `ping` and `host`.

- DHCP runs by itself after the start, and says nothing. Waiting for it would hold up the prompt on a PC
  without a network. A command that needs an address waits up to 5 seconds for one.
- There is one place for each thing that a command can wait for: one ping, one answer about a name. Only the shell
  asks, and it does one thing at a time.
- The first address in an answer about a name counts, even if other names come before it. The server has
  already followed them.
- The tests have a small network of their own, with DHCP and DNS. It loses the first question, sends answers with the wrong
  number, and lengths that lead out of the packet. Another test sends 4000 damaged frames.

## Networking, step 3: a card for each guest

Every guest has an 82540EM, connected to PwnSlopSy and to the other guest.

- The usual way is to stop the guest at each access to a register, and work out what the instruction wanted. That needs a
  decoder for x86. Here the registers are plain memory that is looked at 1000 times a second. The drivers of
  all three systems only poll, so they can't tell the difference. The idea is from CATG64's work on the same card.
- The price is time: a guest that waits until each frame is gone sends about 1000 a second.
- The card is number 3 on PCI at `0xf0000000`, so that both hosts can give their guests the same PC.
- Its address is the real card's with one bit changed, so two PCs with PwnSlopSy in one network don't clash.
- A test guest puts nonsense into the rings: addresses outside its memory, lengths of 0 and of 4 GiB, places
  behind the end, and a ring that its own frames are written over.

## Networking, step 4: one network for all

The guests, PwnSlopSy and the network outside reach each other. DHCP gives each guest an address of its own.

- The real card can listen to 16 addresses, and each guest's is one of them. Letting it take in everything
  would have cost time for frames that are for nobody here.
- Nothing is translated between addresses. A guest is a PC in the same network, so PwnSlopSy only sorts frames.
- CATG64's ring has 32 places, and it doesn't look at them for seconds while it writes to its disk. At first, frames
  for it waited in the real card's ring for up to 20 ms, since everyone shares that one. A recording of a download
  showed what that did: the rest was lost, and the sender waited up to 6 seconds before it tried again.
  Now each guest has a queue of its own. It costs 2 MiB, and no guest can hold up another.
- `ping` asks four times a second instead of once, which also makes the test with two guests much shorter.

## Networking, step 5: CATG64 is online

CATG64 as a guest gets an address, pings, and downloads, also with HTTPS from the internet. It needed no change.

- The test has a web server of its own and compares 5000 lines. Names and HTTPS were tried by hand, since a
  test shouldn't depend on somebody else's server.
- Saving a big file is slow: 3 MB took 24 seconds. CATG64 writes to its disk one word at a time, and each word
  stops the guest, so 512 KiB take over 4 seconds. The same download took 17 seconds in QEMU without PwnSlopSy.

## Networking, step 6: both guests online

InvisOS is online too, at the same time as CATG64, and they reach each other. It needed no code of its own.

- InvisOS asks for an address before anybody logs in, so the tests only need its answers to pings, and no account.
- By hand, with a fresh disk: first setup, login, `ping`, `lookup`, and `get` with HTTP and HTTPS, while CATG64
  was downloading 3 MB.
- While one guest downloads without a pause, the other answers within about 4 ms, which is one turn.
- Still missing: TCP for PwnSlopSy itself, and connections from outside to a guest, which QEMU has to be told about.

## Desktop, step 1: VirtualBox

`os/virtualbox.py` makes a PC in VirtualBox that PwnSlopSy starts in. The system itself needed no change for that.

- A script instead of a list of settings, because two of them matter and are easy to miss: the graphics card has to
  be VBoxVGA, and the network card an 82540EM. With VirtualBox's newer card, VMSVGA, a drawing program stayed black.
- It marks the PCs it makes and refuses to change any other. A PC named PwnSlopSy could be somebody's own.
- VirtualBox hides nested paging from its PCs, also with nested AMD-V turned on. So virtual PCs inside
  PwnSlopSy don't work there. `start` used to say that AMD-V is missing, which was wrong, and now names what is.
- Doing without nested paging would mean keeping a second set of page tables for each guest and following every
  change to its own. That is a project for itself.
- The test gives VirtualBox its own folder for settings and its own socket, so the list of PCs starts empty.

## Desktop, step 2: drawing

`desktop` shows a background with graphics, and `text` leads back.

- Everything is drawn in memory first. Reading from the card is slow, and seeing a window being drawn over
  the background would flicker.
- Only areas that changed are drawn, and in each of them everything that is there, from back to front. That is simpler
  than working out what is visible, and fast enough: rows of dots are moved by one instruction.
- 1024 x 768 is a size that every card of this kind has, and it leaves room around a window with 80 x 25 letters.
- The letters are the card's own. A font of ours would be 4 KiB more, and look different from the text screen.
- The tests read the desktop like a person would: they learn each letter's shape from the text screen and look for it.
  Comparing whole pictures would fail with every small change of the design.

## Desktop, step 3: windows

The desktop has windows to move, close and bring to the front, a taskbar with a clock, and a pointer. The first two
windows are a page of help and a map of the memory.

- A window's content is a picture of its own. That costs up to a MiB for each, but moving a window then doesn't need its
  program, and no program can draw outside its window.
- There is one window of each kind. A list of numbers is enough for that, and nobody needs a second map of memory.
- The language has no pointers to functions, so `apps.pwny` asks for the window's number in each place. With
  a handful of windows that is short, and everything about a window is in one file.
- VirtualBox and QEMU both give the mouse's moves, not its place. So the window of the PC has to catch the mouse,
  and a key lets go of it. Help says which one.
- QEMU keeps only a few moves for a PC that hasn't read them. The tests move the mouse in steps of 100 dots, as a hand
  would.

## Desktop, step 4: the terminal

The shell runs in a window, with the same commands, colors and text as on the text screen.

- There is still only one shell and one text. The text screen already had a copy for the time when a guest has the
  real one, so the window only has to show that. No command had to change.
- Looking for changes 50 times a second is simpler than drawing in `console`, and a command that prints a lot is not
  slowed down by drawing lines that are gone before anybody could read them.
- The serial port always reaches the shell, whichever window is in front. It is a terminal of its own.
- After a crash there is only the text screen. The crash screen has to work when nothing else does.

## Desktop, step 5: programs

New windows: the tasks as pieces, a chess game for two players, and the network. The move generator is a program, too.
PwnSlopSy starts with the desktop.

- `rules.pwny` repeats the move generator from the examples, about 200 lines. Importing it would have been nicer, but
  all files share one set of names, and tasks have a `PAWN` and a `KING` of their own. `start perft` checks the copy
  against the published counts.
- The game asks for all legal moves of one piece, where the example counted them right away. `perft` now does the same
  as the game, and is a little slower for it.
- Moves are listed as `Ng1-f3` with both squares. The short form needs to know which other knight could go there.
- The pieces are pictures made from a font by a script, with 2 bits for each dot. Without half-covered dots at the
  edges they looked torn. At first, mixing two of the three colors in one number left blue edges.
- Buttons type commands instead of calling functions. A click can come while a command is running, and starting a
  program in the middle of it would have mixed up what both print.
- `gateway` is a name now, for the button that pings it.
- The desktop needs memory for each window, so a small PC starts with text. The tests for the text screen use a graphics
  card that PwnSlopSy doesn't know.

## Desktop, step 6: virtual PCs in windows

`start catg64` opens a window with its screen, next to InvisOS and everything else. `Guests` lists, starts and captures
them.

- Little was missing: a guest that doesn't have the screen already draws into memory. The window copies that.
- Both systems use screens that are larger than a window should be. Half the size, with each dot the middle of four,
  can still be read. Leaving out every other dot couldn't. That one loop is in assembly, because it touches a million
  dots 25 times a second.
- The mouse of a PS/2 port only says how far it moved. A guest's pointer can't follow ours, so the guest gets the mouse
  completely after a click. Alt+F1 brings it back, since that key leads back from a guest already.
- The click that catches the mouse is not passed on. At first the guest got the end of it, a button that came
  up without having gone down.
- PwnSlopSy in PwnSlopSy had a desktop without letters. It saved them from the card's memory, where a virtual card has
  none. A real BIOS keeps the address of its letters at the place of interrupt 0x43, and now ours does, too.
- In VirtualBox this part doesn't work, because the virtual PCs don't.
- The test that downloads with CATG64 sometimes failed while many others were running. It began to compare after "200 OK",
  and the first line of the file can come together with that. Now it begins before the download. It also compares letters and
  not lines, because on a very busy PC a line can be printed in two parts.
- The PC that `virtualbox.py` makes has no serial port, and there the desktop stood still. A missing port reads as `0xff`, so
  the shell saw letters without end. All tests had a serial port, since they listen to it. Now two have none.

## InvisOS as a host (plan steps 15 to 18)

InvisOS runs CATG64 and PwnSlopSy, alone and together. The code is in its own project; this one has the contract.

- Its processor is software, so it can't do `vmrun` itself. A new device takes a description of the guest, runs it, and
  says why it stopped. That part is Rust. The rest of the PC is imitated in Veil.
- The timer and the interrupt controllers stayed in Veil. The plan was to move them if they were too slow, but two waiting
  guests take about an eighth of one processor.
- InvisOS as its own guest found two mistakes that the other two hid: a BIOS call that changed a segment register was
  lost when an interrupt came with it, and each sector written cost a whole block on the real disk.

## InvisOS as a host, tested (plan step 19)

A test in the InvisOS project starts CATG64, PwnSlopSy, and both together, and types at them.

- Three machines run side by side, each with its own copy of the packed disk, so the test takes about a minute.
- It asks for answers, not only for prompts: a file from CATG64's disk, and the time from PwnSlopSy, also while the other
  one shows its desktop.
- It showed that Alt+F2 does nothing at the prompt of `possess`, where the keyboard is an ordinary terminal's. The
  manual there now says so.

## All nine at once (plan steps 20 and 21)

`os/nine.py` starts three PCs. In each, one of the three systems is the host of the other two.

- It makes every image anew in a folder of its own. So no system finds the changes of an earlier run, and nobody's
  own images are written to. It only empties a folder that it made itself.
- It types at the PCs like a person, through QEMU's keyboard and mouse, and reads the serial ports. No system has anything
  in it for this.
- With `--test 10`, all nine answered for 10 minutes: 80 to 82 times each, always within 0.5 seconds. PwnSlopSy's clock
  must not go back, InvisOS must still know who logged in, and CATG64 must have started only once, so a system
  that starts again by itself is noticed.
- It isn't part of `cargo test`, which knows nothing about the other two projects.

## All nine in one network (plan step 22)

InvisOS's guests have a network card now, and `os/nine.py` joins its three PCs with cables.

- InvisOS keeps to the contract of the other two hosts, so CATG64 and PwnSlopSy use their drivers unchanged. The card is imitated
  in Veil. The switch is in the kernel's driver for guests, because only the kernel sees the frames of the real card.
- `possess` got the command `run`. It has the prompt while guests are on, so InvisOS could not ping its own guests without it.
- The first PC has a hub from QEMU, with the outside network and the cables of the other two on it. QEMU gives all nine
  their addresses, so nothing needs root or a bridge on Linux.
- Every system pings the other eight: 70 pings, before and after 10 minutes of questions, and all are answered. A ping may be
  tried three times. CATG64 as the host doesn't ping its two guests, which wait while its command runs.
- The PCs wait for each other after the last pings. Before that, the first one to finish was turned off while others still
  asked it.
- PwnSlopSy starts with its desktop now, where keys go to the window in front, which may be a guest's. So the script types at the
  text screen, and turns the desktop on when somebody is there to use it.

## A computer opponent for the chess game

`Two players` in the chess window is a button now, and lets the computer take Black or White.

- It is a task, like any program. A search in the desktop itself would have stopped everything for seconds. One that sleeps
  between moves is quieter than a new one for each move, which would have printed `is done` every time.
- The game and the search only share a question and an answer, each with a number. So a move that is taken back while the
  computer thinks can't be answered by mistake.
- The search has the usual parts, and no more: a table of known positions would need 1 MiB, and starting with little memory
  matters more. Rating a position is done anew each time, which is simple and fast enough for 500,000 positions a second.
- It uses the rules that `perft` checks. The test on Linux checks each of its moves against them once more, and has it play
  whole games: looking three moves ahead beats one move every time, and a rook is enough to win.
- The board turns around when you play Black. The board of tasks uses the same drawing functions, so `turned` is only set
  while the game draws or gets a click.
- The program is 39 KiB larger. It has 420 KiB now, of 512 that a disk image can hold.

## Online, step 1: tests on GitHub

GitHub runs the tests on every push, in three jobs: the compiler, the small PCs and the manual.

- The plan for everything that follows is `PLANNET.md`.
- Guests and VirtualBox are skipped there, since the runners have no nested AMD-V. Whoever changes those has to run `cargo test`
  on a PC that has it.
- Three jobs side by side take as long as the slowest one, and say at once which part is broken.
- The small PCs run two at a time. Each is imitated by QEMU without help from the processor, and a runner has only a few.

## Online, step 2: larger programs

A program for a bare PC can have 4 MiB, instead of 512 KiB. PwnSlopSy already had 420.

- The program is at `0x900000` now, above the stack, and the global variables that start with 0 come right after it. Before, it was
  below 640 KiB, where nothing larger fits.
- The BIOS can't write above 1 MiB. So the boot sector reads 32 KiB at a time to a place that it reaches, and copies them up. For
  that it switches to 32-bit mode for a moment and makes the segments larger. It does so again for each piece, because a BIOS may undo it.
- All of this still fits into the 512 bytes of the boot sector.
- `nasm` needed 4 seconds for 2 MiB of book values, one number for each byte. Eight bytes in one number take a third of that.

## Online, step 3: memory for pieces of any size

`take_memory` and `give_memory`. A web page consists of thousands of small things, and a page of 4 KiB for each would be far too much.

- Places of one size share a page, in eight sizes from 32 to 2016 bytes. A few sizes waste some bytes in each place, but a free
  place always fits the next piece, so memory doesn't end up in useless crumbs.
- Which places are taken is a `board`, as for whole pages. Many systems write a list into the free places instead. That is
  shorter, but one piece written past its end would then break the list, and giving something back twice wouldn't be noticed.
- `take_row` skips boards without a free page now. It looked at every single page before.

## Online, step 4: protection between tasks

Every task runs in ring 3 with page tables of its own, and asks the system for everything else with `int 48`.

- Programs were functions of the system before, and used its variables. Now each is compiled for itself, and the system carries the results: `import
  "count.pwny" to COUNT;`. The build is still one command, and the two sides can't share a variable by accident.
- The system stays in the first 512 GiB of every address space, so an interrupt doesn't need other page tables, and a pointer of a task can never
  mean something of the system's.
- `int 48` instead of `syscall`: it takes a little longer, but it saves a task in the same way as every other interrupt, so there is only one path.
- A call that has to wait is made again later, instead of stopping in the middle. That way no call has a half finished state that a captured
  task could leave behind.
- The chess opponent used to share variables with the game. It gets its questions as messages now, and the game checks the answers.
- `vmrun` leaves some registers of the guest in the processor, among them the one that says where the stack for interrupts is. As long as
  everything was in ring 0, nobody needed it. Now they are changed back before a task goes on. The same goes for vector registers.
- `vandal` found one mistake while this was built: a task that wrote over its own code was told that it had no memory left.

## Online, step 5: the date and random numbers

TLS needs both: a certificate has an end, and a key is only as good as the luck it was made of.

- SHA-256 came early for this, though it belongs to step 26. A pool that is mixed with a real hash is much easier to trust than one of my own making.
- The processor's source isn't enough alone. Some answer with the same number again and again and still say that all is well, so that is checked, and
  the moments of keys go in as well.
- Without a source, `fill_random` says so instead of doing its best quietly. TLS will refuse to start then.
- The clock is read twice until both are the same, because it can move on in the middle. A clock with twelve hours works as well.
- `tests/crypto.rs` compares the hashes and 500 years of dates with Python's.

## Online, step 6: files and folders

A file system on a second disk, up to 4 GiB. `os/files.py` makes and reads such disks elsewhere.

- It is a format of its own. FAT would work with other systems, but it has nothing against crashes, and names are complicated in it. `files.py` is the
  way in and out.
- Changes go through a journal. The other way is to never write over anything, as newer systems do. That needs no journal, but every change then
  moves a whole tree of blocks, which is much harder to read.
- What is inside files doesn't go through the journal, since it would have to be written twice. It goes to free blocks, and the file gets its name at the
  very end. That also means that a program that saves can never leave half a file.
- The layout follows from the size alone, so there are fewer numbers on the disk that could be wrong.
- `files.pwny` gets its disk from whoever imports it. On Linux it is a piece of memory, and the test keeps a list of all writes. It
  plays them back up to each point, leaves out some of those that no flush has made sure of, and then looks at everything. To see that this
  finds mistakes, I built six on purpose, such as a missing flush. It found all of them.
- A PC in VirtualBox gets a disk for files from the start, and keeps it when the image is new.

## Online, step 7: commands for files

`ls`, `cd`, `cat`, `write`, `mkdir`, `cp`, `mv`, `rm`, `df` and `format`, with quotes for names with spaces.

- `cd` and `format` weren't in the plan. Without `cd`, every path has to be typed from the start. Without `format`, a disk for files needs Python on another system.
- `format` is the most dangerous command, so it asks for `erase` unless the disk is blank, and a blank first MiB isn't enough to be blank.
- `cp -r` and `rm -r` go by paths and not by the numbers of nodes. The desktop goes on while they run, and a number could belong to something else by then.
- A line can have 590 letters now, for two long paths. So Backspace leads back to the row above, and the line for buttons is longer and checks whether a
  whole command fits. It only checked for 64 letters before.
- A test turns the PC off in the middle of copying, five times with the same disk, and then `files.py` looks for mistakes.

## Online, step 8: a window for files, and an editor

Files shows a folder, and the editor changes texts of up to 256 KiB.

- The buttons in Files type commands, as in the other windows. The shell already knew how to copy folders and what can go wrong, and everybody sees
  the command. What goes wrong appears in the window as well, since the terminal may be behind it.
- The text is one piece of memory. Editors often use lists of lines or a gap that moves with the cursor, but moving 256 KiB takes far less than a
  thousandth of a second on a PC of today.
- The editor doesn't ask when its window closes, because nothing is lost by that. It asks before another text takes the place of one with changes.
- The first version of Files opened a file that didn't exist, if a copy went to another folder and the next click came quickly. The test found it. The name that
  a command is going to make is remembered separately now, until it is really there.
- The mouse wheel had been read since the desktop's first day, but nobody used it.

## Online, step 9: saving chess games

`Save` and `Load` in the chess window. This ends phase 2, files.

- A game is saved as its moves and not as its position. Then moves can still be taken back, repetitions still count, and people can read it.
- The moves are written as `e2e4`. PGN, which other chess programs use, writes `e4` or `Nbd2`, and one has to work out which piece that means. It could
  come later as a way to exchange games.
- A saved game is checked completely before anything on the board changes.
- `Load` opens the Files window instead of a list of its own.

## Online, step 10: TCP

PwnSlopSy connects to others. `nc` sends words to a port and shows the answer, and `nc --hash` measures.

- `nc` belongs to step 18. But without any command nobody could use or see this, so its first part is here already.
- Everything that is sent comes from one place, `run_tcp`, and what arrives only leaves notes for it. My first idea was to answer right away. But PwnSlopSy can
  connect to itself, and then answers to answers would run inside each other.
- Early data goes straight into the ring where it belongs. A list of waiting messages is what most systems have, and it needs memory that somebody
  from outside decides about. Here it's always 64 KiB.
- For now at most four messages are on their way. How many a line can take is step 11.
- The checksum adds eight bytes at a time now. It was two, and a call for each byte.
- The test is the other side and decides about every message: it loses, doubles and mixes them, both sides connect at the same moment, and the numbers
  start again at 0 in the middle. Another test downloads from a real Linux.

## Online, step 11: fast connections

Larger windows, slow start, repairs before the time is up, and SACK, which wasn't in the plan.

- Without SACK, only one lost message can be repaired for each round trip. A full queue loses 50 at once, so a download stood still for seconds. I tried it.
- To see such things, there is a line on Linux where time is only counted (`tests/tcp/line.pwny`). An hour on it takes a moment, and the same seed always
  does the same. That led to four corrections: a full queue leaves more than 16 gaps, what is sent again can get lost too, a message that
  overtakes another isn't a loss, and after a long silence old answers must not count as new ones.
- The random lines also found a way for two sides to stop understanding each other for good: both went back after a silence, their answers then carried old
  places, and neither listened to old news. Empty messages always carry the highest place now.
- I also planted mistakes to see whether the random lines find them. At first they missed most, because nobody ever read too slowly. Now some readers fall asleep.
- Compared with Linux on a real line that `netem` makes bad (20 ms, and 1 of 100 frames gets lost), PwnSlopSy gets 10 MB from Linux in 6 to 8 seconds, and Linux
  gets it from Linux in 9. Without losses it takes 1.4 seconds.
- CUBIC, which Linux uses, would only be faster than this for sending on long and very fast lines.
- The network card's ring has room for 256 frames instead of 64. The system looks at it once in a thousandth of a second, and a fast sender fills 64 in less.

## Online, step 12: packets in parts, and complaints

A packet can come in several frames, and what routers say about ours is heard.

- 128 boards say which 8 bytes of a packet are there: 64 for each board, and 65536 in all. A part that is there already is ignored, and one that overlaps
  others drops the whole packet, because only somebody who wants to hide something sends those.
- Only four packets can be incomplete at once, each with 64 KiB. So a flood of first parts takes 256 KiB and no more.
- A complaint is easy to forge. For a connection it has to name a place that was sent and not answered yet, and for a ping or a name the number or port in use.
- An open connection only listens to "too large", and never gets below 536 bytes. Everything else is left to time, because a router that is broken now may work again in
  a minute.
- The random lines have a narrow place now, with a router that complains. The one test that sends packets of 65515 bytes in 45 parts has to come back whole.

## Online, step 13: callers

Others can connect to PwnSlopSy: `listen`, `next_caller` and `stop_listening`, and `nc --listen` to try them.

- A caller only gets buffers once it has confirmed. Before that it has one of 32 small places, and when they are taken, a cookie. Using cookies for everybody would be less code, but then
  nobody gets large windows or SACK, and nothing is sent again if our answer gets lost.
- `receive_call` turns a confirmed call into a connection in the state `ANSWERING`, which was there already for two sides that call each other. So the rest of TCP doesn't know
  who has called whom.
- `nc --listen` came earlier than planned (step 18), because a server that nobody can try isn't finished.
- The random lines listen now, too, and there's a flood on some. That found two old mistakes from step 11, and with both a stranger could have stopped the whole
  system. A forged message could say that it has a part of more than 2 GiB, and looking for gaps then ran in circles. And after a full buffer on the other side, a repair could count
  as lost again and again, all within one tick.
- Places that callers could keep for ever are the harder part of a server. Three timers take care of that: for those who never confirm, those who vanish, and those who never take their data.

## Online, step 14: programs with connections

Eleven system calls, a web server and a program that gets pages.

- The calls only move bytes and leave notes. A task can interrupt the system anywhere outside of `poll_network`, so sending from a call could have met a half-finished
  frame. `leave_connection` and `stop_listening` sent something until now, and only leave notes since then, for the shell too.
- Sending to our own address had called the receiving side directly, in the middle of sending. With a server and a client on the same PC that could have freed a connection while
  somebody still used it. Now such frames wait in a ring until the next round.
- A task that sleeps is woken for everything that arrives on its connections, not only for data. It looks again and goes back to sleep if it wasn't enough. That's simpler than
  remembering what each task waits for.
- A call has four values now. The fourth is in `rcx`, which `int 48` leaves alone.
- `vandal` got four new ways: it tries to use the connections of others, to let the network write into the system, to send the system's memory away, and to take everything.

## Online, step 15: names

Names have a file of their own now: a cache, up to three servers, aliases, and answers over TCP.

- The cache and the questions on their way are one table. So two programs that need the same name ask once, and nobody has to remember who is waiting.
- Asking never waits. `find_address` had its own loop until now, which worked for the shell but not for programs. `name_of_host` only leaves a note, and `run_names` does the rest,
  as for connections.
- "There is no such name" is remembered too, but only for a minute. The right time would be in a part of the answer that we don't read.
- An answer has to repeat the question. The number and the port have 30 random bits together, which is all that plain DNS has against forged answers. Only TLS will really
  prove who somebody is.
- `tests/names.rs` tries right and damaged answers, each right before memory that nobody may read. While writing it, I found a hole: until `run_names` had sent the question, its port
  and number were 0, so anybody could have answered it. Now nothing counts before the question is out.
- `address_in` for programs is gone, since `address_of` reads addresses as well as names.

## Online, step 16: a bad line between two PCs

Two PwnSlopSys, and a line in the test between them that loses, doubles, damages and mixes up frames. 10 MB arrive undamaged. Phase 3 of the plan is done.

- `tests/tcp/line.pwny` tried TCP alone, with time that is only counted. Here everything is real: the card, the timer, tasks, system calls, ARP and DHCP, with a server and a client
  that know nothing about the line. No new code was needed in the system.
- The line gives the addresses too, so those questions and answers can also get lost.
- It damages only what a checksum covers. On a real cable, the card throws away frames with a wrong bit, so the system would never see a damaged ARP question, which
  has no checksum of its own.
- 2 MB go the other way at the same time, so each side sends data and answers at once.
- With 2 of 100 frames lost, 10 MB took 13 to 16 seconds with imitated processors, and all seeds that I tried arrived. With 8 of 100 lost, 10 doubled and 40 late by up to
  20 ms, it took 64 seconds.
- The test counts what the line has really done, and fails if that was too little. Otherwise a line that does nothing would pass as well.

## Online, step 17: get

`get URL` shows a page, and `get URL FILE` saves it. Phase 4 of the plan, network tools, has begun.

- HTTP has a file of its own that never waits and only sees bytes. So a test on Linux can cut answers into pieces of any size, and the browser can use the same code later.
- The end of an answer matters most. Only a server that gives neither a length nor chunks may end it by hanging up. In all other cases that is half a page, and isn't saved.
- `get URL` alone shows the page instead of saving it, because without a disk for files there is no other way.
- The name of the file comes from the address that somebody typed. Otherwise a server could choose which file gets replaced.
- Every question has a connection of its own. Keeping one open would save time only with many small files, which is something for the browser.
- `User-Agent` says `get/1.0` and nothing about the system. Some servers refuse questions without that line.
- `tests/http.rs` has the examples of RFC 3986 for addresses, answers whose page it knows, the same ones cut off, and damaged ones, all right before memory that nobody may read.
- Building the manual could fail on a busy PC, because QEMU's socket exists a moment before QEMU listens to it. Now `build.py` tries again.

## Online, step 18: nc

`nc` sends what somebody types, and passes files in both directions, whether it calls or is called.

- `<` and `>` at the end of the command, as in other systems. They are only for `nc`, not for every command, and need spaces, so that words such as `<h1>` can still be sent.
- When a file isn't sent as a whole, the connection ends with a reset. Until now, leaving always looked like a normal end, and half a file would have looked like a whole one.
- Escape saves what has come, but Ctrl+C and a broken connection save nothing. Some programs never end a connection, for example several versions of `nc` on Linux, so
  there has to be a way to say that this was all.
- With files, `--listen` waits for only one caller, since two can't write one file. Without files, everybody hears what is typed.
- `nc` and `get` threw away commands that a button on the desktop had ordered while they were running. With typing, those would even have gone to the other side. Now they wait.

## Online, step 19: trace and ping

`trace` lists the routers on the way to somebody. `ping` takes a count and a size, and ends with what was lost and how long the answers took.

- Both use the same questions, so there is one table for them, with three places. `ping` needs only one.
- `ping NAME COUNT SIZE` has no dashes, like the `ping` of CATG64.
- `trace` asks with echoes and not with UDP as on Linux, because we can recognize every answer to them, and hosts answer them more often than strange ports.
- `trace` shows only addresses. Names for them need another kind of question, which comes with `dig` in the next step.
- `ping` compares all bytes now, and only believes the address that it asked. Until now, anybody could answer if they guessed the number.
- Escape ends `ping`. For that, commands have to look at the keys while they run, and `nc` and `get` threw away all others. Now those wait for the prompt, as they did with `ping` before.

## Online, step 20: dig and whois

`dig` asks for records of any kind and shows the whole answer. `whois` asks to whom a name or an address belongs.

- `dig` is apart from the names that are remembered. Those only need addresses, and what somebody hears from a server they chose themselves shouldn't change where others connect to.
- Showing records has a file of its own without connections, so that a test on Linux can damage them. Each kind lies right before memory that nobody may read.
- If a record makes no sense, `dig` says so and goes on with the next one, because the length in front of it still shows where that begins.
- `dig` doesn't check signatures of DNSSEC. It only shows them.
- `whois` has no rules for its answers, only habits. So it knows four ways to name the next server, and what three servers want to hear in front of the name.
- `whois` only goes on to port 43. Otherwise a server could make us send something to any port of anybody.
- The order of the words is the same as in the usual `dig`, but there are no options with `+` and `-`.

## Online, step 21: sniff

`sniff` shows the frames that pass by, with filters, and saves them in files that Wireshark can open.

- Frames are noted in the switch and not in the card. So those of guests are there too, also when they only talk to each other.
- The shell can only do one thing at a time, so `sniff` alone could never show what our own `get` does. `while` solves that: it runs a command, and shows the frames afterwards. Shown at once, they would get mixed up with what the command prints.
- The filter decides before a frame is copied. Otherwise a download would fill the ring with frames that nobody wants to see.
- At first `sniff` always told the card to hear everything. But QEMU's card is deaf for a second after that, so the first `ping` got no answer. Now that is only done with `--others`, which waits for that second.
- `--others` can only show what reaches the card. A real switch doesn't send us what is for others.
- Saving shows nothing on the screen, since printing is much slower than the disk. Escape still saves everything that came before it, and Ctrl+C saves nothing, as with `nc`.
- Showing frames has a file of its own without a network card, so a test on Linux can damage them. Our own words are used for TCP, "start" and not SYN, as everywhere in PwnSlopSy. Whoever wants more has Wireshark.
- The filters are words like in `tcpdump`, but without brackets. `or` between groups is enough for nearly everything.

## Online, step 22: scan

`scan` finds the computers in our network, and the open ports of one computer.

- Computers are found with ARP and not with `ping`. Many don't answer pings, but whoever doesn't answer ARP can't be reached at all.
- Ports aren't tried with real connections. There are only 64 of those, each with large buffers, and a scan would take them away from everybody else. One message and a number for each port are enough.
- Nothing had to be written to end the half connections: an answer that belongs to nothing was refused before, too.
- What says nothing is asked a second time, because a question can get lost. A third time would only make firewalls slower to scan.
- Before leaving our network, only the whole word `yes` counts. An empty line means no, so that nobody gets there by pressing Enter too often.
- Outside, whole networks can't be scanned, and `--speed` can't lift the limit of 20 a second. Whoever really has to do that has better tools, and knows why.
- UDP isn't scanned. Most programs there don't answer a question that they don't understand, so open and blocked would look the same.
- `scan` names what usually listens at a port, but doesn't connect to find out. `nc` can do that.

## Online, step 23: connections, arp, route and speed

Three commands show what PwnSlopSy knows about its network, and `speed` measures a line.

- There was only room for 8 cards, and each new one took the next place. Eight computers that said something were enough to push out the gateway. Now there are 64 places, the one that was silent the longest goes, and the gateway stays.
- `arp` says if a card has changed or has several addresses. PwnSlopSy still believes every answer, as ARP wants it. Refusing a new card would also shut out a router that was replaced.
- `route` can't change anything. There is one network and one gateway, and DHCP says which.
- `speed` has its own small protocol. The usual tool, `iperf3`, describes its tests in JSON, which would be more work than all the rest. A web server is enough for one direction, so nothing has to be installed on the other side.
- The receiver measures. Our buffer alone holds 256 KiB, which on a slow line would look like many seconds of speed.
- `speed` waits for a hello before it sends anything. Otherwise a wrong port would get five seconds of random bytes.
- `speed --listen` first hung up right after its answer. If the caller had already finished, that was a reset, and the answer got lost. A test found it. Now it waits until the answer has arrived.
- `get` lost its loop for redirects to `follow_page`, which `speed` uses too.

## Online, step 24: serve

`serve FOLDER` is a small web server for a folder on the disk.

- It is a command and not a task like `web`, because tasks can't read files. It ends with Escape, so nobody shows a folder for longer than they know about.
- What visitors ask is hostile until it was checked, so that part has a file of its own, without connections and disks. A test on Linux gives it 30000 strange questions with each seed.
- `..` isn't followed but refused, since browsers do that themselves before they ask. Each name is looked at after decoding it. The other order is a classic mistake: `%2e%2e` looks harmless until it's decoded.
- Every answer ends the connection. Keeping it open for the next question would save some time, but needs a length for every page, and rules for questions that come too early.
- A visitor that has everything gets 5 seconds to hang up. `speed` had shown in step 23 that hanging up at once can cost the last bytes.
- 24 places are more than the 16 connections that one address may have, so one computer alone can't take all of them.
- Lists are sorted, so a folder is read as a whole first. The names stay in memory until the visitor has them.
- There is no `Last-Modified`, no part of a file, and no packing. `get` doesn't need them, and browsers only get a little slower.
- The two PCs with the bad line now have disks, and one saves a file that the other shows.

## Online, step 25: the Network window

The Network window has four views and buttons for the tools. This is the end of phase 4.

- The lists don't have code of their own that turns connections and frames into text. The window lets `show_connections` and `show_frame` print, and catches that. So both always say the same.
- The buttons type commands, as in the other windows. New is that some commands only end with Escape, and the keyboard belongs to the window in front. `Stop` solves that, and Escape in this window does the same.
- The terminal needs most of the screen, so a tool's answer would often be covered. That's why the window can show the end of it.
- While traffic is shown, a click on a tool doesn't change the view. Seeing what `ping` or `get` really sends is what it's for.
- The traffic keeps 64 frames for each look. Copying all of them would slow a download down, for lines that nobody can read. The rest is counted, so the list doesn't pretend to be complete. `sniff` is there for that.
- Unlike `sniff`, it has no filter, and no bytes. A click takes over an address, and everything else is for the command.

## Online, step 26: hashes and keys

TLS 1.3 makes all its keys with HKDF, which is made of HMAC, which is made of a hash. This is where phase 5 begins.

- SHA-256 was there since step 5. SHA-384 is written out next to it, although the two look alike. One function for both would need the numbers 32 and 64 as variables everywhere, and nobody could compare it with the standard line by line.
- The constants were worked out from the prime numbers, not copied.
- TLS chooses between the two hashes while it runs. So HMAC and HKDF get the size, 32 or 48, and there is only one of each.
- An `Hmac` has room for both hashes, about 500 bytes. Pieces can't share memory in Pwny, and there will only be a few of them.
- A function can't give back a whole piece, so a new one is a copy of `NEW_HMAC`. A `book` can't be part of another `book` if it's a piece, so that one is written out in full.
- Python has HMAC but no HKDF. The test builds it from HMAC in a few lines. Since both could then have the same mistake, the published values of RFC 4231 and RFC 5869 are in there as well.
- There is no command for this. The system doesn't even contain `hmac.pwny` yet, since nothing in it would call it. The TLS handshake will.

## Online, step 27: two ciphers

TLS 1.3 encrypts everything with a cipher that also makes a tag. AES-128-GCM is required by the standard, and ChaCha20-Poly1305 is the one that works well without help from the processor.

- `seal.pwny` puts both behind the same three functions. The handshake and the records won't have to know which one it is.
- The usual table for AES is fast, but which part of it is in the cache depends on the key. Boards don't have that problem, and Pwny is made for them: 64 bytes on eight boards, and every step is a few masks. Four blocks at a time is what GCM wants anyway, because it only encrypts counters.
- Replacing the bytes takes 113 steps that Joan Boyar and René Peralta found. They can't be understood by reading them, but the test covers them well: any mistake changes nearly every byte.
- Multiplying for GCM's tag has the same trap. Ordinary multiplication with gaps between the bits works without a table.
- One function of ChaCha20 is in assembly, because it runs 80 times for 64 bytes. That made ChaCha20 more than twice as fast. AES stayed in Pwny, at about 9 MB a second.
- The instructions for AES that newer processors have aren't used. There would have to be a second version for all others, and TLS lets us ask for ChaCha20 first.
- A nonce that is used twice would be a disaster, but `close_seal` can't notice it. TLS makes them by counting.
- `open_seal` checks the tag before it decrypts, so forged data never gets to anybody, not even for a moment.
- The test asks OpenSSL through Python, which has it for its own use. So nothing else has to be installed.
- Not in here: AES-256, which the plan doesn't have and no server insists on.

## Online, step 28: a secret that both know

X25519 is how two sides that never met get the secret from which HKDF makes the keys. TLS 1.3 connections nearly always use it.

- Pwny has no numbers of 128 bits. With parts of 26 and 25 bits, every product and every sum of products fits into 64, so all of it is ordinary Pwny without assembly. It takes about 2 ms, twice for each connection, and nobody will notice that.
- The functions for these numbers have `parts` in their names, and not the curve. Ed25519 in the next step uses the same numbers.
- "Its time must not depend on the key" is easy to write into a comment and hard to see. So there is a test: QEMU's clock counts instructions with `-icount`, and six different keys have to take exactly the same number. One of the functions in it is careless on purpose, to show that the test would notice.
- The ciphers, their tags and HKDF are in that test as well. A forged tag takes the same time whether its first or its last byte is wrong.
- Counting instructions doesn't show which places in memory are read. That part can only be read in the code: no place depends on a secret.
- A result of 0 is refused, as TLS demands. Other strange points are allowed, among them numbers above 2^255 - 19. OpenSSL does the same, and the test compares both.
- 1000 rounds in a row, each with the result of the last one, are part of the standard's own examples. A rare mistake with a carried bit would hardly get past them.

## Online, step 29: checking signatures

A server proves with a signature that it has the key from its certificate, and the certificate itself is signed as well. Web servers use all kinds, so there are five ways to check one.

- PwnSlopSy only checks and never signs. Everything in a signature is known to everybody, so this code may use `check` on it and stop early. That makes it a lot simpler than X25519.
- RSA and ECDSA share `numbers.pwny`, for numbers of any size up to 4096 bits. Special code for each curve would be several times faster, but nobody waits for 20 ms.
- The numbers of the two curves stand there as in the standard, as text, so they can be compared with it. They came from OpenSSL.
- Ed25519 uses the numbers of X25519. It needs SHA-512, which is SHA-384 with another start.
- The hashes got a file of their own, since RSA with PSS needs all three. HMAC can use SHA-512 now, too.
- For PKCS#1, the whole message is made and compared, instead of being read. Reading it is where forgeries got through elsewhere.
- Adding two points fails in the usual formulas if they are equal or opposite. It hardly ever happens by chance, but a forger can choose the key. So `add_points` looks for that, and the tests have keys like 1, 2 and -1 that lead there.
- In ECDSA, x can be larger than the order, with P-256 once in about 2^128 signatures. No random test would ever find a mistake there, so the test works backwards from such a point to a key.
- RSA keys under 2048 bits are refused, and so are powers with more than 4 bytes. They exist only to waste time.
- Where standards leave room, the strict way was taken: DER in only one form, and points of Ed25519 as well.
- OpenSSL rounds the size of an RSA key, so the test makes its own with 2049 and 2055 bits. With 2049, PSS doesn't use the first byte.
- Every piece lies right before locked memory in the test, so reading one byte too many would end it.

## Online, step 30: certificates

This decides whether the other side is who it says it is. Without it, everything before would only keep a secret with a stranger.

- Mozilla's list is part of the system, in the image that it starts from. The plan said "on the disk", and the disk for files was the other choice. But then a PC without one, or with an older one, would trust nobody.
- Of each authority, only the name and the key are there, not the whole certificate. That's 77 KB for 113 of them, all in readable text. curl's own version of the list has the same names and keys.
- The dates after which Mozilla doesn't trust an authority any more are used as well. Many programs leave them out.
- `authorities` is there so that people can see whom they trust.
- Every refusal has its own words. "Certificate error" helps nobody, and the tests can check that something was refused for the right reason.
- The list comes first when looking for a way. Servers often send one certificate more than needed for older devices, and that one sometimes leads to an authority that has run out.
- A way can have wrong turns, so `find_way` goes back if one ends. That could be used to keep it busy, so it checks at most 16 signatures.
- The field with one name in it is ignored, as browsers do. It never said if it's a name of a web server.
- Limits for names are checked for all names in a certificate. Limits for owners would need another comparison, so they lead to a refusal.
- One authority has a key with the curve P-521. Hardly anybody uses it, so it stays unknown for now.
- Mozilla allows one Turkish authority only for certain names, but that is written in Firefox itself and not in the list. So it isn't here.
- Next to the tests, 37 real servers were tried once, and OpenSSL agreed about every one, also about the 8 that have something wrong.

## Online, step 31: TLS 1.3

All parts from steps 26 to 30 come together here, but no command uses them before step 32.

- `tls.pwny` never waits, and doesn't know where its bytes come from. So the same code runs in the system, in a program, and in a test on Linux that is much faster than a virtual PC.
- What is wrong with a server is said in words, and each case has a test for these words and for the number that the server gets.
- There is no list of old versions that still work, so nobody can talk us into one.
- X25519 is the only shared secret on offer. All 28 servers with TLS 1.3 that I tried took it. ChaCha20 stands first because it's faster here, but one of them chose AES.
- The key of the server is copied out of its certificate. The bytes of the certificate are overwritten by the next message, and the first version still pointed there.
- Where a key changes, a record has to end. Otherwise, bytes from before the change could count as if they came after it.
- Without a goodbye, a connection that ends counts as cut off. Many programs let that pass, but then nobody notices that half a file is missing.
- OpenSSL is a good partner for a test, but it does nothing wrong. So there is a server in Python as well, which can replace any part of what it says.
- To test the tests, I put ten mistakes into the code. Two weren't noticed: a missing limit for long messages, and never changing our key. Both have a test now.

## Online, step 32: https

`get` and `speed` load `https://` pages, `nc --tls` talks to any port with TLS, and `tls HOST` shows who a server is.

- `wire.pwny` stands between the commands and TCP. With and without TLS it has the same functions, so `get` has no second way through its code. The browser can use it, too.
- There is no switch to trust a server anyway. Everybody would get used to it, and then the check is worth nothing. `tls` shows what is wrong instead.
- `tls` needs the certificates after the greeting, but later messages take their place in memory. So `tls.pwny` can keep a copy, and `tls` reads and checks that again.
- A certificate can contain any letters. With a new line in it, somebody could write "trusted" on our screen, so everything that isn't plain becomes a `?`.
- An address that leads from `https` to `http` is followed, as in other programs, but `get` says that this part isn't encrypted.
- A page without a length ends with the connection. With TLS, only the server's goodbye counts as that end, so nobody can cut a page short.
- The words behind `nc --tls` go out as one record. One for each word would show from outside how long they are.
- The kernel only trusts Mozilla's authorities, and there is no command to add one. The test builds a system of its own that trusts one more.
- Without `rdrand` and before enough keys were pressed, there is no connection, since its keys could be guessed.
- Next to the tests, I tried example.com, Wikipedia, GitHub, Google and Cloudflare once. In QEMU without KVM the greeting takes about a second there, nearly all of it for the signatures.

## Online, step 33: hard tests for TLS

Much of this was there since steps 30 to 32. This step looked for what was missing. It found no mistake in TLS itself, so only tests are new.

- Our own server is written by the same people as our side, so both could share a mistake. OpenSSL can't, but it only shows that both sides agree. RFC 8448 has a whole connection with all its secrets, and `trace.pwny` makes the same bytes.
- Of its connections, only the one in section 7 has a session number, which we always send and want back. The others can't be repeated with our code.
- We refuse the server of that connection for three reasons: it sends something that we never asked for, its certificate names no host, and its key is too short. The test checks the first two, and then goes around them, instead of a switch in `tls.pwny` that somebody could use by accident.
- Changing random bits had been tested, but not every byte, and not with OpenSSL. Now every byte of the greeting is wrong once, in both directions.
- Two of those bytes may be wrong: the last ones of the versions in front of records that aren't encrypted. TLS says to ignore them, and nothing depends on them.
- Forged certificates were tested alone, and now also as part of a connection and in the real system. The servers count how often somebody trusted them, and it has to be never.
- The `openssl` command is only needed for one thing that Python can't do: changing keys while a connection is open. It can also ask for a second hello, but then its server refuses the small record in front of our answer, also from OpenSSL's own client. So only our own server tests that.
- To test the tests, I put nine mistakes into the code, such as not looking at the signature or at half of the proof. All were noticed.

## Online, step 34: letters for the browser

The browser needs letters of different widths and sizes, bold, italic, and more than 256 of them. The command `fonts` shows them until there is a browser.

- Outlines instead of finished pictures. Web pages ask for any size, and one set of outlines takes less room than pictures in four or five sizes.
- The letters are from DejaVu, as the chess pieces are. Its license allows this if its notice stays with them, so that is in `glyphs.pwny`.
- About 3000 signs, not all of the 6000 in there. The bold and the equally wide faces only have what looks different in them. All of that is 590 KB, and the system's image is now 2.3 MB of 4 at most.
- Numbers in an outline are mostly small, so one letter of text is enough for them. As text, they can be in the source like everything else, and nothing has to be unpacked at the start.
- There are no numbers with a point in Pwny. Places are in 256ths of a dot, and the part of a dot that is covered is worked out exactly from that, not by looking at some places inside of it.
- Small letters are stretched to a whole number of dots. That is the only thing done for sharpness, and it is what makes text of 11 to 16 dots easy to read.
- Italic letters only lean. The real italic face of DejaVu Sans is made in the same way, so two more faces wouldn't be worth 300 KB.
- Drawing the first letter takes a while, and the same letter again only has to be copied. So the pictures are kept. Finding out which one was used last would be more work than drawing all again when the memory is full.
- `Picture` moved out of `paint.pwny` into a file of its own. A page will be a task one day, and it can't import the graphics card.
- FreeType can draw without its own changes for sharpness. In all 55,000 pictures that I compared, no dot differs by more than 31 of 255, and in half of them by at most 8. The rest is rounding: we round the outline, and FreeType the places.
- Not in here: moving pairs such as AV closer together, writing from right to left, and Chinese, Japanese and Korean, whose letters alone would be larger than the whole system.
- While testing this, two older tests failed once on a busy PC, and both were wrong themselves. One took a ticket of OpenSSL's server for its answer to a command, and now that server sends no tickets. The other expected a typed word to come back in one piece.

## Online, step 35: packed pages

Most servers send pages packed with gzip if they are asked to, and some do it without asking. `get` unpacks them now, and the browser will do it in the same way.

- `deflate.pwny` never waits and knows nothing about pages, like `http.pwny`. It can also read zlib, which only differs in what is around the data, because PNG pictures need that in step 40.
- It gives back what it unpacks in parts from its own window. The other way would be to fill memory of the caller, but then every caller would have to find out how much is enough, and nobody knows that before the end.
- There are two ways through a block. The slow one can stop after any bit, and the quick one only works while nothing can run out. The quick one gives back whole bytes that it didn't need, so the slow one never reads a byte too many. For PNG, what is behind the end belongs to somebody else.
- Incomplete codes are refused in the same cases as in zlib. That is stricter than needed, but it allows a much better test: for every damaged page, both have to say the same.
- The first version agreed with zlib in all cases. So I put 34 mistakes into it, to test the test. It missed 7 at first, such as 287 codes for letters, or a repeat with the longest possible codes. Each has a case of its own now, and all 34 are noticed.
- Without a length, a page that stops in the middle looked complete. If it's packed, `get` now notices.
- `speed URL` doesn't ask for gzip, since it would measure something else. For names with `.gz` at the end, `get` doesn't either: some servers say that such a file is a packed page, and unpacking it would save something else than its name says.
- Only gzip. Servers often mean two different things by `deflate`, and Brotli and Zstandard would need a lot more code, while every server that knows those also knows gzip.
- `serve` doesn't pack anything. That would be a program of its own, and the pages there are small.
- A page that unpacks for a long time counted as silence of the server, so `get` could have given up after 30 seconds. Now the time only counts while it waits.
- The system grew by 50 KB, and a PC with 14 MiB had too little left for the graphics card, so the test for a desktop without enough memory uses 16 MiB now.

## Online, step 36: HTML into a tree

`html.pwny` follows the standard step by step, and the command `html` shows the tree of a saved page.

- Being forgiving isn't enough. Pages are tested in other browsers, so the same mistake has to lead to the same tree. The standard says exactly which, so the functions have the same order and mostly the same steps as its text.
- The standard changes. By now, a `<select>` can have almost anything inside, and `<?name ...>` isn't a comment any more. I followed the text of 31 December 2026, and not an older library.
- Browsers share their tests, so I use them: 1955 pages with their trees. They are in the repository, unchanged and with their license. Left out are those that need scripts, and four about `<selectedcontent>`, which shows the chosen option again and isn't a part of reading the page.
- The first version had 6 of them wrong, from two mistakes: when `<frameset>` may still replace the page, and a 0 inside of a picture.
- About 80,000 random pages in Chromium showed no further mistake of ours. In less than 1 of 400, the trees differ, and there ours is what the standard says. Most of these have the character 0 or `&#0;`, and some have a `CDATA` part in a formula, a `<foreignObject>` outside of a picture, a tag after `<base>` in a template, or a `<form>` in a `<form>`.
- To test the tests, I put 410 mistakes into it. The shared tests notice most of them. For the others, 1497 random pages with Chromium's trees and 20 of our own are in the tests now. What is still missed changes nothing that anybody could see, as far as I looked.
- The names of elements are numbers, so comparing them is quick. SVG and MathML have their own range. A rule for a `<title>` then never works by accident on the one in a picture.
- The caller gives the memory, and a page that needs more is cut off. Small pages can ask for very large trees: `<font size=1></p>` again and again opens hundreds of elements each time. In a system with little memory, that has to end somewhere.
- The whole page has to be there first. Showing half of it while the rest arrives would be nicer on a slow line, but then every function would need to stop anywhere, as in `deflate.pwny`. Most pages arrive within a second.
- Pages in other encodings than UTF-8 aren't converted. Almost all are in UTF-8 today.
- `html` cuts long lines. It's for seeing how a page is built, and for finding mistakes in the next steps.
- `same_word` was in `records.pwny`, and moved to `bytes.pwny`, since this needs it, too.

## Online, step 37: CSS

`css.pwny` reads the sheets of a page, `style.pwny` gives each element its style, and the command `style` shows it. Nothing is drawn yet: that needs the layout of step 38.

- The tests that browsers share mostly need scripts. But Chromium can say what every property of every element is, so I compared that, for more than 10,000 random pages. At first 4 of 10 differed. In the last 700, one did: Chromium treats the old `display: -webkit-box` in a special way.
- The browser's own sheet is a file, `standard.css`. The standard has one, but pages are made for what browsers really do, so it follows Chromium where both differ. Every element and every kind of input is compared alone.
- Random pages find mistakes in what is there, but only real ones show what is missing. Ten of them led to `@property`, which every page made with Tailwind needs for its borders, `popover`, without which hidden menus would be open, `appearance`, `text-wrap: nowrap`, drawings with a width of `1em`, and the color of tables in old pages.
- On these ten pages, I looked at the differences that are left, though not at every single one. They come from what is left out on purpose, from pictures that weren't there, from scripts, and from other fonts. Hacker News has no difference at all.
- There are still no numbers with a point in Pwny, so values are in millionths. 13.3333 pixels times 1.2 times 2 should be 32, and was 31.9999. Borders need whole pixels, so they forgive that little.
- `display: grid` is a mistake on purpose. If it were known but not done, pages would rely on it and fall apart. Without it, they show what they have for older browsers.
- Chromium doesn't do all that the standard says. It knows neither `:lang("de")` nor `[type=a s]`, and after some mistakes in a page it forgets to look at `:only-child` again. We follow the standard there, and the random pages leave it out. `::before:hover` is the other way around: the standard allows it, Chromium refuses it, and so do we.
- Most elements look like another one. Sharing their styles makes Wikipedia's article about chess with its 12,000 elements fit into 5 MB, where the styles alone would need 9 MB.
- The worst mistake appeared with too little memory: a name with a backslash needs a copy, and without room for it, the same name was read again forever. Now the text ends there. Also, the room for the first styles is taken before anything else, so that even then there is a plain page.
- The test had a mistake like that, too. When the program ended early, Python waited forever for a thread that still wanted to send something.
- To test the tests, I put 17 mistakes into the code. Three weren't noticed, and have pages of their own now.
- Names are shared by the whole system, and seven were taken, such as `read_block`. Most new ones begin with `css_`.
- The system's image is 3.0 MB now, of 4 at most. It starts at 9 MiB, above the stack, so a PC with 12 MiB has no room for it anymore, and PwnSlopSy needs 14. Hardly anything was free with 12 before, either. The test with a small PC uses 14 now.

## Online, step 38: layout

`boxes.pwny` makes boxes from the elements and their styles, and `layout.pwny`, `lines.pwny`, `tables.pwny` and `flex.pwny` give them their places. The command `layout` shows where an element is. Nothing is drawn yet: that comes with the window, in step 39.

- Drawing is left out on purpose. Places are numbers, so they can be compared with Chromium exactly, and a picture can't. What step 39 draws is then known to be in the right place.
- Chromium gets a font for the comparison whose letters are exactly as wide as ours. Otherwise every line would end somewhere else, and nothing could be compared.
- The random pages have mistakes in them, floats in flexboxes, and tables in tables. About 9 of 10 are the same as in Chromium, down to a fraction of a dot. `random.txt` only has those where both agree, so it finds what gets worse. What still differs is in `docs/os.md`, or so rare that I didn't look into it.
- Of ten real pages, Hacker News has no difference at all. The others differ where pictures weren't there, or where they use `display: grid`, `transform` or other things that are missing. I looked at the largest differences, not at every one.
- The standard leaves the widths of columns in tables open, and old pages have rules that nobody wrote down. Both are found by asking Chromium about small pages, one question at a time.
- There are no boxes for lines, and none around words that stand beside a block. That saves memory, and everything that asks for the block around something has one answer.
- Three mistakes only showed because pages were laid out twice, with another width first. In one, a float moved down because a box in the same line counted its own lines with the same number. That was wrong the first time, too, but nobody had noticed.
- Flexboxes kept their lines on the stack, 29 KB for each. 400 of them in each other were more than the 8 MiB that there are, so the lines are in the memory of the page now.
- A box remembers its last answer. A flexbox asks each part at least twice, so without that, 30 of them in each other would mean a billion questions. At first it forgot too often: laying out GitHub's page for another width took more than a second, and now less than a tenth of one.
- To test the tests, I put mistakes into the code by chance. Most were noticed. For the others I added pages, and one of those showed a real mistake: tables ignored `min-height` if they had a height, and `max-height` always.
- Nine names were taken by other parts of the system, such as `Place` and `Table`. Ours changed.
- The image has 3.4 MB of 4 now. PwnSlopSy still starts with 14 MiB, but `style` and `layout` say there isn't enough memory then. 32 are enough for Hacker News.

## Online, step 39: the browser

`place_page.pwny`, `draw_page.pwny` and `draw_controls.pwny` draw a page, `load_page.pwny` gets it with its sheets, and `browser.pwny` is the window: address line, back, forward, reload, links, scrolling, search, and a lock that shows the certificates. `browse` opens it.

- The window types a command for everything that takes time, like all other windows. So the browser needed no task and no second way to wait, and the old page stays there until the new one is complete.
- Clicks are answered by the code that draws. A second way to find what is at a point would sooner or later disagree with the picture.
- The lock was wrong at first. An encrypted server could send the browser to a page without encryption, and the lock stayed closed, because the certificates of the first server were still there. A test found it. They are forgotten at every such step now, and the lock also looks at the address itself.
- There is no button to go on in spite of a bad certificate. Other browsers have one, and people click on it.
- Without `https://` in the address, it is tried with encryption. If that fails, the browser only offers a link for the other way. Changing by itself would help whoever blocks the encrypted connection.
- Backgrounds and borders could be compared with Chromium, in random pages without text. That found more than I had seen with my eyes: dark borders with a light side get lighter in Chromium, odd dots of a thick border belong to its outer half, and in round boxes with an odd width, a column in the middle was drawn twice. That can only be seen if the color lets something through.
- What still differs is in `docs/os.md`. Most of it is where borders of different kinds meet in tables. I didn't look into every one of those.
- Letters can't be compared that way, since the fonts are others. I looked at 15 pages beside Chromium's, and then kept sums of our pictures. Before that, half of the mistakes that I had put into the code by chance stayed unnoticed. Now it's 8 of 45, and most of those change nothing that can be seen.
- Damaged pages found a division by 0, in a box that was less than nothing wide.
- On Wikipedia, icons are black squares if `mask-image` is ignored. So that is a property now, and such a box stays empty until there are pictures.
- The dots of lists were 5 pixels too far left since step 38. Nobody could see it before they were drawn.
- The page is 970 dots wide, and the window can't be made larger. Most pages are fine with that.
- The image has 3.7 MB of 4 now. Pictures, in step 40, still fit, but the limit will have to go up soon.

## Online, step 40: pictures

`png.pwny`, `jpeg.pwny` and `gif.pwny` read pictures, `load_photos.pwny` gets those of a page, and `draw_photos.pwny` draws them. A bare program can have almost 32 MiB now, instead of 4.

- The limit is where the boot sector's counter of sectors ends. More would need more code in those 512 bytes, and PwnSlopSy has 3.9 MB. Large tables are also written to `nasm` in one line now. Without that, the test for the new limit would take 13 seconds just to compile.
- Nothing asks for memory while it reads a picture. Each reader says before how much it needs, so there is only one place where a lie about the size can do something, and that one has limits.
- JPEG leaves the last steps to whoever reads it, so programs differ by a few shades. I took the sums of libjpeg, which nearly everybody has. Now a test can ask for the same dots, and not for dots that are almost the same. All 1920 random ones that I tried are equal.
- The maker of the PNG and GIF tests knows all dots before it writes the file. So these tests need no other program that could be wrong.
- A page is shown before its pictures, and then they come one by one. To wait for all of them would have been easier, but Wikipedia's page about chess has 79, each with a connection of its own, and that takes up to half a minute.
- To lay out a page again, its boxes are simply made anew. That needs no second way to change boxes that are already there.
- `background-size` and `object-fit` came along. Without the first one, icons for sharp screens would be twice too large.
- Real pages found an older mistake: GitHub had no styles at all since step 39. Its sheets need more room than they got, and then every element lost everything, even what hides scripts. The room depends on the memory now.
- Most pictures that are still missing are SVG. Those are programs for drawing, and not dots, so they aren't part of this step.
- In step 39, GitHub's computers failed in a test that asked for a name that doesn't exist. Their name server answers that it has a problem. The system was right both times, so the test takes any reason now. The reasons themselves are tested with a name server of our own.
- Of 36 mistakes that I put into the readers by chance, the tests found 34. The other two change nothing.

## Online, step 41: forms and cookies

`forms.pwny` fills in and packs forms, `cookies.pwny` keeps cookies, and `use_forms.pwny` brings both into the window. Searching with DuckDuckGo works, and so does logging in.

- What somebody typed is kept beside the tree and not in it. The page's own text stays as it came, which *Reset* needs, and a page without forms costs nothing.
- Both parts know nothing of windows or connections. So I could give Chromium the same clicks and the same cookies, and compare what it sends. That found mistakes that no example of mine had, such as a cookie without a name but with `=` in it, or a field that is `required` but can't be changed.
- "Apart for each site" needs the public suffix list. Without it, `a.co.uk` could set cookies for `b.co.uk`. The list takes 164 KB of the image. It's sorted, so one name is found in about 14 steps.
- Pictures and sheets from other sites get no cookies, although the standard leaves that open. They are what people are followed with. A page that needs them will lack something.
- Cookies aren't stored on the disk. Step 42 brings a place for such things. Until then, a log-in ends with the PC.
- A form isn't sent again by going back or by a second try without the old page, and loading the page again needs two presses. I didn't want a window that asks yes or no, so the same key or click is the answer.
- Many menus on the web have no script and only a hidden box with `:checked`. So a tick can change the styles of the whole page, which is then laid out again. Only pages whose sheets look at it pay for that.
- `link_around` became `clickable_around`. So the code that says what is under a click still is in one place.
- Larger nodes made an old mistake in `html.pwny` visible: at the very end of its memory, a text could be written over its own node, since each was asked about alone. The test with too little memory found it.
- Web addresses lose their tabs and new lines now, instead of getting `%09` and `%0A`. That's what the standard for addresses in pages says. A line can still not be added to a question.
- QEMU can give a second address of its network to a small program (`tests/relay.py`). That way, one server in a test is two sites.

## Online, step 42: what the browser keeps

Bookmarks, a history, downloads, and a cache. `keeping.pwny` has the rules, `web_cache.pwny` the files, and `bookmarks.pwny` the two lists.

- Bookmarks and history are ordinary pages on the disk. So they needed no window of their own, no new kind of address, and no format that only we can read. The editor changes them, and a folder is shown as a page now, too, which gives a list of downloads for free.
- The cache is kept apart for each site. That costs a second copy of things that many sites share. But one cache for all lets every site find out where somebody has been, by the time that a picture takes.
- Files begin to be written as soon as the header is there, and not after everything is in memory. So they can be larger than the memory. They are saved without a question: without scripts, a page can't start that by itself, only a click can.
- Going back shows what was there, even if it isn't good any more, as the standard allows. That makes it quick, which people notice most.
- Wikipedia's pictures were asked about again on every visit at first. Its servers say that they have had a picture for days already, and my limit of one day for guesses counted from then. Now it counts from when we got it. The second visit needs 3 connections instead of about 80. It still takes 20 seconds in QEMU without KVM, because most of that is layout.
- Lines about keeping that are too long or make no sense mean that nothing is kept. Asking once too often does no harm.
- Cookies are still only in memory, although step 41 said that this step brings a place for them. They are often as good as a password, and the disk isn't encrypted. Whoever wants to stay logged in would have to decide that.
- An answer is written again when the server says that it hasn't changed, since files can't be changed in place. If it has to be asked about every time anyway, that isn't done.
- The test `browses` could fail if it stopped a page right after connecting, since the server then heard an empty question. It did so twice now, and the test accepts it.
- The image is a bit larger, so PwnSlopSy needs 15 MiB now, and not 14. With 16, the desktop said that there is no graphics card, when there was only no memory for it. A test noticed that, and the message is right again.

## Online, after step 42: nsa.gov

nsa.gov answered the browser with "Access Denied". Now it shows its page.

- The message names `http://nsa.gov/`, so it looked as if the browser had forgotten the encryption. It hadn't: only port 443 was used. The server writes that into its message in any case.
- The reason was the question. The browser used the one of `get`, with `Accept: */*`, no language and `Connection: close`. I tried the lines one by one, and the site wants to have a page asked for, a language, and `keep-alive`.
- The browser doesn't pretend to be another one. It says `PwnSlopSy/1.0`, which was enough. Sites that only let in the names they know will still refuse it.
- Every question still has a connection of its own. After `keep-alive`, hanging up is allowed at any time, and the browser does so when it has the whole answer.
- `get` still asks as before, so nsa.gov refuses it.
