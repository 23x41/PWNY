//! Reading CSS and giving each element its style (os/css.pwny, os/style.pwny), on Linux. Needs `python3`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn build(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(root.join("tests/css/show.pwny")).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    program
}

fn python(script: &str, program: &Path, arguments: &[String]) -> String {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/css").join(script);
    let out = Command::new("python3").arg(script).arg(program).args(arguments).output().unwrap();
    let says = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "{says}{}", String::from_utf8_lossy(&out.stderr));
    says
}

/// Every element and input, pages about single rules, and random pages, as Chromium styles them: all 91 properties of every element are the same.
#[test]
fn gives_the_same_styles_as_chromium() {
    let files = ["own.txt", "random.txt"].map(|f| Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/css").join(f).to_str().unwrap().to_string());
    // So that nobody loses half of them without noticing.
    assert_eq!(python("styles.py", &build("css_styles"), &files), "747 pages, 0 wrong\n");
}

/// Damaged, endless and very deep sheets, and too little memory, do no harm. More seeds: `PWNY_CSS_SEEDS=20`.
#[test]
fn bad_sheets_do_no_harm() {
    let program = build("css_trouble");
    let seeds = std::env::var("PWNY_CSS_SEEDS").map_or(1, |s| s.parse().unwrap());
    for seed in 1..=seeds {
        let says = python("trouble.py", &program, &[seed.to_string()]);
        assert!(says.starts_with("5404 pages, "), "{says}");
    }
}

/// `css_names.pwny` is what `css_names.py` makes from its lists and `standard.css`.
#[test]
fn names_are_up_to_date() {
    let os = Path::new(env!("CARGO_MANIFEST_DIR")).join("os");
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("css_names");
    std::fs::create_dir_all(&folder).unwrap();
    for name in ["css_names.py", "standard.css"] { std::fs::copy(os.join(name), folder.join(name)).unwrap(); }
    let out = Command::new("python3").arg(folder.join("css_names.py")).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(std::fs::read(folder.join("css_names.pwny")).unwrap() == std::fs::read(os.join("css_names.pwny")).unwrap(), "run python3 os/css_names.py");
}
