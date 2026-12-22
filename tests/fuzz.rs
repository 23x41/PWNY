//! Feeds the compiler thousands of randomly damaged programs. It may reject them, but must never
//! crash, and `nasm` must accept whatever it produces. The programs are the same on every run.
//! Set `PWNY_FUZZ_CASES` to try more of them.

use pwnyc::Target;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::process::Command;
use std::{fs, thread};

const CASES: usize = 5000;
/// How many accepted programs each test also sends through `nasm`.
const ASSEMBLED: usize = 60;

/// xorshift64*
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % limit
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}

const EXAMPLES: &[&str] = &[
    include_str!("../examples/03_variables.pwny"),
    include_str!("../examples/04_check.pwny"),
    include_str!("../examples/05_perpetual.pwny"),
    include_str!("../examples/06_functions.pwny"),
    include_str!("../examples/07_promotion.pwny"),
    include_str!("../examples/08_board.pwny"),
    include_str!("../examples/09_arrays_pointers.pwny"),
    include_str!("../examples/10_struct.pwny"),
    include_str!("../examples/11_1337.pwny"),
    include_str!("../examples/12_queens.pwny"),
    include_str!("../examples/13_perft.pwny"),
    include_str!("../examples/14_bare.pwny"),
    include_str!("../examples/15_hlt_guest.pwny"),
    include_str!("../examples/16_serial_guest.pwny"),
    include_str!("../examples/17_locked_guest.pwny"),
    include_str!("../examples/lib/score.pwny"),
    include_str!("../examples/18_two_files.pwny"),
];

const WORDS: &[&str] = &[
    "opening", "play", "piece", "book", "import", "\"fuzz.pwny\"", "asm", "'a'", "'", "check", "else", "perpetual", "draw", "tempo", "checkmate", "resign",
    "castle", "promote", "underpromote", "to", "white", "black", "pawn", "knight", "bishop", "rook",
    "queen", "king", "board", "in", "true", "false", "vacant", "print", "print_int", "count", "first",
    "x", "Move", "m", "scores", "e4", "h8", "0", "1", "64", "0xffffffffffffffff", "99999999999999999999",
    "\"s\"", "\"", "\\", "->", "&&", "||", "==", "<", ">", ">>", "<<", "{", "}", "(", ")", "[", "]", ";",
    ",", "=", "+", "-", "*", "/", "%", "&", "|", "^", "~", "!", ".", ":", "//", "\n", "♞", "\0", "é",
];

/// Splits a program into words, symbols and spaces.
fn pieces(source: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = source;
    while let Some(c) = rest.chars().next() {
        let word = |c: char| c.is_alphanumeric() || c == '_';
        let len = if word(c) { rest.find(|c| !word(c)).unwrap_or(rest.len()) } else { c.len_utf8() };
        let (piece, tail) = rest.split_at(len);
        out.push(piece);
        rest = tail;
    }
    out
}

fn damage(random: &mut Random) -> String {
    let mut program = pieces(random.pick(EXAMPLES));
    for _ in 0..=random.below(4) {
        let at = random.below(program.len());
        let other = random.below(program.len());
        match random.below(7) {
            0 => drop(program.remove(at)),
            1 => program[at] = random.pick(WORDS),
            2 => program.insert(at, random.pick(WORDS)),
            3 => program.swap(at, other),
            4 => program[at] = program[other],
            5 => program.insert(at, program[other]),
            _ => {
                if random.below(4) == 0 {
                    program.truncate(at + 1);
                }
            }
        }
        if program.is_empty() {
            program.push("x");
        }
    }
    program.concat()
}

fn noise(random: &mut Random) -> String {
    let mut program = String::from(if random.below(2) == 0 { "opening { " } else { "" });
    for _ in 0..random.below(60) {
        program += random.pick(WORDS);
        program += random.pick(&["", " "]);
    }
    program
}

fn fuzz(name: &'static str, seed: u64, times: usize, make: fn(&mut Random) -> String) {
    let cases = std::env::var("PWNY_FUZZ_CASES").map_or(CASES, |n| n.parse().unwrap()) * times;
    let run = move || {
        let mut random = Random(seed);
        let mut accepted = Vec::new();
        for _ in 0..cases {
            let source = make(&mut random);
            let result = catch_unwind(AssertUnwindSafe(|| {
                let missing = |_: &Path| Err("not found".to_string());
                let (files, result) =
                    pwnyc::compile(Path::new("fuzz.pwny"), &source, Target::Linux, &missing);
                let diags = match &result {
                    Ok((_, warnings)) => warnings,
                    Err(blunders) => blunders,
                };
                assert!(result.is_ok() || !diags.is_empty(), "rejected without a reason");
                for diag in diags {
                    diag.render(&files, false);
                }
                result.ok()
            }));
            match result {
                // Only nasm knows whether the text inside `asm` is right.
                Ok(Some((asm, _))) if accepted.len() < ASSEMBLED && !source.contains("asm") => accepted.push((source, asm)),
                Ok(_) => {}
                Err(_) => panic!("the compiler crashed on:\n{source}"),
            }
        }
        accepted
    };
    let thread = thread::Builder::new().stack_size(pwnyc::STACK_SIZE).spawn(run).unwrap();
    let accepted = thread.join().unwrap_or_else(|_| panic!("crashed, see above"));
    // Without this, a compiler that rejects everything would pass.
    assert!(!accepted.is_empty(), "no program was accepted");

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&dir).unwrap();
    let (asm_file, object) = (dir.join("out.asm"), dir.join("out.o"));
    for (source, asm) in accepted {
        fs::write(&asm_file, asm).unwrap();
        let out = Command::new("nasm")
            .args(["-O1", "-f", "elf64", "-o"])
            .args([&object, &asm_file])
            .output()
            .unwrap();
        assert!(out.status.success(), "{}\n{source}", String::from_utf8_lossy(&out.stderr));
    }
}

#[test]
fn damaged_programs_1() {
    fuzz("damaged_1", 1337, 1, damage);
}

#[test]
fn damaged_programs_2() {
    fuzz("damaged_2", 31337, 1, damage);
}

#[test]
fn damaged_programs_3() {
    fuzz("damaged_3", 64, 1, damage);
}

#[test]
fn random_words() {
    // Very few of these are valid programs, so it takes more of them to find some.
    fuzz("noise", 8, 10, noise);
}
