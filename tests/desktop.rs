//! Uses PwnSlopSy's desktop, and reads what is on it. Needs `qemu-system-x86_64`.

mod pc;

use pc::{build, Letters, Pc, IMITATED};

const OS: &str = "os/pwnslopsy.pwny";

/// A PC that shows the desktop, and the letters to read it with.
fn desktop(test: &str) -> (Pc, Letters) {
    let mut pc = Pc::start(&build(test, OS), IMITATED);
    pc.wait("pwny> ");
    // It starts with the desktop.
    pc.wait_picture(|(width, height, _)| (*width, *height) == (1024, 768));
    pc.send("text\r");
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
    let mut pc = Pc::start(&image, &["-cpu", "max", "-m", "16M"]);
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
    pc.send("castle\r");
    pc.wait("no command named `castle`");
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

/// The chess window, played with the mouse.
struct Chess {
    pc: Pc,
    letters: Letters,
    /// The corner of its inside.
    x: usize,
    y: usize,
}

impl Chess {
    fn open(test: &str) -> Chess {
        let (mut pc, letters) = desktop(test);
        let (x, y) = button(&mut pc, &letters, "Chess");
        pc.click(x, y);
        let (x, y) = pc.wait_text(&letters, "White to move");
        Chess { pc, letters, x: x - 424, y: y - 14 }
    }

    fn click(&mut self, square: &str) {
        let [file, rank] = square.as_bytes() else { panic!("{square}") };
        let (file, rank) = (usize::from(file - b'a'), usize::from(rank - b'1'));
        self.pc.click(self.x + 24 + file * 48 + 24, self.y + 10 + (7 - rank) * 48 + 24);
    }

    /// Plays moves such as `e2e4`.
    fn play(&mut self, moves: &str) {
        for text in moves.split_whitespace() {
            self.click(&text[..2]);
            self.click(&text[2..]);
        }
    }

    fn says(&mut self, text: &str) {
        self.pc.wait_text(&self.letters, text);
    }
}

#[test]
fn plays_chess() {
    let mut chess = Chess::open("chess_mate");
    // Neither the other side's piece, nor a move that isn't allowed.
    chess.play("e7e5 e2e5");
    chess.says("White to move");
    chess.play("e2e4");
    chess.says("Black to move");
    chess.says("e2-e4");
    chess.play("e7e5 f1c4 b8c6 d1h5 g8f6 h5f7");
    chess.says("Checkmate, White wins");
    chess.says("Qh5xf7");
    // Nobody moves after the end, but moves can be taken back.
    chess.play("e8f7");
    chess.says("Checkmate, White wins");
    chess.pc.click(chess.x + 540, chess.y + 386);
    chess.says("White to move");
    chess.pc.wait_no_text(&chess.letters, "Qh5xf7");
    chess.pc.click(chess.x + 440, chess.y + 386);
    chess.pc.wait_no_text(&chess.letters, "e2-e4");
    // The same position for the third time.
    chess.play("g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1");
    chess.says("Black to move");
    chess.play("f6g8");
    chess.says("Draw by repetition");
}

#[test]
fn promotes_and_castles() {
    let mut chess = Chess::open("chess_promotion");
    chess.play("h2h4 g7g5 h4g5 h7h6 g5h6 g8f6 h6h7 h8g8 h7g8");
    chess.says("Choose a piece");
    // Another click first: the pawn changes its mind, and comes back.
    chess.play("a2a2");
    chess.says("White to move");
    chess.play("h7g8");
    chess.says("Choose a piece");
    // Knight, bishop, rook, queen.
    chess.pc.click(chess.x + 424 + 3 * 46 + 20, chess.y + 60);
    chess.says("h7xg8=Q");
    chess.says("Black to move");
    chess.play("f6g8 g1f3 a7a6 g2g3 a6a5 f1g2 a5a4 e1g1");
    chess.says("O-O");
    chess.says("Black to move");
}

#[test]
fn finds_stalemate() {
    // The shortest known game that ends this way.
    let mut chess = Chess::open("chess_stalemate");
    chess.play("e2e3 a7a5 d1h5 a8a6 h5a5 h7h5 h2h4 a6h6 a5c7 f7f6 c7d7");
    chess.says("Black is in check");
    chess.play("e8f7 d7b7 d8d3 b7b8 d3h7 b8c8 f7g6 c8e6");
    chess.says("Draw by stalemate");
}

/// The computer plays Black, then White. It is a task like the others, so it can be captured.
#[test]
fn plays_against_the_computer() {
    let mut chess = Chess::open("chess_computer");
    // Low on the buttons, so that the pointer doesn't cover what they say.
    let sides = (chess.x + 470, chess.y + 363);
    let level = (chess.x + 576, chess.y + 363);
    let back = (chess.x + 540, chess.y + 397);
    chess.says("Two players");
    chess.pc.click(sides.0, sides.1);
    chess.says("You are White");
    chess.says("Medium");
    chess.pc.send("tasks\r");
    chess.pc.wait("d1 queen opponent");
    // It answers, and its answer goes back together with the move before.
    chess.play("e2e4");
    chess.says("e2-e4");
    chess.says("White to move");
    chess.play("d2d4");
    chess.says("d2-d4");
    chess.says("White to move");
    chess.pc.click(back.0, back.1);
    chess.pc.wait_no_text(&chess.letters, "d2-d4");
    chess.says("e2-e4");
    chess.says("White to move");
    chess.pc.click(level.0, level.1);
    chess.says("Hard");
    chess.pc.click(level.0, level.1);
    chess.says("Easy");
    // With White, it begins, and the board is turned around.
    chess.pc.click(chess.x + 440, chess.y + 386);
    chess.pc.wait_no_text(&chess.letters, "e2-e4");
    chess.pc.click(sides.0, sides.1);
    chess.says("You are Black");
    chess.says("Black to move");
    let turned = |square: &str| {
        let [file, rank] = square.as_bytes() else { panic!("{square}") };
        format!("{}{}", char::from(b'a' + b'h' - file), char::from(b'1' + b'8' - rank))
    };
    chess.play(&(turned("a7") + &turned("a6")));
    chess.says("a7-a6");
    chess.says("Black to move");
    chess.pc.send("capture d1\r");
    chess.says("The computer is gone");
    chess.says("Two players");
    chess.play("a6a5");
    chess.says("a6-a5");
    chess.says("White to move");
}

#[test]
fn starts_and_captures_tasks() {
    let (mut pc, letters) = desktop("desktop_tasks");
    let (x, y) = button(&mut pc, &letters, "Tasks");
    pc.click(x, y);
    let (x, y) = pc.wait_text(&letters, "system");
    pc.click_text(&letters, "circles");
    pc.wait("start circles\npawn to a2\n");
    // Half a line in the terminal doesn't get in the way.
    pc.send("hel");
    pc.wait("hel");
    pc.click(x - 424 + 48, y - 14 + 10 + 6 * 48 + 24);
    pc.wait_text(&letters, "pawn");
    pc.click_text(&letters, "Capture");
    pc.wait("capture a2\npwny> ");
    pc.wait_text(&letters, "Nobody is here.");
    assert!(!pc.got.contains("no command named `hel"));
}

/// The Network window: its views, its field, and buttons that type commands.
#[test]
fn shows_the_network() {
    let (mut pc, letters) = desktop("desktop_network");
    let (x, y) = button(&mut pc, &letters, "Network");
    pc.click(x, y);
    // Below the word, since the pointer would cover it.
    let click = |pc: &mut Pc, name: &str| {
        let (x, y) = pc.wait_text(&letters, name);
        pc.click(x + 4, y + 18);
    };
    pc.wait_text(&letters, "10.0.2.15");
    pc.wait_text(&letters, "10 frames a second");
    // A tool, and what it says
    click(&mut pc, "Ping");
    pc.wait("ping gateway\n10.0.2.2 answers after");
    pc.wait("4 sent, 4 answered");
    pc.wait_text(&letters, "4 sent, 4 answered, 0 lost.");

    // Who is connected. A click on somebody puts the address into the field.
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let there = format!("10.0.2.2 {}", server.local_addr().unwrap().port());
    pc.send("start web 80\r");
    pc.wait("a page is at port 80\n");
    pc.send(&format!("nc {there}\r"));
    let _line = server.accept().unwrap();
    pc.wait("connected. ");
    click(&mut pc, "Connections");
    pc.wait_text(&letters, "port 80 listens for web a1");
    pc.wait_text(&letters, "the system");
    pc.click_text(&letters, &there.replace(' ', ":"));
    // `Stop` ends the command that is running, and does nothing if there is none.
    click(&mut pc, "Stop");
    pc.wait("stopped\npwny> ");
    click(&mut pc, "Stop");
    click(&mut pc, "Route");
    pc.wait("route 10.0.2.2\n10.0.2.2 is in our network");
    pc.wait_text(&letters, "10.0.2.2 is in our network");

    // Every frame, while a command runs, until the list stands still.
    click(&mut pc, "Traffic");
    pc.wait_text(&letters, "Nothing has passed by yet.");
    click(&mut pc, "Ping");
    pc.wait_text(&letters, "10.0.2.15 > 10.0.2.2  ICMP  ping 1, 56 bytes");
    pc.wait_text(&letters, "10.0.2.2 > 10.0.2.15  ICMP  answer to ping 4, 56 bytes");
    pc.wait("4 sent, 4 answered");
    click(&mut pc, "Hold");
    pc.wait_text(&letters, "Go on");
    click(&mut pc, "Computers");
    pc.wait("scan\n");
    pc.wait("pwny> ");
    pc.wait_text(&letters, "answer to ping 4");
    click(&mut pc, "Go on");
    pc.wait_text(&letters, "Hold");
    // Many more frames than anybody can read
    pc.send("start fetch 10.0.2.15 80 /bytes/90000000\r");
    pc.wait_text(&letters, " frames more");
    pc.send("capture fetch\r");
    pc.wait("capture fetch\n");
    pc.wait("pwny> ");

    // Keys go into the field, and Enter pings.
    pc.press(&"backspace ".repeat(12));
    pc.wait_text(&letters, "a name or an address");
    pc.press("ret");
    pc.type_line("10.0.2.3");
    pc.wait("ping 10.0.2.3\n");
    pc.press("esc");
    pc.wait("stopped\n");
    pc.wait("pwny> ");
    // Nothing is left of all that when the window closes.
    pc.click(341 + 676 - 12, 280 + 13);
    pc.wait_no_text(&letters, "Computers");
    pc.send("test\r");
    pc.wait("taken and given back");
}

fn files_tool(arguments: &[&str]) -> String {
    let tool = concat!(env!("CARGO_MANIFEST_DIR"), "/os/files.py");
    let out = std::process::Command::new("python3").arg(tool).args(arguments).output().unwrap();
    assert!(out.status.success(), "{arguments:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

/// A desktop with a disk for files, and what is on it at the start.
struct Files {
    pc: Pc,
    letters: Letters,
    disk: String,
}

impl Files {
    fn start(test: &str) -> Files {
        Files::start_with(test, &[])
    }

    /// The same with more files in `docs`.
    fn start_with(test: &str, more: &[(&str, &[u8])]) -> Files {
        let image = build(test, OS);
        let dir = image.parent().unwrap();
        let from = dir.join("from");
        std::fs::create_dir_all(from.join("docs")).unwrap();
        std::fs::create_dir_all(from.join("many")).unwrap();
        std::fs::write(from.join("docs/note.txt"), "first line\nsecond line\n").unwrap();
        std::fs::write(from.join("it's \"odd\""), "odd").unwrap();
        for (name, text) in more {
            std::fs::write(from.join("docs").join(name), text).unwrap();
        }
        for i in 0..40 {
            std::fs::write(from.join(format!("many/item{i}")), "x\n".repeat(i)).unwrap();
        }
        let disk = dir.join("files.img").to_str().unwrap().to_string();
        files_tool(&["make", &disk, "16", from.to_str().unwrap()]);
        let drive = format!("format=raw,index=2,file={disk}");
        let mut pc = Pc::start(&image, &[IMITATED, &["-drive", &drive]].concat());
        pc.wait("Files: 15 of 16 MiB free");
        pc.wait("pwny> ");
        pc.send("text\r");
        pc.wait("pwny> ");
        let letters = pc.learn_letters();
        pc.send("desktop\r");
        pc.wait("pwny> ");
        pc.wait_picture(|(width, height, _)| (*width, *height) == (1024, 768));
        Files { pc, letters, disk }
    }

    /// The Files window opens at this place.
    fn click_files(&mut self, x: usize, y: usize) {
        self.pc.click(81 + x, 96 + y);
    }

    fn line(&mut self, line: usize) {
        self.click_files(150, 40 + 18 * line + 9);
    }

    fn click_editor(&mut self, x: usize, y: usize) {
        self.pc.click(241 + x, 186 + y);
    }

    /// QEMU keeps only a few turns for a PC that hasn't read them yet.
    fn wheel(&mut self, turn: i32) {
        self.pc.order(&format!("mouse_move 0 0 {turn}"));
        std::thread::sleep(std::time::Duration::from_millis(60));
    }

    fn says(&mut self, text: &str) {
        self.pc.wait_text(&self.letters, text);
    }
}

const FILES_BUTTON: usize = 380 + 20;

#[test]
fn has_a_window_for_files() {
    let mut f = Files::start("desktop_files");
    let (x, y) = button(&mut f.pc, &f.letters, "Files");
    f.pc.click(x, y);
    f.says("folder");
    f.says("15 MiB free");
    // Buttons that need a name say so.
    f.click_files(320, FILES_BUTTON);
    f.says("Click on a name first.");
    f.click_files(200, FILES_BUTTON);
    f.says("New folder");
    f.pc.type_line("things");
    f.pc.wait("mkdir \"/things\"\npwny> ");
    f.says("things");
    f.click_files(200, FILES_BUTTON);
    f.pc.type_line("docs");
    f.says("this folder is already there");
    // The first click chooses, the second one opens.
    f.line(0);
    f.line(0);
    f.says("note.txt");
    f.line(0);
    f.click_files(320, FILES_BUTTON);
    f.says("New name");
    f.pc.press(&"backspace ".repeat(8));
    f.pc.type_line("memo.txt");
    f.pc.wait("mv \"/docs/note.txt\" \"/docs/memo.txt\"\npwny> ");
    f.says("memo.txt");
    // It is still the chosen one.
    f.click_files(400, FILES_BUTTON);
    f.says("Copy to");
    f.pc.press(&"backspace ".repeat(8));
    f.pc.type_line("../things");
    f.pc.wait("cp \"/docs/memo.txt\" \"/things\"\npwny> ");
    f.click_files(480, FILES_BUTTON);
    f.says("Remove this file?");
    f.click_files(120, FILES_BUTTON);
    f.pc.wait_no_text(&f.letters, "Remove this file?");
    f.pc.press("delete");
    f.says("Remove this file?");
    f.pc.press("ret");
    f.pc.wait("rm \"/docs/memo.txt\"\npwny> ");
    f.says("Nothing is in here.");
    // Up, and then a name with both kinds of quotes.
    f.click_files(580, 20);
    f.says("many");
    f.line(3);
    f.click_files(480, FILES_BUTTON);
    f.says("Remove this file?");
    f.click_files(40, FILES_BUTTON);
    f.pc.wait("rm \"/it's \"'\"odd\"'\npwny> ");
    f.pc.wait_no_text(&f.letters, "odd");
}

#[test]
fn scrolls_through_files() {
    let mut f = Files::start("desktop_scroll");
    let (x, y) = button(&mut f.pc, &f.letters, "Files");
    f.pc.click(x, y);
    f.says("folder");
    f.pc.press("home down ret");
    f.says("item0");
    f.pc.wait_no_text(&f.letters, "item9");
    for _ in 0..12 {
        f.wheel(-1);
    }
    f.says("item9");
    for _ in 0..12 {
        f.wheel(1);
    }
    f.pc.wait_no_text(&f.letters, "item9");
    f.pc.press("end");
    f.says("item9");
    // The folder changes while the window shows it.
    f.pc.send("rm /many/item9\r");
    f.pc.wait_no_text(&f.letters, "item9");
    // A command for the folder that is shown: the window goes to the one around it.
    f.pc.send("rm -r /many\r");
    f.says("docs");
    f.pc.press("home ret");
    f.says("note.txt");
    f.pc.press("backspace");
    f.pc.wait_no_text(&f.letters, "note.txt");
}

#[test]
fn edits_text() {
    let mut f = Files::start("desktop_editor");
    f.pc.send("edit docs/note.txt\r");
    f.says("second line");
    f.says("line 1 column 1");
    f.pc.press("down end");
    f.says("line 2 column 12");
    f.pc.type_line(" is longer");
    f.says("second line is longer");
    f.says("changed");
    f.pc.press("tab x left left delete delete backspace");
    f.says("line 3 column 3");
    f.pc.press("ctrl-s");
    f.says("saved");
    f.pc.send("cat docs/note.txt\r");
    f.pc.wait("first line\nsecond line is longer\n  \npwny> ");
    // Another file, but this one has changes.
    f.pc.press("pgup home");
    f.pc.press("a b c");
    f.says("abcfirst line");
    f.pc.send("edit /new.txt\r");
    f.says("This text has changes. Save them?");
    f.pc.press("d");
    f.click_editor(500, 390 + 20);
    f.says("line 1 column 4");
    f.pc.send("edit /new.txt\r");
    f.says("This text has changes. Save them?");
    f.click_editor(410, 390 + 20);
    f.says("a new file");
    f.pc.type_line("hello");
    // Closed and opened again, the text is still there.
    f.pc.click(241 + 662 - 10, 186 - 13);
    f.pc.wait_no_text(&f.letters, "hello");
    let (x, y) = button(&mut f.pc, &f.letters, "Editor");
    f.pc.click(x, y);
    f.says("hello");
    f.click_editor(120, 390 + 20);
    f.says("Save as");
    f.pc.press(&"backspace ".repeat(7));
    f.pc.type_line("docs/greeting");
    f.says("/docs/greeting");
    f.says("saved");
    f.pc.type_line("");
    f.click_editor(200, 390 + 20);
    f.says("This text has changes. Save them?");
    f.click_editor(330, 390 + 20);
    f.pc.wait_no_text(&f.letters, "/docs/greeting");
    f.pc.send("cat docs/greeting\r");
    f.pc.wait("hello\n\npwny> ");
    f.pc.send("ls /new.txt\r");
    f.pc.wait("/new.txt: there is nothing with this name\npwny> ");
    f.pc.send("cat docs/note.txt\r");
    f.pc.wait("cat docs/note.txt\nfirst line\n");
    // Longer than the window, in both directions.
    f.pc.send(&format!("write wide {}end\r", "0123456789".repeat(12)));
    f.pc.send("edit /many/item39\redit wide\r");
    f.says("/wide");
    f.pc.press("end");
    f.says("789end");
    f.says("line 1 column 124");
    f.pc.send("edit /many/item39\r");
    f.says("/many/item39");
    f.pc.press("ctrl-end pgdn pgdn");
    f.says("line 40 column 1");
    f.pc.press("z");
    f.says("z");
    f.click_editor(40, 390 + 20);
    f.says("saved");
    f.pc.wait("pwny> ");
    assert!(files_tool(&["check", &f.disk]).starts_with("no mistakes"));
}

/// How far the ink reaches from left to right in some rows of the Fonts window, and how much there is.
fn ink((width, _, pixels): &(usize, usize, Vec<u8>), rows: std::ops::Range<usize>) -> (usize, usize) {
    // Without the scroll bar, and without the pointer, which rests in a corner
    let dark = |x: usize, y: usize| pixels[((136 + y) * width + 161 + x) * 3] < 0xf0;
    let columns: Vec<usize> = (0..660).map(|x| rows.clone().filter(|y| dark(x, *y)).count()).collect();
    let first = columns.iter().position(|n| *n > 0).unwrap_or(0);
    let last = columns.iter().rposition(|n| *n > 0).unwrap_or(0);
    (last - first, columns.iter().sum())
}

#[test]
fn shows_fonts() {
    let mut f = Files::start("desktop_fonts");
    f.pc.send("fonts\r");
    f.says("Italic");
    f.pc.point(1000, 20);
    // Five rows of examples below the line, whose letters aren't those of the text screen
    f.pc.wait_picture(|p| (0..5).all(|i| ink(p, 206 + i * 24..206 + i * 24 + 22).0 > 200));
    f.pc.send("fonts docs/note.txt\r");
    f.says("/docs/note.txt");
    f.pc.wait_picture(|p| ink(p, 100..420) == (0, 0));
    let plain = ink(&f.pc.picture(), 46..66);
    assert!((50..70).contains(&plain.0), "{plain:?}");
    // The window is in front, so the keys are for it.
    f.pc.press("b");
    f.pc.wait_picture(|p| ink(p, 46..66).1 > plain.1 && ink(p, 46..66).0 > plain.0);
    f.pc.press("b f");
    f.pc.wait_picture(|p| ink(p, 46..66).0 > 85);
    f.pc.press("f shift-equal");
    f.says("17");
    f.pc.click(161 + 26, 136 + 20);
    f.says("16");
    f.pc.point(1000, 20);
    f.pc.wait_picture(|p| ink(p, 46..66) == plain);
    // A long one can be scrolled, and an empty one is only empty.
    f.pc.send("fonts many/item39\r");
    f.says("/many/item39");
    f.pc.press("end");
    // The last line is empty.
    f.pc.wait_picture(|p| ink(p, 46..66).1 > 0 && ink(p, 408..425) == (0, 0));
    f.pc.send("fonts many/item0\r");
    f.says("/many/item0");
    f.pc.wait_picture(|p| ink(p, 46..420) == (0, 0));
    f.pc.send("fonts nothing\r");
    f.pc.wait("nothing: there is nothing with this name");
    f.pc.send("fonts docs\r");
    f.pc.wait("docs: this is a folder");
    f.pc.send("fonts a b\r");
    f.pc.wait("it goes like this: fonts, or fonts FILE");
    f.pc.click(161 + 370, 136 + 20);
    f.pc.wait_no_text(&f.letters, "Examples");
    f.pc.send("text\rfonts\r");
    f.pc.wait("the fonts need the desktop");
}

/// Pages of plain colors. What is where can be seen without reading their letters.
const PAGE_ONE: &str = "<!doctype html><title>Page one</title><style>body{margin:0;background:#101010}a,div{display:block;height:40px}</style>
<a href=' two.html#far' style='background:#0000ff'></a>
<div style='width:200px;height:100px;overflow:auto'><div style='height:100px;background:#ff0000'></div><div style='height:100px;background:#00ff00'></div></div>
<p style='margin:0;height:60px;color:#fff'>Some Words, some <b>wo</b>rds</p>
<div style='height:2000px;background:#ff8800'></div><p style='margin:0;height:20px'>one more of the words</p><div style='height:700px;background:#008080'></div>";
const PAGE_TWO: &str = "<!doctype html><title>Page two</title><body style='margin:0'><div style='height:1000px;background:#880088'></div><div id=far style='height:900px;background:#00ffff'></div>";

/// Waits until a dot of the page has a color. The Web window opens in one place, and its page begins below the buttons.
fn wait_page_color(pc: &mut Pc, x: usize, y: usize, color: [u8; 3]) {
    pc.wait_picture(|(width, _, pixels)| pixels[((76 + y) * width + 21 + x) * 3..][..3] == color);
}

/// Pages from the disk: links, back and forward, all ways to scroll, and the search.
#[test]
fn browses_files() {
    const TOP_TWO: [u8; 3] = [0x88, 0, 0x88];
    const FAR: [u8; 3] = [0, 0xff, 0xff];
    const LINK: [u8; 3] = [0, 0, 0xff];
    let mut f = Files::start_with("desktop_web", &[("one.html", PAGE_ONE.as_bytes()), ("two.html", PAGE_TWO.as_bytes()), ("50% off?.html", b"<body style='background:#123456'>")]);
    let (x, y) = button(&mut f.pc, &f.letters, "Files");
    f.pc.send("browse\r");
    f.says("Ctrl+L: address");
    // The keys are for the address.
    f.pc.press("slash d o c s slash o n e dot h t m l ret");
    wait_page_color(&mut f.pc, 900, 10, LINK);
    f.pc.wait("Page one, ");
    f.pc.point(300, 90);
    f.says("/docs/two.html");
    // The wheel moves the box that the pointer is in, and at its end the page.
    f.pc.point(100, 150);
    wait_page_color(&mut f.pc, 20, 50, [0xff, 0, 0]);
    f.wheel(-1);
    f.wheel(-1);
    wait_page_color(&mut f.pc, 20, 50, [0, 0xff, 0]);
    f.pc.click(300, 90);
    wait_page_color(&mut f.pc, 500, 2, FAR);
    f.pc.wait("Page two, ");
    f.pc.press("backspace");
    wait_page_color(&mut f.pc, 900, 10, LINK);
    f.pc.click(20 + 1 + 50, 8 + 26 + 15);
    wait_page_color(&mut f.pc, 500, 2, FAR);
    f.pc.press("home");
    wait_page_color(&mut f.pc, 500, 2, TOP_TWO);
    f.pc.click(20 + 1 + 20, 8 + 26 + 15);
    wait_page_color(&mut f.pc, 900, 10, LINK);
    // The end, by key and with the bar
    f.pc.press("end");
    wait_page_color(&mut f.pc, 500, 600, [0, 0x80, 0x80]);
    f.pc.press("home");
    wait_page_color(&mut f.pc, 900, 10, LINK);
    f.pc.click(996, 680);
    wait_page_color(&mut f.pc, 500, 600, [0, 0x80, 0x80]);
    f.pc.press("home");
    // A word can be half bold, and big letters are the same as small ones.
    f.pc.press("ctrl-f w o r d s");
    f.says("1 of 3");
    f.pc.press("ret");
    f.says("2 of 3");
    f.pc.press("down");
    f.says("3 of 3");
    wait_page_color(&mut f.pc, 500, 400, [0, 0x80, 0x80]);
    f.pc.press("down");
    f.says("1 of 3");
    f.pc.press("up");
    f.says("3 of 3");
    f.pc.press("x");
    f.says("not on this page");
    f.pc.press("esc");
    f.says("Ctrl+L: address");
    f.pc.click(20 + 1 + 200, 8 + 26 + 15);
    f.says("This page is a file on this computer.");
    f.pc.press("esc");
    f.pc.wait_no_text(&f.letters, "This page is a file on this computer.");
    // What a name and an address mean by the same signs isn't the same.
    f.pc.send("browse \"./docs/50% off?.html\"\r");
    wait_page_color(&mut f.pc, 500, 300, [0x12, 0x34, 0x56]);
    f.says("/docs/50%25%20off%3F.html");
    // Without a slash or a dot in front, it's a web server, even if there is such a file. Why that one can't be reached depends on the network here.
    f.pc.send("browse docs/note.txt\r");
    f.pc.wait("the page can't be shown\n");
    f.pc.send("browse /docs/note.txt\r");
    f.pc.wait("23 bytes\n");
    // A folder is a page with everything in it.
    f.pc.send("browse /docs\r");
    f.pc.wait("/docs, ");
    f.says("/docs/");
    f.pc.send("browse /nothing\r");
    f.pc.wait("the page can't be shown\n");
    f.pc.send("browse a b\r");
    f.pc.wait("it goes like this: browse, or browse ADDRESS");
    // The other windows are still there.
    f.pc.click(x, y);
    f.says("many");
    f.pc.send("text\rbrowse\r");
    f.pc.wait("the browser needs the desktop");
}

/// PNG, JPEG and GIF, in their own size and in others, and behind a box. What is broken does no harm.
#[test]
fn shows_pictures() {
    let (png, jpeg, gif) = (include_bytes!("images/corners.png"), include_bytes!("images/brown.jpg"), include_bytes!("images/stripes.gif"));
    let page = "<title>Pictures</title><style>body{margin:0;background:#ffff00}img{display:block}</style><img src=corners.png width=100 height=100><img src=brown.jpg>\
        <div style='height:50px;background:#fff url(stripes.gif) 4px 0'></div><img src=broken.png alt='Only words'><img src='data:image/gif;base64,AAAA'>\
        <img src=corners.png style='width:200px;height:50px;object-fit:contain;border-radius:25px;background:#000'><div style='height:900px;background:#ff00ff'></div>";
    let broken = &png[..png.len() - 40];
    let mut f = Files::start_with("desktop_pictures", &[("pictures.html", page.as_bytes()), ("corners.png", png), ("brown.jpg", jpeg), ("stripes.gif", gif), ("broken.png", &broken[..45])]);
    f.pc.send("browse /docs/pictures.html\r");
    f.pc.wait("Pictures, ");
    f.pc.wait("3 pictures, 2 missing\n");
    let colors: [(usize, usize, [u8; 3]); 9] = [
        (25, 25, [0xff, 0, 0]),
        (75, 25, [0, 0xff, 0]),
        (25, 75, [0, 0, 0xff]),
        // Here the picture is empty.
        (75, 75, [0xff, 0xff, 0]),
        (63, 147, [200, 100, 50]),
        (64, 147, [0xff, 0xff, 0]),
        (1, 150, [0xff, 0xff, 0xff]),
        (5, 150, [0, 0x80, 0x80]),
        (500, 400, [0xff, 0, 0xff]),
    ];
    for (x, y, color) in colors {
        wait_page_color(&mut f.pc, x, y, color);
    }
    // A picture by itself is a page, too.
    f.pc.send("browse /docs/brown.jpg\r");
    f.pc.wait("brown.jpg, ");
    f.pc.wait("1 picture\n");
    wait_page_color(&mut f.pc, 30, 30, [200, 100, 50]);
    wait_page_color(&mut f.pc, 300, 300, [0x20, 0x20, 0x20]);
    f.pc.send("browse /docs/broken.png\r");
    f.pc.wait("0 pictures, 1 missing\n");
    f.pc.send("test\r");
    f.pc.wait("taken and given back");
}

#[test]
fn saves_and_loads_chess_games() {
    let mut f = Files::start("desktop_games");
    let (x, y) = button(&mut f.pc, &f.letters, "Chess");
    f.pc.click(x, y);
    let (x, y) = f.pc.wait_text(&f.letters, "White to move");
    let Files { pc, letters, disk } = f;
    let mut chess = Chess { pc, letters, x: x - 424, y: y - 14 };
    let (save, load) = ((chess.x + 440, chess.y + 304 + 20), (chess.x + 540, chess.y + 304 + 20));
    let new_game = (chess.x + 440, chess.y + 386);
    chess.pc.click(load.0, load.1);
    chess.says("No game was saved yet");
    // A whole game with a capture, a promotion and castling
    chess.play("h2h4 g7g5 h4g5 h7h6 g5h6 g8f6 h6h7 h8g8 h7g8");
    chess.pc.click(chess.x + 424 + 20, chess.y + 60);
    chess.says("h7xg8=N");
    chess.play("f6g8 g1f3 a7a6 g2g3 a6a5 f1g2 a5a4 e1g1");
    chess.says("O-O");
    chess.pc.click(save.0, save.1);
    chess.says("game1");
    chess.pc.press("ret");
    chess.says("Saved");
    chess.pc.send("cat /chess/game1.chess\r");
    chess.pc.wait(
        "PwnSlopSy chess\ncomputer: none\n1. h2h4 g7g5\n2. h4g5 h7h6\n3. g5h6 g8f6\n4. h6h7 h8g8\n5. h7g8n f6g8\n\
         6. g1f3 a7a6\n7. g2g3 a6a5\n8. f1g2 a5a4\n9. e1g1\npwny> ",
    );
    // Another game against the computer. The name of the first one is taken.
    chess.pc.click(new_game.0, new_game.1);
    chess.pc.wait_no_text(&chess.letters, "O-O");
    chess.pc.click(chess.x + 470, chess.y + 363);
    chess.says("You are White");
    chess.pc.click(save.0, save.1);
    chess.says("game2");
    chess.pc.press("backspace 1 ret");
    chess.says("There is one already.");
    chess.pc.press("backspace x ret");
    chess.says("Saved");
    chess.pc.send("cat /chess/gamex.chess\r");
    chess.pc.wait("PwnSlopSy chess\ncomputer: black medium\npwny> ");
    // Files that aren't games, or have a move that isn't allowed. The game on the board stays.
    chess.play("a2a3");
    chess.says("a2-a3");
    for (name, moves) in [
        ("a1", "computer: none 1. e2e5"), ("a2", "computer: none 1. e2e4 e2e3"), ("a3", "computer: none 1. e2e4q"),
        ("a4", "computer: none 1. e2i9"), ("a5", "computer: red"), ("a6", "computer: none 1. e2e4 aaaaaaaaaaaaaaaa"),
    ] {
        chess.pc.send(&format!("write /chess/{name}.chess PwnSlopSy chess {moves}\r"));
        chess.pc.wait("\npwny> ");
    }
    chess.pc.click(load.0, load.1);
    chess.says("Click twice on a game");
    for line in 0..6 {
        let says = if [0, 1, 2].contains(&line) { "a move in it isn't allowed" } else { "this isn't a chess game" };
        // The letters that `Letters` knows are without the apostrophe.
        let says = says.split('\'').next().unwrap();
        chess.pc.click(81 + 150, 96 + 40 + 18 * 16);
        chess.pc.wait_no_text(&chess.letters, says);
        for _ in 0..2 {
            chess.pc.click(81 + 150, 96 + 40 + 18 * line + 9);
        }
        chess.says(says);
    }
    // The first game again
    for _ in 0..2 {
        chess.pc.click(81 + 150, 96 + 40 + 18 * 6 + 9);
    }
    chess.says("Two players");
    chess.says("h7xg8=N");
    chess.says("O-O");
    chess.says("Black to move");
    chess.play("a4a3");
    chess.says("a4-a3");
    // Its own name is there, and needs no question.
    chess.pc.click(save.0, save.1);
    chess.says("game1.chess");
    chess.pc.press("ret");
    chess.says("Saved");
    chess.pc.send("cat /chess/game1.chess\r");
    chess.pc.wait("9. e1g1 a4a3\npwny> ");
    // The one against the computer: it is there again, and answers.
    chess.pc.click(load.0, load.1);
    chess.says("Click twice on a game");
    for _ in 0..2 {
        chess.pc.click(81 + 150, 96 + 40 + 18 * 7 + 9);
    }
    chess.says("You are White");
    chess.play("e2e4");
    chess.says("e2-e4");
    chess.says("White to move");
    assert!(files_tool(&["check", &disk]).starts_with("no mistakes"));
}
