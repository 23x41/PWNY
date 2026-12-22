//! TCP on Linux: two connections with a bad line in between, in time that is only counted. See `tests/tcp/line.pwny`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

/// Runs one transfer, and gives back what the program says.
fn line(input: &str) -> String {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    let program = PROGRAM.get_or_init(|| {
        let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join("tcp_line");
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/tcp/line.pwny");
        let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(source).arg("-o").arg(&program).output().unwrap();
        assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
        program
    });
    let mut child =
        Command::new(program).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    // In one piece, since the program only reads once.
    child.stdin.take().unwrap().write_all(format!("{input}\n").as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let says = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "{input}: {says}{} {}", String::from_utf8_lossy(&out.stderr), out.status);
    says
}

/// Whatever a line does, every byte arrives, and nothing is left of the connection afterwards.
#[test]
fn every_byte_arrives_on_bad_lines() {
    let runs: Vec<_> = (0..4)
        .map(|part| std::thread::spawn(move || (1..=60).for_each(|i| drop(line(&format!("{}", part * 1000 + i))))))
        .collect();
    runs.into_iter().for_each(|run| run.join().unwrap());
}

/// The mean time in ms for 2 MB, over a few seeds.
fn mean(what: &str) -> u64 {
    let time = |seed: u64| -> u64 { line(&format!("{seed} {what}")).split(' ').nth(1).unwrap().parse().unwrap() };
    (1..=6).map(time).sum::<u64>() / 6
}

/// Bad lines may be slow, but not slower than they have to be.
#[test]
fn bad_lines_are_not_too_slow() {
    for (what, line, most) in [
        ("10 Mbit/s, which would take 1600 ms at best", "2000000 0 20 0 0 0 1250 60000", 2200),
        ("the same with a short queue", "2000000 0 20 0 0 0 1250 10000", 3000),
        ("100 Mbit/s and far away, with mixed frames", "2000000 0 50 5 0 0 12500 200000", 2000),
        ("the same, and 1 of 1000 gets lost", "2000000 0 50 5 1 0 12500 200000", 4000),
        ("nearby, but 2 of 100 get lost", "2000000 0 2 2 20 0 12500 100000", 1800),
    ] {
        let took = mean(line);
        println!("{what}: {took} ms");
        assert!(took <= most, "{what}: {took} ms, more than {most}");
    }
}
