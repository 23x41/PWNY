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
        color(10, 10) != color(74, 10) && color(10, 10) == color(74, 74)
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
