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

/// Compiles `source`; returns the compiler's output and the finished program's, if it built.
fn play(test: &str, source: &str) -> (Output, Option<Output>) {
    let dir = workdir(test);
    let file = dir.join("game.pwny");
    fs::write(&file, source).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg(&file).output().unwrap();
    let program = dir.join("game");
    assert_eq!(out.status.success(), program.exists());
    let result = program.exists().then(|| Command::new(&program).output().unwrap());
    (out, result)
}

/// Compiles without messages, runs, and checks what the program printed and its exit status.
fn win(test: &str, source: &str, stdout: &str, status: i32) {
    let (out, result) = play(test, source);
    assert_eq!(String::from_utf8(out.stderr).unwrap(), "", "{source}");
    let result = result.unwrap();
    assert_eq!(String::from_utf8(result.stdout).unwrap(), stdout, "{source}");
    assert_eq!(result.status.code(), Some(status), "{source}");
}

fn blunder(test: &str, source: &str, expected: &str) {
    let (out, _) = play(test, source);
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(!out.status.success(), "should not compile: {source}");
    assert!(err.starts_with("?? blunder") && err.contains(expected), "{err}");
}

#[test]
fn examples() {
    win("mate", include_str!("../examples/01_mate.pwny"), "", 42);
    win("hello", include_str!("../examples/02_hello.pwny"), "1. e4\n", 0);
    win("variables", include_str!("../examples/03_variables.pwny"), "", 35);
    win("check", include_str!("../examples/04_check.pwny"), "black is better\n", 0);
    win("perpetual", include_str!("../examples/05_perpetual.pwny"), "", 0);
    win("functions", include_str!("../examples/06_functions.pwny"), "3628800\n", 0);
    win("promotion", include_str!("../examples/07_promotion.pwny"), "", 44);
}

#[test]
fn leet_example() {
    let (_, result) = play("leet", include_str!("../examples/11_1337.pwny"));
    let text = String::from_utf8(result.unwrap().stdout).unwrap();
    assert_eq!(text.lines().count(), 26);
    assert!(text.contains("####") && text.ends_with("\n1337 = 7 * 191\n"), "{text}");
}

#[test]
fn small_programs() {
    win("empty", "opening {}", "", 0);
    win("hex", "opening { checkmate 0x2_a; }", "", 42);
}

/// Runs every operator on edge values of one number type and compares with Rust's answers.
fn math_matches_rust(color: &str, piece: &str, bits: u32) {
    let signed = color == "white";
    let wrap = |v: i128| {
        let low = v & ((1i128 << bits) - 1);
        if signed && low >> (bits - 1) == 1 { low - (1i128 << bits) } else { low }
    };
    let values = if signed {
        let min = -(1i128 << (bits - 1));
        vec![min, min + 1, -7, -1, 0, 1, 3, 100, -min - 1]
    } else {
        vec![0, 1, 3, 7, 100, 1i128 << (bits - 1), (1i128 << bits) - 1]
    };
    let mut body = String::new();
    for &a in &values {
        for &b in &values {
            let shift = (b & i128::from(bits - 1)) as u32;
            let mut tests = vec![
                ("+", wrap(a + b)),
                ("-", wrap(a - b)),
                ("*", wrap(a.wrapping_mul(b))),
                ("&", a & b),
                ("|", a | b),
                ("^", a ^ b),
                ("<<", wrap(a << shift)),
                (">>", a >> shift),
            ];
            if b != 0 {
                tests.extend([("/", wrap(a / b)), ("%", a % b)]);
            }
            body += &format!("check (true) {{ {color} {piece} a = {a}; {color} {piece} b = {b};\n");
            for (op, want) in tests {
                body += &format!("check (a {op} b != {want}) {{ resign \"{a} {op} {b}\"; }}\n");
            }
            for (op, want) in [
                ("<", a < b),
                ("<=", a <= b),
                (">", a > b),
                (">=", a >= b),
                ("==", a == b),
            ] {
                body += &format!("check ((a {op} b) != {want}) {{ resign \"{a} {op} {b}\"; }}\n");
            }
            body += "}\n";
        }
    }
    let (out, result) =
        play(&format!("math_{color}_{piece}"), &format!("opening {{\n{body}}}"));
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let result = result.unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
}

/// One test per type, so they run in parallel.
macro_rules! math_tests {
    ($($name:ident: $color:literal $piece:literal $bits:literal;)*) => {
        $(#[test] fn $name() { math_matches_rust($color, $piece, $bits); })*
    };
}
math_tests! {
    math_white_pawn: "white" "pawn" 8;
    math_white_knight: "white" "knight" 16;
    math_white_bishop: "white" "bishop" 32;
    math_white_rook: "white" "rook" 64;
    math_black_pawn: "black" "pawn" 8;
    math_black_knight: "black" "knight" 16;
    math_black_bishop: "black" "bishop" 32;
    math_black_rook: "black" "rook" 64;
}

#[test]
fn precedence_and_unary() {
    win("prec", "opening { checkmate 2 + 3 * 4 - 10 / 5 % 3 | 1 << 5; }", "", 44);
    win("left", "opening { checkmate 100 - 50 - 8; }", "", 42);
    win("unary", "opening { white bishop x = -5; checkmate -x + ~x; }", "", 9);
    win("not", "opening { black pawn x = 0xf0; check (~x == 15 && !(x == 1)) { checkmate 1; } }", "", 1);
    win("cmp_parens", "opening { check ((1 < 2) == (3 < 4)) { checkmate 1; } }", "", 1);
}

#[test]
fn logic_short_circuits() {
    let source = r#"
        play loud(king k) -> king { print("x"); checkmate k; }
        opening {
            king a = loud(false) && loud(true);
            king b = loud(true) || loud(false);
            king c = loud(true) && loud(false) || loud(true);
            check (!a && b && c) { checkmate 1; }
        }"#;
    win("logic", source, "xxxxx", 1);
}

#[test]
fn loops_and_scopes() {
    let source = r#"
        opening {
            white bishop sum = 0;
            white bishop i = 0;
            perpetual (true) {
                i = i + 1;
                check (i > 10) { draw; }
                check (i % 2 == 0) { tempo; }
                white bishop i = i * 2;
                white bishop j = 0;
                perpetual (true) { check (j == i) { draw; } j = j + 1; sum = sum + 1; }
            }
            checkmate sum;
        }"#;
    win("loops", source, "", 50);
}

#[test]
fn functions_take_many_arguments_in_order() {
    let source = r#"
        opening { print_int(show(1, 2, 3, 4, 5, 6, 7, 8)); skip(true); skip(false); }
        play show(white rook a, white rook b, white rook c, white rook d,
                  white rook e, white rook f, white rook g, white rook h) -> white rook {
            checkmate sub(a * 1000, b * 100) + c * 10 + d + sub(e, f) + sub(g, h);
        }
        play sub(white rook a, white rook b) -> white rook { checkmate a - b; }
        play skip(king quiet) { check (quiet) { checkmate; } print("!"); }"#;
    win("args", source, "832!", 0);
}

#[test]
fn print_int_handles_the_limits() {
    let source = r#"opening {
        print_int(-9223372036854775808); print(" ");
        print_int(9223372036854775807); print(" "); print_int(0); print("");
    }"#;
    win("limits", source, "-9223372036854775808 9223372036854775807 0", 0);
}

#[test]
fn resigning() {
    for (test, source, message) in [
        ("resign", "opening {\n resign \"lost\"; }", "resigns at game.pwny:2: lost\n"),
        ("zero", "opening { white bishop z = 0;\n\n checkmate 1 / z; }", "resigns at game.pwny:3: division by zero\n"),
    ] {
        let result = play(test, source).1.unwrap();
        assert_eq!(String::from_utf8(result.stderr).unwrap(), message);
        assert_eq!(result.status.code(), Some(1));
    }
}

#[test]
fn long_and_deep_programs() {
    win("long", &format!("opening {{ checkmate 0{}; }}", "+1".repeat(5000)), "", 5000 & 255);
    let deep = format!("opening {{ checkmate {}1{}; }}", "(".repeat(50_000), ")".repeat(50_000));
    blunder("deep", &deep, "nested too deeply");
}

#[test]
fn dubious_moves_warn_but_build() {
    let (out, status) = play("dubious", "opening { checkmate 300; checkmate 1; }");
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(status.unwrap().status.code(), Some(44));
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
    blunder("typo", "opening { white rook knights = 1; checkmate knigths; }", "did you mean `knights`?");
    blunder("typo_fn", "opening { pritn(\"x\"); }", "did you mean `print`?");
    blunder("mix", "opening { white rook a = 1; white bishop b = a; }", "`underpromote ... to white bishop`");
    blunder("mix_up", "opening { white bishop a = 1; white rook b = a; }", "`promote ... to white rook`");
    blunder("sign", "opening { white pawn a = 1; black rook b = promote a to black rook; }", "can't be promoted");
    blunder("negative", "opening { black pawn a = -1; }", "-1 does not fit in a `black pawn`");
    blunder("color", "opening { bishop a = 1; }", "needs a color");
    blunder("chain", "opening { check (1 < 2 < 3) {} }", "can't be chained");
    blunder("number_cond", "opening { check (1) {} }", "expected a `king`");
    blunder("no_result", "play f() -> king { check (true) { checkmate true; } } opening {}", "can end without a result");
    blunder("void", "play f() {} opening { white bishop x = f(); }", "has no result to use");
    blunder("args_count", "play f(king k) {} opening { f(); }", "takes 1 argument, not 0");
    blunder("draw", "opening { draw; }", "only works inside `perpetual`");
    blunder("twice", "opening { king a = true; king a = true; }", "already declared");
    blunder("param_twice", "play f(king a) { king a = true; } opening {}", "already declared");
    blunder("scope", "opening { check (true) { king a = true; } a = false; }", "no variable named `a`");
    blunder("keyword", "opening { king rook = true; }", "a Pwny keyword");
    blunder("square", "opening { king e4 = true; }", "`e4` is a square");
    blunder("string", "opening { print(\"hi); }", "never closed");
    blunder("builtin", "play print() {} opening {}", "built in");
    blunder("castle_types", "opening { king a = true; white pawn b = 1; castle(a, b); }", "can't castle");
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
