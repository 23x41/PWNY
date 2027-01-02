# About this manual

This is @@EDITION@@, from @@DATE@@, for `pwnyc` @@VERSION@@.

## How it's made

The text is in `MANUALS/src` in the project. One command turns it into this PDF:

```sh norun
$ python3 MANUALS/build.py
```

Before it writes a single page, the build compiles every program, runs it and takes its real output. The boards are drawn from bits that a Pwny program worked out, and the pictures of the screen come from a virtual PC. If a program doesn't do what its text says, there's no PDF. GitHub checks the same on every push.

The knight on the cover is made of the source code of the move generator.

## Found a mistake?

Please report it at `https://github.com/23x41/PWNY/issues`. The page number and a few words are enough.

## Changes

| Edition | Date | What's new |
|---|---|---|
| 1 | December 2026 | The first edition: the language, the compiler, bare metal, and the plan for PwnSlopSy |
| 2 | December 2026 | The plan for PwnSlopSy also has a later step: a hypervisor for CATG64 and InvisOS |
| 3 | December 2026 | The first step of the hypervisor works: it runs a virtual PC that only halts ({ref:pwnslopsy}) |
| 4 | December 2026 | The second step works too: a virtual PC prints through an imitated serial port |
| 5 | December 2026 | The third step: a virtual PC has memory of its own and can't reach the hypervisor |
| 6 | December 2026 | Programs in several files with `import`, and global variables ({ref:variables}) |
| 7 | December 2026 | The first parts of PwnSlopSy: a prompt, crash screen, timer, keyboard and memory ({ref:pwnslopsy}) |
| 8 | December 2026 | PwnSlopSy runs other systems in virtual PCs: itself and CATG64 ({ref:pwnslopsy}) |
| 9 | December 2026 | InvisOS runs in PwnSlopSy too, both at once, with graphics and a mouse ({ref:pwnslopsy}) |
| 10 | December 2026 | PwnSlopSy has tasks, programs and a full shell ({ref:pwnslopsy}). `resigned` for bare metal ({ref:hardware}) |
| 11 | December 2026 | PwnSlopSy also runs as a guest of CATG64, next to InvisOS ({ref:pwnslopsy}) |
| 12 | December 2026 | PwnSlopSy finds its network card ({ref:pwnslopsy}) |
| 13 | December 2026 | PwnSlopSy gets an address from the network, and has `ping` and `host` ({ref:pwnslopsy}) |
| 14 | December 2026 | Every virtual PC in PwnSlopSy has a network card ({ref:pwnslopsy}) |
| 15 | December 2026 | Virtual PCs reach each other and the network outside ({ref:pwnslopsy}) |
| 16 | December 2026 | CATG64 is online in PwnSlopSy, and downloads web pages ({ref:pwnslopsy}) |
| 17 | December 2026 | InvisOS is online too, at the same time ({ref:pwnslopsy}) |
| 18 | December 2026 | PwnSlopSy starts in VirtualBox ({ref:pwnslopsy}) |
| 19 | December 2026 | PwnSlopSy draws the background of a desktop ({ref:pwnslopsy}) |
| 20 | December 2026 | The desktop has windows, a taskbar and a pointer ({ref:pwnslopsy}) |
| 21 | December 2026 | The shell runs in a window of the desktop ({ref:pwnslopsy}) |
| 22 | December 2026 | PwnSlopSy starts with its desktop, and has a chess game for two players ({ref:pwnslopsy}) |
| 23 | December 2026 | Virtual PCs have windows on the desktop ({ref:pwnslopsy}) |
| 24 | December 2026 | InvisOS runs CATG64 and PwnSlopSy ({ref:pwnslopsy}) |
| 25 | December 2026 | InvisOS as a host is tested with both ({ref:pwnslopsy}) |
| 26 | December 2026 | One command starts nine systems at once ({ref:pwnslopsy}) |
| 27 | December 2026 | The nine systems are in one network ({ref:pwnslopsy}) |
| 28 | December 2026 | A computer opponent for the chess game ({ref:pwnslopsy}) |
| 29 | December 2026 | GitHub tests every program in this manual on every push |
| 30 | December 2026 | A program for a bare PC can have 4 MiB ({ref:bare}) |
| 31 | December 2026 | PwnSlopSy hands out memory in pieces of any size ({ref:pwnslopsy}) |
| 32 | December 2026 | Every task of PwnSlopSy has memory of its own, and programs can carry others inside ({ref:pwnslopsy}) |
| 33 | December 2026 | PwnSlopSy knows the date and has random numbers for keys ({ref:pwnslopsy}) |
| 34 | December 2026 | PwnSlopSy has files and folders on a second disk ({ref:pwnslopsy}) |
| 35 | December 2026 | PwnSlopSy has commands for files ({ref:pwnslopsy}) |
| 36 | December 2026 | PwnSlopSy has a window for files and a text editor ({ref:pwnslopsy}) |
| 37 | December 2026 | Chess games can be saved and loaded ({ref:pwnslopsy}) |
| 38 | December 2026 | PwnSlopSy connects to others with TCP ({ref:pwnslopsy}) |
| 39 | December 2026 | Connections of PwnSlopSy are fast, also on bad lines ({ref:pwnslopsy}) |
| 40 | December 2026 | PwnSlopSy puts packets in several parts together, and shows complaints of routers ({ref:pwnslopsy}) |
| 41 | December 2026 | Others can connect to PwnSlopSy ({ref:pwnslopsy}) |
| 42 | December 2026 | Programs in PwnSlopSy can use connections ({ref:pwnslopsy}) |
| 43 | December 2026 | PwnSlopSy remembers names, and asks several servers for them ({ref:pwnslopsy}) |
| 44 | December 2026 | A test sends 10 MB through a line that loses and mixes up frames ({ref:pwnslopsy}) |
| 45 | December 2026 | `get` shows pages from web servers, and saves them ({ref:pwnslopsy}) |
| 46 | December 2026 | `nc` passes on what you type, and files ({ref:pwnslopsy}) |
| 47 | December 2026 | `trace` shows the way to somebody, and `ping` counts ({ref:pwnslopsy}) |
| 48 | December 2026 | `dig` shows records about names, and `whois` their owners ({ref:pwnslopsy}) |
| 49 | December 2026 | `sniff` shows the frames that pass by, and saves them for Wireshark ({ref:pwnslopsy}) |
| 50 | December 2026 | `scan` finds computers and open ports ({ref:pwnslopsy}) |
| 51 | December 2026 | `connections`, `arp` and `route` show the network, and `speed` measures a line ({ref:pwnslopsy}) |
| 52 | December 2026 | `serve` shows a folder to web browsers ({ref:pwnslopsy}) |
| 53 | December 2026 | The Network window shows connections and live traffic, and has buttons for the tools ({ref:pwnslopsy}) |
| 54 | December 2026 | SHA-384, HMAC and HKDF, the first pieces of TLS ({ref:pwnslopsy}) |
| 55 | December 2026 | ChaCha20-Poly1305 and AES-128-GCM encrypt data ({ref:pwnslopsy}) |
| 56 | December 2026 | X25519 makes a secret that two sides share ({ref:pwnslopsy}) |
| 57 | December 2026 | Checking signatures with RSA, ECDSA and Ed25519 ({ref:pwnslopsy}) |
| 58 | December 2026 | Certificates, and the command `authorities` ({ref:pwnslopsy}) |
| 59 | December 2026 | TLS 1.3, still without a command ({ref:pwnslopsy}) |
| 60 | December 2026 | Encrypted pages with `get https://`, `nc --tls`, and the command `tls` ({ref:pwnslopsy}) |
| 61 | December 2026 | Hard tests for TLS: a published connection, and somebody in the middle ({ref:pwnslopsy}) |
| 62 | December 2026 | Letters of any size, bold and italic, for most alphabets, and the command `fonts` ({ref:pwnslopsy}) |
| 63 | December 2026 | `get` asks for packed pages, and unpacks them ({ref:pwnslopsy}) |
| 64 | January 2027 | Reading HTML, and the command `html` ({ref:pwnslopsy}) |
| 65 | January 2027 | How pages look: CSS, and the command `style` ({ref:pwnslopsy}) |
| 66 | January 2027 | Where everything on a page is: the layout, and the command `layout` ({ref:pwnslopsy}) |
| 67 | January 2027 | The browser, and the command `browse` ({ref:pwnslopsy}) |
| 68 | January 2027 | The browser shows pictures: PNG, JPEG and GIF ({ref:pwnslopsy}). A program for a bare PC can have almost 32 MiB ({ref:bare}) |
| 69 | January 2027 | The browser sends forms, so you can search and log in, and it keeps cookies ({ref:pwnslopsy}) |
| 70 | January 2027 | Bookmarks, history, downloads and a cache in the browser ({ref:pwnslopsy}) |
| 71 | January 2027 | The browser says who it is, so that more sites let it in ({ref:pwnslopsy}) |

## Type and tools

The text is set in Lato, code in Fira Code and the chess pieces in DejaVu Sans. WeasyPrint makes the pages.
