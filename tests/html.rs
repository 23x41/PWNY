//! Reading HTML (os/html.pwny), on Linux. Needs `python3`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn build(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(root.join("tests/html/tree.pwny")).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    program
}

fn python(script: &str, program: &Path, arguments: &[String]) -> String {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/html").join(script);
    let out = Command::new("python3").arg(script).arg(program).args(arguments).output().unwrap();
    let says = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "{says}{}", String::from_utf8_lossy(&out.stderr));
    says
}

/// The tests that all browsers share, some of our own, and random pages as Chromium reads them: every tree is the same.
#[test]
fn makes_the_same_trees_as_browsers() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/html");
    let mut files = vec![folder.join("own.dat"), folder.join("random.dat")];
    files.extend(std::fs::read_dir(folder.join("shared")).unwrap().map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "dat")));
    let files: Vec<String> = files.iter().map(|f| f.to_str().unwrap().to_string()).collect();
    // So that nobody loses half of them without noticing.
    assert_eq!(python("trees.py", &build("html_trees"), &files), "3472 pages, 0 wrong\n");
}

/// Damaged, endless and very deep pages, and too little memory, do no harm. More seeds: `PWNY_HTML_SEEDS=20`.
#[test]
fn bad_pages_do_no_harm() {
    let program = build("html_trouble");
    let seeds = std::env::var("PWNY_HTML_SEEDS").map_or(1, |s| s.parse().unwrap());
    for seed in 1..=seeds {
        let says = python("trouble.py", &program, &[seed.to_string()]);
        assert!(says.starts_with("8665 pages, "), "{says}");
    }
}
