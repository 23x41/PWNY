//! Filling in and sending forms (os/forms.pwny), on Linux. Needs `python3`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn program() -> (PathBuf, PathBuf) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/forms");
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("forms_{:?}", std::thread::current().id()));
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(root.join("form.pwny")).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    (root, program)
}

fn run(script: &str, rest: &[&str], end: &str) {
    let (root, program) = program();
    let out = Command::new("python3").arg(root.join(script)).arg(&program).args(rest).current_dir(&root).output().unwrap();
    let says = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && says.trim_end().ends_with(end), "{says}{}", String::from_utf8_lossy(&out.stderr));
}

/// Forms with things that are hard to meet by chance.
#[test]
fn fills_in_forms() { run("forms.py", &["own"], " 0 wrong"); }

/// Random forms, and what Chromium sent for the same clicks and keys. `chromium.py` makes new ones.
#[test]
fn sends_what_chromium_sends() { run("forms.py", &["random.txt"], " 0 wrong"); }

/// Damaged pages, and keys and clicks without any sense
#[test]
fn bad_forms_do_no_harm() { run("forms.py", &["trouble", "1"], " sent"); }
