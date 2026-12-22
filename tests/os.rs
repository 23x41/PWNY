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
    for (size, says) in [("12M", " of 12\n"), ("128M", " of 128\n"), ("2G", " of 2048\n")] {
        let options = [TEXT_ONLY, &["-m", size]].concat();
        let mut pc = Pc::start(&image, &options);
        pc.wait(says);
        pc.wait("pwny> ");
        if size != "12M" {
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
        if says.contains(' ') && !says.starts_with("vandal") && way != 20 {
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
