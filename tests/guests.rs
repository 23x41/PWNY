//! Runs other systems in PwnSlopSy. Needs `qemu-system-x86_64`, and an AMD processor with nested
//! virtualization. The last tests start CATG64 and InvisOS if `guests.img` has them (see README.md).

mod pc;

use pc::{build, real_amd_v, Pc, IMITATED, REAL};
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

fn start(test: &str, processor: &[&str], packed: &Path) -> Pc {
    let drive = format!("format=raw,index=1,snapshot=on,file={}", packed.display());
    let options = [processor, &["-m", "2G", "-drive", &drive]].concat();
    let mut pc = Pc::start(&build(test, OS), &options);
    pc.wait("pwny> ");
    pc
}

/// PwnSlopSy is a guest of itself: BIOS, disk, timer, keyboard and memory size have to be right.
#[test]
fn runs_itself() {
    if !real_amd_v() {
        return;
    }
    let packed = pack("itself", &[("inner", 64, OS)]);
    let mut pc = start("itself", REAL, &packed);
    pc.type_line("start inner");
    pc.wait("[inner] PwnSlopSy");
    pc.wait_screen(" of 64\nType `help` for the commands.\npwny>", 20);
    pc.type_line("test");
    pc.wait_screen("100 pages and 4 big ones taken and given back", 20);
    pc.type_line("start inner");
    pc.wait_screen("no virtual PC with this name", 20);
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
    pc.wait("[rude] left its memory at 0x1");
    assert!(!pc.got.contains("got it"));
    pc.press("alt-f1");
    pc.type_line("guests");
    pc.wait("rude, 32 MiB: ended");
}

#[test]
fn says_what_is_missing() {
    let packed = pack("missing", &[("inner", 64, OS)]);
    let mut pc = start("missing", IMITATED, &packed);
    pc.send("start other\r");
    pc.wait("no virtual PC with this name");
    drop(pc);
    let mut pc = start("missing_amd", &["-cpu", "qemu64,-svm"], &packed);
    pc.send("start inner\r");
    pc.wait("this processor has no AMD-V, or it is turned off");
}

/// The packed disk with CATG64 and InvisOS. They are projects of their own, so it isn't in this one.
fn guests() -> Option<PathBuf> {
    let packed = Path::new(env!("CARGO_MANIFEST_DIR")).join("guests.img");
    if fs::metadata(&packed).is_err() {
        eprintln!("skipped: no guests.img, see README.md");
        return None;
    }
    real_amd_v().then_some(packed)
}

#[test]
fn runs_catg64() {
    let Some(packed) = guests() else { return };
    let mut pc = start("catg64", REAL, &packed);
    pc.type_line("start catg64");
    pc.wait_screen("catg>", 30);
    pc.type_line("ls");
    pc.wait_screen("17 entries", 20);
    pc.type_line("cat readme.txt");
    pc.wait_screen("Type a program's name to run it", 20);
}
