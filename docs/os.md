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
| `keyboard.pwny` | keys and what they mean, and the mouse |
| `memory.pwny` | hands out memory |
| `bytes.pwny` | reading and writing memory by its address |
| `date.pwny`, `calendar.pwny` | the PC's clock, and turning seconds into dates |
| `random.pwny` | random numbers |
| `crypto/` | hashes (`sha256.pwny`, `sha384.pwny`), keys made with them (`hmac.pwny`), ciphers (`chacha.pwny`, `aes.pwny`, and `seal.pwny` for both), shared secrets (`x25519.pwny`), and signatures (`ecdsa.pwny`, `rsa.pwny`, `ed25519.pwny`, with `numbers.pwny` and `der.pwny`), certificates (`certificates.pwny`), and TLS 1.3 itself (`tls.pwny`) |
| `authorities.pwny` | whom Mozilla trusts to sign certificates, written by `authorities.py` |
| `trust.pwny` | the command `authorities` |
| `wire.pwny` | connections that may be encrypted, for `get`, `speed` and `nc` |
| `show_tls.pwny` | the command `tls` |
| `tasks.pwny` | tasks: turns, sleeping, starting and ending, what they print, and their system calls |
| `protection.pwny` | memory of its own for each task |
| `calls.pwny`, `system.pwny` | the system calls, and functions for programs that use them |
| `network_calls.pwny` | the system calls for connections |
| `words.pwny` | words, numbers and addresses in what a program was started with |
| `programs.pwny`, `programs/` | the programs it brings along |
| `disk.pwny` | the real IDE disks, and the packed one with all guests |
| `drives.pwny` | what is on each of the four IDE disks, and which one has the files |
| `files.pwny` | files and folders on a disk |
| `file_commands.pwny` | the commands for files, and the folder that the shell is in |
| `files.py` | makes, reads and checks such disks on other systems |
| `vm.pwny` | what a virtual PC consists of, and running its processor |
| `display.pwny` | graphics: the real card and the guests' |
| `picture.pwny` | drawing: rectangles, shadows, and pictures into other pictures |
| `paint.pwny` | text in the letters of the text screen |
| `fonts.pwny` | proportional letters of any size, and UTF-8 |
| `glyphs.pwny` | the outlines of these letters, written by `glyphs.py` |
| `fonts_window.pwny` | the command `fonts` and its window |
| `desktop.pwny` | the desktop: windows, taskbar, pointer |
| `apps.pwny` | what is inside each window |
| `files_window.pwny` | the Files window |
| `editor.pwny` | the text editor |
| `network_window.pwny` | the Network window |
| `field.pwny` | a field to type in, a scroll bar, and text with strange letters |
| `guest_window.pwny` | virtual PCs in windows, and the list of them |
| `chess.pwny` | the chess game, and drawing pieces and boards |
| `saved_games.pwny` | chess games in files |
| `opponent.pwny`, `question.pwny` | the computer that plays against you, and what it and the game tell each other |
| `kinds.pwny` | the numbers for the kinds of pieces |
| `rules.pwny` | the rules of chess, and `perft` to check them |
| `pieces.pwny` | what the pieces look like, written by `pieces.py` |
| `network.pwny` | the real network card |
| `internet.pwny` | ARP, IP, ping, UDP and DHCP |
| `names.pwny` | the addresses of names (DNS) |
| `parts.pwny` | IP packets that come in several parts |
| `tcp.pwny` | connections |
| `listening.pwny` | ports where others can call us |
| `network_commands.pwny` | the commands for connections |
| `http.pwny` | HTTP: addresses of pages, questions, and reading answers |
| `deflate.pwny` | unpacking gzip and zlib |
| `html.pwny` | reading HTML into a tree |
| `html_names.pwny` | the names of elements and characters in HTML, written by `html_names.py` |
| `html_commands.pwny` | the command `html` |
| `css.pwny` | reading the sheets of a page: rules, layers, conditions and imports |
| `css_tokens.pwny` | cutting CSS into words, numbers and signs, and the memory for all of it |
| `css_math.pwny` | numbers, lengths, and calculations such as `calc()` |
| `css_colors.pwny` | colors |
| `css_values.pwny` | reading the value of each property |
| `css_selectors.pwny` | reading selectors |
| `css_names.pwny` | the names in CSS and the browser's own sheet, written by `css_names.py` from its lists and `standard.css` |
| `style.pwny` | which rules fit to an element, and the style that comes of it |
| `style_attributes.pwny` | attributes that say how something looks, such as `bgcolor` |
| `show_style.pwny` | styles as text |
| `style_commands.pwny` | the command `style`, and loading a saved page with its sheets |
| `boxes.pwny` | the boxes of a page, made from its elements and their styles |
| `lines.pwny` | words and boxes in lines |
| `layout.pwny` | the place and the size of each box: blocks, floats, and what is somewhere else |
| `tables.pwny` | tables |
| `flex.pwny` | `display: flex` |
| `layout_commands.pwny` | the command `layout` |
| `place_page.pwny` | where each box is on the whole page, and what is in front of what |
| `draw_page.pwny` | drawing a part of a page, and finding what is at a point of it |
| `draw_controls.pwny` | fields, check boxes and the like, and places for missing pictures |
| `controls.pwny` | what somebody has typed and ticked |
| `control_values.pwny` | kinds of controls, what can be chosen, and numbers |
| `forms.pwny` | what clicks and keys do to controls, and packing a form for sending |
| `cookies.pwny` | keeping cookies, and who gets them |
| `suffixes.pwny` | the public suffix list, written by `suffixes.py` |
| `keeping.pwny` | how long an answer of a server may be kept, and names for saved files |
| `web_cache.pwny` | what came from the web, on the disk, and the command `cache` |
| `bookmarks.pwny` | the commands `bookmarks` and `history`, and their lists on the disk |
| `draw_photos.pwny` | the pictures of a page, in any size |
| `photos.pwny` | which address belongs to which picture |
| `load_page.pwny` | getting a page with its sheets, for the browser |
| `load_photos.pwny` | getting its pictures |
| `images.pwny` | reading a picture of any kind |
| `png.pwny`, `jpeg.pwny`, `gif.pwny` | reading each kind |
| `browser.pwny` | the command `browse` and its window |
| `use_forms.pwny` | forms in that window, and the command `cookies` |
| `get.pwny` | the command `get` |
| `ping.pwny` | the commands `ping` and `trace` |
| `records.pwny` | DNS records of many kinds, as text |
| `dig.pwny` | the command `dig` |
| `whois.pwny` | the command `whois` |
| `frames.pwny` | what is in a frame, as text, and filters |
| `sniff.pwny` | the command `sniff`, and files for Wireshark |
| `scan.pwny` | the command `scan`: computers nearby, and open ports |
| `ways.pwny` | the commands `connections`, `arp` and `route` |
| `speed.pwny` | the command `speed` |
| `pages.pwny` | HTTP from the side of a server: understanding questions, and writing answers |
| `serve.pwny` | the command `serve` |
| `card.pwny` | its network card, and the switch that connects all of them |
| `devices.pwny` | its devices |
| `bios.pwny` | its BIOS |
| `guests.pwny` | why it stopped, whose turn it is, and who has the screen |
| `pack.py` | packs the guests' disks into one image |
| `nine.py` | starts all three hosts at once, each with the other two as guests, or tests them |
| `virtualbox.py` | makes a PC for it in VirtualBox |
| `shell.pwny` | the prompt and its commands |

## Interrupts
`interrupt_entries` has one short entry for each of 49 interrupts. They save all registers as a `Frame`
on the stack and call `interrupt`, which gives back the frame to go on with. The labels are of the form
`..@name`, since any other label would break the ones the compiler makes.

- 0 to 31 are mistakes that the processor found. A task is captured for one. The system's own end on
  the crash screen.
- 32 is the timer, 1000 times a second. It counts `ticks` and ends turns.
- 33 is the keyboard. The key's number goes into a line of waiting keys.

- 47 is `pass`: the system gives up the rest of its turn.
- 48 is a system call. Tasks can only cause this one.

The system calls `nap` when it has nothing to do. That passes the turn on, or sleeps until the next
interrupt if nobody else wants to play.

## Tasks
- `tasks` has a place for each of the 64 squares. The boards `ready` and `asleep` say who can play and who waits
  for a tick. `next_task` goes around the board from the last square.
- A turn is as many milliseconds as the piece is worth: 1, 3, 3, 5, 9, and 10 for the king.
- The king on e1 is the system: the shell, and all virtual PCs. A virtual PC stands on the board as a queen,
  but gets its turns from the king.
- `resign` in a task ends only that task.
- What a task prints is collected line by line. The system shows finished lines above the prompt, each
  with the square it came from.
- Code that must not be interrupted by another task raises `dont_switch` and lowers it afterwards.

A new program needs a file in `programs/`, an `import` of it with a name in `programs.pwny`, and an entry in `describe` there.

### Memory of their own
A task is a program that `pwnyc --task` made. It runs in ring 3, where the processor refuses everything that concerns the hardware, and with
page tables of its own.

| Address | Use |
|---|---|
| below 512 GiB | the system's, the same for everybody. Tasks can't read or write it |
| `0x8000000000` | the program: its code and book values can't be changed, and its variables can't be run |
| `0x8040000000` | memory it asked for with `CALL_MEMORY`, up to 1008 MiB |
| up to `0x8080000000` | its stack, up to 8 MiB |

Variables that start with 0, asked memory and the stack get their pages when they are used for the first time. The last 1 MiB of the PC's memory is
never given to tasks. A second stack of 16 KiB, which the task can't see, is for interrupts and system calls.

- While a system call runs, nothing else does. One that has to wait puts the task to sleep and moves it back by one
  instruction, so it makes the same call again when it wakes up. So no call is ever half done.
- The system never uses an address from a task directly. `copy_for_task` looks it up in the task's page tables first. Newer processors
  also stop the system if it did so by mistake (SMAP and SMEP).
- Tasks and the system send each other messages: `CALL_SEND` and `CALL_RECEIVE`, and `send_mail` and `take_mail` on the system's side. Up to 16 wait
  in each direction. `start NAME WORDS` sends the words as the first one.
- What the system reads in a message is only a task's word. The chess game checks that the opponent's move is legal, for example.
- While a guest has its turn, the processor keeps registers for it that a task could see or that the next interrupt needs. `put_guest_away`
  saves them before a task goes on, and tasks can't use vector registers at all.

`start vandal 0` to `start vandal 27` try to do harm in 28 ways, and the tests check that only the vandal itself suffers.

## Memory
Every page of 4 KiB is a square, and one `board` holds 64 of them. A square on the board is a free page.
The clock's chip says how much memory there is, and at most 3 GiB are used, because devices are above
that. `take_big_pages` finds 2 MiB pages in a row, which virtual PCs need.

`take_memory` gives out pieces of any size, and `give_memory` takes them back. Pieces of up to 2016 bytes share pages: a page
has places of one size, and a `Shelf` at its start, whose boards know which places are taken. So giving back something twice,
or an address in the middle of a piece, is noticed. A larger piece gets pages of its own. New pieces are always empty, so nobody finds
what somebody else has left there. `test` in the shell takes and gives back 20,000 of them in a wild order.

| Address | Use |
|---|---|
| `0x100000` to `0x900000` | its stack |
| `0x900000` | PwnSlopSy itself, and after it the global variables that start with zeros |
| after that | free pages |

The image has 4.3 MB, and it could have almost 32 MiB. So PwnSlopSy needs a PC with at least 15 MiB, and 24 MiB more for the desktop.

## Date
`set_date` reads the PC's clock at the start and once a minute, and `seconds_now` counts on with the ticks in between. The clock is taken as the
time in Greenwich (UTC): QEMU and VirtualBox set it that way, if nobody tells them otherwise. `date` shows it.

## Random numbers
`fill_random` fills memory with bytes that nobody can guess. They come out of a pool of 32 bytes with SHA-256, and the pool changes each
time, so they say nothing about earlier ones. What goes in:

- `rdseed` or `rdrand` of the processor. Eight numbers have to be different at the start, since some processors are known to always give the same one.
- the exact moments of keys and mouse movements, and when frames arrive

`fill_random` gives back false if the processor has no source and there were fewer than 256 keys and mouse movements so far. Then the numbers must not be used for
keys. Frames don't count for that, because somebody else may know when they were sent. `random` shows 32 bytes and where they came from.

## Hashes, keys and ciphers
`crypto/` has what TLS 1.3 needs. Its files only import `bytes.pwny`, `calendar.pwny` and `authorities.pwny`, so programs and Linux can use them too.

- `sha256_start`, `sha256_add` and `sha256_end` hash data that comes in pieces of any length. `sha384.pwny` has the same three for SHA-384. For SHA-512, use
  `sha512_start` and `sha512_end` with `sha384_add`. `hash.pwny` has one `Hash` for all three.
- `hmac.pwny` has HMAC in the same form (`Hmac mac = NEW_HMAC;`, then `hmac_start`, `hmac_add`, `hmac_end`), and HKDF with `hkdf_extract` and `hkdf_expand`.
  The first number they get is the size of the hash, 32, 48 or 64. It says which one is used. Any other size stops the program.
- `hkdf_expand` gives back false for more than 255 hashes, and then writes nothing.
- How long all of this takes depends on the lengths, but not on what is in the keys.
- Besides TLS, the system uses SHA-256 for random numbers, the journal, `nc --hash` and the cookies in `listening.pwny`.

`seal.pwny` encrypts with ChaCha20-Poly1305 or AES-128-GCM (`Seal seal = NEW_SEAL;`, then `seal_start` with the kind and the key):

- `close_seal` encrypts data where it is, and writes a tag of 16 bytes behind it. There has to be room for that.
- `open_seal` checks the tag first. If it's wrong, it gives back false, and nothing was decrypted or changed.
- `extra` is data that isn't encrypted, but the tag is for it as well. Both sides need the same.
- The nonce has 12 bytes. Nobody checks that it's a new one each time, so whoever calls `close_seal` has to take care of that.
- There is no table that is read with a part of a key, and no `check` on one. So neither the time nor the cache says anything about keys. `aes.pwny` works on four
  blocks at once for that, on eight boards: each has one bit of all 64 bytes.
- On a Ryzen 3700X, ChaCha20-Poly1305 takes about 72 cycles for each byte and AES-128-GCM about 430. That's roughly 50 and 9 MB a second. If we can choose, it should be the first.

`x25519.pwny` makes a secret that two sides share:

- The secret number is 32 bytes from `fill_random`. `x25519_point` makes the point that the other side gets, and `x25519` makes the shared secret from the other's point.
- `x25519` gives back false if the result is 0. Then the other side has sent one of a few bad points, and the connection has to end. Everything else is accepted, as RFC 7748 says.
- The result isn't an even key. It has to go through `hkdf_extract` first.
- Numbers are in ten parts of 26 and 25 bits (`multiply_parts` and so on). `multiply_parts` takes what `add_parts` or `subtract_parts` made of two numbers that were multiplied
  before, but no longer sums.
- It takes about 9 million cycles on a Ryzen 3700X, or 2 ms. A connection needs it twice.

Checking signatures needs no secret, so this code is allowed to take a different time for different numbers. **It must never be used for signing.**

- `ecdsa_check` takes a curve (`P256` or `P384`), a key of 65 or 97 bytes, a hash and a signature in DER.
- `rsa_check` (PKCS#1) and `pss_check` take the two numbers of the key, a hash and a signature. Keys have 2048 to 4096 bits, and the salt of PSS is as long as the hash.
- `ed25519_check` takes the message itself, not its hash.
- All of them give back false for anything that isn't exactly right, and never stop the program because of what a stranger sent. The lengths they get have to be true. For Ed25519,
  32 bytes for the key and 64 for the signature have to be there.
- `numbers.pwny` calculates with up to 4096 bits. `start_modulus` prepares what everything is divided by. A number goes through `prepare_number` first, then `multiply_numbers` and
  `raise_number` work with it, and `finish_number` makes an ordinary one again.
- `der.pwny` opens what is written in DER, one thing after the other. It refuses each length and number that isn't written in the shortest way.
- On a Ryzen 3700X, one check takes 2 ms (RSA with 2048 bits), 7 ms (RSA with 4096 bits, P-256), 20 ms (P-384) or 4 ms (Ed25519).

`certificates.pwny` decides whether a certificate can be believed:

- `check_certificates` gets the certificates that a server sent, its name and the time. It gives back true, and then `sent(0).key` is the key of the server. Or it gives back false, and
  `mistrust` says why, in words for people.
- `read_certificate` reads one. It has to be of version 3 and in proper DER, and nothing in it may be there twice. If a part is marked as critical and isn't known, it's refused.
- `find_way` looks for somebody on Mozilla's list who signed it, or for another certificate that was sent, and then for whoever signed that one. The order doesn't matter, and there
  may be some that lead nowhere. After 16 signatures it gives up, since a server could send certificates that keep us busy.
- Everybody on the way has to be an authority, valid at this time, allowed to sign for web servers, and within all limits: how many may come after them (`below`) and for which names
  (`limits`).
- Only the list of names in the certificate counts, not the old field with one name. `*` stands for one whole word at the beginning, and needs at least two more behind it. Addresses
  with four numbers work as well.
- SHA-1, MD5 and RSA keys under 2048 bits are refused. The curve P-521 isn't known. One of the 113 authorities uses it, so its certificates are refused, too.
- `trust_also` adds an authority of our own, up to four. Only tests use that so far.
- **What isn't checked:** whether a certificate was taken back before its end, and whether it's in the public logs that browsers ask for.

`authorities.py` makes `authorities.pwny` out of the list in Firefox. How to get that is written in there. For a new version, run it again. Some authorities have a date, because Mozilla lost its trust in
them: what they signed before counts until it runs out, and anything newer doesn't. That file is under Mozilla's license, the MPL 2.0.

`time_says_nothing_about_keys` in `tests/bare.rs` runs X25519, both ciphers and HKDF with different keys on a virtual PC whose clock counts instructions (`-icount`). The numbers have to be exactly the
same. That says nothing about the cache, but no place in memory depends on a key either.

`tests/crypto.rs` compares everything with Python's and OpenSSL's, for many lengths, and with published values: RFC 4231, RFC 5869, RFC 7748, RFC 8439, RFC 8448 and an example from the authors of GCM.
For the ciphers it also changes single bits, and each time `open_seal` has to refuse.
`tls.pwny` is one TLS 1.3 connection, from the side that calls. It never waits, and knows nothing about TCP. Somebody else carries the bytes:

- `tls_start(memory, host, host_bytes, now, chance)` makes a connection in `TLS_MEMORY` bytes (128 KB) and says hello. `chance` is the address of 96 random bytes. They have to come from
  `fill_random`, and if that gives back false, there must be no connection.
- `tls_waiting` and `tls_waiting_at` say what has to be sent, and `tls_sent` how much of it is gone.
- `tls_input` takes what came in, in pieces of any size, and gives back how many bytes it took. It stops when there is data at `plain`. `tls_taken` makes room for more.
- `tls_write` encrypts data, once `state` is `TLS_OPEN`. It gives back how much of it had room.
- `tls_close` says goodbye. `tls_cut` is for when the connection below ends. Without a goodbye from the server, that's an error, because something may be missing.
- `tls_forget` wipes all keys.
- In `TLS_FAILED`, `problem` says why, and the server gets the matching number, unless it was the one who gave up.

We offer ChaCha20-Poly1305 and AES-128-GCM, X25519, and all signatures that can be checked. If the server asks for another hello, that works too. If it asks for a certificate of ours, it
gets an empty answer. After about a million records, our key changes. Tickets for faster connections later are ignored, and data in the first message doesn't exist. Checking certificates
uses global variables, so only one task at a time may call `tls_input`.

If `keep` is the address of `TLS_MOST_MESSAGE` bytes, a copy of the server's certificates goes there, also of bad ones. `doubts` says that `problem` is about the certificate.

`wire.pwny` puts TLS on top of a connection. A `Wire` works the same with and without it, so `get` and `nc` don't have to know:

- `open_wire(wire, host, port, encrypted)` connects and waits until the server has proved who it is. If it gives back false, it has said why, and nothing has to be left.
- `put_wire`, `take_wire` and `end_wire` are like `put_bytes`, `take_bytes` and `end_sending`. Call `take_wire` again and again, even if you only send, because it also moves what waits.
- `wire_over` says that nothing more comes. With TLS, only a goodbye from the server counts. After that, `wire_broken` and `wire_cut_off` say if something went wrong, and `print_broken` prints it.
- `leave_wire` says goodbye, or breaks the connection if something is missing. It also wipes the keys.
- `greet_server` is for `tls`, which wants to know more, also about servers that are refused.

What a certificate says is printed with `?` for every letter that isn't plain, since a new line in it could look like words of ours.
The test `encrypts` in `tests/network.rs` builds a system with one more authority, and `tests/crypto/server.py` has servers with good and bad certificates from there.

None of the bad servers may ever see the end of a greeting, and the test counts that. One of them sits in the middle, passes everything on to a good server, and changes a single bit.

`trace.pwny` repeats the connection from section 7 of RFC 8448 with its secrets, and `rfc8448.txt` has the published values. All keys and everything that we send must be the same, byte for byte.
That server's certificate is refused, as its key only has 1024 bits and it names no host. So the test takes the server's messages apart itself, up to the last one.

`tls.py` is the other side for `tls.pwny`, through pipes: OpenSSL, and a server of our own, with 540 cases together. That one can replace any part of what it says, and then the reason and the number have to be right.
In its last part, somebody sits between us and OpenSSL. Each byte of the greeting gets one wrong bit once, in both directions, and records of data are left out, repeated, swapped, cut, or come from another
connection. Only two bytes of the server's greeting may be wrong: the last ones of the versions in front of records that aren't encrypted. They mean nothing, and TLS says to ignore them.
`authority.py` makes certificates for both scripts. `certificates.py` makes more than 900 chains with exactly one thing wrong, and says which answer has to come. `real_chains.txt` has those of six real web servers.
`signatures.py` makes more than 1200 signatures with new keys each time. Most of them are forged: single bits, every wrong way to write or pack them, keys that aren't on the curve, and numbers
that lead to rare cases.

## Files
Files are on a disk of their own, up to 4 GiB of it. `start_files` looks at all four places for IDE disks and takes the first one that starts with
`PWNYFILE`. It's divided into blocks of 4 KiB:

| Blocks | Use |
|---|---|
| 0 | the start: how many blocks there are, and a hash of that. The rest of the layout follows from it |
| 1 | the state: up to 16 files that are being written |
| 2, and up to 64 more | the journal |
| after that | boards: a square on a board is a free block |
| after that | nodes of 128 bytes, 32 in a block. The one for the folder `/` is number 1 |
| the rest | data |

- A node is a file or a folder: its kind, size and date, and where its blocks are. It has the numbers of the first 12 blocks itself, the next
  1024 are in a block of numbers, and for more there is a block with the numbers of such blocks.
- A folder has entries of 64 bytes: the number of a node, and a name of up to 59 bytes.
- Everything except the data of files goes through a cache of 96 blocks. `commit` writes the changed ones into the journal, together with a SHA-256,
  and waits until they are really on the disk (`flush_files`). Only then it writes them to their places. After a crash, `mount_files` does the rest, or
  ignores a journal whose hash is wrong, because then nothing had happened yet.
- Data goes straight to free blocks. Blocks that a change frees are only used again after its `commit`, so the old contents are there until the new ones are.
- A new file has a node, but no name. `finish_writing` gives it the name, in place of an older file with the same one. So nobody ever finds
  half a file. If the PC stops before that, the node is in the state, and `mount_files` frees it.
- Every number that comes from the disk is checked before use. If one can't be right, `undo` forgets what was changed so far, and `why` says what happened.
- `files.pwny` doesn't know which disk it is on. `drives.pwny` has `move_file_block` and `flush_files` for the real one.

The commands are in `file_commands.pwny`:

- `full_path` turns what somebody typed into a path from `/`, with up to 255 letters. Everything else only knows such paths. `split_words` divides a line, and
  knows quotes.
- `list_folder` reads a folder into memory and sorts it. `cp -r` and `rm -r` do that for each folder and then look up every path again, so
  nothing goes wrong if somebody changes the folder meanwhile.
- `copy_file` moves 64 KiB at a time and calls `idle` in between, so the desktop and the guests go on.
- `format` looks at a disk again right before it writes. A disk is blank if its first MiB and 257 other places have only zeros. The disks
  that PwnSlopSy started from and that has the guests can't be formatted at all.

## Network
`start_network` looks for an Intel 82540EM, which QEMU and VirtualBox give their PCs, and turns it on. Without one,
`net` stays 0 and everything else works as before. `net` in the shell shows the card.

- Frames wait in two rings in our memory, 256 on their way in and 64 on their way out. The card reads and writes
  them by itself.
- The card never interrupts. `idle` and `take_turn` call `poll_network`, so frames are looked at whenever the shell
  waits for a key, also while a guest is busy. Nothing that handles frames can be interrupted by another part of the system that does.
- `receive_frame` handles what arrives at once and never waits. It answers ARP and pings, and keeps what a
  command waits for.
- Commands such as `ping` do wait. They call `idle` meanwhile, so guests go on running and frames go on coming in.
- What the receiving side sends is put together in `answer_frame`, and what a command sends in `question`. A ping
  that arrives while a command waits for its own can't overwrite it.
- DHCP starts by itself and asks again after 1, 2, 4, 8 and then every 16 seconds. It starts anew after half of
  the time that the address is lent for.

- A packet that is too large for one frame comes in several parts (IP fragments). `add_part` puts each at its place in memory, in any order. Up to four such
  packets can be incomplete at once. If more come, the oldest is dropped, and otherwise after 15 seconds. Parts that overlap are never right, so the whole
  packet is dropped (RFC 5722 says so for IPv6). `send_parts` divides what is too large on its way out.
- Routers complain when they can't pass something on (ICMP "unreachable" and "time exceeded"), and send the beginning of it back. `ping`, `host` and `nc` show
  who complained and why. Anybody could send such a message, so it only counts if it fits something that we sent just now.
- If somebody asks for a UDP port where nobody listens, PwnSlopSy complains too, at most ten times a second.

What it doesn't have: IPv6.

### ping and trace
Both send echoes, the questions of ICMP. `start_echoes` in `internet.pwny` prepares one, `send_echo` sends it, and up to three can be on their way at once, in `echoes`. What arrives only
changes their `state`: `receive_echo` for answers, and `receive_complaint` for routers that couldn't pass one on.

- Only an answer from the right address with the right number and turn counts, and its bytes have to be the same. A complaint has to contain the beginning of our question.
- Each packet says how many routers may still pass it on (`routers_left`, usually 64). `trace` begins with 1. The first router has to throw that away and complains, so we know its address.
  Then 2 finds the second one, and so on up to 30.
- All three questions for a step go out together, so a router that says nothing costs only one second.
- `ping` can send up to 65507 bytes. More than 1472 need several parts.
- Keys that are typed while a command runs wait for the prompt (`stop_key`). Only Escape and Ctrl+C count at once.

### nc
`talk` in `network_commands.pwny` reads the command, and `pass_through` does the work for a connection with one other side. It ends when the other side has said everything, and has all of
our file. `answer_callers` is for many callers at once, without files.

- `take_typing` collects a line. What arrives in the meantime is printed in front of it: `hide_typed` removes the line from the screen, and `show_typed` writes it again.
- `typed_letter` in `shell.pwny` is `next_letter` without the commands that buttons have ordered. They wait for the prompt, and nobody on the network gets them.
- `leave_connection` still sends what is in the buffer, and then ends in the usual way. `give_up_connection` sends a reset. `nc` uses it when a file wasn't sent as a whole, or
  when what came can't be used, so the other side can tell.
- A saved file has no name before the end, as with `get`.

### Web pages
`http.pwny` speaks HTTP/1.1, but never waits and knows nothing about connections, so programs and tests on Linux can use it too.

- `read_web_address` reads an address into a `WebAddress`. With the page it was on as `base`, it also understands `../other` and the like, as RFC 3986 says. Letters that aren't
  visible turn into `%0A` and so on, so an address can't add lines to the question.
- `write_web_question` writes the question. It always asks the server to hang up afterwards. With `packed`, the server may use gzip.
  `begin_question` and `end_question` do it in two steps, for those who have more lines to say. `asker` has the lines about who asks.
- The browser has its own `asker` and its own end (`write_page_question`). It says `PwnSlopSy/1.0`, asks for a page in English, and says `keep-alive`, since some sites refuse
  everybody who doesn't. It hangs up anyway when the answer is complete.
- `hear_answer` gets the answer in pieces of any size. Its `state` says what comes next, and after each call `part` and `part_bytes` say which bytes belong to the page. The end is
  known by a length, by chunks, or by the end of the connection, which `end_answer` reports. From `ALL_HERE` on, there is nothing more to read, and with `NONSENSE`, `broken` says why.
- A header can have 64 KiB, a line that matters 8192 bytes, and an address 2048. Two different lengths, and transfers packed in other ways than `chunked`, are refused.
- `packing` says whether the page itself is packed: `NOT_PACKED`, `WITH_GZIP` or `UNKNOWN_PACKING`. `length` and `part` are about the packed bytes. Whoever asked for them has to
  unpack them.

`get.pwny` puts this together with a connection and a file. It follows redirects up to 10 times. While a page arrives, its file has no name yet, so half a page never takes the
place of a whole file. The name comes from the address that was typed, not from where the server leads. After 30 seconds without a byte, `get` gives up.

It asks for gzip, except in two cases. `speed URL` measures the line, so there the server shouldn't make anything shorter. And if the name ends in `.gz` or `.tgz`, the packed
file itself is wanted: some servers say that such a page is packed, which would mean to unpack it.

### Unpacking
`deflate.pwny` unpacks DEFLATE with gzip or zlib around it, or nothing (`GZIP`, `ZLIB`, `BARE`). zlib is for PNG pictures. It never waits and only needs `bytes.pwny`.

- `start_unpacking` makes an `Unpacker` in memory of `UNPACK_MEMORY` bytes (48 KiB).
- `unpack` takes packed bytes in pieces of any size, and says how many it has read. `part` and `part_bytes` are what came out, at most 32 KiB, until the next call. Call it again
  with the rest, even if that is nothing, until it has read everything and nothing comes out any more. A few bytes can become a thousand times as many, so whoever calls it has to
  set a limit, and let others have a turn in between. For `get`, the limit is the disk or Escape.
- `end_unpacking` says whether everything was there. If not, or if `state` is `UNPACK_FAILED`, `broken` says why. What came out before that can't be trusted.
- The window has the last 32 KiB, and begins again after its end. Nothing can repeat what is further back than the beginning of the data, so nobody gets to see old memory.
- `unpack_step` does one thing after the other, and stops where bytes are missing. `unpack_quickly` does most of the work, as long as 8 more bytes and enough room are there.
- Codes of up to 10 bits are found with one look into a table, and longer ones bit by bit. Both checksums and the length at the end are checked, but not the checksum of gzip's header.
- Several gzip files in a row count as one. What else is behind the end is ignored.

It makes about 100 MB a second on a PC with 4 GHz.

### Reading HTML
`html.pwny` makes a tree of `HtmlNode`s from a page, by the rules of the [HTML standard](https://html.spec.whatwg.org/multipage/parsing.html) of December 2026. It never waits
and only needs `bytes.pwny` and `html_names.pwny`.

- `start_html` begins with a page that is completely in memory. It needs more memory for the tree, about 3 times the size of a usual page. Texts grow in there from the bottom, and
  nodes from the top. Nothing is given back one by one: with the page, all of it goes at once.
- `read_html` goes on for so many tokens, and gives back whether there is more. In between, others can have a turn. The tree is right after every call.
- If the memory is full, `full` is true, and the tree has the page up to there. `quirks` is true for old pages, which want the margins and sizes of old browsers.
- `start_html_piece` is for the inside of an element, which a script may want to replace one day. So far, only the tests use it.
- A node has a `kind`. For an element, `tag` is a number such as `TAG_TABLE`, or 0 for an unknown name, and `text` is the name. Parts of SVG pictures have `SVG_SPACE` added to
  their number, and those of formulas `MATH_SPACE`, so a `<title>` in a picture is never taken for the title of the page. `attribute_of` finds an attribute.
- All names are in small letters, also those that SVG writes as `viewBox`. All texts end with a 0, and have none inside.
- What a `<template>` has inside is just inside of it. Whoever draws the page has to leave it out.
- At most 512 elements are open at once. What is inside of more than that ends up next to each other, as in Chromium. So going through the tree can't go too deep.

`next_html_token` cuts the page into tags, texts and comments. `read_html` hands each to the function for the mode, such as `in_body` or `in_cell`, or to `in_foreign` inside of pictures
and formulas. If that gives back true, the same token is handled once more, mostly in another mode.

The 1.5 MB of Wikipedia's article about chess take about 0.15 seconds. One token never takes longer than about a millisecond, whatever is open, unless it's a very long text.

There are no scripts yet, so `<noscript>` counts. Pages have to be in UTF-8. In others, letters beyond ASCII are wrong.

### Styles
`css.pwny` and `style.pwny` give each element of a page its `Style`: a value for each of 92 properties. They never wait, and don't know where sheets come from. The steps are:

1. `start_css` gets the tree of a whole page, memory for everything, and the size of the window. It reads the browser's own sheet, and finds the `<style>`s and links of the page.
2. `next_sheet` reads what is there, and gives back the next sheet whose text is missing. The caller loads it from `address`, which begins at the address of the sheet `from`, or of the page.
   It calls `give_sheet`, with 0 bytes if there is none. A sheet can import more, so this goes on until `next_sheet` gives back vacant.
3. `finish_css` puts the layers and rules into their order.
4. `style_elements` does some elements, and gives back whether there are more. In between, others can have a turn.
5. `style_of` has the style of a node. `look_of(node).before` and `after` are the styles of `::before` and `::after`, or vacant if there is nothing to show.

**Values.** A value is one number of 64 bits: 8 for its kind, 8 for its unit, and 48 for a number in millionths or an address. After step 4, all lengths are in pixels. Only percents are
left, since they depend on the layout, and calculations with them. `pixels_of` gives the result when the size is known. `color_of` is for colors, since a border without one has the color of the text.
`border_width` is 0 if a border has no line: the value itself stays, as in Chromium.

**Rules.** Each rule is in the list of a class, a name or a tag that its last part needs, so an element only looks at few of them. Names are kept once, so comparing them means comparing
addresses. Which value wins is one number, too: `!important` counts most, then who wrote the rule, its layer, the weight of its selector, and its place.

**The same style again.** Most elements have the same rules and the same parent style as another one. They share one `Style`.

**Harm.** One element may look at 2 million others, for example for `:has()`. After that, nothing fits any more. Brackets, blocks, variables and imports can only be so deep, and there are at most
512 sheets. If the memory is full, `c.memory.full` is true, and the remaining elements look plain. At least `CSS_LEAST_MEMORY` is needed. A usual page needs 1 to 2 MB, and Wikipedia's article about
chess 5 MB and 0.3 seconds.

**What is missing or simpler:**
- `display: grid` counts as a mistake, so that pages use what they have for old browsers.
- No `color-mix()`, `color()`, `attr()` outside of `content`, `@container`, `@scope`, `@font-face` and `@keyframes`. So nothing moves, and the window says `prefers-reduced-motion`.
- Text always goes from left to right for names such as `margin-inline-start`.
- Corners are round in the same way in both directions. Only the first picture of a background counts.
- `:hover`, `:focus` and `:active` never fit. `:visited` doesn't either, so no page can find out where you were.
- There are only letters with equal width and others. Serifs are missing, and `font-family: serif` is known but looks like the others.
- `text-wrap` only knows `nowrap`. `@property` gives variables their first value, but nothing compares a value with its syntax.
- `color-scheme` is ignored: pages are always light. `mask-image` is known, but almost all such icons are SVG, so they aren't drawn at all. Otherwise it would be a black square.
- The old `display: -webkit-box` is the same as `flex`.

### Layout
`layout.pwny` gives everything in a page with styles its place. It never waits, and has two steps, since the window can change its width:

1. `make_boxes` makes the boxes, in memory that the caller gives.
2. `lay_out` gives each box its place, for a window of some width and height. It can be called again with another size, and is then faster.

`box_area` says where a box is on the page, or the area around all parts of something that goes over several lines.

**Boxes.** Most elements have a `Box`, some have none, and a few boxes have no element, such as the cell around a word that stands alone in a table. Texts have smaller ones. A box has its style,
its sides, its size, and its place inside of what is around it. So if a box moves, everything inside moves with it. There are no boxes for the lines: a block has a list of `Line`s, and each has
`Strip`s, which are the parts of texts and of inline boxes that are in this line.

**Sizes** are in 64ths of a dot (`DOT`), as in Chromium. So thirds and percents add up in the same way.

**Widths from outside, heights from inside.** `lay_box` gets the width of a box and gives back how high it is. Some widths depend on what is inside, for example in tables and for floats. For
them, `measure_box` finds the smallest and the largest useful width once. Flexboxes and tables ask the same box several times. It remembers the last answer, and the one without a fixed height,
which keeps boxes in boxes quick.

**Old pages.** Without a modern `<!doctype html>`, some rules are others: `<body>` fills the window, percents of a height look further up, lines can be lower than their block wants, and the usual
margins at the top of the page and of cells don't count.

**Harm.** Every page has 20 million steps. After that, what is left gets simple places, and `l.steps` is 0. That needs pages such as one with 5000 floats beside each other. If the memory is full,
`l.memory.full` is true. At least `LAYOUT_LEAST_MEMORY` is needed. 500 flexboxes in each other fit on the stack, and elements can't be deeper than 512. Wikipedia's article about chess needs 10 MB, and
less than half a second with its tree and its styles.

**What is missing or simpler:**
- No grid, no columns and no `transform`. `position: sticky` only works with `top`, and that is done while drawing.
- Text always goes from left to right, and `counter()` gives nothing.
- The commands don't load pictures, so there they are as large as the page says, or as their text. The browser sets `css.photos`, and then they have their own size.
- A soft hyphen counts as invisible at the very end of a text. Chromium makes some boxes wide enough for it.
- In tables where percents contradict each other, some columns have other widths than in Chromium.
- In old pages, a margin that a page sets to just what is usual doesn't count either.
- `text-box` and `content-visibility` are unknown.

### Drawing pages
After `lay_out`, `place_page` in `place_page.pwny` goes through all boxes once and notes for each where it is on the page, and how far what belongs to it reaches. It also makes the layers.

**Layers.** What is in front isn't always what comes last in the page. Everything with a `position`, or that can be seen through, gets a `Layer`. Inside of one, they are sorted by `z-index`, and each
is drawn as the standard wants it: the background, layers below 0, blocks, floats, lines, and the other layers. A layer knows what cuts it off, which isn't always what it is in.

**Drawing.** `start_painter` takes a picture, the part of it to use, and how far the page is scrolled, and `paint_page` draws. Only what can be seen costs time, since `reach` says what to leave out.
A group that can be seen through is drawn into a second picture (`spare`) first. Without one, each part gets fainter by itself. Round corners are looked at in 16 places for each dot.
`find_at_point` does the same without drawing, and remembers the last box that would have covered the point. So a click always finds what is seen there.

**Boxes that scroll** keep how far in `scrolled_x` and `scrolled_y`. `scroll_box` moves one, and then the places of everything inside.

**Harm.** `p.work` counts down, and at 0 the rest isn't drawn.

**Pictures.** `draw_photo` draws one into any rectangle. Each dot is the mean of what it covers, with at most about 5 by 5 places, and at least one dot wide, which makes larger pictures smooth. Dots that
cover less count less. `paint_photo` is for `<img>` with `object-fit`, and `paint_behind` for backgrounds with their size, place and repetition. Both cut at round corners.

**What is missing or simpler:**
- No shadows. A gradient is only its first color.
- `overflow: hidden` cuts at straight edges, even if the corners are round.
- Where two colors meet in a round corner, and where different borders meet in a table with `border-collapse`, some dots aren't the same as in Chromium.
- Wavy lines below words are straight.

### The browser
`load_page.pwny` gets a page, and `browser.pwny` shows it. Both use the same parts as `get`, `tls` and `style`.

- The window never waits. A link or a button puts what it wants into `web_wanted` and types `browse ADDRESS` into the shell, like all buttons. The command makes `new_page`, calls `idle` in between, and
  in the end puts it in the place of `web_shown`. So the old page can be used meanwhile, and two pages need memory for a moment. If there isn't enough, it tries again without the old one.
- Who clicks on three links gets only the last one. `web_orders` counts the commands that are still waiting, so those that nobody needs any more do nothing.
- A `Page` has everything that belongs to it, and `forget_page` gives it back. Its texts stay where they came in, since the tree points into them.
- `is_secure` decides about the lock: the page itself has to be encrypted, and its last server must have proven who it is. The text about the certificates is kept while the page loads, because they
  are gone afterwards. Each time that a server sends us elsewhere, it's forgotten.
- For addresses on the disk, `host` is empty. Files can link to the web, but pages from the web can't link to files or load them, and encrypted ones load no sheets without encryption.
- `read_typed` is for what people type. Without `https://` it guesses that, and never changes to `http://` by itself: somebody in the middle only has to block a connection to make that happen. The
  page about the mistake has a link for it.
- A picture that somebody opens by itself becomes the only thing on a page (`show_picture_alone`). `kind_of_text` asks what the server says, and looks at the text if it says nothing. Plain text becomes a page that begins with `<plaintext>`, where nothing is a tag any more.
- `visits` has the last 40 addresses and how far each was scrolled. Going back takes what is on the disk, even if it isn't good any more, and only asks the server if nothing is there or `no-cache` forbids it.
- The search goes through the texts of a block as if they were one, so it finds words that are half bold. It marks up to 2000 parts.
- The picture of a page is always 970 dots wide.
- A page that was the answer to a form keeps what was sent (`sent`), since loading it again sends that again, after a question. Going back to one never sends anything: a page says so instead.
- The styles get up to an eighth of the memory. GitHub's sheets need more than 5.5 MB, for a page of 0.4 MB.

### Forms
An element that can be filled in has a `Control` with what somebody did to it, and `node.control` leads there. Until something happens, its text is still the page's own. `start_controls` makes them for
a whole page, and everybody asks `controls.pwny`: drawing, styles (`:checked`, `:placeholder-shown`) and sending.

- `use_control` is a click, `type_into` and `change_text` are keys. They say what happened, and never draw or send. So a program on Linux can use them in tests.
- `order_form` packs a form in one of the three ways that exist, and finds its address. `GET` puts it into the address, and `POST` behind the header. `load_page.pwny` sends that. If the server answers with
  301, 302 or 303, the next question is a plain `GET`, and with 307 or 308 the form goes along, but never from an encrypted server to one without encryption.
- `use_forms.pwny` has the keys if `web_focus` is `ON_FIELD`. `web_field` gets them, and `web_list` is the list that is open. Both are forgotten with the page.
- If a sheet asks for `:checked` or `:placeholder-shown`, or a `<details>` opens, the page gets new styles and another layout (`show_changes`). That happens in a handler of the window, where nobody may
  call `idle`, so `lays_quietly` is set. If it takes more than 3 seconds, it isn't done again for this page.
- `is_sure` is for what has to be wanted twice: the first time, the window only says what it means, and the next click or key has to be the same wish.
- A text can have up to 1 MiB. What is typed into a page is gone when you leave it.
- **Missing:** sending files, choosing colors and dates, suggestions, selecting and copying text in a field, and the checks for `type=email` and `pattern`. `required` is checked.

### Cookies
`cookies.pwny` follows RFC 6265 with the changes that all browsers have: `SameSite`, `Lax` if a cookie says nothing, and the names `__Host-` and `__Secure-`. It gets the lines and the time, and knows nothing of
connections. All cookies are in one block of 1 MiB (`open_jar`), and the oldest make room for new ones.

- A *site* is the last part of a name that somebody can own: `example.co.uk`, and not `co.uk`. Only the public suffix list knows where that begins (`site_of`). A page with encryption and one without are two sites.
- `say_cookies` has to know who asks: `FROM_HERE`, `BY_LINK` from another site, or `FROM_ABROAD`, which is a form from there. `SameSite=Strict` needs the first, and `Lax` one of the first two.
- Sheets and pictures get and set cookies only if they and all servers on the way are of the page's own site. Other browsers still allow more, and that's how somebody can be followed through the web.
- Scripts can't steal any, as there are none. `HttpOnly` is kept but changes nothing.
- `Referer` is never sent. A form says in `Origin` which page it was on, since many servers refuse it otherwise.
- At most 180 for each site, 4096 bytes each, for 400 days.

### What the browser keeps on the disk
Without a disk for files, nothing of this happens, and everything else works as before. Only the shell reads and writes here: the star and the buttons type commands.

**The cache.** `load_address` asks `find_kept` before it asks a server, for the page and for each of its parts. `keeping.pwny` has the rules of RFC 9111, for a cache that belongs to one person, and touches no disk.

- Each answer is a file in `/browser/cache`: a `Kept`, what is known about the server's certificates, and then the bytes, already unpacked. Its name is a hash of the site whose page wanted it and of the address. Both
  are compared again, since two could have the same hash. Nothing in the file is believed before its lengths are checked.
- **Kept apart for each site**, as in other browsers today. Otherwise, a site could measure whether a picture of another one is already here, and so know where you have been.
- `cache_way` says how new things have to be: `NEW_ENOUGH`, `ASK_AGAIN` for Ctrl+R, and `AS_IT_WAS` for going back. If something is too old but has an `ETag` or a `Last-Modified`, the server is asked whether it has
  changed. With 304, `load_once` gives `LOAD_SAME`. If the disk has lost it meanwhile, all of it is asked for again.
- If a server doesn't say how long something is good, a page is always asked about. Its parts are good for a tenth of the time since they last changed, and at most for a day.
- `Vary: Cookie` belongs to the cookies that were sent, and with any other value than that, only `*` matters: all other lines of our questions are always the same. Answers to forms are never kept, and sending a form
  forgets what is there for its address.
- A page with a closed lock needs its certificates, so they are kept with it. An answer without them, such as a picture that is opened by itself later, is asked about again.
- At most 1000 files, 2 MiB each, and together an eighth of the disk or 64 MiB. The oldest make room. If the disk is nearly full, nothing is kept.

**Files.** `load_once` decides as soon as the header is there: `Content-Disposition: attachment`, a kind that can't be shown, or `GO_SAVE` from Ctrl+S and `<a download>`. Then the bytes go straight to the disk and never into
memory. `is_file` says that there is no page, and `save_says` how it went. `name_for_answer` makes a name of whatever the server says: no folders, no signs that can't be seen, at most 52 bytes. A file that isn't complete is never there.

**The lists.** `bookmarks.html` and `history.html` are pages with one entry on each line. `change_list` only touches lines that begin as its own do, so people can write more into the file. Links in there count as typed (`is_own_page`),
so cookies with `SameSite=Strict` go along. The history has 500 entries, each address once. Going back, loading again, and pages about mistakes don't count as visits.

- A folder is shown as a page, with the same functions as in `serve`.
- **Missing:** cookies stay in memory. They are often as good as a password, and the disk isn't encrypted.

### Pictures
`images.pwny` knows what kind a file is from its first bytes, and never from its name. `measure_image` finds the size and how much memory the work needs, `start_image` begins, and each
`read_image_part` does a bit. So the system goes on while a large one is read. They need nothing of the system, and never ask for memory. A picture of 3 million dots takes about 0.3 seconds.

- `png.pwny` reads every kind, also those that come in seven rounds, with 16 bits, or with one color that can't be seen. Its packed data goes through `deflate.pwny`.
- `jpeg.pwny` reads those with 8 bits, in one round or several (*progressive*), with 1, 3 or 4 planes. Its sums are those of libjpeg, so all dots are the same. Pictures with 12 bits or arithmetic codes are refused.
- `gif.pwny` reads the first picture.

`load_photos.pwny` goes through the boxes of a page that is already shown and gets every picture once. `photos.pwny` finds it again by where the text of its address is, which costs nothing while drawing.

- An address in a sheet begins where the sheet is. So 8 bytes in front of its text say where in which sheet it was (`css_kept_address`).
- If a picture changes where things are, the page is laid out again, at most once a second. What was at the top of the window stays there (`lay_out_again`).
- Pages from the web can't load pictures from the disk. Encrypted pages ask for all pictures with encryption, even if the address begins with `http://`.
- What came before a picture was broken can be seen. If that is nothing, its words stand there.
- **Harm.** One picture can have 64 million dots, and all of a page together half of the memory. A JPEG can come in 200 rounds. What needs more is missing. A page can have 600 pictures.
- **Missing:** SVG, WebP and AVIF, moving pictures, `srcset`, colors that aren't sRGB, and the note in a photo that says which side is up.

### serve
`pages.pwny` is the side of a server, and like `http.pwny` it never waits and knows nothing about connections or disks.

- `hear_question` gets the question in pieces of any size, until its `status` isn't 0: 200, or what is wrong. A question can have 16 KiB, and its first line 1023 bytes.
  Only `GET` and `HEAD` are answered. An invisible letter ends it at once, so whoever tries TLS doesn't have to wait.
- `read_asked_path` turns the address into a path. It divides at every `/` first and reads `%2e` and the like after that. A name that is then `.` or `..`, or contains a `/`, gives 404. So no path leads
  out of the folder. A redirect is written from this path and not from what was asked, so it can't lead to another server.
- `add_html` and `add_link` write names into a page, so that a file's name can't bring its own HTML.

`serve.pwny` has 24 places for visitors (`Visitor`), and does for each in turn what is possible without waiting. A visitor first `ASKS`, then `GETS` the answer, and then `HAS_ALL`:

- The header and the lines of a folder go through `text`. A file goes from the disk into the connection in parts of 16 KiB, whenever there is room for a whole one.
- Every answer ends with the connection. A visitor gets the length of a file, but not of a list.
- If a file is removed or replaced on the way, or somebody presses Escape, `give_up_connection` sends a reset. So nobody takes half a file for a whole one.
- After the last byte, it waits for the other side to hang up, for at most 5 seconds. Hanging up at once could turn into a reset, and the end of the page would get lost.
- A question has to be there after 15 seconds. Whoever takes nothing for 30 seconds has to go.

### Names
`names.pwny` asks DNS servers which address a name has. `name_of_host` gives back the place of a name in `known_names`, and never waits. If the name is new, `run_names` asks
for it in the next `poll_network`. Whoever needs it looks at its state until that is no longer `ASKING`:

| State | Meaning |
|---|---|
| `ASKING` | a question is on its way |
| `KNOWN` | `address` is right until the tick `until` |
| `UNKNOWN` | there is no such name, or it has no address. This is remembered for a minute |
| `FAILED` | nobody could tell, and `why` says why. After two seconds, somebody can ask again |

- There are 32 places. A name stays for as long as its server allows, but from two seconds to one day. If all places are taken, the name that is right for the shortest time goes.
  All are forgotten when our address or the servers change.
- DHCP names up to three servers. The one that answered last is asked first. If it says nothing for a second, or has a problem, it's the next one's turn, and everybody gets
  two tries.
- An answer can say that a name is only another name for something else (CNAME). `read_answer` follows such aliases inside the answer, in any order. If the last one has no
  address there, it asks for that name. After eight aliases it gives up, because they could lead in a circle.
- An answer that is too long for a packet comes back cut off, with a mark. Then `ask_with_connection` asks the same server over TCP.
- Anybody could send an answer. It only counts if it comes from the server that was asked, to the right port, with the right number, and repeats the question. Port and number are
  random for every question.
- Names in an answer can lead to an earlier place in it, to save room. `read_name` only follows them further to the front, so it always comes to an end.
- Tasks ask with `CALL_ADDRESS`, or `address_of` in `system.pwny`. They sleep until `wake_for_names`.

### dig and whois
`dig` has one question at a time, in `lookup`, apart from the names that are remembered. An answer has to fulfil the same conditions as for those. It asks each server twice, two seconds
at a time. If the answer is cut off, it asks the same server over TCP. Nothing of what `dig` hears gets into the cache.

`show_records` prints the whole answer. For each kind, `show_inside` knows what is inside, and says if it makes no sense. Every length is compared with the end of the record, and
names may lead further to the front, but only visible letters are printed. Kinds that it doesn't know are shown as `\# LENGTH BYTES`, the way that RFC 3597 suggests.

`whois` sends one line to port 43 and prints what comes until the end, at most 128 KiB. `find_referral` looks for a line that names another server. It goes on there up to 4 times, always
to port 43, and never to the same server twice in a row. What the first server says is only shown if it doesn't know anybody else.

### sniff
`pass_frame` in `card.pwny` brings every frame to where it belongs, whether it comes from us, a guest or outside. So `note_frame` sees each one there exactly once. Only frames from us to
ourselves don't come through it, and `keep_own_frame` notes those. If `sniff` runs and the filter agrees, a copy goes into a ring of 4096 places (256 with little memory). The command
takes them out again and shows or saves them. If it is too slow for that, it says at the end how many are missing.

- `read_packet` checks the headers of a frame. Filters and `show_frame` only use what it found. Its checksums aren't checked, so `sniff` also shows frames that nobody will accept.
- A filter is a row of conditions, and `OR` divides it into groups. It is enough if all conditions of one group are fulfilled.
- `while` moves the second command to the start of the line, and runs it with `do_command`. The filter was read before, since the command uses the same words. For another half a second
  it notes the last answers.
- Usually the card only hands over what is for us, for a guest or for everybody. `--others` changes that with `hear_everything`. QEMU's card then hands over nothing for a second, so `sniff`
  waits that long before it begins. That's why it isn't the usual way.
- Files have the format pcap, with times in milliseconds, because our ticks don't know better.

### scan
`scan.pwny` has a number for each place, which is a computer or a port: not wanted, wanted, asked, or what came of it. `ask_places` goes through them, and a second time through those that
said nothing. The answers are noted while frames arrive: `receive_arp` calls `note_computer`, `receive_whole` calls `note_port`, and `receive_complaint` calls `note_blocked`.

- Computers are asked with ARP, at most 4096 at once, and only in our own network. If that is larger, `scan` alone looks at the 256 addresses around us.
- A port gets the first message of a connection, but there is no `Connection`. If it is open, `receive_tcp` doesn't know what the answer belongs to, and refuses it. So the other side forgets it at once.
- An answer only counts if it repeats the place of our first byte, which is random, and comes to our random port.
- `may_ask` limits the speed. If the PC was busy, at most 5 ms are caught up on.
- `next_on_way` decides what is outside. There, `may_leave` wants a typed `yes`, and 20 questions a second are the limit. Only single computers can be scanned there.

### connections, arp and route
`ways.pwny` only shows what others know. `put_in` and `taken_out` in a `Connection` count what its user has moved. What has arrived at the other side is `put_in` without what is
still in the buffer.

`neighbors` has 64 places for cards. If all are taken, whoever has said nothing for the longest time goes, but never the gateway. Each place remembers the card that the address had
before. `arp NAME` forgets the card first, so that it really asks.

### speed
`speed --listen` says `speed 1`, and then hears one line. The other side only goes on after that hello, so nobody else gets nonsense by mistake. Each direction has a connection of its own:

- After `down`, it sends random bytes until the other side hangs up, for at most 20 seconds.
- After `up`, it takes what comes for 5 seconds, and then answers with the number of bytes and of milliseconds, such as `3000000 5000`.
- Whoever receives measures, from the first byte on. What waits in the buffer of the sender doesn't count.
- It serves one caller at a time. The others wait, because they would share the line.

With an address that has a `/` in it, `speed` uses `follow_page` of `get.pwny` with `MEASURE`.

### Connections
`tcp.pwny` has up to 64 connections. `connect` starts one and gives back its number, and `connection_named` finds it again. Its user only uses its two
buffers, with `put_bytes` and `take_bytes`. Nobody waits in there:

- `receive_tcp` looks at a message right when it arrives. It moves data into the buffer and remembers in `answers_due` that the other side needs an answer.
- `run_tcp` runs after that, in every `poll_network`. It sends answers and data, and repeats what nobody has answered in time.
- `leave_connection` says that the user needs it no more. What is in the buffer still goes out. If the other side sends something that nobody will read, it hears
  that the connection is gone.

| State | Meaning |
|---|---|
| `FINDING` | asks for the card that leads there |
| `CALLING` | has asked, and nobody has answered yet |
| `ANSWERING` | both have asked |
| `OPEN` | data can go both ways. `ends`, `end_answered` and `in_ended` say who has finished |
| `RESTING` | both have finished. It stays for a minute, in case the last answer got lost |
| `BROKEN` | it didn't work, and `broken` says why |

- Both buffers are rings. Data that comes too early is put at its own place in the ring at once, and `early` remembers from where to where, for up to 128 parts.
- How long to wait for an answer follows from how long earlier ones took (RFC 6298), at least 200 ms. It doubles every time that nobody answers.
- If the other side has no room, it gets a single byte from time to time, so that a lost message about new room does no harm.
- A connection can have 512 KiB on its way to us and 256 KiB to the other side, or 64 KiB each if less than 64 MiB of memory are free. The header only has
  room for 64 KiB, so both sides agree on larger units (window scaling).
- `allowed` is how much may be on its way at once. It begins with 10 messages and grows by everything that arrives, until something gets lost. Then it's
  halved, and grows by only one message for each round trip (slow start and congestion avoidance, RFC 5681).
- Both sides say which parts they have beyond the first gap (SACK, RFC 2018). `next_gap` finds what is missing, and `send_repair` sends only that. If
  the other side doesn't say it, three equal answers in a row mean that the first message after them is missing (RFC 6582).
- Messages can also overtake each other. So repairs only begin when a gap is still there after a quarter of a round trip. If something arrives twice, the other side hears
  about it, because it was probably too impatient.
- A message must not be divided on its way. If it's too large for a line, the router there says how large it may be, and the connection goes on with smaller ones
  (path MTU discovery, RFC 1191), but never with less than 536 bytes of data. Other complaints only end a connection that isn't open yet, because ways can be
  repaired (RFC 5927).
- Everything begins at a random place, and a reset only counts at exactly the right place (RFC 5961). So nobody who can't see the frames can put bytes
  into a connection or end it.
- While `poll_network` runs, no task can play, since tasks could change the same connections.

### Callers
`listening.pwny` is the other side of that. After `listen(port)`, others can connect to that port. `next_caller(port)` gives back the connection of the one who has waited
the longest, or 0, and never waits itself. `stop_listening(port)` ends it, and whoever was taken before stays connected.

### Tasks with connections
Tasks use connections with the calls from `CALL_CONNECT` to `CALL_ADDRESS` (`network_calls.pwny`). `programs/web.pwny` and `programs/fetch.pwny` are a server and a client.

- A call can come while the system is in the middle of something, such as a guest's network card. So it never sends anything. It moves bytes between the task and the buffers, or
  leaves a note such as `leaves`, and `run_tcp` does the rest within a thousandth of a second. What we send to our own address waits in a ring for the same reason.
- `owner` says whose connection it is. For any other task, the number leads nowhere. `clear_square` calls `leave_all`, so nothing is left of a task that ended.
- A call that waits puts the task to sleep. `receive_tcp` calls `wake_owner` for everything that arrives on a connection, and then the task tries again.
- `CALL_MOVES` is for programs with several connections. It gives back control when something has happened since the last time, also if that was before the call. So nothing gets missed
  between looking at all of them and going to sleep.
- One call moves up to 64 KiB, because nothing else runs meanwhile. A task can have 24 connections and 4 ports, and gets none if memory is short.

### Too many callers
A caller has to be stopped from taking everything, also one who sends from made-up addresses:

- Until a caller has answered once, it only gets a place in `calls`, without buffers. There are 32, and one address gets up to 8 of them.
- When there is none left, nothing is remembered. What we would need later is in the place of our first byte: 24 bits of a SHA-256 over the addresses, the ports, the time and a
  secret, and 8 bits for the time and the size of messages (SYN cookies, RFC 4987). The caller sends that back, and it's good for one to two minutes. Such a connection
  works without larger windows and SACK, since nothing says that the caller knows them.
- 48 of the 64 connections can come from callers, so there are always places for our own calls. One address gets up to 16. For each port, 16 can wait to be taken.
  Whoever comes when there is no room hears nothing, and tries again by itself.
- A caller who says nothing for two minutes is asked if it's still there, and loses its place a minute later. A connection that nobody uses here any more, and whose other side takes
  nothing for two minutes, ends too.

## The desktop
The system starts with it, if there is a graphics card that `start_display` knows and at least 24 MiB are free. The
command `desktop` starts it too.

- It is put together in `screen`, a picture in ordinary memory. `changed` remembers which areas need to be drawn
  again, up to 16, and `update_screen` draws those and copies them to the card.
- Every drawing function cuts off what is outside the picture's `clip`. Drawing an area again means setting
  `clip` to it and drawing everything.
- Each window in `windows` has a picture of its own, so a program only draws when something in it changes. `order` has
  the open ones from back to front.
- `apps.pwny` knows by a window's number what it is called, how large it is, what it shows and what a click does.
  `update_app` is called when a window's `next` tick has come.
- The mouse's moves wait in the line that `keyboard.pwny` has for the system, and `follow_mouse` takes them.
- The letters are those of the text screen, saved before the first change to graphics. In a virtual PC there are none, so
  they come from the BIOS. Without any, there is no desktop.
- The Fonts window uses other letters, which the next section is about. All other windows still have those of the text screen.
- `idle` calls `run_desktop`, as it does for the network and the guests. So it goes on while a command waits.
- The text that the system prints goes to `own_screen` meanwhile, and `text` shows it again. The terminal is a
  window that compares `own_screen` with what it shows 50 times a second, and draws the letters that changed.
- A button that starts something calls `order_command`, which types a command for the shell. So everything runs in
  one place, after the command that is running now, and clicking teaches the commands.
- The Files window's buttons type commands like the others. `say_why` keeps the last problem in `shell_problem`, so the window can show why a command
  didn't work. `files_state` is another number after every change on the disk, and then the window lists its folder again.
- The Network window shows the same text as commands do. Between `catch_text` and `release_text`, everything that is printed goes into `caught_text` and nowhere else. `add_caught_lines`
  makes lines of it. Nothing may wait in between, and a crash ends it.
- For the traffic, `note_frame` hands every frame to `watch_frame`, but only while somebody looks. It keeps 64 of them until the next look, four times a second, and counts the others. The list has the
  last 96 lines.
- `Stop` sets `stop_ordered`, and `typed_letter` makes an Escape of that. So it reaches the command that is running, while everything from `order_command` waits for the prompt.
- After a click on a tool, the window shows the end of `own_screen`, since the terminal may be covered. Only the traffic stays, because there the tool can be seen at work.
- The editor has its text in one piece of memory, and moves everything behind the cursor for each letter. That is fast enough for 256 KiB. It keeps bytes that
  aren't letters, and shows them as `?`. Its text stays when the window closes. `text_mode` is what the line at the bottom is for right now: buttons, a new
  name, or the question about changes.
- The mouse wheel is the fourth byte of a move, and `wheel_app` gets it for the window in front.
- Keys are for the window in front. If that is the terminal, `next_letter` takes them as on the text screen.
  Otherwise `run_desktop` does and calls `key_app`. The serial port is always the shell's.

## Chess
`rules.pwny` is the move generator of `examples/13_perft.pwny`, with the numbers that tasks have for kinds of pieces.
`legal_targets` gives the squares where one piece may go. The game shows them, and `perft` counts with them, so the
published counts check exactly what the game uses.

`game` keeps every position. Taking a move back means going to the one before, and a repetition is found by
comparing. Playing at most 1000 moves, counting each side's, has to be enough.

The computer's side is a task, a queen called `opponent`, so the desktop goes on while it thinks. It sleeps until `asked` is
above `answered`. `ask_opponent` puts the position and the numbers of those before it there, and `go_on_with_game` looks for the
answer 20 times a second. If the game goes on somewhere else, `stop_asking` makes the search stop early. If somebody captures
the task, the game is one for two players again.

`saved_games.pwny` writes a game as text: who plays, and the moves such as `e2e4` or `h7g8q`. `follow_game` goes through such a file twice. The first
time it checks every word and every move on a board of its own, and only if all of it is right, the second time plays the moves in the window. So a wrong
file never harms the game that is there. A name that ends with `.chess` opens in the chess window, from Files too.

How it finds a move:

- `position_worth` rates a position: the pieces, and where they stand. With few pieces left, other places are good for the
  king, pawns should go on, and a king that is alone should be driven to the edge.
- `search` tries every move, every answer, and so on. It leaves out what can't change the result, because one side has something better
  (alpha-beta). It tries captures first, then moves that were good elsewhere, since a good first move saves the most work.
- Late moves in the list get a look that is less deep, and the full one only if they turn out well.
- At the end of a line, `settle` goes on with captures, so that no exchange is judged half-way. A check makes a line longer.
- `think` looks one move deep, then two, and so on, until its time is up. The last answer of a complete or half-done round counts.
- A position that was there before counts as a draw. `key_of` turns a position into one number to compare.
- Easy looks 1 move ahead, Medium 3. Hard has up to 5 seconds, which with KVM is about 6 moves in the middle of a game. All
  add some luck to what each move is worth, Easy most of all, so no two games are the same.

## Fonts
`fonts.pwny` needs nothing of the system, so tasks can use it, too. Whoever does gives it memory with `start_fonts`, best 1 MiB (`FONT_MEMORY`).

| Function | What it does |
|---|---|
| `next_sign` | reads the next sign of a text in UTF-8. Wrong bytes become U+FFFD, as many as in browsers |
| `sign_width`, `signs_width` | how far it is to the next letter, without drawing anything |
| `room_above`, `room_below` | how much room a line needs above and below the place where letters stand |
| `draw_sign`, `draw_signs` | draw into a `Picture`, and say how far they got |

A size is in dots, from 1 to 128. Styles can be added up: `BOLD_STYLE`, `ITALIC_STYLE` and `MONO_STYLE`, where all letters have the same width.

- `glyphs.py` takes the outlines from four DejaVu fonts, rounds them to 1024 units, and writes them as text, about 590 KB. `glyphs.pwny` explains the format.
- `find_outline` looks in the face for the style, and then in plainer ones. If none has the sign, there is a box.
- `put_outline` walks along the lines and curves. `add_in_row` notes for each dot how much more is covered than in the one on its left, and `glyph_of` adds that up. So every
  dot gets exactly the part that is covered, in 255 steps.
- The height is changed a little, so that small letters such as x are a whole number of dots high. Otherwise, their upper edges would be blurred.
- Widths are whole dots, too. Letters that belong closer together, such as AV, aren't moved.
- Italic letters are the upright ones, leaning by 11 degrees around the middle of a capital.
- `glyph_of` keeps the finished pictures in that memory, up to 3072. When it is full, it forgets all of them and starts again.
- Accents that are signs of their own have no width, and land on the letter before them. There is no writing from right to left, and nothing that joins letters.

`break_lines` in `fonts_window.pwny` breaks a whole file into lines once, and again when the size or the style changes.

## Guests
What a guest can expect is in [hypervisor.md](hypervisor.md). How it works here:

- `start` finds the name in the table on the packed disk, takes big pages for its memory, and calls `power_on`.
- While the shell waits for a key, it calls `idle`, which gives each guest a turn. A turn ends after 4 ms or
  when the guest sleeps. If all of them sleep, so does the real processor.
- `enter` does the switch. Our own interrupts stay on, so the timer always gets the processor back.
- `handle` looks at why the guest stopped. `prepare` gives it a waiting interrupt, or asks for a stop as
  soon as it can take one.
- Alt with F1, F2 or F3 is seen in the keyboard's interrupt, so no guest can prevent it. Our own text goes
  to a copy of the screen while a guest has the real one.
- A guest's text screen is compared with what is shown 50 times a second, and only changes are copied.
- For graphics, `show_graphics` and `hide_graphics` move the guest's pixels between the real card and its own
  memory, by changing eight entries in its nested page tables.

- On the desktop, `draw_guest` shows a guest in a window 25 times a second. A guest without the whole screen
  draws into a picture in memory anyway, so this only has to be copied. If it is larger than 800 x 600, it is made
  smaller by a whole number, and each dot is the middle of four if that number is 2.
- `pass_keys` gives the keys' numbers to the guest whose window is in front. After a click into it, `caught` is its
  window and the mouse's moves go to it, too. Alt+F1 sets `let_go`, again in the keyboard's interrupt.
- A guest chooses the size and place of its picture itself, so `draw_guest_picture` checks that all of it is inside
  the guest's 16 MiB.
- A guest's network card is a page of 2 MiB that it writes to without being stopped. `run_card` looks at it each
  time the guest stops, sends what is in the ring, and does the reset if the guest asked for one.
- `pass_frame` is the switch: it brings a frame to a guest, to PwnSlopSy itself, to the real card, or to all.
  The real card listens to the guests' addresses as well as its own.
- A frame for a guest whose ring is full waits in a queue of the guest's own, with room for 1024. The guest can't reach
  the queue. `empty_queue` hands over what waits, each time the guest stops.
- Every address in a guest's rings goes through `guest_place`, which only knows the guest's own memory. The
  registers are read again for each frame, because an answer may already have changed them.

## Tests
`tests/os.rs` starts it, types on its keyboard and serial port, and reads both screen and serial port.
`tests/pc/mod.rs` has the virtual PC for that. `tests/opponent.rs` runs the chess opponent on Linux. `tests/desktop.rs` uses the desktop. It learns the letters
from the text screen, and then reads what the desktop shows in pictures of it. `tests/guests.rs` runs guests.
The commands for files are in `tests/os.rs`, and also a PC that is turned off again and again while it copies.
`tests/files.rs` uses the files on Linux, with a disk in memory (`tests/files/disk.pwny`). It stops after every single write and looks at
what is left, also with some of the last writes missing, and it tries disks with wrong bytes.
`tests/tcp.rs` has two connections on Linux with a bad line in between (`tests/tcp/line.pwny`). Time is only counted there, so hundreds of transfers on
lines that lose, double, mix and only take small packets take seconds, and each can be repeated. Some of them forge headers, and on some one side listens, also during a flood of others who call. It also checks how long transfers take.
`tests/line.rs` starts two PCs with a bad line in between (`tests/pc/line.rs`). The line loses, doubles, damages and mixes up their frames, and also gives them addresses. One
gets 10 MB from the other, while 2 MB go the other way, and then saves a file that the other shows with `serve`. `PWNY_LINE_SEED=5` makes the line decide in another way.
`tests/records.rs` lets `records.pwny` show every kind of record, and damages each 8000 times (`tests/names/records.pwny`).
`tests/frames.rs` lets `frames.pwny` show frames of every kind, and damages each 4000 times (`tests/frames/show.pwny`).
`tests/http.rs` gives `http.pwny` answers of web servers in the same way, and addresses (`tests/http/answers.pwny`). More seeds: `PWNY_HTTP_SEEDS=100 cargo test --test http`.
It also asks `pages.pwny` right, wrong and damaged questions, and checks that no path leads out of the folder (`tests/http/questions.pwny`).
`tests/unpack.rs` compares `deflate.pwny` with zlib (`tests/unpack/cases.py`): everything that zlib can pack, blocks written by hand that it never makes, and 8000 damaged ones, which
have to be refused exactly when zlib refuses them. The pieces and the memory for unpacking lie right before memory that nobody may touch. More seeds: `PWNY_UNPACK_SEEDS=50 cargo test --test unpack`.
`tests/html.rs` gives `html.pwny` the pages of the tests that all browsers share (`tests/html/shared`), some of our own, and 1497 random ones with Chromium's trees. `trees.py` compares
the trees. `trouble.py` sends damaged, endless and very deep pages, and gives too little memory for others. More seeds: `PWNY_HTML_SEEDS=20 cargo test --test html`. With Chromium,
`python3 tests/html/chromium.py PROGRAM SEED 4000` compares new random pages. `PROGRAM` is made from `tests/html/tree.pwny`. The few differences are cases where
Chromium doesn't follow the standard, mostly about the character 0.
`tests/images.rs` reads 300 PNG and GIF pictures of every kind, made by `tests/images/cases.py`, which knows their dots, and 240 JPEG pictures with what libjpeg makes of them (`jpegs.dat`). Then it
reads 6000 damaged ones, with memory around them that nobody may touch. More seeds: `PWNY_IMAGE_SEEDS=50 cargo test --test images`. With Pillow and `cjpeg`, `python3 tests/images/jpegs.py PROGRAM 7` compares
new JPEG pictures, and with a file behind that it writes `jpegs.dat` again. `PROGRAM` is made from `tests/images/image.pwny`.
`tests/cookies.rs` has 94 questions about the rules for cookies, and 235 random walks through sites with what Chromium sent on each (`random.txt`). `tests/forms.rs` has 21 forms of our own, 300 random ones
with what Chromium sent for the same clicks and keys, and damaged ones with keys that make no sense. `python3 tests/forms/chromium.py PROGRAM SEED 300` compares new ones, and with a file behind that it
writes `random.txt` again. `tests/cookies/chromium.py` is the same for cookies. The programs are made from `form.pwny` and `jar.pwny`. In a few rare forms, Chromium does something else than the standard.
`tests/keeping.rs` asks `keeping.pwny` about 42 headers whose meaning is in the standard, 28 names for files, and 5000 headers of nonsense. `python3 tests/keeping/rules.py PROGRAM SEED` makes others, with a program from `rules.pwny`.
`tests/css.rs` compares all properties but one of each element with Chromium 150, for 780 pages: every element and kind of input, single rules, and 300 random pages (`tests/css/own.txt` and
`random.txt`). `trouble.py` sends damaged and endless sheets, some that take very long, and too little memory. More seeds: `PWNY_CSS_SEEDS=20 cargo test --test css`. With Chromium,
`python3 tests/css/chromium.py PROGRAM SEED 700` compares new random pages, `PROGRAM pages FILES` saved ones, and `PROGRAM own` writes `own.txt` again from `tests/css/pages.py`. It makes
a page that differs as short as it can. `PROGRAM` is made from `tests/css/show.pwny`. After changes in `standard.css` or `css_names.py`, run `python3 os/css_names.py`.
`tests/layout.rs` compares the place of every element and of every line of text with Chromium 150, for 450 pages: 96 of our own and 354 random ones (`tests/layout/own.txt` and `random.txt`).
Chromium gets letters for it that are as wide as ours (`fonts.py`). Every second page is laid out with another width first. `trouble.py` sends damaged, deep and endless pages, and gives too little
memory. More seeds: `PWNY_LAYOUT_SEEDS=20 cargo test --test layout`. With Chromium, `python3 tests/layout/chromium.py PROGRAM WIDTHS 7 150` compares new random pages, `PROGRAM WIDTHS pages FILES`
saved ones, and `PROGRAM WIDTHS own` writes `own.txt` again from `pages.py`. `PROGRAM` is made from `tests/layout/show.pwny` and `WIDTHS` from `widths.pwny`. About 9 of 10 new random pages are the same.
It also compares how 289 random pages without text are drawn (`painted.txt`): every seventh dot in both directions has to have nearly the color that it has in Chromium. `drawn.txt` has sums of our
own pictures of 15 more pages, with letters, controls, marks and boxes that scroll. They only show that something has changed: after a change that is meant, `python3 tests/layout/drawn.py PROGRAM FOLDER`
makes them again, and the pictures to look at. `paint_trouble.py` draws the pages of `trouble.py`, and checks that a page looks the same when it's scrolled. `python3 tests/layout/paint_chromium.py PROGRAM 7 400`
compares new random pages with Chromium. `PROGRAM` is made from `tests/layout/paint.pwny`. About 17 of 20 are the same, and without tables almost all.
The browser itself is in `tests/desktop.rs` (`browses_files`, `shows_pictures`) and `tests/network.rs` (`browses`, `browses_with_a_lock`, `sends_forms_and_keeps_cookies`, `keeps_things_on_the_disk`), with pages of plain colors, so that the tests can see what is where.
`tests/letters.rs` compares `fonts.pwny` with pictures made by FreeType (`tests/letters/freetype.txt`), and its UTF-8 with Rust's. It also draws every sign, with a place behind the memory
that has to stay as it is. `python3 tests/letters/freetype.py PROGRAM` compares all signs with FreeType, if that and the DejaVu fonts are installed. `PROGRAM` is made from `tests/letters/draw.pwny`.
`tests/names.rs` gives `names.pwny` right answers, whose result it knows, and damaged ones (`tests/names/answers.pwny`). Each lies right before memory that nobody may read. More
seeds: `PWNY_NAME_SEEDS=500 cargo test --test names`.
`tests/network.rs` is the other end of the network cable, with `tests/pc/net.rs`. `Peer` in there is the other side of a TCP connection, and decides about every
single message. `tests/virtualbox.rs` starts it in
VirtualBox, which gets a folder of its own for its settings, so your own PCs don't matter and aren't touched.
