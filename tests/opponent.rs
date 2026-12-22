//! The opponent of PwnSlopSy's chess game, on Linux: puzzles, and whole games against itself. `tests/desktop.rs` plays
//! against it with the mouse.

use std::path::Path;
use std::process::Command;

#[test]
fn solves_puzzles_and_wins_games() {
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join("opponent");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/chess/play.pwny");
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(source).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = Command::new(&program).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    // It also resigns if a move isn't legal.
    assert!(out.status.success(), "{text}{}", String::from_utf8_lossy(&out.stderr));
    for line in [
        "mate in one: a1a8",
        "mate in two: a1a6",
        "free queen: c1g5",
        "knight, not queen: e7e8N",
        "for black: e8e1",
    ] {
        assert!(text.contains(&format!("{line}\n")), "{line}\n{text}");
    }
    // A queen or a rook is enough to win.
    for line in ["queen: white wins", "rook: white wins"] {
        assert!(text.contains(&format!("\n{line}")), "{line}\n{text}");
    }
    // Who looks further ahead wins, with either color.
    assert_eq!(text.matches("three against one: white wins").count(), 4, "{text}");
    assert_eq!(text.matches("one against three: black wins").count(), 4, "{text}");
}
