//! Compiles and runs every program in the manual (`MANUALS/src`) and checks what it prints.
//! Also checks that the manual explains every message and word of the compiler.
//! Needs `python3` and `qemu-system-x86_64`.

use std::process::Command;

#[test]
fn every_program_in_the_manual_works() {
    let out = Command::new("python3")
        .args(["MANUALS/build.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("PWNYC", env!("CARGO_BIN_EXE_pwnyc"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .expect("this test needs python3");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
