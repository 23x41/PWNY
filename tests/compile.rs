use std::path::PathBuf;
use std::process::{Command, Output};
use std::{env, fs};

/// A fresh directory per test, so tests can run in parallel.
fn workdir(test: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Compiles `source`; returns the compiler's output and the program's exit status if it built.
fn play(test: &str, source: &str) -> (Output, Option<i32>) {
    let dir = workdir(test);
    let file = dir.join("game.pwny");
    fs::write(&file, source).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(&file).output().unwrap();
    let program = dir.join("game");
    assert_eq!(out.status.success(), program.exists());
    let status = program.exists().then(|| Command::new(&program).status().unwrap().code().unwrap());
    (out, status)
}

fn blunder(test: &str, source: &str, expected: &str) {
    let (out, _) = play(test, source);
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(!out.status.success(), "should not compile: {source}");
    assert!(err.starts_with("?? blunder") && err.contains(expected), "{err}");
}

#[test]
fn mate_example_exits_with_42() {
    let (out, status) = play("mate", include_str!("../examples/01_mate.pwny"));
    assert_eq!(status, Some(42));
    assert!(out.stderr.is_empty());
}

#[test]
fn empty_opening_exits_with_0() {
    assert_eq!(play("empty", "opening {}").1, Some(0));
}

#[test]
fn hex_and_separators() {
    assert_eq!(play("hex", "opening { checkmate 0x2_a; }").1, Some(42));
}

#[test]
fn dubious_moves_warn_but_build() {
    let (out, status) = play("dubious", "opening { checkmate 300; checkmate 1; }");
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(status, Some(44));
    assert!(err.contains("will be 44") && err.contains("never runs"), "{err}");
}

#[test]
fn blunders() {
    blunder("semi", "opening {\n  checkmate 42\n}", "game.pwny:3:1");
    blunder("no_opening", "", "expected `opening`, found the end of the file");
    blunder("unclosed", "opening {", "found the end of the file");
    blunder("two", "opening {} opening {}", "only have one `opening`");
    blunder("range", "opening { checkmate 2147483648; }", "does not fit in a `white bishop`");
    blunder("huge", "opening { checkmate 99999999999999999999; }", "does not fit in 64 bits");
    blunder("number", "opening { checkmate 12ab; }", "not a valid number");
    blunder("unicode", "opening { ♞ }", "`♞` is not supported yet");
}

#[test]
fn refuses_to_overwrite_the_source() {
    let file = workdir("overwrite").join("game.pwny");
    fs::write(&file, "opening {}").unwrap();
    let out =
        Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(&file).arg("-o").arg(&file).output().unwrap();
    assert!(!out.status.success());
    assert_eq!(fs::read_to_string(&file).unwrap(), "opening {}");
}
