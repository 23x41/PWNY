//! Runs other systems in PwnSlopSy. Needs `qemu-system-x86_64`, and an AMD processor with nested
//! virtualization. The last tests start CATG64 and InvisOS if `guests.img` has them (see README.md).

mod pc;

use pc::{build, real_amd_v, Letters, Pc, IMITATED, REAL};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use std::fs;

const OS: &str = "os/pwnslopsy.pwny";

/// Packs programs of ours as virtual PCs.
fn pack(test: &str, guests: &[(&str, u32, &str)]) -> PathBuf {
    let mut arguments = Vec::new();
    for (name, memory, file) in guests {
        let image = build(&format!("{test}_{name}"), file);
        arguments.push(format!("{name}:{memory}={}", image.display()));
    }
    let packed = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{test}_packed.img"));
    let done = Command::new("python3")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("os/pack.py"))
        .arg(&packed)
        .args(&arguments)
        .status()
        .unwrap();
    assert!(done.success());
    packed
}

/// A PC whose card has none of the registers that we know, so that everyone stays with text.
const TEXT: &[&str] = &["-enable-kvm", "-cpu", "host", "-vga", "cirrus"];

fn start(test: &str, processor: &[&str], packed: &Path) -> Pc {
    let drive = format!("format=raw,index=1,snapshot=on,file={}", packed.display());
    let options = [processor, &["-m", "2G", "-drive", &drive]].concat();
    let mut pc = Pc::start(&build(test, OS), &options);
    pc.wait("pwny> ");
    // These tests are about guests that have the whole screen, so they don't start on the desktop.
    if !processor.contains(&"cirrus") {
        pc.send("text\r");
        pc.wait("pwny> ");
        pc.wait_picture(|(width, height, _)| (*width, *height) == (720, 400));
    }
    pc
}

/// The same with the desktop, and the letters to read it.
fn start_desktop(test: &str, packed: &Path) -> (Pc, Letters) {
    let mut pc = start(test, REAL, packed);
    let letters = pc.learn_letters();
    pc.send("desktop\r");
    pc.wait("pwny> ");
    pc.wait_picture(|(width, height, _)| (*width, *height) == (1024, 768));
    (pc, letters)
}

/// PwnSlopSy is a guest of itself: BIOS, disk, timer, keyboard and memory size have to be right.
#[test]
fn runs_itself() {
    if !real_amd_v() {
        return;
    }
    let packed = pack("itself", &[("inner", 64, OS)]);
    let mut pc = start("itself", TEXT, &packed);
    pc.type_line("start inner");
    pc.wait("[inner] PwnSlopSy");
    pc.wait_screen(" of 64\nType `help` for the commands.\npwny>", 20);
    pc.type_line("test");
    pc.wait_screen("100 pages and 4 big ones taken and given back", 20);
    pc.type_line("start inner");
    pc.wait_screen("no program or virtual PC with this name", 20);
    // Restarting only restarts the guest.
    pc.type_line("restart");
    pc.wait("[inner] PwnSlopSy");
    pc.press("alt-f1");
    pc.wait_screen("pwny> start inner\npwny>", 20);
    pc.type_line("capture inner");
    pc.type_line("guests");
    pc.wait("inner, 64 MiB: off");
    pc.type_line("memory");
    pc.wait(" MiB free of 2048");
}

/// One guest never gives the processor back. Everyone else still gets their turns.
#[test]
fn shares_the_processor() {
    if !real_amd_v() {
        return;
    }
    let packed = pack("shares", &[("busy", 32, "tests/guests/busy.pwny"), ("inner", 64, OS)]);
    let mut pc = start("shares", REAL, &packed);
    pc.send("start busy\r");
    pc.wait("[busy] busy");
    pc.press("alt-f1");
    pc.wait_screen("pwny> start busy\npwny>", 20);
    // And a task of our own that never rests either.
    pc.type_line("start circles");
    pc.wait("pawn to a2");
    pc.type_line("start inner");
    pc.wait("[inner] Type `help`");
    let start = Instant::now();
    pc.type_line("time");
    pc.wait("[inner] pwny> time");
    pc.wait(" seconds");
    pc.press("alt-f1");
    pc.type_line("guests");
    pc.wait("busy, 32 MiB: running");
    pc.wait("inner, 64 MiB: running");
    assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
    // Neither can a task see what the processor keeps for the guests.
    for (way, says) in [(0, "this memory isn't its own"), (18, "vector registers aren't for tasks"), (5, "not allowed")] {
        pc.type_line(&format!("start vandal {way}"));
        pc.wait(&format!("b2 {says}"));
    }
    pc.type_line("start queens");
    pc.wait("eight queens can stand in 92 ways");
    pc.type_line("guests");
    pc.wait("busy, 32 MiB: running");
    pc.wait("inner, 64 MiB: running");
}

#[test]
fn ends_a_guest_that_leaves_its_memory() {
    if !real_amd_v() {
        return;
    }
    let packed = pack("rude", &[("rude", 32, "tests/guests/rude.pwny")]);
    let mut pc = start("rude", REAL, &packed);
    pc.send("start rude\r");
    pc.wait("[rude] reached for 0x40000000");
    pc.wait("[rude] left its memory at 0x9");
    assert!(!pc.got.contains("got it"));
    pc.press("alt-f1");
    pc.type_line("guests");
    pc.wait("rude, 32 MiB: ended");
}

/// A guest's network card, used well and badly. Whatever is in the rings, it only reaches its own memory.
#[test]
fn has_a_network_card() {
    if !real_amd_v() {
        return;
    }
    let packed = pack("rings", &[("rings", 32, "tests/guests/rings.pwny")]);
    let mut pc = start("rings", REAL, &packed);
    pc.send("start rings\r");
    pc.wait("[rings] 10.0.2.15 answers");
    pc.wait("[rings] nonsense is over");
    pc.wait("[rings] 10.0.2.15 answers");
    pc.wait("[rings] done");
    pc.press("alt-f1");
    pc.type_line("net");
    pc.wait("[rings] 52:54:00:52:34:56, ");
    pc.type_line("test");
    pc.wait("taken and given back");
    let free = |pc: &mut Pc| {
        pc.type_line("memory");
        pc.wait(" MiB free of 2048");
        pc.got.rsplit_once(" MiB free").unwrap().0.rsplit('\n').next().unwrap().to_string()
    };
    pc.type_line("capture rings");
    let before = free(&mut pc);
    pc.type_line("start rings");
    pc.wait("[rings] 10.0.2.15 answers");
    pc.press("alt-f1");
    pc.type_line("capture rings");
    assert_eq!(free(&mut pc), before);
}

/// Two guests, PwnSlopSy around them, and QEMU's network outside all reach each other.
#[test]
fn guests_reach_each_other() {
    if !real_amd_v() {
        return;
    }
    let packed = pack("reach", &[("one", 64, OS), ("two", 64, OS)]);
    let mut pc = start("reach", &[TEXT, &["-nic", "user,model=e1000"]].concat(), &packed);
    pc.type_line("ping 10.0.2.15");
    pc.wait("10.0.2.15 answers");
    pc.wait("pwny> ");
    let ping = |pc: &mut Pc, who: &str, to: &str| {
        pc.type_line(&format!("ping {to}"));
        for _ in 0..4 {
            pc.wait(&format!("{who}{to} answers after"));
        }
        pc.wait("pwny> ");
    };
    for (name, address) in [("one", 16), ("two", 17)] {
        pc.type_line(&format!("start {name}"));
        pc.wait(&format!("[{name}] pwny> "));
        ping(&mut pc, &format!("[{name}] "), "10.0.2.2");
        pc.type_line("net");
        pc.wait(&format!("[{name}] address 10.0.2.{address}, "));
        ping(&mut pc, &format!("[{name}] "), "10.0.2.15");
        if name == "one" {
            pc.press("alt-f1");
        }
    }
    ping(&mut pc, "[two] ", "10.0.2.16");
    pc.press("alt-f2");
    ping(&mut pc, "[one] ", "10.0.2.17");
    pc.press("alt-f1");
    ping(&mut pc, "", "10.0.2.16");
    ping(&mut pc, "", "10.0.2.17");
    // Nobody answers for one that has ended.
    pc.type_line("capture two");
    pc.type_line("ping 10.0.2.17");
    pc.wait("10.0.2.17 doesn't answer");
}

#[test]
fn says_what_is_missing() {
    let packed = pack("missing", &[("inner", 64, OS)]);
    let mut pc = start("missing", IMITATED, &packed);
    pc.send("start other\r");
    pc.wait("no program or virtual PC with this name");
    drop(pc);
    let mut pc = start("missing_amd", &["-cpu", "qemu64,-svm"], &packed);
    pc.send("start inner\r");
    pc.wait("this processor has no AMD-V, or it is turned off");
    drop(pc);
    // As in VirtualBox.
    let mut pc = start("missing_paging", &["-cpu", "max,-npt"], &packed);
    pc.send("start inner\r");
    pc.wait("nested paging is missing");
}

/// A guest draws on the real card while it has the screen. Its picture comes back after a while away.
#[test]
fn draws() {
    if !real_amd_v() {
        return;
    }
    let packed = pack("draws", &[("draw", 32, "tests/guests/draw.pwny")]);
    let mut pc = start("draws", REAL, &packed);
    let before = pc.picture();
    pc.send("start draw\r");
    pc.wait("[draw] drawn");
    let right = |(width, height, pixels): &(usize, usize, Vec<u8>)| {
        (*width, *height) == (640, 480)
            && (0..480).step_by(37).all(|y| {
                (0..640).step_by(41).all(|x| {
                    let color = [(x * 255 / 639) as u8, (y * 255 / 479) as u8, 0];
                    pixels[(y * 640 + x) * 3..][..3] == color
                })
            })
    };
    pc.wait_picture(right);
    pc.press("alt-f1");
    pc.wait_picture(|(width, height, _)| (*width, *height) == (before.0, before.1));
    // Our letters are back as well: the first line looks as before.
    pc.wait_picture(|(width, _, pixels)| pixels[..width * 3 * 16] == before.2[..width * 3 * 16]);
    pc.press("alt-f2");
    pc.wait_picture(right);
    pc.order("mouse_move 5 3");
    pc.wait("[draw] right 5, down 3");
    pc.wait("[draw] turned itself off");
}

/// The packed disk with CATG64 and InvisOS. They are projects of their own, so it isn't in this one.
/// `PWNY_GUESTS` can name another one, for example while a PC is using `guests.img`.
fn guests() -> Option<PathBuf> {
    let usual = Path::new(env!("CARGO_MANIFEST_DIR")).join("guests.img");
    let packed = std::env::var_os("PWNY_GUESTS").map_or(usual, PathBuf::from);
    if fs::metadata(&packed).is_err() {
        eprintln!("skipped: no {}, see README.md", packed.display());
        return None;
    }
    real_amd_v().then_some(packed)
}

#[test]
fn runs_catg64() {
    let Some(packed) = guests() else { return };
    let mut pc = start("catg64", TEXT, &packed);
    pc.type_line("start catg64");
    pc.wait_screen("catg>", 30);
    pc.type_line("ls");
    pc.wait_screen("17 entries", 20);
    pc.type_line("cat readme.txt");
    pc.wait_screen("Type a program's name to run it", 20);
}

#[test]
fn runs_invisos() {
    let Some(packed) = guests() else { return };
    let mut pc = start("invisos", TEXT, &packed);
    pc.type_line("start invisos");
    pc.wait_screen("login:", 30);
    pc.type_line("nobody");
    pc.wait_screen("login: nobody\nPassword:", 20);
    pc.type_line("wrong");
    pc.wait_screen("That name and password are not right.", 20);
}

/// CATG64 has its own driver, DHCP and TCP. It downloads from a web server in this test.
#[test]
fn catg64_downloads() {
    let Some(packed) = guests() else { return };
    let lines: Vec<String> = (0..5000).map(|i| format!("move {i} is {}", i * 64 % 1337)).collect();
    let port = pc::net::serve(lines.join("\n") + "\n");
    let mut pc = start("downloads", &[TEXT, &["-nic", "user,model=e1000"]].concat(), &packed);
    pc.type_line("start catg64");
    pc.wait_screen("catg>", 30);
    pc.send("ping 10.0.2.2 3\r");
    pc.wait("e1000 52:54:00:52:34:56");
    pc.wait("3 packets transmitted, 3 received");
    // From before the download: its first lines can come together with "200 OK".
    let start = pc.got.len();
    pc.send(&format!("wget http://10.0.2.2:{port}/moves -\r"));
    pc.wait("200 OK");
    pc.wait_up_to("move 4999 is ", 60);
    // On a busy PC, a tenth of a second can pass within a line, and PwnSlopSy then prints it in two parts. So this
    // compares all letters, but not where the lines end.
    let printed: String = pc.got[start..].lines().filter_map(|l| l.strip_prefix("[catg64] ")).collect();
    assert!(printed.contains(&lines[..4999].concat()), "something is missing or damaged:\n{printed}");
    // PwnSlopSy reaches it, too.
    pc.press("alt-f1");
    pc.type_line("ping 10.0.2.16");
    pc.wait("10.0.2.16 answers after");
}

/// InvisOS gets its address before anybody logs in, and answers.
#[test]
fn invisos_answers() {
    let Some(packed) = guests() else { return };
    let mut pc = start("answers", &[TEXT, &["-nic", "user,model=e1000"]].concat(), &packed);
    pc.type_line("ping 10.0.2.15");
    pc.wait("10.0.2.15 answers");
    pc.wait("pwny> ");
    pc.type_line("start invisos");
    pc.wait_screen("login:", 30);
    pc.press("alt-f1");
    pc.type_line("ping 10.0.2.16");
    pc.wait("10.0.2.16 answers after");
}

/// The two guests reach each other. Then InvisOS answers PwnSlopSy while CATG64 downloads without a pause.
#[test]
fn both_are_online() {
    let Some(packed) = guests() else { return };
    let port = pc::net::serve("one more move\n".repeat(200_000));
    let mut pc = start("online", &[TEXT, &["-nic", "user,model=e1000"]].concat(), &packed);
    pc.type_line("start catg64");
    pc.wait_screen("catg>", 30);
    pc.send("ping 10.0.2.2 1\r");
    pc.wait("1 packets transmitted, 1 received");
    pc.press("alt-f1");
    pc.type_line("start invisos");
    pc.wait_screen("login:", 30);
    pc.press("alt-f2");
    pc.send("ping 10.0.2.17 3\r");
    pc.wait("3 packets transmitted, 3 received");
    pc.send(&format!("wget http://10.0.2.2:{port}/moves -\r"));
    pc.wait("[catg64] one more move");
    pc.press("alt-f1");
    pc.send("ping 10.0.2.17\r");
    for _ in 0..4 {
        pc.wait("10.0.2.17 answers after");
    }
    pc.wait("[catg64] one more move");
}

/// Both at once and with graphics, while CATG64's moving desktop always has something to do.
#[test]
fn runs_both() {
    let Some(packed) = guests() else { return };
    let mut pc = start("both", REAL, &packed);
    pc.send("start catg64\r");
    pc.wait("disk: CATG64FS");
    let drawn = |(width, height, _): &(usize, usize, Vec<u8>)| width * height > 1000000;
    pc.wait_picture(drawn);
    pc.type_line("gui");
    pc.wait("gui: ");
    pc.press("alt-f1");
    pc.wait_screen("pwny> start catg64\npwny>", 20);
    pc.type_line("start invisos");
    pc.wait("disk 0 is the root file system");
    pc.wait_picture(drawn);
    std::thread::sleep(Duration::from_secs(3));
    let empty = pc.picture().2;
    pc.press("w w w w w w");
    std::thread::sleep(Duration::from_millis(500));
    assert!(pc.picture().2 != empty, "InvisOS shows nothing of what was typed");
    // Back to the desktop, and out of it.
    pc.press("alt-f2 esc");
    std::thread::sleep(Duration::from_millis(500));
    pc.type_line("cat readme.txt");
    pc.wait("Type a program's name to run it");
    pc.press("alt-f1");
    pc.type_line("guests");
    pc.wait("catg64, 512 MiB: running");
    pc.wait("invisos, 128 MiB: running");
}

/// A guest's graphics in a window. A click gives it the mouse, and it gives that back when it ends.
#[test]
fn draws_in_a_window() {
    if !real_amd_v() {
        return;
    }
    let packed = pack("window", &[("draw", 32, "tests/guests/draw.pwny")]);
    let (mut pc, letters) = start_desktop("window", &packed);
    pc.click_text(&letters, "Guests");
    pc.wait_text(&letters, "MiB");
    pc.click_text(&letters, "Start");
    pc.wait("start draw");
    pc.wait("[draw] drawn");
    // Its window is the first one's, whose inside starts at 21, 46.
    pc.wait_picture(|(width, _, pixels)| {
        (0..480).step_by(37).all(|y| {
            (0..640).step_by(41).all(|x| {
                let color = [(x * 255 / 639) as u8, (y * 255 / 479) as u8, 0];
                pixels[((y + 46) * width + x + 21) * 3..][..3] == color
            })
        })
    });
    pc.click(100, 300);
    pc.wait_text(&letters, "brings the mouse back");
    pc.slide(5, 3);
    pc.wait("[draw] right 5, down 3");
    pc.wait("[draw] turned itself off");
    pc.wait_no_text(&letters, "brings the mouse back");
    // The pointer is where it was before.
    pc.click_text(&letters, "Guests");
    pc.wait_text(&letters, "ended");
    pc.click_text(&letters, "Capture");
    pc.wait("capture draw");
    pc.wait_text(&letters, "Start");
}

/// Keys go to the window in front, and Alt with F1 and F2 still gives a guest the whole screen.
#[test]
fn types_in_a_window() {
    if !real_amd_v() {
        return;
    }
    let packed = pack("typing", &[("inner", 64, OS)]);
    let (mut pc, letters) = start_desktop("typing", &packed);
    pc.type_line("start inner");
    pc.wait("[inner] Type `help` for the commands.");
    // What is typed can come back in several lines, if the PC is slow.
    pc.type_line("memory");
    pc.wait("MiB free of 64");
    // Its own desktop is there, half as large. With the whole screen, it can be read.
    pc.press("alt-f2");
    pc.wait_text(&letters, "MiB free of 64");
    pc.press("alt-f1");
    pc.wait_text(&letters, "inner");
    pc.wait_no_text(&letters, "MiB free of 64");
    // The mouse is the guest's after a click, until Alt+F1.
    pc.click(400, 300);
    pc.wait_text(&letters, "brings the mouse back");
    pc.press("alt-f1");
    pc.wait_no_text(&letters, "brings the mouse back");
    let (x, y) = pc.wait_text(&letters, "inner");
    // Closing the window only hides the guest.
    pc.click(x + 512 - 20, y + 5);
    pc.wait_text(&letters, "no command named");
    pc.type_line("time");
    pc.wait("seconds since the start");
    pc.send("show inner\r");
    pc.wait_no_text(&letters, "no command named");
    pc.send("capture inner\r");
    pc.wait_text(&letters, "no command named");
}

#[test]
fn both_in_windows() {
    let Some(packed) = guests() else { return };
    let (mut pc, letters) = start_desktop("windows", &packed);
    pc.send("start catg64\r");
    pc.wait("disk: CATG64FS");
    pc.type_line("cat readme.txt");
    pc.wait("Type a program's name to run it");
    pc.send("start invisos\r");
    pc.wait("disk 0 is the root file system");
    pc.wait_text(&letters, "invisos");
    pc.send("show catg64\r");
    pc.wait("show catg64\npwny> ");
    pc.type_line("ls");
    pc.wait("17 entries");
    // Both have drawn something: many places in each window aren't black.
    pc.wait_picture(|(width, _, pixels)| {
        let bright = |x: usize, y: usize| {
            let at = |i: usize| pixels[((y + i / 300) * width + x + i % 300) * 3..][..3].iter().any(|c| *c > 60);
            (0..300 * 100).filter(|i| at(*i)).count()
        };
        bright(21, 46) > 300
    });
}
