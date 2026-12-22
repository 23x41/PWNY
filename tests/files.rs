//! The file system of PwnSlopSy, on Linux with a disk in memory, and `os/files.py`. Needs `python3`.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs `tests/files/disk.pwny`, which says at its top what it can do.
fn disk(line: &str, image: &[u8]) -> Vec<u8> {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    let program = PROGRAM.get_or_init(|| {
        let program = folder("files_disk").join("disk");
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/files/disk.pwny");
        let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(source).arg("-o").arg(&program).output().unwrap();
        assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
        program
    });
    let mut child =
        Command::new(program).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    // If it doesn't read all of it, its own message says why.
    let _ = input.write_all(format!("{line}\n").as_bytes()).and_then(|()| input.write_all(image));
    drop(input);
    let out = child.wait_with_output().unwrap();
    let says = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{line}: {}{says}", String::from_utf8_lossy(&out.stdout[..out.stdout.len().min(300)]));
    out.stdout
}

/// Runs the same thing with several seeds, side by side.
fn seeds(what: &str) -> String {
    let runs: Vec<_> = (1..=4)
        .map(|seed| {
            let line = format!("{what} {seed}");
            std::thread::spawn(move || String::from_utf8(disk(&line, &[])).unwrap())
        })
        .collect();
    runs.into_iter().map(|run| run.join().unwrap()).collect()
}

fn files(arguments: &[&str]) -> Output {
    let program = Path::new(env!("CARGO_MANIFEST_DIR")).join("os/files.py");
    Command::new("python3").arg(program).args(arguments).output().unwrap()
}

fn says(arguments: &[&str]) -> String {
    let out = files(arguments);
    assert!(out.status.success(), "{arguments:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

fn refused(arguments: &[&str]) -> String {
    let out = files(arguments);
    assert!(!out.status.success(), "{arguments:?} worked");
    String::from_utf8(out.stderr).unwrap()
}

/// The PC stops after every single write, also with some of the last writes missing or half done. The change has then happened
/// completely or not at all, everything else is as before, and no block is lost.
#[test]
fn a_crash_does_no_harm() {
    let said = seeds("crash");
    assert!(said.lines().any(|l| !l.ends_with(", 0 times full")), "the disk was never full\n{said}");
}

/// Wrong bytes on the disk are noticed, or do no harm outside the files.
#[test]
fn a_damaged_disk_does_no_harm() {
    seeds("damage");
}

/// What `files.pwny` writes, `files.py` can read.
#[test]
fn python_reads_the_disk() {
    let dir = folder("files_out");
    let image = dir.join("files.img");
    let bytes = disk("image", &[]);
    fs::write(&image, &bytes).unwrap();
    let image = image.to_str().unwrap();
    assert!(says(&["check", image]).starts_with("no mistakes: 215 files and folders"));
    let list = says(&["list", image]);
    assert!(list.contains("     5000000  2026-12-23 04:26:40  /large\n"), "{list}");
    assert!(list.contains("/empty/fajt\n") && list.contains("      folder  2026-12-23 04:26:40  /moved/\n"), "{list}");
    let large = dir.join("large");
    says(&["get", image, "/large", large.to_str().unwrap()]);
    let large = fs::read(large).unwrap();
    assert_eq!(large.len(), 5_000_000);
    assert!(large.iter().enumerate().all(|(i, b)| *b == (((i * 167) ^ (i >> 8)) + 7) as u8));
    // The same mistakes are found on both sides. The first board starts after the start, the state and the journal.
    let mut wrong = bytes.clone();
    let last = 67 * 4096 + 2047 / 8;
    assert_eq!(wrong[last] & 128, 128);
    wrong[last] &= 127;
    fs::write(image, &wrong).unwrap();
    assert_eq!(refused(&["check", image]), "block 2047 is lost\n");
    fs::write(image, &bytes[..4096 * 100]).unwrap();
    assert!(refused(&["list", image]).contains("is missing"));
}

/// And what `files.py` writes, `files.pwny` can read.
#[test]
fn python_makes_a_disk() {
    let dir = folder("files_in");
    let from = dir.join("from");
    fs::create_dir_all(from.join("sub/deep")).unwrap();
    fs::create_dir_all(from.join("nothing")).unwrap();
    let large: Vec<u8> = (0..4_500_000u32).map(|i| (i * 7 ^ i >> 9) as u8).collect();
    fs::write(from.join("large"), &large).unwrap();
    fs::write(from.join("empty"), "").unwrap();
    fs::write(from.join("sub/deep/hello.txt"), "hello\n").unwrap();
    for i in 0..100 {
        fs::write(from.join(format!("sub/{i}")), vec![b'x'; i * 100]).unwrap();
    }
    let image = dir.join("files.img");
    let (image, from) = (image.to_str().unwrap(), from.to_str().unwrap());
    assert!(says(&["make", image, "8", from]).ends_with(" with 8 MiB, and 106 files and folders\n"));
    assert!(says(&["check", image]).starts_with("no mistakes"));
    let list = String::from_utf8(disk("read", &fs::read(image).unwrap())).unwrap();
    let sum = |bytes: &[u8]| bytes.iter().fold(0u64, |sum, b| (sum * 31 + u64::from(*b)) % 1_000_000_007);
    for line in [
        "0 empty 0 0".to_string(),
        format!("0 large 4500000 {}", sum(&large)),
        "0 nothing/".into(),
        "1 deep/".into(),
        format!("2 hello.txt 6 {}", sum(b"hello\n")),
        format!("1 99 9900 {}", sum(&[b'x'; 9900])),
    ] {
        assert!(list.lines().any(|l| l == line), "{line}\n{list}");
    }
    // There and back
    let back = dir.join("back");
    says(&["get", image, "/", back.to_str().unwrap()]);
    assert!(Command::new("diff").args(["-r", from, back.to_str().unwrap()]).status().unwrap().success());
    // Nothing that is there already is written over.
    assert!(refused(&["make", image, "8"]).contains("already there"));
    assert!(refused(&["get", image, "/", back.to_str().unwrap()]).contains("stays as it is"));
    let small = dir.join("small.img");
    assert!(refused(&["make", small.to_str().unwrap(), "1", from]).contains("too small"));
    assert!(!small.exists());
}
