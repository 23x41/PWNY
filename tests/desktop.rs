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
    let first = "The buttons at the bottom open windows, or bring";
    let help = pc.wait_text(&letters, first);
    // Memory opens in front of it and covers most of the text.
    let (x, y) = button(&mut pc, &letters, "Memory");
    pc.click(x, y);
    let memory = pc.wait_text(&letters, "MiB are free, of 128");
    pc.wait_no_text(&letters, first);
    // A click on what is still visible brings Help to the front.
    // Not on the text, since the pointer would hide a part of it.
    pc.click(help.0 - 12, help.1 + 5);
    assert_eq!(pc.wait_text(&letters, first), help);
    // Drag Memory by its title, which is above its first line of text.
    let (x, y) = button(&mut pc, &letters, "Memory");
    pc.click(x, y);
    pc.wait_no_text(&letters, first);
    pc.point(memory.0, memory.1 - 30);
    pc.button(true);
    pc.slide(100, 60);
    pc.slide(250, 140);
    pc.button(false);
    pc.wait_picture(|p| letters.find(p, "MiB are free, of 128") == Some((memory.0 + 350, memory.1 + 200)));
    pc.wait_text(&letters, first);
    // It stays where it is without the button, and never leaves the screen completely.
    pc.point(memory.0 + 350, memory.1 + 170);
    pc.button(true);
    pc.slide(2000, 2000);
    pc.button(false);
    pc.wait_no_text(&letters, "MiB are free, of 128");
    pc.slide(-300, -300);
    pc.point(1000, 768 - 34 - 20);
    pc.button(true);
    pc.slide(-400, -500);
    pc.button(false);
    pc.wait_text(&letters, "MiB are free, of 128");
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
