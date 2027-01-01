//! Where everything in a page is, and how it is drawn (os/layout.pwny, os/draw_page.pwny and the files that they import), on Linux. Needs `python3`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn build(name: &str, source: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(root.join("tests/layout").join(source)).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    program
}

fn python(script: &str, program: &Path, arguments: &[String]) -> String {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/layout").join(script);
    let out = Command::new("python3").arg(script).arg(program).args(arguments).output().unwrap();
    let says = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "{says}{}", String::from_utf8_lossy(&out.stderr));
    says
}

/// Blocks, lines, lists, tables and flexboxes are where Chromium has them, and so is each line of each text. Every second page had another width before.
#[test]
fn puts_everything_where_chromium_does() {
    let files = ["own.txt", "random.txt"].map(|f| Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/layout").join(f).to_str().unwrap().to_string());
    // So that nobody loses half of them without noticing.
    assert_eq!(python("layout.py", &build("layout_places", "show.pwny"), &files), "450 pages, 0 wrong\n");
}

/// Damaged, endless and very deep pages, and too little memory, do no harm. More seeds: `PWNY_LAYOUT_SEEDS=20`.
#[test]
fn bad_pages_do_no_harm() {
    let program = build("layout_trouble", "show.pwny");
    let seeds = std::env::var("PWNY_LAYOUT_SEEDS").map_or(1, |s| s.parse().unwrap());
    for seed in 1..=seeds {
        let says = python("trouble.py", &program, &[seed.to_string()]);
        assert!(says.starts_with("4258 pages, "), "{says}");
    }
}

/// Backgrounds, borders, round corners, what is cut off and what is in front look like in Chromium.
#[test]
fn draws_like_chromium() {
    let program = build("paint_places", "paint.pwny");
    // The second file has letters, controls, boxes that scroll and marks. It was made from our own pictures, after looking at them.
    for (file, says) in [("painted.txt", "289 pages, 0 wrong\n"), ("drawn.txt", "15 pages, 0 wrong\n")] {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/layout").join(file).to_str().unwrap().to_string();
        assert_eq!(python("paint.py", &program, &[file]), says);
    }
}

/// The same bad pages do no harm when they are drawn, wherever the window is, and with too little memory. More seeds: `PWNY_LAYOUT_SEEDS=20`.
#[test]
fn drawing_bad_pages_does_no_harm() {
    let program = build("paint_trouble", "paint.pwny");
    let seeds = std::env::var("PWNY_LAYOUT_SEEDS").map_or(1, |s| s.parse().unwrap());
    for seed in 1..=seeds {
        let says = python("paint_trouble.py", &program, &[seed.to_string()]);
        assert!(says.contains(" pages, "), "{says}");
    }
}
