//! Starts PwnSlopSy on a virtual PC and uses it. Needs `qemu-system-x86_64`.

mod pc;

use pc::{build, Pc, IMITATED};
use std::time::{Duration, Instant};

const OS: &str = "os/pwnslopsy.pwny";

#[test]
fn types_on_the_keyboard() {
    let mut pc = Pc::start(&build("os_keyboard", OS), IMITATED);
    pc.wait("pwny> ");
    pc.type_line("Helq");
    pc.wait("no command named `Helq`");
    pc.press("h e l l backspace p ret");
    pc.wait("this list");
    pc.wait("pwny> ");
    let screen = pc.screen();
    assert!(screen.contains("pwny> help\nhelp      this list\n"), "{screen}");
    assert!(screen.starts_with("PwnSlopSy\n"), "{screen}");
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
        let options = [IMITATED, &["-m", size]].concat();
        let mut pc = Pc::start(&image, &options);
        pc.wait(says);
        pc.wait("pwny> ");
        if size != "12M" {
            pc.send("test\r");
            pc.wait("100 pages and 4 big ones taken and given back");
        }
    }
}

#[test]
fn keeps_time() {
    let mut pc = Pc::start(&build("os_time", OS), IMITATED);
    pc.wait("pwny> ");
    let start = Instant::now();
    let seconds = |pc: &mut Pc| {
        pc.send("time\r");
        pc.wait("time\n");
        let from = pc.got.len();
        pc.wait(" seconds");
        pc.got[from - from.min(4)..].split_whitespace().find_map(|w| w.parse::<u64>().ok())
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
    let mut pc = Pc::start(&build("os_crash", OS), IMITATED);
    pc.wait("pwny> ");
    pc.send("crash\r");
    pc.wait("checkmated: no memory at this address");
    pc.wait("error 14, number 0x0, at 0x1");
    pc.wait("reaching for 0x100000000");
    pc.wait("play again.");
    assert!(pc.screen().starts_with("?? PwnSlopSy has been checkmated"));
}
