# PwnSlopSy goes online: TCP, TLS 1.3, tools and a web browser

**Status:** steps 1 to 14 are done. `[x]` marks finished steps, and `docs/log.md` says how each was built.

**Goal:** PwnSlopSy opens `https://` pages in its own browser, checks who the server is, and has a full set of network tools. All of it in Pwny.

**Why PwnSlopSy:** CATG64 and InvisOS already have TLS 1.3 and a browser. PwnSlopSy only has ARP, ping, UDP, DHCP and names. Phase 8 improves the other two.

**Rules for every step**
- One commit with code, tests, README, docs, manual and log. `cargo test` passes first.
- Each step is pushed to `main` as soon as it's committed. If its tests fail, it isn't pushed.
- Each phase ends with something you can use.
- Everything that arrives from the network counts as hostile: every length is checked before use.
- (S), (M), (L) say how large a step is.

## Phase 1: Foundations
1. [x] (S) Tests on GitHub for every push: compiler, small PCs, manual examples. Guests need AMD-V and stay on your PC.
2. [x] (M) Larger programs: a disk image can hold 512 KB, and 420 are used. Load the rest above 1 MiB. **Done when** a 2 MB image starts in QEMU and VirtualBox.
3. [x] (M) `take_memory` and `give_memory` for pieces of any size. Pages alone are too coarse for a browser.
4. [x] (L) Protection between tasks: page tables for each task, programs outside the kernel's ring, system calls. **Done when** `lost` and a program that writes over the kernel only end themselves.
5. [x] (M) The date from the PC's clock, and good random numbers from `rdrand` mixed with timing. TLS needs both. Without a good source, TLS refuses to start.

## Phase 2: Files
6. [x] (M) A file system on a second disk: folders, names, sizes. A crash while writing must not damage other files.
7. [x] (S) Commands: `ls`, `cat`, `cp`, `mv`, `rm`, `mkdir`, `df`.
8. [x] (M) A Files window and a small text editor.
9. [x] (S) Chess games can be saved and loaded.

## Phase 3: TCP
10. [x] (L) TCP as a client: connect, send, receive, close, repeat what was lost, sort what arrives in the wrong order.
11. [x] (M) Window sizes, slow start and fast repeats, so that downloads are quick.
12. [x] (S) IP packets in several parts, and "unreachable" messages from routers.
13. [x] (M) TCP as a server: listen, several connections at once, limits against floods.
14. [x] (M) System calls for connections, so tasks can use the network without stopping the desktop.
15. [ ] (S) Names: a cache, several name servers, aliases, and answers over TCP.
16. [ ] (M) A test network that loses, doubles and reorders frames. **Done when** a 10 MB download arrives undamaged through it.

## Phase 4: Network tools
17. [ ] (S) `get URL`: HTTP/1.1 with redirects, chunks and saving to a file.
18. [ ] (S) `nc`: connect or listen, and pass text or files through.
19. [ ] (S) `trace`: the routers on the way. `ping` gets a count, sizes and statistics.
20. [ ] (S) `dig`: every kind of DNS record. `whois` for names and addresses.
21. [ ] (M) `sniff`: shows frames live with filters, and saves them for Wireshark.
22. [ ] (M) `scan`: which computers and ports answer, for your own network. It has a speed limit and asks before leaving the local network.
23. [ ] (S) `connections`, `arp`, `route`, and `speed` for measuring a line.
24. [ ] (M) `serve FOLDER`: a small web server, so the nine systems can load pages from each other.
25. [ ] (M) The Network window shows connections, live traffic, and buttons for the tools.

## Phase 5: Cryptography and TLS 1.3
26. [ ] (M) SHA-256, SHA-384, HMAC and HKDF.
27. [ ] (M) ChaCha20-Poly1305, and AES-128-GCM, which the standard requires.
28. [ ] (M) X25519 for the shared secret. Its time must not depend on the key.
29. [ ] (L) Checking signatures: ECDSA with P-256 and P-384, RSA with PSS and PKCS#1, and Ed25519.
30. [ ] (L) Certificates: read them, follow the chain, check names, dates and what each may be used for. Mozilla's list of authorities is on the disk.
31. [ ] (L) The TLS 1.3 handshake, records, new keys and a proper end. Only 1.3: older versions are refused with a clear message.
32. [ ] (S) `get https://`, `nc --tls`, and `tls HOST`, which shows a server's certificates and settings.
33. [ ] (M) Hard tests: the published test values, OpenSSL as the other side, and servers with expired, wrong or forged certificates. **Done when** every bad one is refused.

## Phase 6: The web browser
34. [ ] (M) Fonts: proportional letters in several sizes, bold and italic, and Unicode beyond ASCII.
35. [ ] (M) Unpacking gzip, which most sites send.
36. [ ] (L) HTML into a tree, forgiving about mistakes like other browsers.
37. [ ] (L) CSS: selectors, inheritance, colors, fonts, margins, borders.
38. [ ] (L) Layout: blocks, lines, lists and tables, then flexbox.
39. [ ] (M) The window: address line, back, forward, reload, scrolling, links, search in the page, and a lock that shows the certificate.
40. [ ] (M) Pictures: PNG, JPEG and GIF. Broken ones must do no harm.
41. [ ] (M) Forms, so that searching works. Cookies, kept apart for each site.
42. [ ] (S) Bookmarks, history, downloads and a cache on the disk.
43. [ ] (M) Tabs. Each page is a protected task of its own, so a crash only closes that tab.
44. [ ] (M) A fixed set of real pages as a test, compared as pictures. **Done when** Wikipedia, example.com and the PWNY page on GitHub can be read.

## Phase 7: JavaScript
45. [ ] (L) The language: parser and interpreter with functions, objects, closures and garbage collection.
46. [ ] (L) Pages: finding and changing elements, events, timers, `fetch`.
47. [ ] (M) Limits on time and memory for every page, and a switch to turn it off.

## Phase 8: More for all three systems
48. [ ] (M) IPv6 for PwnSlopSy: addresses, ping, names and TCP.
49. [ ] (M) Chat and file sending between the nine systems, over TLS.
50. [ ] (M) Chess over the network, person or computer, between any two PwnSlopSys.
51. [ ] (M) CATG64's guests go on while a shell command runs, so it can ping them.
52. [ ] (M) SSH as a client. It reuses most of phase 5.
53. [ ] (S) `os/nine.py --test` also downloads over TLS from each system to each.
54. [ ] (L) Sound, more processor cores, and starting through UEFI, one at a time.

## Good to know
- Phases 1 to 5 build on each other, so I'd keep their order. Phase 8 can be mixed in anywhere.
- We write the cryptography ourselves and no expert checks it. It's for learning and reading, not for banking or important passwords.
- Even with phase 7, large web apps such as YouTube or Gmail won't work. Pages for reading, searching and simple logins are the target.
- Phase 7 is the largest risk. The browser is already useful without it.

## Decided
- PwnSlopSy is the system for this.
- Protection between tasks (step 4) comes before the network.
- Steps 1 to 44 now, in order. JavaScript (phase 7) and phase 8 come later.
