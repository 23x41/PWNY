# PwnSlopSy

PwnSlopSy is an operating system written in Pwny. This chapter shows how to use it, how it works, and what is still planned.

## Starting it

You can start it and type on it. It's in the folder `os`, in several files:

```pwny file=os/pwnslopsy.pwny bare noserial ready="pwny> " keys=h,e,l,p,ret,m,e,m,o,r,y,ret until="free of 128\npwny" shot=1 caption="PwnSlopSy, photographed after the build typed help and memory."
```

```sh norun
$ pwnyc --bare os/pwnslopsy.pwny -o pwnslopsy.img
$ qemu-system-x86_64 -cpu max -drive format=raw,file=pwnslopsy.img
```

It starts with a desktop, and you can type in its terminal right away. On a PC with a graphics card that PwnSlopSy doesn't know, or with less than about 32 MiB of memory, there is only text.

{ix:PwnSlopSy}`help` lists the commands. `docs/os.md` in the project explains each file of the source.

It's meant for learning and for fun. It's small enough to read completely, and everything in it is written in Pwny with a little `asm`.

### In VirtualBox

{ix:VirtualBox}VirtualBox works too. This makes a PC with the right settings and starts it:

```sh norun
$ python3 os/virtualbox.py pwnslopsy.img
$ VBoxManage startvm PwnSlopSy
```

Run the first line again after you've built a new image, while the PC is off. Only one part of this chapter doesn't work there: VirtualBox doesn't offer *nested paging*, which PwnSlopSy needs to run other systems. Use QEMU for those.

## Tasks are pieces on squares

{ix:tasks}A running program is a *task*. Every task sits on a square, so there can be up to 64, and its piece says how important it is.

```drawing tasks
How the board can look with the system and six tasks.
```

The processor can only do one thing at a time, so tasks take {ix:turns}turns. A timer ticks, and when a task's ticks are used up, the next one gets to play. More valuable pieces get longer turns, with the values every chess player knows, in milliseconds. The king is the system itself and gets 10:

```drawing turns
Turns go around the board. Nobody waits forever.
```

One `board` can hold "all the tasks that are ready to run", and then choosing the next one takes only a few steps. This small program shows the idea, and PwnSlopSy has the same function:

```pwny want="a1 d1 b2 a1 d1 b2"
// The next ready square after `last`, starting again at a1 when there is none.
play next_task(board ready, black pawn last) -> black pawn {
    board after = (~{} << last) & ~{last};
    check ((ready & after) != {}) { checkmate first(ready & after); }
    checkmate first(ready);
}

play print_square(black pawn square) {
    black pawn[3] name = ['a' + square % 8, '1' + square / 8, 0];
    print(&name[0]);
}

opening {
    board ready = {a1, d1, b2};
    black pawn now = h8;
    white rook turn = 0;
    perpetual (turn < 6) {
        now = next_task(ready, now);
        print_square(now);
        print(" ");
        turn = turn + 1;
    }
}
```

Here a program counts to ten, once a second, while another one looks for a way for the knight across the board. The letters and numbers in front say which square a line came from:

```pwny file=os/pwnslopsy.pwny hide bare noserial ready="pwny> " keys=s,t,a,r,t,spc,c,o,u,n,t,ret,s,t,a,r,t,spc,t,o,u,r,ret,b,o,a,r,d,ret until="2 2" shot=1 caption="A pawn counts on a2, while a knight on b1 has found its way."
```

`start perft` counts chess positions with the move generator from {ref:perft}, and compares them with the published numbers. The chess game uses the same rules.

Tasks go wrong sometimes. If one resigns, or the processor finds a mistake, only that piece is captured. `start blunder` and `start lost` show both.

### Everybody has their own board

{ix:protection}{ix:system calls}Each task is a program of its own, with memory of its own. Everything else is out of its reach: the memory of the others, the system, the screen and all hardware. The processor itself takes care of that. It looks up every address in the task's page tables, and refuses instructions that only the system may use.

So how does `print` still work? A task can ask for something with `int 48`, a *system call*. It puts a number into `rax` that says what it wants, and the system decides. `os/system.pwny` has functions for them:

```pwny file=os/programs/count.pwny part
```

`start vandal 0` up to `start vandal 27` try to do harm, each in another way. One writes over the system, one wants to turn off interrupts, one takes all the memory it can get. Try them. Only the vandal gets captured:

```pwny file=os/pwnslopsy.pwny hide bare noserial ready="pwny> " keys=s,t,a,r,t,spc,v,a,n,d,a,l,spc,0,ret,s,t,a,r,t,spc,v,a,n,d,a,l,spc,5,ret,b,o,a,r,d,ret until="g  h" shot=1 caption="Two pawns tried to do harm. The king is still well."
```

{ix:`import`, a program}Your own program gets into PwnSlopSy with a file in `os/programs/` and one line in `os/programs.pwny`, plus an entry in the list below it:

```pwny part
import "programs/count.pwny" to COUNT;
```

## Memory is boards, too

{ix:memory management}An operating system hands out memory in {ix:pages of memory}*pages* of 4 KiB and has to remember which ones are free. One square per page means that one `board` keeps track of 256 KiB, and PwnSlopSy has an array of 12288 boards, enough for 3 GiB.

Taking a page means taking a square off the board:

```pwny want="page 0, page 1, 62 left"
play take_page(queen<board> free) -> black pawn {
    check (*free == {}) { resign "out of memory"; }
    black pawn page = first(*free);
    *free = *free & ~{page};
    checkmate page;
}

opening {
    board free = ~{};                  // all 64 pages are free
    print("page ");
    print_int(promote take_page(&free) to white rook);
    print(", page ");
    print_int(promote take_page(&free) to white rook);
    print(", ");
    print_int(promote count(free) to white rook);
    print(" left");
}
```

## The shell

{ix:shell}These are the commands:

| Command | What it does |
|---|---|
| `help`, `help network` | lists the commands |
| `board`, `tasks` | show the tasks as pieces on squares, or as a list |
| `programs` | lists the programs that can be started |
| `guests` | lists the virtual PCs, which come later in this chapter |
| `start tour` | starts a program or a virtual PC |
| `capture b1`, `capture tour` | ends a task: its piece leaves the board |
| `show catg64` | shows the screen of a virtual PC |
| `net` | shows the network card, and the address it got |
| `ping 10.0.2.2`, `ping example.com` | asks somebody to answer, four times |
| `ping example.com 10 1000` | the same ten times, with 1000 bytes each |
| `trace example.com` | lists the routers on the way to somebody |
| `host example.com`, `host` | finds the address of a name, or shows the names it knows |
| `dig example.com mx`, `dig 1.1.1.1` | shows what DNS knows about a name or an address |
| `whois example.com` | shows to whom a name or an address belongs |
| `sniff`, `sniff tcp port 80` | shows the frames that pass by |
| `sniff dns > names.pcap` | saves them for Wireshark |
| `scan` | shows which computers are in your network |
| `scan 10.0.2.2`, `scan 10.0.2.2 1-1024` | shows which ports of a computer are open |
| `connections` | shows who is connected, and which ports listen |
| `arp`, `route` | show the cards nearby, and which way messages take |
| `speed http://example.com/large` | measures how fast a page comes |
| `speed 10.0.0.7`, `speed --listen` | measures the line between two PwnSlopSys |
| `get example.com`, `get example.com page` | shows a page from a web server, or saves it as a file |
| `browse example.com` | shows it in the browser |
| `cookies`, `cookies forget` | shows what web sites have left here, or throws it away |
| `bookmarks`, `history`, `cache` | what the browser keeps on the disk. `help browser` shows more |
| `serve /pages`, `serve /pages 8000` | shows a folder to web browsers |
| `nc example.com 80 hello` | connects to a port, sends words, and shows the answer |
| `nc 10.0.2.2 9000` | sends what you type |
| `nc 10.0.2.2 9000 < note.txt` | sends a file, and with `>` it saves what comes |
| `memory` | shows how much memory is free |
| `ls`, `cat` and others | use files, see below |
| `time`, `date` | show the time since the start, and the clock in Greenwich |
| `random` | shows 32 random bytes that nobody can guess |
| `desktop`, `text` | show the desktop, and go back to text |
| `clear`, `restart` | empty the screen, start the PC again |
| `test`, `crash`, `log` | try out the memory, show the crash screen, watch the virtual PCs |

`crash` makes the system itself do something wrong. The king can't be captured, so this is the end of the game: a red screen says what happened and where.

## Files

{ix:files}{ix:disk, for files}Files are on a second disk. This makes one with 64 MiB and starts a PC with it:

```sh norun
$ python3 os/files.py make files.img 64
$ qemu-system-x86_64 -cpu max -drive format=raw,file=pwnslopsy.img \
    -drive format=raw,index=2,file=files.img
```

PwnSlopSy says `Files: 63 of 64 MiB free` while it starts. Without such a disk, everything else works as before. These are the commands:

| Command | What it does |
|---|---|
| `ls`, `ls docs` | shows what is in a folder |
| `cd docs`, `cd ..` | goes to another folder, or to the one around it |
| `cat note.txt` | shows a file, at most its first 64 KiB |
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
| `format`, `format 3` | lists the disks, or makes one ready for files |

The prompt shows the folder you're in, such as `pwny /docs>`. {ix:path}A *path* says where something is: `/docs/note.txt` starts at the outermost folder, and `note.txt` in yours. A name with spaces needs quotes, as in `cat "my file"`.

!!! blunder "Gone is gone"
    `cp`, `mv` and `write` replace a file that has the name already, and nothing brings back what `rm` removed. `format` refuses a disk with something on it. With `erase` after the number it doesn't.

This function sorts the names for `ls`. It's called {ix:Shellsort}Shellsort: first it compares names that are far apart, then closer ones, and at the end neighbors:

```pwny file=os/file_commands.pwny take=sort_listing
```

A disk is like memory: blocks of 4 KiB, and one square on a board for each. But memory is empty after a crash, and a disk isn't. If the PC stops while a file is being saved, a block could be used and free at the same time.

{ix:journal}So each change is written into a *journal* first, all of it. Only then the blocks themselves change. If the PC stops in the middle, one of two things is true: the journal is complete, and the change is finished at the next start, or it isn't, and nothing has happened yet. It's like writing down a move before playing it.

A disk also likes to write things in another order than it was told to. This function waits until everything so far is really there:

```pwny file=os/drives.pwny take=flush_files
```

A test stops the PC after every single write, thousands of times, and checks that nothing is broken or lost.

## The network

{ix:networking}{ix:DHCP}{ix:DNS}QEMU gives every PC a network card, and answers for a small network behind it. PwnSlopSy asks that network for an address while it starts. After that it can ask others, here QEMU itself at `10.0.2.2`:

```pwny file=os/pwnslopsy.pwny hide bare noserial ready="pwny> " keys=p,i,n,g,spc,1,0,dot,0,dot,2,dot,2,ret,n,e,t,ret until="names from" shot=1 caption="QEMU answers, and net shows what PwnSlopSy knows about the network."
```

Everything travels in *frames* of up to 1514 bytes. The card writes them into memory by itself, and PwnSlopSy looks for new ones whenever it has time:

```pwny file=os/card.pwny take=poll_network
```

Each kind of question has its own layer inside the frame, like boxes in boxes. A ping is an ICMP message in an IP packet in an Ethernet frame. All numbers in them have their highest byte first, the other way around than in x86 memory, so small functions turn them:

```pwny file=os/bytes.pwny take=get16b
```

### Names

{ix:names, on the network}{ix:DNS}Computers have numbers as addresses, and people like names. *DNS servers* know which address belongs to `example.com`, or whom to ask. PwnSlopSy hears from the network which servers there are:

```sh norun
pwny> host example.com
```

{ix:cache}It remembers each answer for as long as the server allows, so it doesn't have to ask again for every page. Such a memory is called a *cache*. `host` alone shows what is in it.

In an answer, a name is written in parts, each with its length in front. To save room, the rest of a name can be a hint: "it goes on like at place 12". A hint that leads to itself would never end, and somebody could send one on purpose. So each hint has to lead further to the front than all before it:

```pwny file=os/names.pwny take=read_name
```

A name can also be an {ix:alias, of a name}*alias*, which only leads to another name. Those can run in a circle too, so PwnSlopSy gives up after eight.

{ix:dig, command}{ix:records, of names}DNS knows more than addresses. Each piece is a *record*, and `dig` shows records of any kind. `MX` says who takes the mail for a name, `NS` who is responsible for it, and `TXT` is any text:

```sh norun
pwny> dig example.com mx
pwny> dig 1.1.1.1
```

The second line asks for the name of an address. DNS keeps those as names, too, with the numbers backwards: `4.3.2.1.in-addr.arpa` for `1.2.3.4`. That's because in a name, the most important part comes last, but in an address it comes first.

{ix:base64}Some records have keys and signatures in them. Those are only bytes, so `dig` writes three bytes as four letters. 64 different letters are enough for that, which gives this way of writing its name, *base64*:

```pwny file=os/records.pwny take=show_base64
```

{ix:whois, command}`whois` asks to whom a name or an address belongs. No server knows that for all of them, so it begins with one that knows whom to ask, and goes on from there.

### Connections

{ix:TCP}{ix:connection}A frame can get lost, and two frames can arrive in the wrong order. Web pages and most other things need every byte, once, in the right order. *TCP* makes that out of frames: every byte has a number, and the other side keeps saying up to which one it has everything. What isn't answered in time is sent again.

`nc` connects to another computer. Computers have 65535 numbered doors, called {ix:port}*ports*, and web servers wait behind number 80. This asks one for a page:

```sh norun
pwny> nc example.com 80 GET / HTTP/1.0\nHost: example.com\n
```

The numbers of bytes have 32 bits. After 4 GiB they start again at 0, so 5 can come after 4 billion. This function knows that. It counts from `b` on, and whatever is less than half of all numbers ahead is later:

```pwny file=os/tcp.pwny take=later
```

{ix:slow start}How much can be on its way at once? Nobody knows, because nobody knows the whole line. So a connection begins with a little and sends twice as much after each answer. At some point a queue on the way is full, and something gets lost. From then on it takes half of that, and only tries slowly whether there is room for more. This function decides, each time that `bytes` have arrived:

```pwny file=os/tcp.pwny take=allow_more
```

Everybody does it this way, so thousands of connections can share a line, and none of them has to be told.

{ix:listening}With `--listen`, `nc` waits for others to connect. They get the words, and what they say appears on the screen:

```sh norun
pwny> nc --listen 80 HTTP/1.0 200 OK\n\nHello from a chess board
```

Without words, `nc` sends each line that you type. Ctrl+D says that nothing more follows, and Escape ends the connection. If something arrives while you're in the middle of a line, your line moves behind it.

{ix:files, over the network}It can also pass on files. On one PC, `>` saves what comes, and on the other, `<` sends a file there:

```sh norun
pwny> nc --listen 9000 > copy.txt
pwny> nc 10.0.0.7 9000 < note.txt
```

{ix:reset, of a connection}What if you stop in the middle? A connection can end in two ways. Usually, one side says "that was all". But then half a file would look like a whole one. So `nc` sends a *reset* instead, which means that something went wrong, and the other side saves nothing. This is the end of a connection that somebody has left, in both ways:

```pwny file=os/tcp.pwny take=let_go
```

### Pages

{ix:HTTP}{ix:get, command}{ix:web pages}Web servers speak *HTTP*: a question in a few lines of text, then an answer that begins with a few lines about the page. `get` does that for you:

```sh norun
pwny> get example.com
pwny> get http://example.com/index.html /docs
```

The first one shows the page, the second saves it in the folder `/docs`. {ix:redirect}Often the answer is only "it's somewhere else". Such a *redirect* can say `../b/page`, starting from where you are. This function follows the dots, and never goes back further than to the beginning:

```pwny file=os/http.pwny take=tidy_path
```

A redirect can lead to another one, and at worst back to the first. So `get` gives up after ten.

{ix:chunk}How does it know that a page is complete? Either its length stands in front of it, or it comes in *chunks*, each with its own length, and one of length 0 at the end. If the connection ends before that, the page isn't saved, and a file that had the name before stays as it was. With `https://` in front, the page is encrypted, which is what the end of this chapter is about.

### Packed pages

{ix:gzip}{ix:packed pages}{ix:compression}Texts repeat themselves, and web pages do it even more. So most servers send pages packed with *gzip*, and `get` unpacks them. The article about chess in Wikipedia has 1.5 MB, but only 220 KB of that are on the line:

```sh norun
pwny> get https://en.wikipedia.org/wiki/Chess chess
/chess: 1528154 bytes in 489 ms, packed 220421
```

{ix:Huffman codes}Packing uses two ideas. The first one is to say "the same as 40 letters ago, for 12 letters" instead of repeating something. The second one is that frequent letters get short codes, and rare ones get long codes, as in Morse code. A code of 1 to 15 bits replaces the usual 8. Each page brings its own list of codes, and even that list is packed.

Following the first idea is only copying, with one surprise. How can something repeat what was 1 letter ago, for 100 letters? Only one of these letters is there yet. The answer is to copy one byte after the other. Each is there when it's needed, and you get 100 times the same letter:

```pwny file=os/deflate.pwny take=repeat_bytes
```

{ix:window, for unpacking}Nothing may go back further than 32 KiB, so that much memory is enough for a page of any length. When this *window* is full, it begins again at its start.

Whoever made the page may want to harm you. A page could ask for something from before its beginning, where the secrets of another page might still be, so PwnSlopSy refuses that. And 100 KB can unpack to 100 MB. So `get` still listens to Escape while it unpacks, and stops when the disk is full. A checksum at the end shows whether everything is right, and only then is the page saved.

If a name ends in `.gz` or `.tgz`, `get` saves the packed file as it is.

### What a page means

{ix:HTML}{ix:html, command}{ix:tree, of a page}A page is a text with *tags* in it. `<b>` says that bold letters begin, and `</b>` that they end. A browser makes a tree from that: the page has paragraphs inside, and a paragraph has texts and bold parts inside. `html` shows this tree for a saved page:

```sh norun
pwny> write page '<title>a&amp;b</title><p class=x>1<b>2<p>3<li>4'
pwny> html page
<html>
  <head>
    <title>
      "a&b"
  <body>
    <p class="x">
      "1"
      <b>
        "2"
    <p>
      <b>
        "3"
    <li>
      <b>
        "4 "
10 elements, without a modern <!doctype html>
```

This page is full of mistakes, and still there is no message about them. {ix:mistakes, in pages}Nobody would use a browser that refuses pages, so browsers have always guessed what was meant, each in its own way. Today, a standard says what comes of every possible mistake, and PwnSlopSy follows it. Here it added `<html>`, `<head>` and `<body>`. A paragraph can't be inside another one, so the second `<p>` ended the first. But nobody ended the `<b>`, so bold letters go on in the next paragraph, and that needs a `<b>` of its own.

While it reads, PwnSlopSy keeps a list of the elements that are open. This function closes those that end without being asked, such as a paragraph or an item of a list:

```pwny file=os/html.pwny take=close_implied
```

Tables are the strangest part. Words between two cells have no place there, so they move in front of the table. And what `&amp;` means is in a list of 2231 names, from `&AElig;` to `&zwnj;`. `&lt;` is the one for `<`, which would begin a tag otherwise.

If a page needs more memory than `html` has for it, its end is missing, and `html` says so.

### How a page looks

{ix:CSS}{ix:style, command}{ix:sheet, of a page}The tags only say what something is. How it looks is written in *sheets*, in a language with the name CSS. A sheet has rules, and each rule says for which elements it is, and what it wants from them. `style` collects everything that the sheets of a saved page say about an element:

```sh norun
pwny> write page '<link rel=stylesheet href=look.css><h1 class=top>Hi</h1>'
pwny> write look.css 'h1 { color: red } .top { margin: 2px 4px }'
pwny> style page .top
<h1 class="top">
  font-size: 32px
  font-weight: 700
  color: rgb(255 0 0)
  display: block
  margin-top: 2px
  margin-right: 4px
  margin-bottom: 2px
  margin-left: 4px
the only element that fits
```

{ix:selector}What stands behind the page is a *selector*, as in front of a rule. `h1` means all elements with this name, `.top` those with this class, and `.menu a` all links somewhere inside of a menu. If several elements fit, you see the first one. `style` only shows what isn't as usual. Nobody asked for large and bold letters here: that is in a sheet of PwnSlopSy's own, which says how pages look that say nothing about it.

{ix:cascade, in CSS}Rules often want different things. Then the more exact one wins: a class counts more than a name, and an id counts more than any number of classes. Between equal ones, the last one wins. But what is marked with `!important` is stronger than all of that, and there the order of who wrote it turns around, so that a page can't take away what you need:

```pwny file=os/style.pwny take=rank_of
```

The whole answer is one number. Of two rules, the one with the larger number wins, and no other question is needed.

{ix:inheritance, in CSS}Some things go from an element to everything inside, such as the color and the letters. Others don't, such as margins and borders, or every word in a box would have a box of its own.

A page can link to sheets that aren't there. `style` looks for them where the link says, seen from the page, and tells you how many are missing. It also ignores some newer parts of CSS, such as `display: grid`. Pages usually have something for older browsers, and PwnSlopSy takes that.

### Where everything is

{ix:layout, of a page}{ix:layout, command}When every element has its style, the page still has no shape. The *layout* gives everything its place. `layout` shows it, here for the same page as above:

```sh norun
pwny> layout page .top
<h1 class="top">
  a block
  12 from the left, 8 from the top
  1000 wide, 38 high
  margin 2 4 2 4
  1 line
the only element that fits
```

All numbers are in dots. Four numbers in a row are for the top, the right, the bottom and the left. The page is as wide as the screen, so 1024 dots.

{ix:block, in a page}Most elements are *blocks*. A block is as wide as what is around it, and stands below the one before. Words are put into lines, and a line ends where the next word doesn't fit. So widths are known from the outside, but heights come from the inside: nobody knows how high a block is before everything in it has its place. That's why the layout begins with the whole page, goes inside, and has the heights on its way back.

{ix:margins, of a page}This title wants 2 dots of space above, and the page itself has 8 around it. Still the title begins at 8, not at 10. Margins that meet don't add up. Only the largest one counts, or two paragraphs would be twice as far from each other as from a picture. Margins can also be below 0, which pulls things together. So two numbers are enough for any amount of margins:

```pwny file=os/layout.pwny take=join_margin
```

{ix:table, in a page}{ix:flexbox}Not everything is a block. Something can *float* at the side, and then lines make room for it. In a table, all cells in a column are as wide as the one that needs the most. And in a *flexbox*, the parts share the room that is left, as the page wants it. `layout` says what kind an element is.

An element that is hidden has no box at all. `layout` doesn't load pictures, so they are only as large as the page says. In the browser, they have their real size. `display: grid` and `transform` are ignored.

### Your own pages

{ix:serve, command}{ix:web server}PwnSlopSy can also be the server. This shows a folder to every browser in your network, and to `get` on another PwnSlopSy:

```sh norun
pwny> mkdir /pages
pwny> write /pages/index.html <h1>Hello from a chess board</h1>
pwny> serve /pages
```

If a folder has a file with the name `index.html`, visitors see that, and otherwise a list of what is in it. Each question appears as a line on your screen. Escape ends it.

Everybody who can reach your PC can read everything in that folder, so think about what is in there. But nobody may get out of it. In a path, `..` means one folder back, and `/../secret` would lead to a file next to the folder. Somebody could even hide the dots and write `%2e%2e`. So PwnSlopSy decodes each name first, and then looks at it:

```pwny file=os/pages.pwny take=read_asked_path
```

{ix:HTML, names in}The names of files can be dangerous, too. Somebody could call a file `<script>`, and a browser would take that for a part of the page. So these letters are written in another way:

```pwny file=os/pages.pwny take=add_html
```

### Watching frames

{ix:sniff, command}{ix:frames, watching}`sniff` shows what really travels through the cable, one line for each frame. It can watch while another command runs:

```sh norun
pwny> sniff not arp while get example.com
pwny> sniff tcp port 80 or dns
```

The first line shows how a page arrives: a question for the name, the start of a connection, the page itself, and the end. In a filter, all conditions have to be right, `not` turns one around, and `or` begins another group. This function decides about each frame:

```pwny file=os/frames.pwny take=is_wanted
```

{ix:Wireshark}{ix:pcap}With `> FILE`, `sniff` saves the frames instead. *Wireshark*, a program for other systems, can open the file and explains every byte. The format is simple. After 24 bytes for the whole file, each frame follows with its time and its length in front:

```pwny file=os/sniff.pwny take=write_frame
```

Whatever isn't encrypted, everybody on the way can read like this. That's why web pages with `https` are encrypted. Only watch networks that belong to you, or where you were allowed to.

### Looking around

{ix:scan, command}{ix:ports, open}`scan` shows who else is in your network. With the name of a computer, it shows which of its ports are open:

```sh norun
pwny> scan
pwny> scan 10.0.2.2
pwny> scan 10.0.2.2 22,80,8000-8100
```

For computers, it asks every address with ARP who has it. For ports, it sends the first message of a connection. An open port answers "fine", a closed one refuses, and a *silent* one says nothing, usually because a firewall throws the question away. If somebody on the way refuses it instead, the port is *blocked*. An answer only counts if it comes to the right port and knows a random number from the question:

```pwny file=os/scan.pwny take=note_port
```

{ix:speed limit}Too many questions at once disturb small devices, and get lost. So `scan` has a speed limit, 200 a second or what `--speed` says. This function decides when the next one may go out:

```pwny file=os/scan.pwny take=may_ask
```

Open ports are like doors, and trying the doors of strangers isn't polite. In some countries it can even be forbidden. So before `scan` leaves your own network, it asks if you are allowed to, and then sends at most 20 questions a second. Only scan what belongs to you, or where you were allowed to.

### Cards, ways and speed

{ix:arp, command}{ix:card, of a neighbor}Inside a network, a frame needs the number of a card, not only an address. `arp` shows which cards PwnSlopSy knows, and `route` which way a message takes:

```sh norun
pwny> arp
pwny> route example.com
pwny> connections
```

{ix:route, command}{ix:gateway}Whoever is in your network gets the frame directly. Everything else goes to the *gateway*, a router that knows more. One question decides that: is the first part of both addresses the same? How long that part is, the {ix:mask, of a network}*mask* says:

```pwny file=os/internet.pwny take=next_on_way
```

Everybody can claim to have an address, and ARP believes it. So `arp` tells you if an address has another card than before, or if two addresses share one. Often that's harmless, such as a new PC. But if it's the gateway, somebody may want to read along.

There is room for 64 cards. If a new one comes, whoever has been silent the longest has to go, but never the gateway:

```pwny file=os/internet.pwny take=remember
```

{ix:connections, command}`connections` lists every connection, with its state and how many bytes went each way.

{ix:speed, command}{ix:line, measuring}How fast is a line? `speed` with the address of a large page loads it and throws it away. Between two PwnSlopSys it measures both directions. One listens, and the other asks:

```sh norun
pwny> speed --listen
pwny> speed 10.0.0.7
```

The one who receives has to measure. The sender only knows what it has put into its buffer, and not what has arrived. The clock starts with the first byte:

```pwny file=os/speed.pwny take=measure
```

### Too many callers

{ix:SYN cookie}{ix:flood}Whoever calls sends a first message, PwnSlopSy answers, and the caller confirms. In between, PwnSlopSy has to remember the caller. Somebody can use that: they send thousands of first messages from made-up addresses, and never confirm, until there is no room for anybody else.

So when its 32 places are taken, PwnSlopSy remembers nothing any more. It hides what it needs in its answer, as a number that only it can calculate. A real caller sends the number back:

```pwny file=os/listening.pwny take=make_cookie
```

### Programs on the network

Programs can use connections too, with system calls. This one waits at a port, and says hello to everybody:

```pwny part
import "../system.pwny";

opening {
    listen(7);
    perpetual (true) {
        black rook number = next_caller(7, FOREVER);
        put_all(number, underpromote "hello\n" to black rook, 6);
        leave_connection(number);
    }
}
```

While it waits it sleeps, and the desktop goes on. A connection belongs to the program that has it. Nobody else can use its number, and when the program ends, the connection ends too.

PwnSlopSy has two such programs. `web` is a small web server, and `fetch` gets something from one, here from itself:

```pwny file=os/pwnslopsy.pwny hide bare noserial ready="pwny> " keys=s,t,a,r,t,spc,w,e,b,ret,p,i,n,g,spc,1,0,dot,0,dot,2,dot,2,ret,s,t,a,r,t,spc,f,e,t,c,h,spc,1,0,dot,0,dot,2,dot,1,5,spc,8,0,spc,slash,ret until="fetch is done" shot=1 caption="A bishop gets a page from a rook. The long number is its SHA-256."
```

### A bad line

How do you know that all this works, if a good line hardly ever loses anything? You build a bad one. A test starts two PCs and carries every frame from one to the other itself. Of 1000 frames it loses 20 and sends 20 twice. In 5 it turns a bit around, and 100 come late, so that others overtake them. Then one PC gets 10 MB from the other:

```sh norun
$ cargo test --test line -- --nocapture
```

{ix:checksum}At the end, both SHA-256 have to be the same. A wrong bit is found by the *checksum* in each message: all its numbers added up. If the sum is wrong, PwnSlopSy throws the message away, as if it had never come, and the other side sends it again.

### The way there

{ix:trace, command}{ix:router}A packet to somebody far away passes many *routers*, and nobody knows the whole way. Still, `trace` can find it:

```sh norun
pwny> trace example.com
```

Each packet carries a number, and every router takes one away from it. If nothing is left, the router throws the packet away and complains to the sender. That's there so that no packet runs in circles for ever. `trace` sends one that may pass only one router on purpose, and the first router tells its name. Then it sends one that may pass two:

```pwny file=os/internet.pwny take=send_echo
```

Some routers never complain. Then `trace` says `no answer`, and goes on with the next one. In QEMU, the first step is QEMU itself.

### Complaints and parts

{ix:ICMP}A router that can't pass a packet on sends its beginning back, with a number for the reason. `ping`, `host` and `nc` show it in words:

```pwny file=os/internet.pwny take=complaint_text
```

Anybody could send such a complaint, though. So it only counts if the packet in it is one that PwnSlopSy has really just sent.

{ix:fragments}A packet can have up to 65535 bytes, but a frame only 1514. A larger one travels in several parts, and each says where it belongs. They can arrive in any order, so PwnSlopSy marks on boards which places are filled. When no square is empty any more, the packet is whole.

A frame can come from anyone and say anything. So every length in it is compared with what really arrived before it is used.

### Keys out of a secret

{ix:TLS}Whatever PwnSlopSy sends can be read and changed on the way. *TLS* prevents both, and is made of several pieces. The next pages show them one by one, and then how they fit together.

{ix:hash}{ix:SHA-256}A *hash* such as SHA-256 makes 32 bytes out of any amount of data. Change one bit, and all of them look different. But a hash alone doesn't stop anybody: whoever changes a message can hash it again.

{ix:HMAC}*HMAC* mixes a key into the hash. Only somebody with the key can make the right one, so it shows who a message is from:

```pwny
import "crypto/hmac.pwny";

play sign(queen<black pawn> key, queen<black pawn> message, black rook bytes) {
    Hmac mac = NEW_HMAC;
    hmac_start(&mac, 32, underpromote key to black rook, 6);
    hmac_add(&mac, underpromote message to black rook, bytes);
    black bishop[8] result = [0; 8];
    hmac_end(&mac, underpromote &result[0] to black rook);
    print(message);
    print(": ");
    print_int(promote result[0] to white rook);
    print("\n");
}

opening {
    sign("secret", "e2 to e4", 8);
    sign("secret", "e2 to e3", 8);
    sign("Secret", "e2 to e4", 8);
}
```

This prints only 4 of the 32 bytes, as a number. The 32 in `hmac_start` stands for SHA-256. With 48, it's SHA-384.

{ix:HKDF}Two computers with TLS share one secret, but they need several keys: one for each direction, and new ones later. *HKDF* makes them. Each key is an HMAC of the one before, of what the key is for, and of a number:

```pwny file=os/crypto/hmac.pwny take=hkdf_expand
```

Knowing one of these keys doesn't help with finding another.

### Sealed data

{ix:cipher}{ix:encryption}With such a key, a *cipher* makes data unreadable for everybody else. PwnSlopSy knows the two that matter most in TLS: {ix:ChaCha20}ChaCha20 and {ix:AES}AES. Both come with a *tag* of 16 bytes, which is like an HMAC but faster. It shows if anybody changed something:

```pwny
import "crypto/seal.pwny";

opening {
    black pawn[32] key = [7; 32];            // a real one has to come from HKDF
    black pawn[12] once = [1; 12];
    black rook nonce = underpromote &once[0] to black rook;
    black pawn[25] text = [0; 25];           // 8 letters, the tag and a 0
    black rook at = underpromote &text[0] to black rook;
    copy(at, underpromote "e2 to e4" to black rook, 8);

    Seal seal = NEW_SEAL;
    seal_start(&seal, CHACHA20_POLY1305, underpromote &key[0] to black rook);
    close_seal(&seal, nonce, 0, 0, at, 8);

    text[7] = text[7] ^ 1;                   // somebody changes one bit
    check (!open_seal(&seal, nonce, 0, 0, at, 8)) { print("forged!\n"); }
    text[7] = text[7] ^ 1;                   // and back
    check (open_seal(&seal, nonce, 0, 0, at, 8)) {
        text[8] = 0;
        print(&text[0]);
        print("\n");
    }
}
```

{ix:nonce}The *nonce* is a number that is never used twice with the same key. It isn't secret, and counting up is enough.

The tag is checked before anything is decrypted:

```pwny file=os/crypto/seal.pwny take=open_seal
```

{ix:time, secrets in}It compares the whole tag, even if the first byte is wrong already. If it stopped there, a forger could measure the time and guess the tag byte by byte.

AES has the same problem. It replaces each byte by another one, usually with a table. But what was read a moment ago is in the processor's cache, and others can measure that. So PwnSlopSy uses boards instead. Eight of them hold 64 bytes: each byte has a square, and each of its bits a board. Now moving the rows of all four blocks takes a few masks:

```pwny file=os/crypto/aes.pwny take=shift_rows
```

### A secret that both know

{ix:X25519}{ix:shared secret}Both sides need the same key, but they have never met, and everybody can read what they send. *X25519* solves that. Each side thinks of a secret number and sends a point on a curve: a start point that everybody knows, times that number. Then both multiply the other's point by their own number. The order doesn't matter, so both get the same:

```pwny
import "crypto/x25519.pwny";

play show(queen<black pawn> who, queen<black bishop> secret) {
    print(who);
    print_int(promote secret[0] to white rook);
    print("\n");
}

opening {
    black pawn[32] white_number = [3; 32];   // real ones have to come from `random`
    black pawn[32] black_number = [8; 32];
    black pawn[32] white_point = [0; 32];
    black pawn[32] black_point = [0; 32];
    black bishop[8] one = [0; 8];
    black bishop[8] two = [0; 8];
    black rook white_side = underpromote &white_number[0] to black rook;
    black rook black_side = underpromote &black_number[0] to black rook;
    black rook from_white = underpromote &white_point[0] to black rook;
    black rook from_black = underpromote &black_point[0] to black rook;
    x25519_point(from_white, white_side);    // White sends this,
    x25519_point(from_black, black_side);    // and Black this.
    x25519(underpromote &one[0] to black rook, white_side, from_black);
    x25519(underpromote &two[0] to black rook, black_side, from_white);
    show("White: ", &one[0]);
    show("Black: ", &two[0]);
}
```

Whoever listens has both points. Getting a number back out of one would take longer than the universe is old, as far as anybody knows.

The number is worked through bit by bit. An ordinary program would say `check (bit == 1)`, and then its time would tell how many bits are 1. So this one always does the same work. Where it has to exchange two numbers or not, it uses a mask:

```pwny file=os/crypto/x25519.pwny take=swap_parts
```

A test makes sure of that. It runs on a virtual PC whose clock counts instructions, and every key has to take exactly as many.

One thing is missing: who is on the other side? Somebody in the middle could agree on one secret with each of them. That is what signatures and certificates are for.

### Signatures

{ix:signature}A *signature* turns things around: only one person can make it, but everybody can check it. {ix:RSA}*RSA* does that with a power and a division. Everybody knows two numbers, here 3233 and 17. The signature to the power of 17, divided by 3233, has to leave the message as the rest:

```pwny want="588 shows 65\n589 shows 2838"
import "crypto/numbers.pwny";

play check_it(black rook signature) {
    black pawn[2] key = [0x0c, 0xa1];        // 3233, the highest byte first
    black pawn[1] power = [17];
    Modulus m = NEW_MODULUS;
    start_modulus(&m, underpromote &key[0] to black rook, 2);
    black rook[1] n = [signature];
    prepare_number(&n[0], &n[0], &m);
    raise_number(&n[0], &n[0], underpromote &power[0] to black rook, 1, &m);
    finish_number(&n[0], &n[0], &m);
    print_int(underpromote signature to white rook);
    print(" shows ");
    print_int(underpromote n[0] to white rook);
    print("\n");
}

opening {
    check_it(588);
    check_it(589);
}
```

The message was 65. To find 588 for it, one has to know that 3233 is 61 times 53. That's easy to see here, but a real key has more than 600 digits, and nobody can take it apart.

Each step multiplies two such numbers and divides by a third. Dividing is slow, so this function avoids it:

```pwny file=os/crypto/numbers.pwny take=multiply_numbers
```

{ix:ECDSA}{ix:Ed25519}*ECDSA* and *Ed25519* do the same with points on a curve, and their keys are much shorter. PwnSlopSy can check all three, but it can't sign.

What is signed is always a hash, packed up with something around it. Several well-known programs read that packing carelessly, and forgers put their own data where nobody looked. PwnSlopSy makes the whole packing itself and compares every byte. More than 1000 forged signatures are part of the tests.

So now somebody can prove that a key is theirs. But whose name belongs to that key?

### Certificates

{ix:certificate}{ix:authority}A *certificate* says that a key belongs to a name, and somebody has signed that. Why believe them? Because somebody else has signed theirs, and so on, until there is one that we know already. Mozilla keeps a list of those *authorities* for Firefox, and PwnSlopSy has it, too:

```sh norun
pwny> authorities isrg
ISRG Root X1
ISRG Root X2
2 authorities of 113, from Mozilla's list
```

That way is easy to get wrong. A real certificate for one server must not sign another one, and one for `pwny.example` says nothing about `www.pwny.example`. So this has to be true for everybody on the way:

```pwny file=os/crypto/certificates.pwny take=may_sign
```

The last one is for authorities that may only sign certain names, such as those of one company.

{ix:wildcard, in certificates}A server's own certificate also has to be for the right name. `*.pwny.example` stands for one word and the rest, so for `www.pwny.example`, but not for `a.b.pwny.example`:

```pwny file=os/crypto/certificates.pwny take=name_fits
```

If anything is wrong, PwnSlopSy says what, for example `it has run out` or `it's for another name`. It doesn't find out whether a certificate was taken back early because somebody stole the key.

### TLS 1.3

{ix:TLS}{ix:handshake}*TLS* puts all of this together. It's what the `s` in `https` stands for, and it starts with a greeting:

1. PwnSlopSy says hello, with the name of the server and its half of a shared secret.
2. The server sends its half. From here on, everything is encrypted.
3. The server shows its certificate, and signs everything that was said so far. So it must have the key, and nobody can play back an old greeting.
4. Both prove with an HMAC that they heard the same words.

After that, data goes back and forth in *records* of up to 16384 bytes. Each one is sealed with a nonce that is never used twice, made from its number:

```pwny file=os/crypto/tls.pwny take=tls_nonce
```

So a record that is missing, repeated or in the wrong place doesn't open. After many records, both sides move on to a new key. It's made from the old one, but there is no way back:

```pwny file=os/crypto/tls.pwny take=renew_key
```

At the end, each side says that it's done. If the connection just stops, somebody may have cut it off, and PwnSlopSy says so.

PwnSlopSy only knows version 1.3, from 2018. Older ones have too many traps, so a server that has nothing newer is refused.

How do we know that all of this is right? The tests repeat a connection that was published with all its secrets, and every byte has to be the same. Then somebody sits between PwnSlopSy's code and OpenSSL, and changes one bit in each byte of the greeting, one after the other. Each time, the connection has to end before any data comes through. Only two bytes don't count: old version numbers, which TLS says to ignore.

### Who is there?

{ix:https}Now `get` can load encrypted pages, and `nc --tls` talks to any port with TLS:

```sh norun
pwny> get https://example.com/ page.html
pwny> nc --tls example.com 443 HEAD / HTTP/1.0\r\nHost: example.com\r\n\r
```

{ix:tls, command}`tls` shows whom you are talking to, here from QEMU with an imitated processor, which is slow at checking signatures. The other three certificates are left out:

```sh norun
pwny> tls github.com
connected in 36 ms, and the greeting took 1133 ms
TLS 1.3 with X25519 and ChaCha20-Poly1305. The server signs with ECDSA and SHA-256
1. github.com
   for github.com, www.github.com
   signed by YE2, Let's Encrypt, with ECDSA and SHA-384
   valid from 2026-12-27 23:42:10 to 2027-03-27 23:42:09, 86 more days
   key: ECDSA, P-256
trusted, because of ISRG Root X2
```

If a server can't prove who it is, `get` and `nc` stop before they have sent a single word of yours. `tls` still shows its certificates, and what is wrong with them. If all servers seem to have run out, look at your PC's clock with `date`.

The commands don't care whether a connection is encrypted. They take bytes from a `Wire`, which decrypts them if it has to:

```pwny file=os/wire.pwny take=take_wire
```

!!! blunder "Not for real secrets"
    Nobody with experience has checked this code. It's there to be read, not to protect your bank account.

## The desktop

{ix:desktop}{ix:graphics}The buttons at the bottom open windows. This one is a chess game:

```pwny file=os/pwnslopsy.pwny hide bare noserial ready="pwny> " keys=@198:751,@441:478,@441:382,@441:238,@441:334,@537:526,@489:430,@297:190,@345:286,@489:526,@297:334,@249:238,@249:286,@441:526 until="pwny> " shot=1 caption="The build has played three moves with the mouse. The green marks show where the king can go."
```

{ix:chess game}Click on a piece and then on a marked square. Every rule is there: castling, en passant, choosing a new piece for a pawn, stalemate, and draws after 50 moves or by repetition. `Take back` undoes moves, as many as you like.

{ix:chess opponent}`Two players` is a button. Click on it and the computer takes Black, click again and it takes White. The next button sets how well it plays. It tries every move and every answer, a few moves deep, and then has to say how good the position at the end is. This function does that, for the side whose turn it is:

```pwny file=os/opponent.pwny take=position_worth
```

The computer is a task, a queen on the board of tasks, so the desktop goes on while it thinks. If you are losing, `capture d1` gets rid of it.

{ix:chess game, saving}With a disk for files, `Save` and `Load` keep games for another day. A saved game is a text that you can read, and write yourself in the editor:

```code
PwnSlopSy chess
computer: none
1. e2e4 e7e5
2. f1c4 b8c6
3. d1h5 g8f6
4. h5f7
```

Anybody could write anything into it. So PwnSlopSy checks every move with the rules, and only puts the game on the board if all of them are allowed.

| Window | What it shows |
|---|---|
| Terminal | the shell |
| Tasks | the tasks as pieces, with buttons to start and capture them |
| Chess | the game |
| Memory | which parts are free |
| Network | the addresses, connections and frames, with buttons for the tools |
| Guests | the virtual PCs, with buttons to start, show and capture them |
| Files | what is in a folder, with buttons to make, rename, copy and remove |
| Editor | a text, once you have opened one |
| Fonts | letters of all kinds, once you have typed `fonts` |
| Web | the browser |
| Help | the most important things about the desktop |

A button in Tasks, Files or Network types a command in the terminal, so you can see what it does.

Drag a window by its title, close it with the x, and click on another one to bring it to the front. `Text` at the bottom right leads to the text screen, and the command `desktop` back.

{ix:Network window}In Network, write a name or an address into `Host`, and click on a tool:

```pwny file=os/pwnslopsy.pwny hide bare noserial ready="pwny> " keys=@350:751,@595:324,@390:700 until="4 answered" shot=1 caption="Every frame of a ping, live. Dig and Get are only a click away."
```

`Traffic` shows each frame while it passes by, and `Hold` stops the list so that you can read it. `Connections` shows who is connected. A click on a line takes the address from there. `Stop` ends a command that is running, like Escape.

How does a window get the lines that `sniff` prints? All text goes through one function, `console`. While `catches_text` is on, it keeps the letters instead of showing them, and the window draws them:

```pwny file=os/network_window.pwny take=add_caught_lines
```

{ix:editor}In Files, click on a name to choose it and once more to open it. A file opens in the editor, which has room for 256 KiB. Ctrl+S saves. Closing the window doesn't lose anything: the text is still there when you open it again.

The editor keeps its text in one piece of memory, letter after letter. A new letter in the middle needs a gap, so everything behind it moves up by one, beginning at the end:

```pwny file=os/editor.pwny take=move_up
```

`std` makes `rep movsb` go backwards. Forwards, it would write over letters that it hasn't moved yet.

{ix:terminal}The terminal is the same shell as before, and what you type goes to the window in front. A command such as `ping` doesn't hold up the desktop: while it waits, you can use the other windows.

The screen is 1024 dots wide and 768 high, and each dot is a `black bishop` with a color.

Drawing directly on the screen would flicker. So PwnSlopSy draws into a picture in memory and copies it to the graphics card when it's done. A rectangle is one instruction for each of its rows:

```pwny file=os/picture.pwny take=fill_box
```

`cut` makes the rectangle smaller where it would leave the picture. `rep stosd` writes `rax` into memory `rcx` times.

{ix:windows}Every window has a picture of its own. When something changes, only that part of the screen is put together again, from the back to the front: the background, the windows, the taskbar, and the pointer last.

### Letters of any size

{ix:fonts}{ix:Unicode}The letters in windows and on the text screen are little pictures of 8 x 16 dots, and there are only 256 of them. A web page needs more: wide and narrow letters, titles, bold words, and other alphabets. The command `fonts` shows what there is, and `fonts FILE` shows a text from the disk:

```pwny file=os/pwnslopsy.pwny hide bare noserial ready="pwny> " keys=f,o,n,t,s,ret until="fonts\npwny> " shot=1 caption="About 3000 signs, from the fonts DejaVu Sans and DejaVu Sans Mono."
```

The buttons, or the keys `+`, `-`, `b`, `i` and `f`, change the size and the style. The arrows, Page Up, Page Down and the wheel scroll.

{ix:outline}These letters aren't pictures but *outlines*: lines and curves around the ink, which can be drawn in any size. For each dot, PwnSlopSy works out how much of it is inside. A dot that is half covered gets half of the color, so slanted edges look smooth:

```pwny file=os/fonts.pwny take=add_in_row
```

Imagine walking around the letter. Where you go down, everything to your right becomes ink, and where you go up on the other side, it stops being ink. So each dot only notes a difference, and adding them up from left to right gives the letter. There is no need to ask for each dot whether it's inside.

{ix:UTF-8}Texts are in UTF-8, where a sign has one to four bytes. Files and pages can contain anything, so `next_sign` checks every byte. What makes no sense becomes `�`, and the text goes on behind it.

### The browser

{ix:browser}{ix:browse, command}`browse example.com` opens a page from the web, and `browse /docs/page.html` one from the disk. This one comes from PwnSlopSy itself. Its own program `web` is the server:

```pwny file=os/pwnslopsy.pwny hide bare noserial ready="pwny> " keys=s,t,a,r,t,spc,w,e,b,spc,8,0,ret,b,r,o,w,s,e,spc,h,t,t,p,shift-semicolon,slash,slash,l,o,c,a,l,h,o,s,t,ret until="868 bytes" shot=1 caption="A page from PwnSlopSy, in PwnSlopSy's browser. It isn't encrypted, so the lock is open."
```

| Key | What it does |
|---|---|
| Ctrl+L | goes to the address line |
| Ctrl+F | searches in the page. Enter goes to the next place |
| Ctrl+R | loads the page again |
| Ctrl+D | makes the page a bookmark, or takes the bookmark away |
| Ctrl+B | shows your bookmarks |
| Ctrl+S | saves the page or picture |
| Backspace | goes back |
| arrows, Page Up, Page Down, Space | scroll, like the wheel |
| Escape | stops a page that is still coming |

{ix:lock, in the browser}Look at the lock before you type or believe anything. It's closed if the page is encrypted and the server has proven who it is. A click shows the certificates. If a server can't prove it, its page isn't shown, and no button gets around that.

If you leave out `https://`, the browser adds it. Some old servers have no encryption. Then you can try it without, but the browser never does that by itself: whoever sits in the middle would only have to block the encrypted way.

The browser tells each server its name, `PwnSlopSy/1.0`, and that you prefer English. {ix:Access Denied}Some sites let only browsers in that they know, and answer with *Access Denied*. Such a message may name the address with `http://` even if the page was encrypted. The lock and the address at the top are right.

A page is drawn from the back to the front, and only what you can see. A click on it asks the same code again: which box was the last one drawn here? If that is in a link, a button or something else that can be used, the browser does what it is for:

```pwny file=os/draw_page.pwny take=clickable_around
```

### Forms

{ix:forms, in the browser}{ix:search, in the web}Fields, boxes, lists and buttons work as you would expect, so you can search the web or log in somewhere. A click puts the keys into a field, and then these are for it:

| Key | What it does |
|---|---|
| Tab | goes to the next field, box or button |
| Space | ticks a box, presses a button, opens a list |
| arrows | move in a text, choose in a list, or move a slider |
| Enter | sends the form, and begins a new line in a large field |
| Escape | gives the keys back to the page |

{ix:password, in the browser}Some things can't be taken back once they are sent. So the browser asks before it sends a form for the second time, and before a form leaves an encrypted page without encryption. It asks in the line at the bottom, and if you do the same once more, it happens. That line also warns you if you type a password where others could read it.

Files can't be sent yet, and colors can't be chosen.

### Cookies

{ix:cookies}{ix:cookies, command}A web server forgets you after each page. So it can leave a *cookie* here, a small text that it gets back with the next question. That is how a shop knows what is in your cart. It's also how others can follow you from site to site, if a browser lets them.

This one doesn't. A cookie only goes back to the site that it came from, and pictures from other sites get none at all. But what is a site? `shop.example.com` and `example.com` belong together, while `a.co.uk` and `b.co.uk` don't. No rule tells which is which, so there is a public list of all such ends, with about 10000 names. PwnSlopSy comes with it:

```pwny file=os/cookies.pwny take=site_of
```

`cookies` lists what is here, and `cookies forget example.com` throws the cookies of a site away. Without a name, all of them go. You can also click on the lock, and then on `Forget them`. When the PC is off, they are gone anyway.

### What stays on the disk

{ix:bookmarks}{ix:history, in the browser}{ix:downloads}With a disk for files, the browser remembers more than one evening. The star at the top makes a page a bookmark, and the button beside it shows all of them. From there, links lead to the history and to your downloads.

What the browser can't show, such as a ZIP file, goes to `/downloads`. The server suggests a name, and it can suggest anything, even `../../start`. So only the last part counts, and if there is a file with that name already, the new one gets a number.

{ix:cache}Most of a page is the same the next time. So everything that comes is kept in a *cache*, for as long as the server says. After that, the browser asks a short question: has this changed? If not, the answer is only a few lines long. If the server says nothing, the browser guesses. What hasn't changed for ten days will probably stay for one more:

```pwny file=os/keeping.pwny take=life_of
```

{ix:cache, command}{ix:history, command}{ix:bookmarks, command}`cache` says how much is there. `cache forget` and `history forget` throw it away. Do that before you give the disk to somebody, because nothing on it is encrypted.

### Pictures

{ix:pictures, in the browser}{ix:PNG}{ix:JPEG}{ix:GIF}The browser shows PNG, JPEG and GIF pictures. The page is there first, and its pictures come one after the other while you already read. If one is missing or broken, you see the words that the page has for it. You can also open a picture by itself, such as `browse /docs/photo.jpg`.

Each kind gets small in its own way. A JPEG is made of waves, and leaves out those that nobody would miss. A GIF remembers which rows of dots were there before. And a PNG only says how each dot differs from what one would expect there. This is how it guesses from three neighbors that are already known:

```pwny file=os/png.pwny take=png_guess
```

{ix:harm, from pictures}A picture comes from strangers, and it can lie about everything: its size, its codes, where it ends. So each number is checked before it's used. The tests give the three readers thousands of damaged pictures, with memory right behind them that nobody may touch. Nothing has got there so far.

Of a GIF that moves, you see the first picture. SVG and WebP are missing.

## What comes next

The rest of this chapter is about virtual PCs. It ends with a list of what PwnSlopSy doesn't have yet.

## A hypervisor for CATG64 and InvisOS

{ix:hypervisor}{ix:CATG64}{ix:InvisOS}A *hypervisor* is a system that runs other operating systems, each in its own virtual PC. PwnSlopSy runs two finished ones side by side: CATG64, whose programs can be written as DNA, and InvisOS, whose source is invisible characters. Neither needs changes.

!!! good "Three directions"
    PwnSlopSy runs CATG64 and InvisOS, unchanged and at the same time. CATG64 runs InvisOS and PwnSlopSy the same way. So does InvisOS with the other two.

### Why they fit

- **CATG64** runs directly on the processor with full control, and uses fixed addresses starting near 0. In a virtual PC it gets an address 0 of its own.
- **InvisOS** runs on a processor made of software, `invis-vm`. The program `invis-box` starts that on a PC without Linux, so to the hypervisor it's an ordinary PC program.
- **Pwny** has `asm` in NASM syntax, which knows the instructions this needs, such as `vmrun`.

Both expect nearly the same PC, so most of its imitated devices are written once:

| Device | CATG64 | InvisOS |
|---|---|---|
| Disk | IDE, by asking | the same, with `rep insw` and `rep outsw` |
| Network | Intel e1000 | the same family, 82540EM |
| Timer, interrupts | PIT and PIC | the same, 1000 ticks a second |
| Keyboard, mouse | PS/2 | PS/2 |
| Screen | VESA framebuffer | VirtualBox's adapter, ports `0x1ce` and `0x1cf` |
| Other | COM1, sound (can wait) | CMOS: clock and memory size |

### How it works

This uses {ix:AMD-V}AMD-V, also called SVM. Intel's processors do the same with other instructions, which are not planned.

1. **Turn it on:** ask `cpuid` whether it's there, set bit 12 of the EFER register, and give the processor a page to save its own state in (`VM_HSAVE_PA`).
2. **Describe each virtual PC** in a page called a VMCB: the state of its processor, and what should stop it.
3. **Give it memory** with *nested page tables*, which put its address 0 somewhere else in real memory. CATG64 gets 512 MiB, because several windows need 354. InvisOS gets 128.
4. **Run it** with `vmrun` until something stops it, deal with that, and go on:

| Reason to stop | What the hypervisor does |
|---|---|
| a port is used | imitates the disk, timer, keyboard or screen |
| memory that isn't there | ends the virtual PC |
| `hlt` | lets the other virtual PC run |
| a real interrupt | handles it, then chooses who runs next |
| `cpuid`, special registers | answers, or refuses |

### The hard parts

- **BIOS:** both use it to start. Each of its calls is a `vmmcall`, which stops the guest, and Pwny does the work.
- **Devices that write to memory:** a real network card given to a virtual PC could write anywhere, unless the IOMMU stops it. So the card is always imitated.
- **Size:** a bare Pwny program can have almost 32 MiB, and use one processor core.
- **Real PCs** need drivers for their own disk, network and USB. Until then this runs in QEMU, and without virtual PCs of its own also in VirtualBox.

### The steps

1. A tiny virtual PC that only runs `hlt`, and the hypervisor notices. **Done**, see below.
2. One that prints through an imitated COM1. **Done**, see below.
3. Nested page tables, and a test that a virtual PC can't reach the hypervisor's memory. **Done**, see below.
4. CATG64 up to its shell: PIC, PIT, disk and keyboard. **Done.**
5. InvisOS up to its login: CMOS, `rep` on ports, and its screen. **Done.**
6. Both at once, with a key to switch between them. **Done.**
7. CATG64 as the host, for InvisOS and PwnSlopSy. **Done**, in its own project.
8. InvisOS as the host, for CATG64 and PwnSlopSy. **Done**, in its own project.
9. The network card and a virtual switch, so that they can ping each other. **Done**, see below.
10. All nine at once: three PCs, each with one of the systems as the host of the other two. **Done**, see below.
11. Extras: saving and restoring a virtual PC, a core for each, and sound.

To develop it on an AMD PC with Linux, QEMU can pass AMD-V on, if nested virtualization is on:

```sh norun
$ qemu-system-x86_64 -enable-kvm -cpu host -m 2G \
    -drive format=raw,file=hv.img -serial stdio
```

### What works: a PC that only halts

`examples/15_hlt_guest.pwny` is step 1. It turns AMD-V on and starts a virtual PC, the *guest*, whose whole program is one byte: the instruction `hlt`. The guest stops, the processor comes back to Pwny, and the program says why:

```pwny file=examples/15_hlt_guest.pwny hide bare until="exit 0x78, hlt at 0x0"
```

`0x78` is AMD's number for "the guest ran `hlt`", and `0x0` is where in the guest that happened. This function fills in the VMCB:

```pwny file=examples/15_hlt_guest.pwny take=set_up
```

And this one hands the processor over:

```pwny file=examples/15_hlt_guest.pwny take=run
```

{ix:`vmrun`}`vmrun` returns when the guest stops, but most registers then still hold the guest's values. `asm` may not change `rbp`, so it's saved first.

QEMU can imitate AMD-V, so this runs on any PC, just slower:

```sh norun
$ pwnyc --bare examples/15_hlt_guest.pwny -o guest.img
$ qemu-system-x86_64 -cpu max -drive format=raw,file=guest.img -serial stdio
```

With `-enable-kvm -cpu host` in place of `-cpu max`, it uses the real one.

!!! blunder "This guest isn't locked in yet"
    Without nested page tables, it uses the same memory as the hypervisor and could overwrite it. The third example below changes that.

### What works: a PC that prints

In `examples/16_serial_guest.pwny`, the guest prints to {ix:COM1, imitated}COM1, the serial port, as it would on any PC. But there is no port. Every `in` and `out` stops the guest, and Pwny answers in its place:

```pwny file=examples/16_serial_guest.pwny hide bare until="stop number 91"
```

The two lines after `guest:` come from inside. They took 91 stops, because the guest asks before each letter whether the port is ready. This is how the hypervisor answers:

```pwny file=examples/16_serial_guest.pwny take=port_read
```

After the answer, the guest has to go on as if nothing had happened. So `run` now stores all of its registers after each stop and loads them again before the next start.

To watch every stop, set `LOG` to `true` at the top of the example. Each access gets a line of its own, like `out 0x3f8, 0x48`. What a guest can expect from its PC is written down in `docs/hypervisor.md`.

### What works: a PC that can't get out

In `examples/17_locked_guest.pwny`, the guest gets 2 MiB of memory of its own, and then attacks. It writes to `0xa00000`, where the hypervisor keeps the VMCB:

```pwny file=examples/17_locked_guest.pwny hide bare until="stop number 46"
```

{ix:nested page tables}The write never happens. The processor sends every address of the guest through the nested page tables, and those have just one entry:

```pwny file=examples/17_locked_guest.pwny take=set_up_memory
```

Page tables aren't enough, though. These would get around them, so they stop the guest too:

| The guest tries | Why it's a problem | What happens |
|---|---|---|
| `wrmsr` | changes the real processor's settings | refused, except for its own EFER |
| `vmsave` and the rest of AMD-V | writes to real memory, past the tables | refused |
| `invd` | throws away what the hypervisor just wrote | skipped |

One hole is left in this small program: a guest that runs in circles never stops. PwnSlopSy closes it with its timer.

### What works: a whole system as a guest

PwnSlopSy puts these pieces together. It gives a guest a PC with a BIOS, a timer, a keyboard, a mouse, disks and a screen. CATG64 and InvisOS start in it without any change, at the same time, each with its desktop. PwnSlopSy can even be its own guest:

```sh norun
$ python3 os/pack.py guests.img inner:64=pwnslopsy.img
$ qemu-system-x86_64 -enable-kvm -cpu host -m 2G \
    -drive format=raw,file=pwnslopsy.img -drive format=raw,file=guests.img
```

| At PwnSlopSy's prompt | What it does |
|---|---|
| `guests` | lists the virtual PCs on the packed disk |
| `start inner` | starts one and shows its screen |
| `show inner` | shows it again; so does Alt+F2, or Alt+F3 for a second one |
| `capture inner` | ends it and takes its memory back |
| `log` | prints everything the guests ask for, to the serial port |

{ix:virtual PC, in a window}On the desktop, every guest has a window of its own. Keys go to the window in front. A click on the guest's screen gives it the mouse, too, and Alt+F1 brings it back. A screen that is too large for a window is shown smaller, and Alt+F2 or Alt+F3 gives the guest the whole screen. Without the desktop it always has that.

With the folders of the other two projects, one command starts nine systems in three windows, each system once as the host of the other two:

```sh norun
$ python3 os/nine.py ../CATG64 ../InvisOS
```

It needs 6 GB of free memory, and both projects on their branch `main`. The three PCs are joined by a cable, so all nine are in one network and can ping each other. Only CATG64 as the host can't reach its own two guests, because they wait while its command runs. With `--test 10` it opens no windows, lets each system ping the others, and asks all nine for answers for 10 minutes.

Alt+F1 always leads back to PwnSlopSy. The keyboard's interrupt looks for it first, so no guest can prevent it.

A guest with graphics draws directly on the real card while it has the screen. When you switch away, its pixels move to a picture in memory. It goes on drawing there and doesn't notice, because only eight entries of its nested page tables change:

```pwny file=os/display.pwny take=hide_graphics
```

This is what happens during a guest's turn:

```pwny file=os/guests.pwny take=take_turn
```

{ix:network card, imitated}Each guest has a network card, too. Its registers are ordinary memory that the guest can use without being stopped, and `run_card` looks at them once per stop. An address in there can be anything, so this function decides what the card may touch:

```pwny file=os/card.pwny take=guest_place
```

{ix:switch}Each card has its own address, and a switch brings every frame to the right one. So the guests, PwnSlopSy and the network outside can all ping each other:

```pwny file=os/card.pwny take=pass_frame
```

{ix:web pages}CATG64 brings its own driver for this card, and everything else that web pages need. In CATG64 as a guest, this shows a page from the internet:

```sh norun
wget https://example.com/ -
```

InvisOS can do the same at the same time, with `get https://example.com/`. While one guest downloads, the other still gets its turns, and answers a ping within a few milliseconds.

The timer stops every guest 1000 times a second, even one that has turned interrupts off. After 4 of those, the next one gets the processor. `docs/hypervisor.md` lists everything a guest can expect.

## What it doesn't have

- Sound.
- SVG and WebP pictures, sending files, and scripts in the browser. Its cookies are gone when the PC is off. Pages that are made by scripts stay empty.
- Text from right to left, and Chinese, Japanese or Korean letters.
- More than one processor core.
- Starting through UEFI, the newer replacement for BIOS.

Leaving these out keeps it small enough to read. The README at `https://github.com/23x41/PWNY` always says which step the project is at.
