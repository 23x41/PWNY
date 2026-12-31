//! Proportional letters (os/fonts.pwny), on Linux: compared with what FreeType draws, and with everything that Unicode has.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Builds `tests/letters/draw.pwny`. Tests run at the same time, so each has a file of its own.
fn program(test: &str) -> PathBuf {
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("letters_{test}"));
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/letters/draw.pwny");
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(source).arg("-o").arg(&program).output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
    program
}

fn run(program: &Path, numbers: &[u64], more: &[u8]) -> Vec<u8> {
    let mut child = Command::new(program).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut input: Vec<u8> = numbers.iter().flat_map(|n| n.to_le_bytes()).collect();
    input.extend(more);
    let mut to = child.stdin.take().unwrap();
    // If the program stops early, its own message says more than ours would.
    let writer = std::thread::spawn(move || to.write_all(&input));
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    writer.join().unwrap().unwrap();
    out.stdout
}

struct Shape {
    left: i64,
    top: i64,
    width: i64,
    height: i64,
    dots: Vec<u8>,
}

impl Shape {
    /// How much of a dot is covered, seen from the start of the letter.
    fn at(&self, x: i64, y: i64) -> i64 {
        let (x, y) = (x - self.left, y + self.top);
        if x < 0 || y < 0 || x >= self.width || y >= self.height { 0 } else { self.dots[(y * self.width + x) as usize] as i64 }
    }
}

#[test]
fn looks_like_freetype() {
    let file = include_str!("letters/freetype.txt");
    let mut asked = vec![0, file.lines().count() as u64];
    let mut wanted = Vec::new();
    for line in file.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        let n: Vec<i64> = words[..7].iter().map(|w| w.parse().unwrap()).collect();
        asked.extend(n[..3].iter().map(|n| *n as u64));
        let dots = if words[7] == "-" { "" } else { words[7] };
        let dots = (0..dots.len()).step_by(2).map(|i| u8::from_str_radix(&dots[i..i + 2], 16).unwrap()).collect();
        wanted.push((&line[..20.min(line.len())], Shape { left: n[3], top: n[4], width: n[5], height: n[6], dots }));
    }
    assert!(wanted.len() > 80);
    let out = run(&program("freetype"), &asked, &[]);
    let mut rest = &out[..];
    for (name, want) in &wanted {
        let n: Vec<i64> = rest[..40].chunks(8).map(|b| i64::from_le_bytes(b.try_into().unwrap())).collect();
        let size = (n[3] * n[4]) as usize;
        let got = Shape { left: n[1], top: n[2], width: n[3], height: n[4], dots: rest[40..40 + size].to_vec() };
        rest = &rest[40 + size..];
        for y in -60..60 {
            for x in -60..120 {
                let (a, b) = (got.at(x, y), want.at(x, y));
                // Both round, but at different places. 255 is a whole dot.
                assert!((a - b).abs() <= 32, "{name}: {a} instead of {b} at {x}, {y}");
            }
        }
    }
    assert!(rest.is_empty());
}

#[test]
fn reads_utf8() {
    let program = program("utf8");
    let mut text = "A é € 😀 \u{7ff}\u{800}\u{ffff}\u{10000}\u{10ffff}".as_bytes().to_vec();
    // Too long, surrogates, too large, cut off
    text.extend(b"\xc0\x80\xc1\xbf\xe0\x9f\x80\xed\xa0\x80\xf0\x8f\x80\x80\xf4\x90\x80\x80\xf5\x80\xff\xe2\x82A\xf0\x9f\x98B\x80");
    // Bytes that mean something in UTF-8, in any order
    let mut wild = 1337u64;
    while text.len() < 60000 {
        wild = wild.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
        let some = [0x41, 0x80, 0x8f, 0x90, 0x9f, 0xa0, 0xbf, 0xc0, 0xc2, 0xdf, 0xe0, 0xe1, 0xed, 0xef, 0xf0, 0xf1, 0xf4, 0xf5, 0xff];
        text.push(if wild >> 63 == 0 { some[(wild >> 40) as usize % some.len()] } else { (wild >> 50) as u8 });
    }
    // One that ends in the middle of a sign
    text.extend(b"\xf0\x9f\x98");
    let out = run(&program, &[1, text.len() as u64], &text);
    let got: Vec<u64> = out.chunks(8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).collect();
    let want: Vec<u64> = String::from_utf8_lossy(&text).chars().map(|c| c as u64).collect();
    for (i, (got, want)) in got.iter().zip(&want).enumerate() {
        assert_eq!(got, want, "sign {i}");
    }
    assert_eq!(got.len(), want.len());
}

/// Every sign, all styles and sizes, with little memory, and letters that are cut off.
#[test]
fn draws_everything() {
    assert_eq!(run(&program("everything"), &[2], &[]), b"51043");
}
