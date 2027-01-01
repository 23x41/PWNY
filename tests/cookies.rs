//! Which cookies are kept, and who gets them (os/cookies.pwny), on Linux. Needs `python3`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn program() -> (PathBuf, PathBuf) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cookies");
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("cookies_{:?}", std::thread::current().id()));
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(root.join("jar.pwny")).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    (root, program)
}

fn run(script: &str, rest: &[&str], end: &str) {
    let (root, program) = program();
    let out = Command::new("python3").arg(root.join(script)).arg(&program).args(rest).current_dir(&root).output().unwrap();
    let says = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && says.trim_end().ends_with(end), "{says}{}", String::from_utf8_lossy(&out.stderr));
}

/// Rules that are hard to meet by chance, each with what the standard says.
#[test]
fn keeps_to_the_rules() { run("jar.py", &["own"], " 0 wrong"); }

/// Random walks through sites that set cookies, and what Chromium sent on each of them. `chromium.py` makes new ones.
#[test]
fn sends_what_chromium_sends() { run("jar.py", &["random.txt"], " 0 wrong"); }
