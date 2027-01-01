//! Unpacking gzip and zlib (os/deflate.pwny), on Linux, compared with zlib. Needs `python3`.

use std::path::Path;
use std::process::Command;

/// Everything that zlib can pack comes out as it was. Damaged data is refused exactly where zlib refuses it, and nobody reads or writes outside
/// of the memory for it. More seeds: `PWNY_UNPACK_SEEDS=50`.
#[test]
fn unpacks_like_zlib() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join("unpack");
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(root.join("tests/unpack/unpack.pwny")).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    let seeds = std::env::var("PWNY_UNPACK_SEEDS").map_or(1, |s| s.parse().unwrap());
    for seed in 1..=seeds {
        let out = Command::new("python3").arg(root.join("tests/unpack/cases.py")).arg(&program).arg(seed.to_string()).output().unwrap();
        let says = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "seed {seed}: {says}{}", String::from_utf8_lossy(&out.stderr));
        // So that nobody loses half of the cases without noticing.
        assert!(says.starts_with("8763 cases, "), "{says}");
    }
}
