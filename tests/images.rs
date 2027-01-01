//! Reading PNG, JPEG and GIF pictures (os/images.pwny), on Linux. Needs `python3`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn program() -> (PathBuf, PathBuf) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/images");
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("images_{:?}", std::thread::current().id()));
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(root.join("image.pwny")).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    (root, program)
}

/// More of them: `PWNY_IMAGE_SEEDS=50`.
fn seeds() -> u32 {
    std::env::var("PWNY_IMAGE_SEEDS").map_or(1, |s| s.parse().unwrap())
}

fn run(command: &mut Command, begin: &str) {
    let out = command.current_dir(env!("CARGO_TARGET_TMPDIR")).output().unwrap();
    let says = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && says.starts_with(begin), "{command:?}: {says}{}", String::from_utf8_lossy(&out.stderr));
}

/// Every kind of PNG and GIF comes out dot for dot. Of 3000 damaged ones, none reads or writes outside of the memory for it.
#[test]
fn reads_png_and_gif() {
    let (root, program) = program();
    for seed in 1..=seeds() {
        run(Command::new("python3").arg(root.join("cases.py")).arg(&program).arg(seed.to_string()), "300 pictures, 0 wrong, 3000 damaged");
    }
}

/// The same for JPEG. `jpegs.dat` has pictures of all kinds, and what libjpeg makes of them.
#[test]
fn reads_jpeg_like_libjpeg() {
    let (root, program) = program();
    for seed in 1..=seeds() {
        let data = root.join("jpegs.dat");
        run(Command::new("python3").arg(root.join("stored.py")).arg(&program).arg(data).arg(seed.to_string()), "240 pictures, 0 wrong, 3000 damaged");
    }
}
