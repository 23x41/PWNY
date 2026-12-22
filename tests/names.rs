//! Answers about names on Linux, right and damaged ones. See `tests/names/answers.pwny`.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Right answers give the right address, and damaged ones never read outside of themselves or leave anything behind.
#[test]
fn reads_only_what_is_there() {
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join("names_answers");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/names/answers.pwny");
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(source).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    let seeds: u64 = std::env::var("PWNY_NAME_SEEDS").ok().map_or(12, |s| s.parse().unwrap());
    for seed in 1..=seeds {
        let mut child =
            Command::new(&program).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(format!("{seed}\n").as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        let says = String::from_utf8_lossy(&out.stdout);
        println!("seed {seed}: {says}");
        assert!(out.status.success(), "seed {seed}: {says}{} {}", String::from_utf8_lossy(&out.stderr), out.status);
    }
}
