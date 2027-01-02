# PWNY

A chess-themed systems language, its compiler, and eventually **PwnSlopSy**, an operating system
written in it.

**New here? Read [the manual](MANUALS/PwnSlopSy-Manual.pdf) (PDF).** It starts at the first program
and ends with a PC that runs nothing but your code.

Chess shapes how Pwny works, not just its keywords. A chessboard has 64 squares and a CPU word has
64 bits, so the language has a built-in `board` type: a set of squares stored in one word.

```
play factorial(white rook n) -> white rook {   // white rook: signed 64-bit
    check (n <= 1) { checkmate 1; }            // check: if, checkmate: return
    checkmate n * factorial(n - 1);
}
opening {                                      // the program starts here
    print_int(factorial(10));
    print("\n");
}
```

- **Pwny** is the language. Source files end in `.pwny`.
- **`pwnyc`** is the compiler, written in Rust with no dependencies. It generates its own x86-64
  assembly.

And `board` at work:

```
opening {
    board center = {d4, e4, d5, e5};
    board pawns = {e4, d2};
    check (e4 in center & pawns) { print("center held\n"); }
}
```

## Status

Steps 1 to 7 are done. `pwnyc` compiles programs with variables, math, conditions, loops,
functions, pointers, arrays, structs, strings and the built-in `board` type, and reports every
mistake it finds in one go. A complete chess move generator written in Pwny gets every published
count right. Programs can also start a PC by themselves, with no operating system. A manual explains
all of it. PwnSlopSy, the operating system, runs programs as chess pieces on a board and has
a shell to start and capture them. It keeps files on a disk of their own. It has a desktop with windows, a text editor and a chess game, for two players or against the computer, and a
network, with `ping` and names. It can also run other systems in virtual PCs,
unchanged and online: CATG64 and InvisOS at the same time, with their desktops, and itself. CATG64 can do the same for InvisOS and PwnSlopSy, and InvisOS for CATG64 and PwnSlopSy. Chapter 25 of the manual explains it and has the plan for the rest.

- [x] 1. Language spec and example programs
- [x] 2. Smallest program through every compiler stage
- [x] 3. Variables, math, `check`/else, loops, functions, basic printing
- [x] 4. Pointers, arrays, structs, strings, `board`
- [x] 5. Better error messages and a wider test suite
- [x] 6. Chess move generator in Pwny: 4,865,609 positions at depth 5 from the start
- [x] 7. Bare-metal mode: no runtime, inline assembly, hardware memory access
- [x] The manual: 37 chapters, with every program in it tested
- [x] 8. PwnSlopSy, the operating system: interrupts, memory, tasks, a shell and its first programs
  - [x] The move generator as a program, and a chess game for two players
- [x] 9. PwnSlopSy as a hypervisor that runs CATG64 and InvisOS (design in chapter 25 of the manual,
  all steps in [PLANHYPER.md](PLANHYPER.md))
  - [x] Proof: a guest that only does `hlt` runs, and the hypervisor reports why it stopped
  - [x] A guest prints through an imitated serial port
  - [x] Nested paging: a guest can't reach the hypervisor's memory
  - [x] In the language: programs in several files, and global variables
  - [x] The base of PwnSlopSy: crash screen, timer, keyboard, page allocator
  - [x] CATG64 starts as a guest
  - [x] InvisOS starts as a guest
  - [x] Both at once, with keys to switch between them
  - [x] Tasks and a shell for PwnSlopSy
- [x] 10. CATG64 as a hypervisor for InvisOS and PwnSlopSy, both at once (in the CATG64 project)
- [x] 11. InvisOS as a hypervisor for CATG64 and PwnSlopSy (in the InvisOS project)
  - [x] A device that runs guests, its driver, and `possess`, which imitates the PC
  - [x] Fast enough, measured
  - [x] An automatic test with CATG64, PwnSlopSy, and both together
- [x] 12. Networking for PwnSlopSy and its guests
  - [x] PwnSlopSy finds the network card, and receives frames
  - [x] An address by DHCP, `ping`, and names
  - [x] A network card for each guest, which reaches PwnSlopSy
  - [x] Guests reach each other, and the network outside
  - [x] CATG64 downloads a file as a guest
  - [x] InvisOS too, both at once
- [x] 13. A desktop for PwnSlopSy, in QEMU and VirtualBox
  - [x] PwnSlopSy starts in VirtualBox
  - [x] Drawing: rectangles, pictures and text
  - [x] A pointer, windows and a taskbar
  - [x] The shell in a window
  - [x] Programs with windows, and chess for two players
  - [x] A computer opponent for the chess game
  - [x] Virtual PCs in windows, in QEMU
- [x] 14. All nine at once: three PCs, each with one of the systems as the host of the other two
  - [x] In one network, in which they ping each other
- [ ] 15. PwnSlopSy online: files, TCP, network tools, TLS 1.3 and a web browser (all steps in [PLANNET.md](PLANNET.md))
  - [x] GitHub runs the tests on every push
  - [x] Disk images with programs of almost 32 MiB
  - [x] Memory for pieces of any size
  - [x] Every task has memory of its own, and only the system may touch the hardware
  - [x] The date, and random numbers that are good enough for keys
  - [x] Files and folders on a disk of their own, which a crash can't damage
  - [x] Commands for files: `ls`, `cd`, `cat`, `write`, `mkdir`, `cp`, `mv`, `rm`, `df` and `format`
  - [x] A window for files, and a small text editor
  - [x] Chess games can be saved and loaded
  - [x] TCP: connections to others, and `nc` to try them
  - [x] Connections find out how much a line can take, and fill several gaps at once
  - [x] IP packets in several parts, and complaints from routers
  - [x] Others can connect to PwnSlopSy, and a flood of callers doesn't stop it
  - [x] Programs can use connections: `web`, a small web server, and `fetch`
  - [x] Names are remembered, and work with several servers, aliases and long answers
  - [x] 10 MB arrive undamaged through a line that loses, doubles, damages and mixes up frames
  - [x] `get URL` shows a page from a web server, or saves it
  - [x] `nc` passes on what you type, and files, in both directions
  - [x] `trace` shows the routers on the way, and `ping` counts, with any size
  - [x] `dig` shows records of any kind about a name, and `whois` to whom it belongs
  - [x] `sniff` shows every frame that passes by, with filters, and saves them for Wireshark
  - [x] `scan` shows which computers are in your network, and which of their ports are open
  - [x] `connections`, `arp` and `route` show what PwnSlopSy knows about the network, and `speed` measures a line
  - [x] `serve FOLDER` is a small web server that shows a folder to every browser in the network
  - [x] The Network window shows connections and every frame that passes by, and has buttons for the tools
  - [x] SHA-256, SHA-384, HMAC and HKDF in `os/crypto`, the first part of TLS 1.3
  - [x] ChaCha20-Poly1305 and AES-128-GCM, which encrypt data and show if anybody changed it
  - [x] X25519, with which two sides agree on a secret while others listen. A test shows that its time doesn't depend on the key
  - [x] Checking signatures: ECDSA with P-256 and P-384, RSA with PKCS#1 and PSS, and Ed25519
  - [x] Certificates: who signed them, for which names, until when and what for. Mozilla's list of authorities is part of the system, and `authorities` shows it
  - [x] The TLS 1.3 connection itself: the greeting, encrypted data, new keys and a proper end. Older versions are refused with a clear message
  - [x] `get https://`, `speed https://`, `nc --tls`, and `tls HOST`, which shows the certificates and settings of a server
  - [x] Hard tests for TLS: a published connection byte for byte, OpenSSL, forged certificates, and somebody in the middle who changes every byte once
  - [x] Proportional letters of any size, bold and italic, with about 3000 signs of Unicode. `fonts` shows them, or a file with them
  - [x] Pages packed with gzip, which most servers send. `get` unpacks them, so they arrive several times faster
  - [x] HTML is read into a tree, with every mistake understood as in other browsers. `html` shows the tree of a saved page
  - [x] CSS says how each element looks, compared with Chromium on thousands of pages. `style` shows that for a saved page
  - [x] Layout: blocks, lines, floats, lists, tables and flexboxes get their places, compared with Chromium. `layout` shows where something is
  - [x] The browser's window, with an address line, back and forward, links, search, and a lock that shows the certificates. `browse` opens it
  - [x] Pictures in the browser: PNG, JPEG and GIF, in any size and behind other things. Damaged ones do no harm
  - [x] Forms in the browser, so you can search and log in. Cookies go only to the site they came from, and `cookies` lists them
  - [x] Bookmarks, a history, and downloads in the browser. What is still good comes from the disk, without asking the server again

## Quick start

You need x86-64 Linux (any CPU from about 2009 on), Rust 1.82 or newer, `nasm`, and `ld` (from binutils).
Starting bare-metal programs needs `qemu-system-x86_64`. PwnSlopSy needs a PC with at least 15 MiB of memory. The tests need that, Python 3 and the `openssl` command, and test VirtualBox
if it is installed.

```
cargo run -- examples/01_mate.pwny -o mate
./mate; echo $?        # 42
cargo test                 # everything
cargo test --test compile  # or one part: compile, bare, os, desktop, network, line, tcp, names,
                           # records, frames, http, html, css, guests, files, virtualbox, fuzz or manual
```

For the 1337 demo, a Mandelbrot set drawn with whole numbers only:

```
cargo run -- examples/11_1337.pwny -o leet
./leet
```

For eight queens, solved with `board`:

```
cargo run -- examples/12_queens.pwny -o queens
./queens
```

For the chess move generator, which checks itself against published counts:

```
cargo run -- examples/13_perft.pwny -o perft
./perft
```

It ends with `start, depth 5: 4865609`: every possible way to play the first five moves (counting
each side's move as one). All the counts together take about a second.

## Without an operating system

This draws a chessboard on a PC that has nothing on it but Pwny:

```
cargo run -- --bare examples/14_bare.pwny -o board.img
qemu-system-x86_64 -cpu max -drive format=raw,file=board.img
```

The move generator works this way too, unchanged. It prints to the serial port:

```
cargo run -- --bare examples/13_perft.pwny -o perft.img
qemu-system-x86_64 -cpu max -drive format=raw,file=perft.img -display none -serial stdio
```

Press Ctrl+C to stop it.

This one is the smallest possible hypervisor. It uses AMD-V to run a virtual PC inside the virtual PC,
and prints `the guest stopped: exit 0x78, hlt at 0x0`:

```
cargo run -- --bare examples/15_hlt_guest.pwny -o guest.img
qemu-system-x86_64 -cpu max -drive format=raw,file=guest.img -display none -serial stdio
```

In the next one, the virtual PC prints two lines to a serial port that the hypervisor imitates:

```
cargo run -- --bare examples/16_serial_guest.pwny -o serial.img
qemu-system-x86_64 -cpu max -drive format=raw,file=serial.img -display none -serial stdio
```

And this one tries to overwrite the hypervisor, which stops it:

```
cargo run -- --bare examples/17_locked_guest.pwny -o locked.img
qemu-system-x86_64 -cpu max -drive format=raw,file=locked.img -display none -serial stdio
```

QEMU imitates AMD-V there, which works on any PC. On an AMD PC with nested virtualization turned on,
`-enable-kvm -cpu host` instead of `-cpu max` uses the real one.

All of this has only been tried on a virtual PC so far, not a real one.

## PwnSlopSy

```
cargo run -- --bare os/pwnslopsy.pwny -o pwnslopsy.img
qemu-system-x86_64 -cpu max -m 256M -drive format=raw,file=pwnslopsy.img -serial stdio
```

It starts with a desktop. Type `help` in its terminal, or in the one where you started QEMU. `programs` lists what you can start, for example `start tour`,
`board` shows it as a piece on its square, and `net` shows its place in the network. [docs/os.md](docs/os.md) explains how it works.

The buttons at the bottom of the desktop open windows: the terminal, the tasks as pieces on a board, a chess game,
the memory, the network, the files and a page of help. Click into QEMU's window to use the mouse there, and
press Ctrl+Alt+G to get it back. `text` leads to a plain text screen and `desktop` back. With a graphics card
that PwnSlopSy doesn't know, or with less than about 32 MiB, it starts with text.

`Network` has four views: an overview with a graph, all connections, the traffic with every frame that passes by, and the output of the tools. Write a name or an address into `Host`,
or click on a line in a list to take the address from there. The buttons below type commands such as `ping`, `trace` or `scan` for that host, and Enter means `Ping`. `Computers` finds
everybody in your network, and `Cards` shows which of them we know. `Stop` ends a command, as Escape does. In the traffic, `Hold` makes the list stand still, so you can read it. If too much passes by, only
some frames are shown and the others are counted.

To play chess against the computer, open `Chess` and click on `Two players`. Then you are White, and after another click
Black. The button next to it sets how well it plays: Easy, Medium or Hard, which thinks for up to 5 seconds. Add `-enable-kvm -cpu host`
instead of `-cpu max` to QEMU's command, and it sees further ahead in that time.

With a disk for files (see below), `Save` keeps the game in the folder `/chess`, and `Load` shows all saved ones. A game is a text file with moves such as `e2e4`,
so you can also write one yourself. If a move in it isn't allowed, the game isn't loaded.

QEMU gives the PC a network card without being asked, and through it an address. `ping 10.0.2.2` asks QEMU
itself, `ping example.com` somebody far away, and `host example.com` only looks for the address. Linux has to
allow QEMU to ping: `cat /proc/sys/net/ipv4/ping_group_range` should show a range with your group in it.
If a router can't pass something on, `ping`, `host` and `nc` say which one and why.

`ping example.com 10 1000` asks 10 times with 1000 bytes each. At the end, `ping` says how many answers were lost and how long they took. `trace example.com` lists the routers on the
way there, with three times for each. Escape ends both. This also works through QEMU's own network, which is the first step then.

`host example.com` finds the address of a name. Names are remembered for as long as their servers allow, and `host` alone shows them.

`dig` shows everything that a server says about a name, and `whois` asks to whom a name or an address belongs:

```
dig example.com mx
dig 1.1.1.1
dig example.com txt @8.8.8.8
whois example.com
whois 1.1.1.1
```

Without a kind, `dig` asks for the address of a name, or for the name of an address. After `@` comes the server to ask. It knows 26 kinds of records by name, also those of DNSSEC, and any other as `type1234`.
`whois` begins at `whois.iana.org` and goes on to where it is sent. With `@SERVER` it asks only that one.

`sniff` shows every frame that passes by, also those of guests, until you press Escape:

```
sniff
sniff tcp port 80 or dns
sniff not arp while get example.com
sniff host 10.0.2.2 > trace.pcap
```

A filter is made of `arp`, `ip`, `ip6`, `icmp`, `tcp`, `udp`, `dns`, `dhcp`, `host NAME`, `from NAME`, `to NAME` and `port NUMBER`. All of them have to be right.
`not` turns the next one around, and `or` begins another group. `while` runs a command, and then shows what was sent meanwhile. `> FILE` saves the frames for Wireshark,
and `python3 os/files.py get DISK /trace.pcap trace.pcap` brings the file to your PC.
In front of the filter, `--bytes` also shows all bytes, `--count 10` ends after 10 frames, and `--others` also hears frames that are for other computers, as far as they reach the card.

`scan` shows which computers are in your network, and which ports of a computer are open:

```
scan
scan 10.0.2.0/28
scan 10.0.2.2
scan 10.0.2.2 22,80,8000-8100
scan --speed 50 10.0.2.2 all
```

Without ports, it asks for 41 that are often used. What it says about an open port is only what usually listens there. A closed port says so, a blocked one is refused by somebody on the way,
and a silent one says nothing. `scan` asks 200 times a second, or as often as `--speed` says, up to 1000. If a computer isn't in your network, `scan` asks you first whether you are allowed
to do that, and then never sends more than 20 questions a second. Only scan what belongs to you, or where you were allowed to. Escape ends it, and shows what was found until then.

These show what PwnSlopSy knows about the network right now:

| Command | What it shows |
|---|---|
| `authorities`, `authorities isrg` | who may sign the certificates of web servers, from Mozilla's list |
| `connections` | which ports listen and for whom, and every connection with its state and how many bytes went each way |
| `arp` | which card belongs to which address nearby, and when it last told us. It says if a card has changed, or has several addresses |
| `arp 10.0.2.2` | the same for one computer, which is asked again |
| `arp --forget` | nothing, but all cards are forgotten |
| `route`, `route example.com` | which way messages take: directly, or through the gateway |

`speed` measures how much a line can take. With the address of a page, it loads that and throws it away. Take a large one, of which it loads up to 10 seconds:

```
speed http://example.com/large.iso
```

Between two PwnSlopSys, it measures both directions for 5 seconds each, and how long an answer takes. Start `speed --listen` on one of them, and `speed 10.0.0.7` with its address
on the other. This uses port 1337, or the one that you write behind it on both sides. Escape ends it. While it listens, everybody who can reach that port can use your line, one after the other.

`get URL` shows a page from a web server. With a disk for files (see below), a second word saves it, as a file with that name or in that folder:

```
get example.com
get http://example.com/index.html page.html
get http://example.com/index.html /docs
```

It follows up to 10 redirects, and a page that doesn't arrive completely is never saved. A file that has the name already is replaced. Escape stops it.

Most servers can pack a page with gzip, and `get` unpacks it on the way. For a saved page, it then says how much was on the line:

```
/chess: 1528154 bytes in 489 ms, packed 220421
```

If the packed page is damaged or incomplete, nothing is saved. A file whose name ends in `.gz` or `.tgz` stays packed, and there is no command to unpack it yet.

`html` shows how a saved page is built, as a browser understands it. It adds what whoever wrote the page left out, and moves what is in a wrong place:

```
get example.com page
html page
```

Long lines are cut off, and Escape stops it. Pages can have up to 16 MiB, and have to be in UTF-8. The browser sees a page in the same way.

`style` shows how an element of a saved page should look, from everything that its sheets (CSS) say. Behind the page comes a selector, as in a sheet:

```
style page h1
style page .menu a
style page "ul > li:first-child"
```

It shows the first element that fits, with everything that isn't as usual, and says how many others fit. Sheets that the page only links to have to lie where the link says, seen from the
page, for example in the same folder. Otherwise it says how many are missing. The window counts as 1024 x 768 dots. Not everything works yet: `display: grid`, `@container` and `color-mix()` are ignored.

`layout` shows where such an element is on the page, and how large, in dots:

```
layout page h1
layout page "table td"
```

The page is as wide as the screen. Blocks, lines, lists, tables, flexboxes and what floats at the side are where other browsers have them. `layout` doesn't load pictures,
so they are only as large as the page says, and `display: grid` and `transform` are ignored.

`browse` opens the browser, a window of the desktop:

```
browse example.com
browse /docs/page.html
```

The first one is a page from the web, and the second one a file on the disk. An address that begins with neither `http://` nor `https://` is asked for with encryption. If that isn't possible,
the browser says so, and a link tries it without. Servers get to know that it is `PwnSlopSy/1.0` and prefers English. In the window, Ctrl+L is for the address, Ctrl+F for searching in the page, Ctrl+R loads it again, and Backspace leads back. Arrows, Page Up,
Page Down, Space and the wheel scroll, and Escape stops a page that is still coming. Below the page is where the link at the pointer leads. Until the next page is there, the old one stays.

The lock is closed and green if the page is encrypted and the server has proven who it is. Click on it to see the certificates. A server that can't prove it gets no question, and there is no way
around that. Sheets without encryption aren't loaded into an encrypted page.

A page is there before its pictures: PNG, JPEG, and the first picture of a GIF. They come one after the other, and what you read stays where it is. If one is missing or damaged, its words stand there.
`browse /docs/photo.jpg` shows a picture by itself, and `browse /docs` what is in a folder. Encrypted pages ask for all of them with encryption.

Fields, boxes, lists and buttons work with the mouse and the keys: Tab goes to the next one, Space ticks or presses, arrows choose, and Enter sends. No form is sent twice before you have asked for it
twice, and the same goes for a form that would leave an encrypted page without encryption. Below a field for a password, a warning says if others could read it.

Sites can leave cookies here, which is how they know that you have logged in. Each site gets only its own, its pictures and sheets from other sites get none, and all of them are gone when the PC is off:

```
cookies
cookies forget example.com
cookies forget
```

The first command shows the names, but not what is in them, since that can be as good as a password. A click on the lock also says how many cookies a site has, with a button to forget them.

If there is a disk for files, the browser remembers more:

- The star, or Ctrl+D, makes a page a bookmark, or takes the bookmark away. The button beside it, or Ctrl+B, shows all of them, with links to the history and the downloads.
- Files that can't be shown, such as ZIP or PDF, go to `/downloads`. Each gets a name that isn't there yet, so nothing is ever replaced. Ctrl+S saves the page or picture that you see. Files can be as large as the disk has room.
- Pages, sheets and pictures are kept for as long as the server allows. Then the browser only asks whether they have changed. Ctrl+R asks about all of them. Going back mostly needs no connection at all.

```
bookmarks
history
history forget
cache
cache forget
```

`history` has the last 500 pages. Both lists are pages in `/browser`, so `browse /browser/history.html` shows them, and you can change your bookmarks with `edit`. What a site has made the browser get is kept apart from
all other sites, so none of them can find out where you have been. The cache takes an eighth of the disk at most, and 64 MiB. Nothing of this is encrypted: whoever has the disk can read it. `help browser` lists all commands and keys.

What's missing: SVG and WebP pictures, sending files, choosing colors and dates, scripts, and cookies that stay when the PC is off. Pages that need scripts show little or nothing. The browser only writes to `/browser` and `/downloads`, and no page from the
web can open a file. It needs at least 40 MiB of memory for small pages, and 128 MiB are enough for Wikipedia.

With `https://`, the page is encrypted, and the server has to prove who it is. If it can't, `get` says why and asks for nothing. `tls` shows more about a server:

```
get https://example.com/
tls example.com
tls 10.0.0.7 8443
```

It lists the certificates with their names, dates and keys, how both sides encrypt, and because of whom the server is trusted, or why not. Only TLS 1.3 works, so some older servers are refused.
A wrong clock in your PC also makes certificates look too old or too new: `date` shows it. Nobody with experience has checked this code, so don't use it for real secrets.

`serve FOLDER` is the other side of that. It shows a folder from the disk for files to web browsers, and to `get` on another PwnSlopSy:

```
serve /pages
serve /pages 8000
```

Its port is 80, or the one that you write behind the folder. If a folder has an `index.html`, that is shown, and otherwise a list of what is in it. 24 visitors can be served at once, and each
question appears as a line with the address, the status and the path. Everybody who can reach this PC can read everything in that folder, but nothing outside of it, and nobody can change
anything. What is sent isn't encrypted. The desktop goes on while it runs, and Escape ends it. In QEMU, it needs a door as for `nc --listen` below, and the disk:

```
qemu-system-x86_64 -cpu max -m 256M -serial stdio -nic user,model=e1000,hostfwd=tcp:127.0.0.1:8080-:80 \
    -drive format=raw,file=pwnslopsy.img -drive format=raw,index=2,file=files.img
```

Then `serve /` shows the whole disk at `http://localhost:8080`.

`nc HOST PORT WORDS` connects to a port, sends the words, and shows what comes back. In the words, `\n` starts a new line. This asks for a web page by hand:

```
nc example.com 80 GET / HTTP/1.0\nHost: example.com\n
```

Without words, `nc HOST PORT` sends each line that you type. Ctrl+D ends what you send, and Escape ends the connection.
`nc --hash` shows only how much came, how fast, and its SHA-256. `nc --tls` encrypts, as `https` does, and only talks to servers that can prove who they are. `help network` lists these commands.

With a disk for files, `< FILE` at the end sends a file, and `> FILE` saves what comes. There has to be a space around the arrows, and a file that has the name already is replaced:

```
nc 10.0.2.2 9000 < note.txt
nc 10.0.2.2 9000 > answer.txt
nc --listen 80 > visitor.txt
```

If the connection breaks, or you press Ctrl+C, nothing is saved. Escape saves what has come so far, since some servers never end a connection. If you stop while a file is being sent, the
other side hears that the connection broke.

`nc --listen PORT WORDS` waits for others instead. Everybody who connects gets the words, or without words what you type, and you see what they say. With a file, it only waits for one caller. For QEMU, add a door through which this PC can
come in, here from its port 8080 to PwnSlopSy's port 80, and open `http://localhost:8080` in your browser:

```
qemu-system-x86_64 -drive format=raw,file=pwnslopsy.img -nic user,model=e1000,hostfwd=tcp:127.0.0.1:8080-:80
nc --listen 80 HTTP/1.0 200 OK\n\nHello from a chess board
```

`start web 80` is a real web server for the same door. It runs next to everything else, can answer 16 at once, and gives any number of bytes at `/bytes/1000000`. `start fetch 10.0.2.15 80 /`
gets a page, here from PwnSlopSy itself, and shows its length and SHA-256.

### Files

PwnSlopSy keeps files on a second disk. `os/files.py` makes one, here with 64 MiB. If you name a folder after the size, everything
in it is copied to the disk:

```
python3 os/files.py make files.img 64
qemu-system-x86_64 -cpu max -m 256M -serial stdio \
    -drive format=raw,file=pwnslopsy.img -drive format=raw,index=2,file=files.img
```

It says `Files: 63 of 64 MiB free` while it starts. These commands use the files, and `help files` lists them:

| Command | What it does |
|---|---|
| `ls`, `ls docs` | shows what is in a folder |
| `cd docs`, `cd ..` | goes to another folder, which the prompt then shows |
| `cat note.txt` | shows a file |
| `html page` | shows how a saved web page is built |
| `style page h1` | shows how the first `<h1>` of a saved page should look |
| `layout page h1` | shows where the first `<h1>` of a saved page is, and how large |
| `edit note.txt` | opens a file in the editor, or a new one |
| `write note.txt some words` | makes a file with one line |
| `mkdir docs` | makes a folder |
| `cp note.txt docs`, `cp -r docs copy` | copies a file, or a folder with everything in it |
| `mv note.txt docs` | moves something, or gives it another name |
| `rm note.txt`, `rm -r docs` | removes a file, or a folder with everything in it |
| `df` | says how much room is left |
| `format`, `format 3` | lists the disks, or makes a blank one ready for files |

A name with spaces needs quotes. `cp`, `mv` and `write` replace a file that has the name already. `format` refuses a disk with something on it, unless
you add `erase`, and never touches the disks of PwnSlopSy itself and of the virtual PCs.

On the desktop, `Files` shows the same in a window. Click on a name to choose it, and again to open it. The buttons below make, rename, copy and remove, and
type the commands for that in the terminal. The mouse wheel and the arrow keys work, too. A file opens in the editor, which has room for texts of up to 256 KiB.
Ctrl+S saves. If you close the editor's window, the text is still there when you open it again, and changes are only given up after a question.

`fonts note.txt` shows a text with proportional letters, and `fonts` alone shows examples. The buttons, or the keys `+`, `-`, `b`, `i` and `f`, change
the size and make the letters bold, italic or equally wide. Texts are in UTF-8. There are about 3000 signs: Latin letters with all accents, Greek,
Cyrillic, and symbols. Others, such as Chinese, Arabic or Hebrew letters, appear as boxes. File names and what you type are still limited to ASCII.
The letters come from the DejaVu fonts, whose notice is in `os/glyphs.pwny`. `os/suffixes.pwny` is made from the public suffix list, and is under the Mozilla Public License 2.0, as that list is.

With the PC off, `python3 os/files.py list files.img` shows what is on the disk, `get files.img / FOLDER` copies everything from it,
and `check` looks for mistakes.

### In VirtualBox

This makes a PC named PwnSlopSy in VirtualBox, with the right settings, and starts it:

```
python3 os/virtualbox.py pwnslopsy.img
VBoxManage startvm PwnSlopSy
```

After building a new image, turn the PC off and run the first line again: the same PC gets the new disk. PCs that
it didn't make are never changed. It also has a disk of 64 MiB for files, which stays when the image is new. This was tried with VirtualBox 7.2.

Everything works there except virtual PCs inside PwnSlopSy. VirtualBox doesn't give its PCs nested paging, even
if nested AMD-V is turned on, so those need QEMU.

### Virtual PCs

It can run other systems, each in a virtual PC. This needs an AMD processor and Linux with KVM.
`os/pack.py` puts their disks together, with a name and the memory in MiB for each. Here PwnSlopSy is
its own guest:

```
python3 os/pack.py guests.img inner:64=pwnslopsy.img
qemu-system-x86_64 -enable-kvm -cpu host -m 2G -serial stdio \
    -drive format=raw,file=pwnslopsy.img -drive format=raw,file=guests.img
```

Type `start inner`. The guest gets a window on the desktop, and `Guests` at the bottom lists all of them. Keys go to
the window in front. A click on the guest's screen gives it the mouse, and Alt+F1 brings that back. Alt+F2 gives
the guest the whole screen, and from the text screen it always has that.

The guest has a network card of its own and gets its own address, so `net` and `ping` work in
both, also to each other. Alt+F1 leads back to the outer one, and Alt+F2 to the guest. In the terminal, Ctrl+]
leads back.

CATG64 and InvisOS need no changes for this. With the images that their own projects make, both fit in one
`guests.img`:

```
python3 os/pack.py guests.img catg64:512=os.img,apps.img invisos:128=invisos.img.boot,invisos.img
```

Start it with the command above. `Guests` starts both, each in a window, and Alt with F1, F2 and F3 switches
between the desktop and the whole screen for one of them. CATG64 has a network without any setup: try `ping example.com` or `wget https://example.com/ -`
in it. In InvisOS, `ping`, `lookup` and `get` do the same. If
`guests.img` has them, `cargo test --test guests` tests them too. While a PC is using `guests.img`, name
a copy: `PWNY_GUESTS=/path/to/copy.img cargo test --test guests`. A guest
writes to the copy in `guests.img`, never to the original.

CATG64 can be the host instead:

```
python3 os/pack.py guests.img pwnslopsy:128=pwnslopsy.img invisos:128=invisos.img.boot,invisos.img
qemu-system-x86_64 -enable-kvm -cpu host -m 2G -serial stdio \
    -drive format=raw,file=os.img,index=0 -drive format=raw,file=guests.img,index=2
```

There, type `vm start pwnslopsy` and `vm start invisos`. The keys are the same.

All nine at once, three PCs in which each system is the host of the other two, need the folders of the other two
projects, each on its branch `main`, and 6 GB of free memory:

```
python3 os/nine.py ../CATG64 ../InvisOS
```

It makes its own images in `nine/`, opens three windows and starts all guests by itself in about 10 seconds. Alt+F1 shows
the host, and Alt+F2 and Alt+F3 its guests; in InvisOS as the host, `show catg64` does it at the prompt. Root's password
in InvisOS is `rootpass`. Ctrl+C in the terminal ends everything. The serial logs are `nine/a/serial.log`, and so on for `b` and `c`.

All nine are in one network and get their addresses from QEMU. `net` shows a system's address in PwnSlopSy and InvisOS, and
CATG64 says its own at its first `ping`. In InvisOS as the host, type `run net` and `run ping 10.0.2.16`, since `possess` has the
prompt. Only CATG64 as the host can't ping its own two guests, because they wait while its command runs.

With `--test 10` there are no windows: it asks all nine for an answer again and again for 10 minutes, and lets each ping
the others before and after that.
PwnSlopSy as the host shows its desktop once its guests have started. `Guests` there opens their windows.

## Using `pwnyc`

```
pwnyc FILE.pwny [-o OUTPUT] [-S] [--bare | --task]
```

- `-o OUTPUT` sets where the result goes. The default is the source name without `.pwny`.
- `-S` writes assembly (`FILE.asm`) instead of a program.
- `--bare` makes a disk image (`FILE.img`) that starts a PC without an operating system.
- `--task` makes a program for PwnSlopSy (`FILE.task`). `import "file.pwny" to NAME;` puts one into another program.

Messages use chess annotations: `??` blunder is an error, `?!` dubious is a warning, and `!`
suggests a fix. All blunders are reported together:

```
?? blunder: no variable named `totl`
 --> game.pwny:3:12
3 |     check (totl > 3) { print("x"); }
  |            ^^^^
  ! did you mean `total`?

?? blunder: no function named `prnt`
 --> game.pwny:4:5
4 |     prnt("big");
  |     ^^^^
  ! did you mean `print`?

2 blunders, nothing was built
```

Messages are in color in a terminal. Set `NO_COLOR` to turn that off.

## Examples

All 18 programs in `examples/` compile and run. They start with the smallest program and add one
idea at a time; `11_1337.pwny`, `12_queens.pwny` and
`13_perft.pwny` are bigger demos, and `18_two_files.pwny` imports a file from `examples/lib/`. `14_bare.pwny`,
`15_hlt_guest.pwny`, `16_serial_guest.pwny` and `17_locked_guest.pwny` only work with `--bare`.

## Tests

`cargo test` runs everything. What a PC can't do is skipped, and says so with `cargo test -- --nocapture`: guests need an AMD processor
with nested virtualization, and one test needs VirtualBox. GitHub runs the rest on every push, as described in
[tests.yml](.github/workflows/tests.yml).

## Documentation

- [The manual](MANUALS/PwnSlopSy-Manual.pdf): learn Pwny, and look up every word and message.
  [How it's built](MANUALS/README.md)
- [Language spec](docs/spec.md): what Pwny means, with working parts marked
- [Compiler guide](docs/compiler.md): how `pwnyc` is built and how to extend it
- [PwnSlopSy guide](docs/os.md): the files of the operating system and how they work
- [Hypervisor contract](docs/hypervisor.md): what a virtual PC can expect from its host, so far
- [Project log](docs/log.md): what each step added and why
