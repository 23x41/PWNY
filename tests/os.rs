//! Starts PwnSlopSy on a virtual PC and uses it. Needs `qemu-system-x86_64`.

mod pc;

use pc::{build, Pc, IMITATED, REAL, TEXT_ONLY};
use std::time::{Duration, Instant};

const OS: &str = "os/pwnslopsy.pwny";

#[test]
fn types_on_the_keyboard() {
    let mut pc = Pc::start(&build("os_keyboard", OS), TEXT_ONLY);
    pc.wait("pwny> ");
    let screen = pc.screen();
    assert!(screen.starts_with("PwnSlopSy\n"), "{screen}");
    pc.type_line("Helq");
    pc.wait("no command named `Helq`");
    pc.press("h e l l backspace p ret");
    pc.wait("this list");
    pc.wait("pwny> ");
    let screen = pc.screen();
    assert!(screen.contains("pwny> help\nhelp      this list\n"), "{screen}");
    // Enough lines to scroll the first one away.
    for _ in 0..3 {
        pc.send("help\r");
        pc.wait("pwny> ");
    }
    let screen = pc.screen();
    assert!(!screen.contains("PwnSlopSy") && screen.trim_end().ends_with("pwny>"), "{screen}");
    pc.send("clear\r");
    pc.wait("pwny> ");
    assert_eq!(pc.screen().trim(), "pwny>");
}

#[test]
fn hands_out_memory() {
    let image = build("os_memory", OS);
    // The system itself needs up to 14 MiB. Below 16, the clock's chip counts the memory in another way.
    for (size, says) in [("14M", " of 14\n"), ("128M", " of 128\n"), ("2G", " of 2048\n")] {
        let options = [TEXT_ONLY, &["-m", size]].concat();
        let mut pc = Pc::start(&image, &options);
        pc.wait(says);
        pc.wait("pwny> ");
        if size != "14M" {
            pc.send("test\r");
            pc.wait("100 pages and 4 big ones taken and given back");
            pc.wait("20000 times a piece taken or given back");
        }
    }
}

#[test]
fn keeps_time() {
    let mut pc = Pc::start(&build("os_time", OS), TEXT_ONLY);
    pc.wait("pwny> ");
    let start = Instant::now();
    let seconds = |pc: &mut Pc| {
        pc.send("time\r");
        pc.wait("time\n");
        pc.wait(" seconds");
        // The whole answer can arrive at once, so look back from its end.
        let (answer, _) = pc.got.rsplit_once(" seconds")?;
        answer.split_whitespace().last()?.parse::<u64>().ok()
    };
    let before = seconds(&mut pc);
    std::thread::sleep(Duration::from_secs(3));
    let after = seconds(&mut pc);
    let (before, after) = (before.unwrap(), after.unwrap());
    let real = start.elapsed().as_secs();
    assert!((2..=real + 1).contains(&(after - before)), "{before} to {after} in {real}");
}

#[test]
fn shows_what_went_wrong() {
    let mut pc = Pc::start(&build("os_crash", OS), TEXT_ONLY);
    pc.wait("pwny> ");
    pc.send("crash\r");
    pc.wait("checkmated: no memory at this address");
    pc.wait("error 14, number 0x0, at 0x9");
    pc.wait("reaching for 0x100000000");
    pc.wait("play again.");
    assert!(pc.screen().starts_with("?? PwnSlopSy has been checkmated"));
}

/// Tasks only have their own memory, and only the system calls. `os/programs/vandal.pwny` says what each of these tries.
fn stops_vandals(test: &str, cpu: &[&str]) {
    let mut pc = Pc::start(&build(test, OS), &[TEXT_ONLY, cpu].concat());
    pc.wait("MiB free of ");
    pc.wait("pwny> ");
    pc.send("start count\r");
    pc.wait("a2 1");
    let foreign = "this memory isn't its own";
    let wrong = "vandal gave a wrong address";
    for (way, says) in [
        foreign, foreign, foreign, foreign, foreign, "not allowed", "not allowed", "not allowed", "not allowed", "not allowed",
        foreign, "not allowed", "not allowed", "vandal ran out of its stack", wrong, wrong, wrong, "vandal is captured",
        "vector registers aren't for tasks", "vandal made an unknown call", "no more memory", "not allowed",
    ].iter().enumerate() {
        pc.send(&format!("start vandal {way}\r"));
        pc.wait(&format!("b2 {}", if way == 20 { "resigns at vandal.pwny:" } else { says }));
        pc.wait(if way == 20 { says } else { "\n" });
        if way == 20 {
            pc.wait("b2 vandal has resigned");
        } else if says.contains(' ') && !says.starts_with("vandal") {
            pc.wait("b2 vandal is captured");
        }
    }
    // Messages that nobody reads: it waits, and doesn't fill the memory.
    pc.send("start vandal 22\r");
    pc.wait("pawn to b2");
    std::thread::sleep(Duration::from_millis(500));
    pc.send("memory\r");
    pc.wait("memory\n");
    pc.wait("MiB free");
    pc.send("capture b2\rstart vandal 23\r");
    pc.wait("b2 vandal is captured");
    // Connections. There is no way to anybody here, but that doesn't matter.
    for (way, says) in [(24, "none of them is mine"), (25, wrong), (26, wrong), (27, "24 connections and 4 ports\n")] {
        pc.send(&format!("start vandal {way}\r"));
        pc.wait(says);
        pc.wait(if says == wrong { "\n" } else { "vandal has resigned\n" });
    }
    // All of its memory came back, and everybody else is well.
    pc.send("test\r");
    pc.wait("20000 times a piece taken or given back");
    pc.send("start queens\r");
    pc.wait("eight queens can stand in 92 ways");
    pc.wait_all("a2 7");
    assert!(!pc.got.contains("it worked!"), "{}", pc.got);
}

#[test]
fn stops_vandals_on_an_imitated_processor() {
    stops_vandals("os_vandals", IMITATED);
}

#[test]
fn stops_vandals_on_the_real_processor() {
    if std::fs::OpenOptions::new().read(true).write(true).open("/dev/kvm").is_ok() {
        stops_vandals("os_vandals_real", REAL);
    }
}

/// The number before ` ms` in the line of `tasks` that has `name`.
fn played(got: &str, name: &str) -> u64 {
    let line = got.lines().rev().find(|l| l.contains(name) && l.contains(" ms")).unwrap();
    line.split(" ms").next().unwrap().rsplit(' ').next().unwrap().parse().unwrap()
}

#[test]
fn tasks_take_turns() {
    let mut pc = Pc::start(&build("os_tasks", OS), TEXT_ONLY);
    pc.wait("pwny> ");
    // Two that never end, and the others finish anyway.
    for (name, place) in [
        ("circles", "pawn to a2"),
        ("circles", "pawn to b2"),
        ("count", "pawn to c2"),
        ("queens", "rook to a1"),
        ("tour", "knight to b1"),
    ] {
        pc.send(&format!("start {name}\r"));
        pc.wait(place);
    }
    pc.send("board\r");
    pc.wait("2  P  P  P  .  .  .  .  . \n1 ");
    for text in ["eight queens can stand in 92 ways", "a1 queens is done", "b1 tour is done"] {
        pc.wait_all(text);
    }
    // The tour visits every square: all the numbers from 1 to 64 are there.
    let mut order: Vec<u32> = (pc.got.lines())
        .filter_map(|l| Some(l.split_once("b1 ")?.1))
        .flat_map(|l| l.split_whitespace().map_while(|w| w.parse().ok()))
        .collect();
    order.sort();
    assert_eq!(order, (1..=64).collect::<Vec<_>>());
    pc.wait_all("c2 3\n");
    // A bishop is worth three pawns.
    pc.send("start primes\r");
    pc.wait("bishop to c1");
    std::thread::sleep(Duration::from_millis(600));
    pc.send("tasks\r");
    pc.wait("c1 bishop primes, has played ");
    pc.wait("b2 pawn circles, has played ");
    pc.wait("pwny> ");
    let before = (played(&pc.got, "primes"), played(&pc.got, "b2 pawn"));
    std::thread::sleep(Duration::from_millis(600));
    pc.send("tasks\r");
    pc.wait("c1 bishop primes, has played ");
    pc.wait("b2 pawn circles, has played ");
    pc.wait("pwny> ");
    let bishop = played(&pc.got, "primes") - before.0;
    let pawn = played(&pc.got, "b2 pawn") - before.1;
    assert!((2 * pawn..=4 * pawn).contains(&bishop) && pawn > 50, "{bishop} and {pawn}");
    pc.send("capture primes\r");
    pc.send("capture a2\rcapture circles\rcapture count\rtasks\r");
    pc.wait("pwny> tasks\ne1 king system");
    pc.wait("pwny> ");
    assert!(!pc.got[pc.got.rfind("e1 king").unwrap()..].contains("pawn"));
    pc.send("capture e1\r");
    pc.wait("nobody captures the king");
}

/// The date is the PC's, and random numbers are never the same, even if the PC starts in the same way.
#[test]
fn knows_the_date_and_random_numbers() {
    let image = build("os_date", OS);
    let mut seen = std::collections::HashSet::new();
    let bases = ["2024-02-29T23:59:58", "2026-12-31T12:00:00", "2026-12-31T12:00:00"];
    let says = [["Friday, 2024-03-01 00:00:0"], ["Thursday, 2026-12-31 12:00:0"], ["Thursday, 2026-12-31 12:00:0"]];
    for (base, says) in bases.iter().zip(says) {
        let mut pc = Pc::start(&image, &[TEXT_ONLY, &["-rtc", &format!("base={base}")]].concat());
        pc.wait("pwny> ");
        std::thread::sleep(Duration::from_millis(2500));
        pc.send("date\r");
        pc.wait(says[0]);
        for _ in 0..3 {
            pc.send("random\r");
            pc.wait("random\n");
            pc.wait("from the processor (");
            let line = pc.got.lines().rev().find(|l| l.len() == 64).unwrap().to_string();
            assert!(line.bytes().all(|b| b.is_ascii_hexdigit()) && seen.insert(line), "{}", pc.got);
        }
        pc.send("start lucky\r");
        pc.wait(&format!("on {}", &says[0].split_once(", ").unwrap().1[..10]));
        pc.wait(" the lucky square is ");
    }
    // Without a source in the processor, it takes some keys first.
    let mut pc = Pc::start(&image, &["-cpu", "qemu64", "-vga", "cirrus"]);
    pc.wait("pwny> ");
    pc.send("random\r");
    pc.wait("0 moments of keys and the mouse\nnot good enough for keys");
    for _ in 0..12 {
        pc.type_line("123456789012");
        pc.wait("try `help`");
    }
    pc.send("random\r");
    pc.wait("moments of keys and the mouse\npwny>");
}

/// The disk with files can be in any place, and others are left alone.
#[test]
fn finds_the_disk_with_files() {
    let image = build("os_files_disk", OS);
    let dir = image.parent().unwrap();
    let make = |name: &str, size: &str| {
        let path = dir.join(name);
        let tool = concat!(env!("CARGO_MANIFEST_DIR"), "/os/files.py");
        let out = std::process::Command::new("python3").arg(tool).arg("make").arg(&path).arg(size).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        path
    };
    let (files, damaged) = (make("files.img", "64"), make("damaged.img", "8"));
    let mut bytes = std::fs::read(&damaged).unwrap();
    bytes[16] ^= 1;
    std::fs::write(&damaged, &bytes).unwrap();
    let drive = |index: u8, path: &std::path::Path| format!("format=raw,index={index},file={}", path.display());
    for index in 1..4 {
        let mut pc = Pc::start(&image, &[TEXT_ONLY, &["-drive", &drive(index, &files)]].concat());
        pc.wait("Files: 63 of 64 MiB free\n");
        pc.wait("pwny> ");
    }
    let mut pc = Pc::start(&image, &[TEXT_ONLY, &["-drive", &drive(1, &damaged), "-drive", &drive(3, &files)]].concat());
    pc.wait("The disk for files can't be used: this isn't a disk with files\n");
    pc.wait("Files: 63 of 64 MiB free\n");
    drop(pc);
    assert!(std::fs::read(&damaged).unwrap() == bytes);
}

fn files_tool(arguments: &[&str]) -> String {
    let tool = concat!(env!("CARGO_MANIFEST_DIR"), "/os/files.py");
    let out = std::process::Command::new("python3").arg(tool).args(arguments).output().unwrap();
    assert!(out.status.success(), "{arguments:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

/// Types a command, and checks all of what it says, up to the next prompt.
fn answers(pc: &mut Pc, prompt: &str, command: &str, says: &str) {
    pc.send(&format!("{command}\r"));
    pc.wait(&format!("{command}\n"));
    let from = pc.got.rfind(&format!("{command}\n")).unwrap() + command.len() + 1;
    pc.wait(prompt);
    assert_eq!(&pc.got[from..pc.got.len().min(from + says.len() + prompt.len())], format!("{says}{prompt}"), "{command}");
}

#[test]
fn has_commands_for_files() {
    let image = build("os_file_commands", OS);
    let dir = image.parent().unwrap();
    let disk = dir.join("files.img");
    // Nothing at the start, but something further on.
    let mut bytes = vec![0; 16 << 20];
    bytes[(16 << 20) - 1] = 1;
    std::fs::write(&disk, &bytes).unwrap();
    let blank = dir.join("blank.img");
    std::fs::write(&blank, vec![0; 8 << 20]).unwrap();
    let drives = [
        "-drive".to_string(), format!("format=raw,index=1,file={}", disk.display()),
        "-drive".to_string(), format!("format=raw,index=3,file={}", blank.display()),
    ];
    let options: Vec<&str> = TEXT_ONLY.iter().copied().chain(drives.iter().map(|d| d.as_str())).collect();
    let mut pc = Pc::start(&image, &options);
    pc.wait("Disk 2 is blank. To keep files on it: format 2\n");
    pc.wait("pwny> ");
    let pc = &mut pc;
    let top = "pwny> ";
    answers(pc, top, "ls", "there is no disk for files, `format` lists all disks\n");
    answers(pc, top, "format 1 erase", "PwnSlopSy started from this disk, so it stays as it is\n");
    answers(pc, top, "format 3 erase", "there is no such disk\n");
    answers(pc, top, "format 2", "there is something on this disk. To lose all of it: format 2 erase\n");
    answers(pc, top, "format 2 erase", "Files: 15 of 16 MiB free\n");
    answers(pc, top, "write old kept", "");
    // A second disk gets ready, and the first one stays in use.
    answers(pc, top, "format 4", "The disk is ready, but disk 2 stays the one in use\n");
    answers(pc, top, "cat old", "kept\n");
    answers(pc, top, "mkdir docs", "");
    answers(pc, top, "mkdir docs", "/docs: this folder is already there\n");
    answers(pc, top, "write docs/note.txt two   words", "");
    answers(pc, top, "write 'docs/my file' \"it's  here\"", "");
    answers(pc, "pwny /docs> ", "cd docs", "");
    let docs = "pwny /docs> ";
    answers(pc, docs, "cat note.txt", "two words\n");
    answers(pc, docs, "cat ./'my file'", "it's  here\n");
    answers(pc, docs, "cat ../docs/../../old", "kept\n");
    // The tree of a page, with everything that whoever wrote it forgot
    answers(pc, docs, "write page '<title>a&amp;b</title><p class=x>1<b>2<p>3<li>4'", "");
    let tree = [
        "<html>", "  <head>", "    <title>", "      \"a&b\"", "  <body>", "    <p class=\"x\">", "      \"1\"", "      <b>", "        \"2\"",
        "    <p>", "      <b>", "        \"3\"", "    <li>", "      <b>", "        \"4 \"", "10 elements, without a modern <!doctype html>\n",
    ];
    answers(pc, docs, "html page", &tree.join("\n"));
    answers(pc, docs, "html .", "/docs: this is a folder, `ls` shows it\n");
    answers(pc, docs, "html", "it goes like this: html FILE\n");
    // What its sheets say about an element. One of them is there, and the other isn't.
    answers(pc, docs, "write page '<!doctype html><link rel=stylesheet href=look.css><link rel=stylesheet href=no.css><h1 class=top>a</h1><p>b<p style=\"width:calc(50% - 8px)\">c'", "");
    answers(pc, docs, "write look.css 'h1 { color: red } .top { margin: 2px 4px } p::before { content: \"> \" }'", "");
    let style = [
        "<h1 class=\"top\">", "  font-size: 32px", "  font-weight: 700", "  color: rgb(255 0 0)", "  display: block", "  margin-top: 2px", "  margin-right: 4px",
        "  margin-bottom: 2px", "  margin-left: 4px", "the only element that fits", "1 sheet is missing here\n",
    ];
    answers(pc, docs, "style page .top", &style.join("\n"));
    let style = [
        "<p>", "  display: block", "  margin-top: 16px", "  margin-bottom: 16px", "::before", "  content: \"> \"", "the first of 2 elements that fit", "1 sheet is missing here\n",
    ];
    answers(pc, docs, "style page body > p", &style.join("\n"));
    answers(pc, docs, "style page 7", "this is no selector. Examples: h1, .menu a, \"ul > li:first-child\"\n1 sheet is missing here\n");
    answers(pc, docs, "style page", "it goes like this: style FILE SELECTOR\n");
    // Where elements are, in a window as large as the screen
    answers(pc, docs, "write page '<!doctype html><h1 style=\"border:1px solid\">a</h1><p hidden>b<p style=\"width:60px\">one <b>two</b> three<table><td>c'", "");
    answers(pc, docs, "layout page h1", "<h1 style=\"border:1px solid\">\n  a block\n  8 from the left, 21.4375 from the top\n  1008 wide, 40 high\n  margin 21.4375 0 21.4375 0\n  border 1 1 1 1\n  1 line\nthe only element that fits\n");
    answers(pc, docs, "layout page p", "<p hidden=\"\">\n  has no box, so nobody sees it\nthe first of 2 elements that fit\n");
    answers(pc, docs, "layout page body > p + p", "<p style=\"width:60px\">\n  a block\n  8 from the left, 82.875 from the top\n  60 wide, 57 high\n  margin 16 0 16 0\n  3 lines\nthe only element that fits\n");
    answers(pc, docs, "layout page b", "<b>\n  a part of the text\n  8 from the left, 101.875 from the top\n  34 wide, 19 high\nthe only element that fits\n");
    answers(pc, docs, "layout page td", "<td>\n  a cell of a table\n  10 from the left, 157.875 from the top\n  11 wide, 21 high\n  padding 1 1 1 1\n  1 line\nthe only element that fits\n");
    answers(pc, docs, "layout page ul", "no element fits\n");
    answers(pc, docs, "layout page", "it goes like this: layout FILE SELECTOR\n");
    answers(pc, docs, "rm page look.css", "");
    answers(pc, docs, "cat 'my file", "there is no second ' for the first one\n");
    answers(pc, docs, "cat .", "/docs: this is a folder, `ls` shows it\n");
    answers(pc, docs, "cp note.txt note.txt", "/docs/note.txt: that is the same place\n");
    answers(pc, docs, "cp note.txt second", "");
    answers(pc, docs, "cp /old .", "");
    answers(pc, docs, "cp /docs /copy", "/docs: this is a folder, `cp -r` copies it\n");
    answers(pc, docs, "cp -r /docs /docs/inside", "/docs/inside: a folder can't be inside itself\n");
    answers(pc, docs, "cp -r /docs .", "/docs: that is the same place\n");
    answers(pc, docs, "cp -r /docs /copy", "");
    answers(pc, docs, "cp -r /docs /copy", "");
    answers(pc, docs, "cat /copy/docs/old", "kept\n");
    answers(pc, docs, "mv second ../copy", "");
    answers(pc, docs, "rm /copy", "/copy: the folder isn't empty\n`rm -r` removes a folder with everything in it\n");
    answers(pc, docs, "rm /copy/old nothing '/copy/my file'", "/docs/nothing: there is nothing with this name\n");
    answers(pc, docs, "rm -r /", "/: this folder has to stay\n");
    pc.send("ls /copy\r");
    pc.wait("      folder  20");
    pc.wait("  docs/\n          10  20");
    pc.wait("  note.txt\n          10  20");
    pc.wait("  second\npwny /docs> ");
    // The shell's folder is gone, or has another name.
    answers(pc, "pwny /copy/docs> ", "cd /copy/docs", "");
    answers(pc, top, "rm -r /copy", "");
    answers(pc, top, "cd old", "/old: this is a file, not a folder\n");
    answers(pc, top, &format!("write long {}", "word ".repeat(100)), "");
    answers(pc, top, &format!("mkdir {}", "x".repeat(60)), &format!("{}: the name is too long\n", "x".repeat(60)));
    pc.send("df\r");
    pc.wait("Files: 15 of 16 MiB free\nThat is ");
    pc.wait(" KiB, on disk 2\npwny> ");
    let disk = disk.to_str().unwrap();
    assert!(files_tool(&["check", disk]).starts_with("no mistakes: 6 files and folders"), "{}", files_tool(&["list", disk]));
    assert!(files_tool(&["check", blank.to_str().unwrap()]).starts_with("no mistakes: 0 files"));
}

/// A line can be longer than the screen is wide, and Backspace leads back up.
#[test]
fn types_long_lines() {
    let mut pc = Pc::start(&build("os_long_line", OS), TEXT_ONLY);
    pc.wait("pwny> ");
    pc.send("clear\r");
    pc.wait("pwny> ");
    pc.send(&"a".repeat(200));
    pc.wait(&"a".repeat(200));
    // The serial port gets each letter before the screen does.
    pc.wait_screen(&format!("pwny> {}\n{}\n{}\n", "a".repeat(74), "a".repeat(80), "a".repeat(46)), 20);
    pc.send(&"\x7f".repeat(199));
    pc.wait(&"\x08 \x08".repeat(199));
    pc.wait_screen("pwny> a\n\n\n", 20);
    // More than fits is ignored.
    pc.send(&"b".repeat(700));
    pc.wait(&"b".repeat(589));
    pc.send("\r");
    pc.wait("no command named `abbb");
}

/// The PC is turned off while it copies and removes files, again and again.
#[test]
fn turning_it_off_does_no_harm() {
    let image = build("os_files_off", OS);
    let dir = image.parent().unwrap();
    let from = dir.join("from");
    std::fs::create_dir_all(from.join("folder")).unwrap();
    let large: Vec<u8> = (0..1_500_000u32).map(|i| (i * 7 ^ i >> 9) as u8).collect();
    std::fs::write(from.join("large"), &large).unwrap();
    for i in 0..20 {
        std::fs::write(from.join(format!("folder/{i}")), &large[..i * 1000]).unwrap();
    }
    let disk = dir.join("files.img");
    files_tool(&["make", disk.to_str().unwrap(), "32", from.to_str().unwrap()]);
    let drive = format!("format=raw,index=2,file={}", disk.display());
    for wait in [150, 320, 470, 610, 890] {
        let mut pc = Pc::start(&image, &[TEXT_ONLY, &["-drive", &drive]].concat());
        pc.wait("MiB free\n");
        pc.wait("pwny> ");
        pc.send("rm -r copy\r");
        pc.wait("pwny> ");
        pc.send("cp -r folder copy\rcp large copy/large\rcp large copy/large\rmv copy/large other\rcp -r copy copy2\rrm -r copy2\r");
        std::thread::sleep(Duration::from_millis(wait));
        drop(pc);
    }
    // The next start puts everything in order.
    let mut pc = Pc::start(&image, &[TEXT_ONLY, &["-drive", &drive]].concat());
    pc.wait("MiB free\n");
    pc.wait("pwny> ");
    drop(pc);
    let disk = disk.to_str().unwrap();
    assert!(files_tool(&["check", disk]).starts_with("no mistakes"));
    let back = dir.join("back");
    files_tool(&["get", disk, "/", back.to_str().unwrap()]);
    assert!(std::fs::read(back.join("large")).unwrap() == large);
    for i in 0..20 {
        assert!(std::fs::read(back.join(format!("folder/{i}"))).unwrap() == large[..i * 1000]);
        // A copy is complete, or it isn't there.
        let copy = std::fs::read(back.join(format!("copy/{i}")));
        assert!(copy.is_err() || copy.unwrap() == large[..i * 1000]);
    }
    let other = std::fs::read(back.join("other"));
    assert!(other.is_err() || other.unwrap() == large);
}

#[test]
fn a_blunder_costs_one_piece() {
    let mut pc = Pc::start(&build("os_blunder", OS), TEXT_ONLY);
    pc.wait("pwny> ");
    pc.send("memory\r");
    pc.wait("memory\n");
    for _ in 0..3 {
        pc.send("start blunder\r");
        pc.wait("pawn to a2");
        pc.wait(": division by zero\n");
        pc.wait("a2 blunder has resigned");
        pc.send("start lost\r");
        pc.wait("pawn to a2");
        pc.wait("a2 no memory at this address");
        pc.wait("a2 lost is captured");
    }
    pc.send("test\r");
    pc.wait("taken and given back");
    // What tasks print appears above the line that is being typed.
    pc.press("s t a r t spc c o u n t ret h e l");
    pc.wait("a2 2\n");
    pc.wait("pwny> hel");
    pc.press("p ret");
    pc.wait("this list");
}

/// The move generator counts what is published. The chess game uses the same rules.
#[test]
fn counts_chess_positions() {
    let mut pc = Pc::start(&build("os_perft", OS), TEXT_ONLY);
    pc.wait("pwny> ");
    pc.send("start perft\r");
    for line in [
        "start, depth 3: 8902", "castling, depth 2: 2039", "en passant, depth 3: 2812", "promotion, depth 3: 9467",
        "pins, depth 2: 1486", "start, depth 4: 197281", "perft is done",
    ] {
        pc.wait_all(line);
    }
}

/// A port that isn't there answers with all bits on, which must not look like letters.
#[test]
fn works_without_a_serial_port() {
    let mut pc = Pc::start_without_serial(&build("os_no_serial", OS), TEXT_ONLY);
    pc.wait_screen("pwny>", 20);
    pc.type_line("ping 10.0.2.2");
    pc.wait_screen("10.0.2.2 answers after", 20);
}

/// Mozilla's list is part of the system, so it needs no disk for files.
#[test]
fn knows_whom_to_trust() {
    let mut pc = Pc::start(&build("os_trust", OS), TEXT_ONLY);
    pc.wait("pwny> ");
    let all = include_str!("../os/authorities.pwny").matches("{ checkmate \"").count();
    let top = "pwny> ";
    let isrg = format!("ISRG Root X1\nISRG Root X2\n2 authorities of {all}, from Mozilla's list\n");
    answers(&mut pc, top, "authorities isrg", &isrg);
    let old = format!("ISRG Root X2\n1 authority of {all}, from Mozilla's list\n");
    answers(&mut pc, top, "authorities 'root x2'", &old);
    answers(&mut pc, top, "authorities pwny", &format!("0 authorities of {all}, from Mozilla's list\n"));
    answers(&mut pc, top, "authorities a b", "it goes like this: authorities, or authorities WORD\n");
    pc.send("authorities\r");
    pc.wait(", only for certificates from before 20");
    pc.wait(&format!("\n{all} authorities, from Mozilla's list\npwny> "));
    assert_eq!(pc.got.matches("ISRG Root X1\n").count(), 2);
}
