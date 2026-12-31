//! Answers of web servers on Linux, right and damaged ones, and addresses, in `tests/http/answers.pwny`. Questions to our own server are in
//! `tests/http/questions.pwny`.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

/// Right answers give the right page, and damaged ones never read outside of themselves.
#[test]
fn reads_only_what_is_there() {
    try_seeds("answers");
}

/// The same for questions. No path may lead out of the folder.
#[test]
fn understands_questions() {
    try_seeds("questions");
}

fn try_seeds(name: &str) {
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("http_{name}"));
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/http/{name}.pwny"));
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(source).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    let seeds: u64 = std::env::var("PWNY_HTTP_SEEDS").ok().map_or(12, |s| s.parse().unwrap());
    let run = |seed: u64| {
        let mut child =
            Command::new(&program).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(format!("{seed}\n").as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        let says = String::from_utf8_lossy(&out.stdout);
        println!("seed {seed}: {says}");
        assert!(out.status.success(), "seed {seed}: {says}{} {}", String::from_utf8_lossy(&out.stderr), out.status);
    };
    // Four at a time. Each takes the next seed that nobody has yet.
    let next = AtomicU64::new(1);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| loop {
                let seed = next.fetch_add(1, Ordering::Relaxed);
                if seed > seeds {
                    break;
                }
                run(seed);
            });
        }
    });
}
