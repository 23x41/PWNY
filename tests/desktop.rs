//! Uses PwnSlopSy's desktop, and reads what is on it. Needs `qemu-system-x86_64`.

mod pc;

use pc::{build, Letters, Pc, IMITATED};

const OS: &str = "os/pwnslopsy.pwny";

/// A PC that shows the desktop, and the letters to read it with.
fn desktop(test: &str) -> (Pc, Letters) {
    let mut pc = Pc::start(&build(test, OS), IMITATED);
    pc.wait("pwny> ");
    let letters = pc.learn_letters();
    pc.send("desktop\r");
    pc.wait("pwny> ");
    pc.wait_picture(|(width, height, _)| (*width, *height) == (1024, 768));
    (pc, letters)
}

#[test]
fn switches_to_the_desktop_and_back() {
    let (mut pc, _) = desktop("desktop_switch");
    // The background is a chessboard.
    pc.wait_picture(|(width, _, pixels)| {
        let color = |x: usize, y: usize| &pixels[(y * width + x) * 3..][..3];
        color(900, 10) != color(964, 10) && color(900, 10) == color(964, 74)
    });
    pc.send("text\r");
    pc.wait("pwny> ");
    pc.wait_picture(|(width, height, _)| (*width, *height) == (720, 400));
    assert!(pc.screen().contains("pwny> desktop\npwny> text\npwny>"), "{}", pc.screen());
    // The letters are really there again, and not only their numbers.
    let letters = pc.learn_letters();
    let picture = pc.picture();
    assert!(letters.find_wide(&picture, "no command named").is_some());
}

#[test]
fn needs_a_card_and_memory() {
    let image = build("desktop_missing", OS);
    let mut pc = Pc::start(&image, &["-cpu", "max", "-vga", "cirrus"]);
    pc.wait("pwny> ");
    pc.send("desktop\r");
    pc.wait("there is no graphics card that I know");
    drop(pc);
    let mut pc = Pc::start(&image, &["-cpu", "max", "-m", "14M"]);
    pc.wait("pwny> ");
    pc.send("desktop\r");
    pc.wait("not enough memory for the desktop");
}

/// The place of a button in the taskbar.
fn button(pc: &mut Pc, letters: &Letters, name: &str) -> (usize, usize) {
    let (width, height, pixels) = pc.picture();
    let bar = pixels[(height - 34) * width * 3..].to_vec();
    let (x, y) = letters.find(&(width, 34, bar), name).unwrap_or_else(|| panic!("no button {name}"));
    (x + 4, height - 34 + y + 8)
}

#[test]
fn moves_windows() {
    let (mut pc, letters) = desktop("desktop_windows");
    let free = "MiB are free, of 128";
    // Memory opens in front of the terminal, which covers it after a click.
    let (x, y) = button(&mut pc, &letters, "Memory");
    pc.click(x, y);
    let memory = pc.wait_text(&letters, free);
    pc.click(100, 45);
    pc.wait_no_text(&letters, free);
    // A click on what is still visible brings it back.
    pc.click(900, 400);
    assert_eq!(pc.wait_text(&letters, free), memory);
    // Drag it by its title, which is above its first line of text.
    pc.point(memory.0, memory.1 - 30);
    pc.button(true);
    pc.slide(-100, 60);
    pc.slide(-250, 140);
    pc.button(false);
    pc.wait_picture(|p| letters.find(p, free) == Some((memory.0 - 350, memory.1 + 200)));
    // It never leaves the screen completely, so it can be brought back.
    pc.point(memory.0 - 350, memory.1 + 170);
    pc.button(true);
    pc.slide(1100, 800);
    pc.button(false);
    pc.wait_no_text(&letters, free);
    pc.point(1000, 768 - 34 - 20);
    pc.button(true);
    pc.slide(-400, -500);
    pc.button(false);
    // Without the button, nothing moves.
    let there = pc.wait_text(&letters, free);
    pc.slide(-100, -100);
    assert_eq!(pc.wait_text(&letters, free), there);
}

#[test]
fn closes_and_opens_windows() {
    let (mut pc, letters) = desktop("desktop_close");
    let first = "The buttons at the bottom";
    let (x, y) = pc.wait_text(&letters, first);
    // The x is at the right end of the title.
    pc.click(x - 20 + 440 - 10, y - 82 - 13);
    pc.wait_no_text(&letters, first);
    let (x, y) = button(&mut pc, &letters, "Help");
    pc.click(x, y);
    pc.wait_text(&letters, first);
    let (x, y) = button(&mut pc, &letters, "Text");
    pc.click(x, y);
    pc.wait_picture(|(width, height, _)| (*width, *height) == (720, 400));
    // Back again, everything is as before. The clock runs, too.
    pc.send("desktop\r");
    pc.wait_text(&letters, first);
    let (_, _, pixels) = pc.picture();
    let clock = (1024, 34, pixels[(768 - 34) * 1024 * 3..].to_vec());
    let time = letters.find(&clock, ":").expect("the clock");
    assert!(time.0 > 900);
}

#[test]
fn has_a_terminal() {
    let (mut pc, letters) = desktop("desktop_terminal");
    pc.type_line("ping 10.0.2.2");
    pc.wait_text(&letters, "10.0.2.2 answers after");
    // The desktop goes on while the command waits for more answers.
    let (x, y) = button(&mut pc, &letters, "Memory");
    pc.click(x, y);
    pc.wait_text(&letters, "MiB are free, of 128");
    // The keys are for Memory now, which doesn't want any.
    pc.type_line("time");
    pc.send("host\r");
    pc.wait("no command named `host`");
    assert!(!pc.got.contains("since the start"));
    pc.click_text(&letters, "Terminal");
    pc.type_line("time");
    pc.wait_text(&letters, "seconds since the start");
    // A task prints above the line that is being typed.
    pc.type_line("start tour");
    pc.wait_text(&letters, "b1 tour is done");
    // All lines move up when the last one is full.
    for _ in 0..2 {
        pc.send("help\r");
        pc.wait("start the PC again");
    }
    pc.wait_text(&letters, "restart   start the PC again");
    pc.wait_no_text(&letters, "b1 tour is done");
    // The same text is on the text screen.
    pc.send("text\r");
    pc.wait_picture(|(width, height, _)| (*width, *height) == (720, 400));
    assert!(pc.screen().contains("restart   start the PC again\npwny> text\npwny>"), "{}", pc.screen());
}

/// A crash is shown in text, as without a desktop.
#[test]
fn crashes_in_text() {
    let (mut pc, _) = desktop("desktop_crash");
    pc.send("crash\r");
    pc.wait("play again.");
    pc.wait_picture(|(width, height, _)| (*width, *height) == (720, 400));
    assert!(pc.screen().starts_with("?? PwnSlopSy has been checkmated"));
}
