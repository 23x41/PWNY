//! What the browser may keep of an answer, and the names of saved files (os/keeping.pwny), on Linux. Needs `python3`.

use std::path::Path;
use std::process::Command;

/// Answers whose life we know from the standard, names that servers give to files, and nonsense.
#[test]
fn keeps_what_it_may() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/keeping");
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join("keeping");
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(root.join("rules.pwny")).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = Command::new("python3").arg(root.join("rules.py")).arg(&program).output().unwrap();
    let says = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && says.trim_end().ends_with(" 0 wrong"), "{says}{}", String::from_utf8_lossy(&out.stderr));
}
