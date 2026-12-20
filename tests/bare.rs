//! Starts bare-metal programs on a virtual PC and reads what they send to the serial port.
//! Needs `qemu-system-x86_64`.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use std::{fs, thread};

/// Compiles and boots `source`, and waits until it has printed exactly `want`.
fn boot(test: &str, source: &str, want: &str) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let (file, image, serial) = (dir.join("game.pwny"), dir.join("game.img"), dir.join("serial"));
    fs::write(&file, source).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg("--bare").arg(&file).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    let mut pc = Command::new("qemu-system-x86_64")
        .args(["-cpu", "max", "-display", "none", "-monitor", "none", "-no-reboot"])
        .arg("-drive")
        .arg(format!("format=raw,file={}", image.display()))
        .arg("-serial")
        .arg(format!("file:{}", serial.display()))
        .stdin(Stdio::null())
        .spawn()
        .expect("these tests need qemu-system-x86_64");
    let start = Instant::now();
    let mut got = String::new();
    // If the program crashes, the virtual PC would restart, and `-no-reboot` makes it stop instead.
    while start.elapsed() < Duration::from_secs(50) && pc.try_wait().unwrap().is_none() {
        got = String::from_utf8_lossy(&fs::read(&serial).unwrap_or_default()).into_owned();
        if got.len() >= want.len() {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    // Leave a moment for anything printed that shouldn't be.
    thread::sleep(Duration::from_millis(200));
    let running = pc.try_wait().unwrap().is_none();
    let _ = pc.kill();
    let _ = pc.wait();
    if running {
        got = String::from_utf8_lossy(&fs::read(&serial).unwrap_or_default()).into_owned();
    }
    assert_eq!(got, want);
    assert!(running, "the virtual PC stopped");
}

#[test]
fn draws_a_chessboard() {
    // Read the screen back after drawing.
    let source = include_str!("../examples/14_bare.pwny");
    let end = source.rfind('}').unwrap();
    let check = r#"
        white bishop i = 0;
        perpetual (i < 8) {
            black pawn[2] letter = [SCREEN[WIDTH * 22 + 4 + i * 6].letter, 0];
            print(&letter[0]);
            i = i + 1;
        }
        check (SCREEN[WIDTH * 22 + 4].color != DARK + WHITE_PIECE) { resign "a1 should be dark"; }
        check (SCREEN[4].color != LIGHT) { resign "a8 should be light"; }
        print("\n");
    }"#;
    boot("chessboard", &format!("{}{check}", &source[..end]), "board drawn\nRNBQKBNR\n");
}

#[test]
fn move_generator_runs_without_linux() {
    let source = include_str!("../examples/13_perft.pwny");
    let last = "    verify(\"start\", start, 5, 4865609);\n";
    assert!(source.contains(last));
    let want = "start, depth 1: 20\nstart, depth 2: 400\nstart, depth 3: 8902\n\
        start, depth 4: 197281\ncastling, depth 3: 97862\nen passant, depth 4: 43238\n\
        promotion, depth 3: 9467\npins, depth 3: 62379\n";
    boot("bare_perft", &source.replace(last, ""), want);
}

#[test]
fn large_programs_load_completely() {
    // Big enough to be read from the disk in several parts.
    let source = r#"
        book black rook[40000] BIG = [0x1122334455667788; 40000];
        opening {
            white bishop i = 0;
            perpetual (i < 40000) {
                check (BIG[i] != 0x1122334455667788) { resign "not loaded"; }
                i = i + 1;
            }
            print("loaded");
        }"#;
    boot("large", source, "loaded");
}

#[test]
fn resigning_and_custom_console() {
    let source = "opening {\n print_int(-42);\n black pawn s = 99;\n board b = {s};\n}";
    boot("bare_resign", source, "-42resigns at game.pwny:4: not a square\n");
    let source = r#"
        play console(black pawn letter) {
            check (letter == '!') { resign "inside console"; }
            perpetual (asm("in al, dx", rdx: 0x3fd) to black pawn & 32 == 0) { }
            asm("out dx, al", rdx: 0x3f8, rax: letter + 1);
        }
        opening { print("HAL"); print("!"); print("never"); }"#;
    boot("console", source, "IBMsftjhot!bu!hbnf/qxoz;4;!jotjef!dpotpmf\u{b}");
}

#[test]
fn refuses_what_cannot_boot() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("refused");
    fs::create_dir_all(&dir).unwrap();
    for (source, message) in [
        ("book black rook[70000] A = [1; 70000]; opening {}", "too big to boot"),
        ("play console() {} opening {}", "`console` has the wrong parameters"),
    ] {
        let file = dir.join("game.pwny");
        fs::write(&file, source).unwrap();
        let out =
            Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg("--bare").arg(&file).output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success() && err.contains(message), "{err}");
    }
}
