//! The hashes, ciphers and signatures of PwnSlopSy, on Linux, compared with Python's. Needs `python3`.

use std::path::Path;
use std::process::Command;

/// Runs a program from `tests/crypto`, and gives back what it printed.
fn run(name: &str) -> String {
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("crypto_{name}"));
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/crypto/{name}.pwny"));
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(source).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = Command::new(&program).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success(), "{text}{}", String::from_utf8_lossy(&out.stderr));
    text
}

fn python(code: &str) -> String {
    let out = Command::new("python3").args(["-c", code]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

fn same(got: &str, want: &str) {
    for (i, (got, want)) in got.lines().zip(want.lines()).enumerate() {
        assert_eq!(got, want, "line {}", i + 1);
    }
    assert_eq!(got.lines().count(), want.lines().count());
}

#[test]
fn hashes_and_dates() {
    let want = "
import hashlib, datetime
for i in range(301): print(hashlib.sha256(bytes(j & 255 for j in range(i))).hexdigest())
for i in range(1880): print((datetime.datetime(1970, 1, 1) + datetime.timedelta(seconds=i * 97 * 86400 + 43200 + i)).strftime('%Y-%m-%d %H:%M:%S %A'))
";
    same(&run("hashes"), &python(want));
}
