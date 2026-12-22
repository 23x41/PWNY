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
    win("board", include_str!("../examples/08_board.pwny"), "center held\n", 5);
    win("arrays", include_str!("../examples/09_arrays_pointers.pwny"), "", 10);
    win("struct", include_str!("../examples/10_struct.pwny"), "", 16);
}

#[test]
fn eight_queens_example() {
    let (_, result) = play("queens", include_str!("../examples/12_queens.pwny"));
    let text = String::from_utf8(result.unwrap().stdout).unwrap();
    assert!(text.ends_with("\n92 solutions\n"), "{text}");
    assert_eq!(text.matches('Q').count(), 8);
}

#[test]
fn move_generator_counts_are_right() {
    win("perft", include_str!("../examples/13_perft.pwny"), "\
start, depth 1: 20
start, depth 2: 400
start, depth 3: 8902
start, depth 4: 197281
castling, depth 3: 97862
en passant, depth 4: 43238
promotion, depth 3: 9467
pins, depth 3: 62379
start, depth 5: 4865609
", 0);
}

/// The counts only mean something if breaking a rule of chess changes them.
#[test]
fn move_generator_notices_a_broken_rule() {
    let source = include_str!("../examples/13_perft.pwny");
    let rule = "check (kind == PAWN && to == p.passant) {";
    assert_eq!(source.matches(rule).count(), 1);
    let broken = source.replace(rule, "check (kind == 9 && to == p.passant) {");
    let result = play("perft_broken", &broken).1.unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8(result.stderr).unwrap().ends_with("wrong count\n"));
}

#[test]
fn pointers_write_only_their_own_bytes() {
    let source = r#"
        play set(queen<white pawn> p, white pawn v) -> white pawn { white pawn old = *p; *p = v; checkmate old; }
        play local(white knight n) -> white knight { queen<white knight> p = &n; *p = *p - 1; checkmate n; }
        opening {
            white pawn x = -1;
            check (set(&x, 5) != -1 || x != 5) { resign "a"; }
            check (x + set(&x, 100) != 10) { resign "order"; }
            check (local(-32768) != 32767) { resign "param"; }
            king k = true; queen<king> q = &k; *q = false;
            check (k) { resign "king"; }
            white pawn[4] a = [1, 2, 3, 4];
            a[1] = -128;
            check (a[0] != 1 || a[1] != -128 || a[2] != 3 || a[3] != 4) { resign "array"; }
            Holder h = Holder { p: &a[2] };
            queen<queen<white pawn>> pp = &h.p;
            **pp = 9;
            check (a[2] != 9) { resign "double"; }
        }
        piece Holder { queen<white pawn> p; }"#;
    win("pointers", source, "", 0);
}

#[test]
fn pieces_nest_copy_and_follow_c_layout() {
    let source = r#"
        piece Pair { black pawn tag; white bishop value; }
        piece Box { king open; Pair[3] pairs; board squares; queen<Box> next; }
        play total(queen<Box> b) -> white bishop {
            white bishop sum = 0;
            white bishop i = 0;
            perpetual (i < 3) { sum = sum + b.pairs[i].value; i = i + 1; }
            check (b.next != vacant) { sum = sum + total(b.next); }
            checkmate sum;
        }
        opening {
            Pair p = Pair { value: -7, tag: 255 };
            Box a = Box { open: true, pairs: [p; 3], squares: {a1, h8}, next: vacant };
            Box b = a;
            b.pairs[1].value = 100;
            b.pairs[2] = Pair { tag: 1, value: 50 };
            a.next = &b;
            check (total(&a) != 122) { resign "total"; }
            check (a.pairs[1].tag != 255 || !a.open || !(h8 in a.next.squares)) { resign "fields"; }
            castle(a.pairs[0], b.pairs[2]);
            check (a.pairs[0].value != 50 || b.pairs[2].value != -7) { resign "castle"; }
            p = Pair { tag: 2, value: promote p.tag to white bishop + 1 };
            check (p.value != 256) { resign "alias"; }
            Pair[2] row = [Pair { tag: 0, value: 0 }; 2];
            queen<black pawn> bytes = &row[0].tag;
            row[0].value = 0x01020304; row[1].tag = 77;
            check (bytes[4] != 4 || bytes[7] != 1 || bytes[8] != 77) { resign "layout"; }
        }"#;
    win("pieces", source, "", 0);
}

#[test]
fn arrays_of_arrays() {
    let source = r#"opening {
        white rook[2][3] grid = [[1, 2, 3], [4, 5, 6]];
        black pawn i = 1;
        castle(grid[0][2], grid[i][0]);
        grid[0] = [grid[0][2], grid[0][1], grid[0][0]];
        print_int(grid[0][0]); print_int(grid[0][1]); print_int(grid[0][2]); print_int(grid[1][0]);
        white bishop[1000] many = [7; 1000];
        checkmate many[0] + many[999] + many[500];
    }"#;
    win("grid", source, "4213", 21);
}

#[test]
fn boards() {
    let source = r#"opening {
        black pawn s = h8;
        board b = {a1, s, 10};
        check (count(b) != 3 || first(b) != a1 || first(b & ~{a1}) != 10) { resign "a"; }
        check (underpromote b to black rook != 0x8000_0000_0000_0401) { resign "bits"; }
        check (({e2} << 8) != {e3} || ({h8} >> 63) != {a1} || ({a1, b2} ^ {a1}) != {b2}) { resign "b"; }
        check (count(~{}) != 64 || b == {} || e4 in b || !(s in b)) { resign "c"; }
        black rook bits = 3;
        board back = underpromote bits to board;
        check (back != {a1, b1}) { resign "d"; }
    }"#;
    win("boards", source, "", 0);
}

#[test]
fn strings() {
    let source = r#"
        play length(queen<black pawn> s) -> white rook {
            white rook n = 0;
            perpetual (s[n] != 0) { n = n + 1; }
            checkmate n;
        }
        opening {
            queen<black pawn> s = "knight\n";
            print(s); print(&s[2]); print_int(length(s)); print("a\0b");
            black pawn[3] word = [104, 105, 0];
            print(&word[0]); print("");
        }"#;
    win("strings", source, "knight\night\n7ahi", 0);
}

#[test]
fn unsafe_moves_resign() {
    for (test, body, reason) in [
        ("over", "white bishop[3] a = [0; 3]; white rook i = 3; a[i] = 1;", "index outside the array"),
        ("under", "white bishop[3] a = [0; 3]; white pawn i = -1; a[i] = 1;", "index outside the array"),
        ("vacant", "queen<king> p = vacant; *p = true;", "this queen is vacant"),
        ("vacant_print", "queen<black pawn> p = vacant; print(p);", "this queen is vacant"),
        ("off_board", "black pawn s = 64; king k = s in {a1};", "not a square"),
        ("off_board2", "black pawn s = 64; board b = {s};", "not a square"),
        ("no_first", "board b = {}; black pawn s = first(b);", "no first square on an empty board"),
    ] {
        let result = play(test, &format!("opening {{ {body} }}")).1.unwrap();
        let message = format!("resigns at game.pwny:1: {reason}\n");
        assert_eq!(String::from_utf8(result.stderr).unwrap(), message);
        assert_eq!(result.status.code(), Some(1));
    }
}

#[test]
fn memory_blunders() {
    blunder("m_len", "opening { king[2] a = [true]; }", "needs 2 values, not 1");
    blunder("m_fill", "opening { king[2] a = [true; 3]; }", "needs 2 values, not 3");
    blunder("m_zero", "opening { king[0] a = [true]; }", "at least one value");
    blunder("m_index", "opening { king[2] a = [true; 2]; a[2] = true; }", "index 2 is outside");
    blunder("m_negative", "opening { king[2] a = [true; 2]; a[-1] = true; }", "index -1 is outside");
    blunder("m_big", "opening { king[99999999999] a = [true; 99999999999]; }", "too big");
    blunder("m_nested_big", "piece A { king[1000000] k; } piece B { A[9] a; } opening {}", "too big");
    blunder("m_self", "piece A { B b; } piece B { A a; } opening {}", "contains itself");
    blunder("m_unknown", "piece Move { king k; } opening { Mave m = vacant; }", "did you mean `Move`?");
    blunder("m_field", "piece A { king open; } opening { A a = A { open: true }; a.opem = true; }", "did you mean `open`?");
    blunder("m_missing", "piece A { king x; king y; } opening { A a = A { x: true }; }", "`y` has no value");
    blunder("m_twice", "piece A { king x; } opening { A a = A { x: true, x: true }; }", "set twice");
    blunder("m_param", "piece A { king x; } play f(A a) {} opening {}", "`queen<A>`");
    blunder("m_deref", "opening { king k = true; *k = false; }", "expected a `queen`");
    blunder("m_pointee", "opening { king k = true; queen<board> b = &k; }", "found a `queen<king>`");
    blunder("m_vacant", "opening { king k = vacant; }", "found `vacant`");
    blunder("m_square", "opening { board b = {64}; }", "64 is not a square");
    blunder("m_target", "opening { 5 = 6; }", "isn't stored anywhere");
    blunder("m_print", "opening { print(5); }", "use `print_int` for numbers");
    blunder("m_compare", "opening { king[1] a = [true]; check (a == a) {} }", "doesn't work on a `king[1]`");
    blunder("m_board_math", "opening { board b = {} + {}; }", "`+` doesn't work on a `board`");
    blunder("m_untyped", "opening { [1, 2]; }", "never used");
}

#[test]
fn returning_a_local_address_is_dubious() {
    let source = "play f() -> queen<king> { king k = true; checkmate &k; } opening {}";
    let (out, _) = play("dangling", source);
    assert!(String::from_utf8(out.stderr).unwrap().contains("gone once the function ends"));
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
    // The same values as constants, so the compiler's own arithmetic is tested too.
    let mut books = String::new();
    for (i, value) in values.iter().enumerate() {
        books += &format!("book {color} {piece} B{i} = {value};\n");
    }
    let (mut body, mut calls) = (String::new(), String::new());
    for (i, &a) in values.iter().enumerate() {
        for (j, &b) in values.iter().enumerate() {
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
            // Small functions, because `nasm` is slow on one huge one.
            calls += &format!("test_{i}_{j}();\n");
            body += &format!("play test_{i}_{j}() {{ {color} {piece} a = {a}; {color} {piece} b = {b};\n");
            for (op, want) in tests {
                body += &format!("check (a {op} b != {want}) {{ resign \"{a} {op} {b}\"; }}\n");
                body += &format!("check (B{i} {op} B{j} != {want}) {{ resign \"constant {a} {op} {b}\"; }}\n");
            }
            for (op, want) in [
                ("<", a < b),
                ("<=", a <= b),
                (">", a > b),
                (">=", a >= b),
                ("==", a == b),
            ] {
                body += &format!("check ((a {op} b) != {want}) {{ resign \"{a} {op} {b}\"; }}\n");
                body += &format!("check ((B{i} {op} B{j}) != {want}) {{ resign \"constant {a} {op} {b}\"; }}\n");
            }
            body += "}\n";
        }
    }
    let (out, result) =
        play(&format!("math_{color}_{piece}"), &format!("{books}{body}opening {{\n{calls}}}"));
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
    blunder("semi", "opening {\n  checkmate 42\n}", "game.pwny:2:15");
    blunder("no_opening", "", "expected `opening`, found the end of the file");
    blunder("unclosed", "opening {", "found the end of the file");
    blunder("two", "opening {} opening {}", "only have one `opening`");
    blunder("range", "opening { checkmate 2147483648; }", "does not fit in a `white bishop`");
    blunder("huge", "opening { checkmate 99999999999999999999; }", "does not fit in 64 bits");
    blunder("number", "opening { checkmate 12ab; }", "not a valid number");
    blunder("unicode", "opening { ♞ }", "`♞` is not part of Pwny");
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

/// The exact text of several messages at once.
#[test]
fn reports_every_blunder() {
    let source = "play half(white bishop n) -> white bishop {
    checkmate m / 2;
}
opening {
    white rook total = half(10);
    check (totl > 3) { prnt(\"big\"); }
    total = total + m;
    king total = true;
}
";
    let (out, _) = play("many", source);
    let err = String::from_utf8(out.stderr).unwrap();
    let file = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("many/game.pwny");
    let want = "?? blunder: no variable named `m`
 --> FILE:2:15
2 |     checkmate m / 2;
  |               ^

?? blunder: expected a `white rook`, found a `white bishop`
 --> FILE:5:24
5 |     white rook total = half(10);
  |                        ^^^^^^^^
  ! write `promote ... to white rook`

?? blunder: no variable named `totl`
 --> FILE:6:12
6 |     check (totl > 3) { prnt(\"big\"); }
  |            ^^^^
  ! did you mean `total`?

?? blunder: no function named `prnt`
 --> FILE:6:24
6 |     check (totl > 3) { prnt(\"big\"); }
  |                        ^^^^
  ! did you mean `print`?

?? blunder: no variable named `m`
 --> FILE:7:21
7 |     total = total + m;
  |                     ^

?? blunder: `total` is already declared in this block
 --> FILE:8:10
8 |     king total = true;
  |          ^^^^^
  ! it is first declared on line 5

6 blunders, nothing was built
";
    assert_eq!(err.replace(file.to_str().unwrap(), "FILE"), want);
}

/// How many blunders a program has, and their text.
fn count_blunders(test: &str, source: &str) -> (usize, String) {
    let err = String::from_utf8(play(test, source).0.stderr).unwrap();
    (err.matches("?? blunder").count(), err)
}

#[test]
fn syntax_blunders_do_not_cascade() {
    for (test, source, count) in [
        ("c_semi", "opening {\n king a = true\n king b = 5 5;\n a = b;\n print(;\n}", 2),
        ("c_open", "opening {\n check (true) {\n perpetual (true) {\n", 1),
        ("c_item", "opening {\n check (true) {\nplay f() { x x; }", 2),
        ("c_paren", "opening {\n check (true { print(\"a\"); } else { }\n ) ;\n}", 2),
        ("c_lex", "opening {\n king a = @ 3 $;\n king b = 0xz;\n x x;\n}", 4),
        ("c_header", "play f( { } play g) {} opening {}", 2),
        ("c_unknown", "opening { a = 1; a = 2; check (a == 3) { a = 4; } }", 1),
        ("c_declared", "opening { king a = 5; check (a) { checkmate 1; } }", 1),
    ] {
        let (found, err) = count_blunders(test, source);
        assert_eq!(found, count, "{test}:\n{err}");
    }
}

#[test]
fn many_blunders_are_cut_short() {
    let (shown, err) = count_blunders("cut", &format!("opening {{ {} }}", "x x;\n".repeat(50)));
    assert_eq!(shown, 20);
    assert!(err.ends_with("and 30 more\n50 blunders, nothing was built\n"), "{err}");
}

#[test]
fn words_from_other_languages() {
    blunder("w_if", "opening { if (true) { print(\"x\"); } }", "this is `check`");
    blunder("w_while", "opening { while (true) { } }", "this is `perpetual`");
    blunder("w_return", "opening { return 5; }", "this is `checkmate`");
    blunder("w_break", "opening { perpetual (true) { break; } }", "this is `draw`");
    blunder("w_int", "opening { int x = 5; }", "this is `white bishop`");
    blunder("w_fn", "fn main() {}", "this is `play`");
    blunder("w_equals", "opening { king k = true; check (k = true) {} }", "use `==` to compare");
    // They are ordinary names as long as they are used correctly.
    win("w_name", "play swap(white bishop for) -> white bishop { checkmate for; } opening { checkmate swap(3); }", "", 3);
}

#[test]
fn unread_variables_are_dubious() {
    let (out, _) = play("unread", "opening { king a = true; a = false; king _b = true; king c = true; check (c) {} }");
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("`a` is never read"), "{err}");
    assert_eq!(err.matches("?!").count(), 1, "{err}");
}

#[test]
fn book_values() {
    let source = r#"
        piece Pair { black pawn tag; white bishop value; }
        book white bishop SIZE = 3 * 4;
        book white bishop NEGATIVE = -SIZE / 5;
        book king BIG = SIZE > 10 && !(SIZE == 12 && false);
        book board CORNERS = {a1, h1} | ({a1, h1} << 56);
        book black pawn SMALL = underpromote 300 to black pawn;
        book queen<black pawn> NAME = "book";
        book white knight[2][3] TABLE = [[1, -2, 3], [0x1234; 3]];
        book Pair[2] PAIRS = [Pair { value: NEGATIVE, tag: 'x' }, Pair { tag: 1, value: SIZE }];
        play sum(queen<white knight> row) -> white knight { checkmate row[0] + row[1] + row[2]; }
        opening {
            check (SIZE != 12 || NEGATIVE != -2 || !BIG || SMALL != 44) { resign "numbers"; }
            check (CORNERS != {a1, h1, a8, h8} || !(h8 in CORNERS)) { resign "board"; }
            black pawn i = 1;
            check (TABLE[0][i] != -2 || TABLE[i][2] != 0x1234 || sum(&TABLE[0][0]) != 2) { resign "table"; }
            check (PAIRS[0].value != -2 || PAIRS[0].tag != 'x' || PAIRS[i].value != 12) { resign "pairs"; }
            Pair copy = PAIRS[1];
            copy.value = 5;
            white bishop SIZE = 1;
            check (copy.value + SIZE != 6) { resign "shadow"; }
            print(NAME);
        }"#;
    win("books", source, "book", 0);
}

#[test]
fn letters() {
    win("letters", r#"opening { black pawn c = 'a'; check (c + 1 == 'b' && '\n' == 10 && '\'' == 39 && '"' == 34 && '\\' == 92) { checkmate 1; } }"#, "", 1);
    blunder("l_long", "opening { black pawn c = 'ab'; }", "not a letter");
    blunder("l_empty", "opening { black pawn c = ''; }", "not a letter");
    blunder("l_wide", "opening { black pawn c = 'é'; }", "not a letter");
    blunder("l_open", "opening { black pawn c = '", "not a letter");
}

#[test]
fn inline_assembly() {
    let source = r#"
        play add(white rook a, white rook b) -> white rook {
            checkmate asm("mov rax, rdi" "add rax, rsi", rdi: a, rsi: b) to white rook;
        }
        opening {
            check (add(40, 2) != 42) { resign "add"; }
            white pawn low = asm("mov eax, 0x1ff") to white pawn;
            check (low != -1) { resign "narrow"; }
            white bishop x = 1;
            asm("mov dword [rcx], 7", rcx: &x);
            check (x != 7) { resign "pointer"; }
            asm("mov eax, 1" "syscall", rdi: 1, rsi: "hi\n", rdx: 3);
            asm("xor ebx, ebx\n.again:\ninc ebx\ncmp ebx, 5\njne .again");
        }"#;
    win("asm", source, "hi\n", 0);
    blunder("asm_register", "opening { asm(\"nop\", rsp: 1); }", "not a register to set here");
    blunder("asm_twice", "opening { asm(\"nop\", rax: 1, rax: 2); }", "set twice");
    blunder("asm_result", "opening { white rook x = asm(\"nop\"); }", "no result to use");
    blunder("asm_empty", "opening { asm(); }", "a string with assembly code");
    // Mistakes inside the assembly point at the Pwny source.
    let (out, _) = play("asm_bad", "opening {\n\n asm(\"frobnicate rax\");\n}");
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("game.pwny:3: error"), "{err}");
}

#[test]
fn raw_addresses() {
    let source = r#"opening {
        white bishop x = 5;
        black rook address = underpromote &x to black rook;
        queen<white bishop> p = underpromote address to queen<white bishop>;
        *p = 6;
        queen<black pawn> bytes = underpromote p to queen<black pawn>;
        check (bytes[0] != 6 || underpromote 0xb8000 to queen<king> == vacant) { checkmate 1; }
        checkmate x;
    }"#;
    win("raw", source, "", 6);
}

#[test]
fn book_blunders() {
    blunder("b_call", "play f() -> king { checkmate true; } book king A = f(); opening {}", "before the program runs");
    blunder("b_zero", "book white bishop A = 1 / 0; opening {}", "before the program runs");
    blunder("b_order", "book king A = B; book king B = true; opening {}", "defined above it");
    blunder("b_set", "book king A = true; opening { A = false; }", "`A` is a book value");
    blunder("b_set_item", "book king[1] A = [true]; opening { A[0] = false; }", "`A` is a book value");
    blunder("b_castle", "book king[2] A = [true; 2]; opening { castle(A[0], A[1]); }", "`A` is a book value");
    blunder("b_address", "book king A = true; opening { queen<king> p = &A; }", "isn't stored anywhere");
    blunder("b_twice", "book king A = true; book king A = true; opening {}", "already defined");
    blunder("b_type", "book king A = 5; opening {}", "expected a `king`");
    blunder("b_typo", "book king OPEN = true; opening { king a = OPN; }", "did you mean `OPEN`?");
    blunder("b_text", "book queen<black pawn>[1] A = [\"x\"]; opening {}", "before the program runs");
    blunder("b_const", "const int A = 5;", "this is `book`");
}

#[test]
fn global_variables() {
    win("globals", r#"
        piece Clock { black pawn hours; white rook ticks; }
        book white rook START = 40;
        white rook moves = START + 2;
        king white_to_move = true;
        board pawns = {a2, b2};
        black knight[3] counts = [1, 2, 3];
        Clock clock = Clock { hours: 2, ticks: -7 };
        queen<black pawn> name = "white";
        queen<Clock> other = vacant;
        white bishop[70000] big = [0; 70000];
        white pawn small = -1;
        play step() -> white rook { moves = moves + 1; checkmate moves; }
        opening {
            step();
            print_int(step());
            white_to_move = !white_to_move;
            check (!white_to_move && a2 in pawns) { print(name); }
            name = "black"; print(name);
            castle(counts[0], counts[2]);
            counts[1] = 65535;
            print_int(promote counts[0] to white rook + promote counts[1] to white rook);
            other = &clock;
            other.ticks = other.ticks * 2;
            print_int(clock.ticks); print_int(promote clock.hours to white rook);
            check (big[69999] == 0) { big[69999] = 5; }
            print_int(promote big[69999] to white rook);
            queen<white pawn> p = &small; *p = -128;
            print_int(promote small to white rook);
            white rook moves = 1; moves = moves + 1; print_int(moves);
            print_int(step());
        }"#, "44whiteblack65538-1425-128245", 0);
    blunder("g_none", "white rook x; opening {}", "variables need a starting value");
    blunder("g_call", "play f() -> king { checkmate true; } king x = f(); opening {}", "before the program runs");
    blunder("g_other", "white rook a = 1; white rook b = a; opening {}", "before the program runs");
    blunder("g_book", "white rook a = 1; book white rook B = a; opening {}", "before the program runs");
    blunder("g_twice", "book king A = true; king A = true; opening {}", "already defined");
    blunder("g_type", "king a = 5; opening {}", "expected a `king`");
    blunder("g_index", "king[2] a = [true; 2]; opening { a[2] = true; }", "outside the array");
}

/// Compiles `files`, of which the first is the main one, in a folder of their own.
fn play_files(test: &str, files: &[(&str, &str)]) -> (Output, Option<Output>) {
    let dir = workdir(test);
    for (name, source) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc"))
        .current_dir(&dir)
        .arg(files[0].0)
        .output()
        .unwrap();
    let program = dir.join(files[0].0).with_extension("");
    let result = program.exists().then(|| Command::new(&program).output().unwrap());
    (out, result)
}

#[test]
fn several_files() {
    let (out, result) = play_files("two_files", &[
        ("game.pwny", include_str!("../examples/18_two_files.pwny")),
        ("lib/score.pwny", include_str!("../examples/lib/score.pwny")),
    ]);
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    assert_eq!(String::from_utf8_lossy(&result.unwrap().stdout), "3 captures, 10 : 9\n");

    // Files can import each other, and each is used once. Paths start at the importing file.
    let (out, result) = play_files("circle", &[
        ("game.pwny", "import \"lib/a.pwny\";\nimport \"./lib/b.pwny\";\nopening { a(); }"),
        ("lib/a.pwny", "import \"b.pwny\"; play a() { b(N); }"),
        ("lib/b.pwny", "import \"a.pwny\";\nimport \"../game.pwny\";\nbook white rook N = 1;\n\nplay b(white rook n) {\n check (n == 0) { resign \"done\"; } b(n - 1); }"),
    ]);
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    let result = result.unwrap();
    assert_eq!(String::from_utf8_lossy(&result.stderr), "resigns at b.pwny:6: done\n");
}

#[test]
fn programs_inside_of_programs() {
    let dir = workdir("inside");
    fs::write(dir.join("small.pwny"), "white rook[600] some = [1; 600]; opening { print(\"hi\"); }").unwrap();
    let main = "import \"small.pwny\" to SMALL;\nimport \"./small.pwny\" to SAME;\nopening {
        check (SMALL != SAME) { print(\"twice \"); }
        white rook i = 0;
        perpetual (i < 8) { black pawn[2] text = [SMALL[i], 0]; print(&text[0]); i = i + 1; }
    }";
    let (out, run) = play_files("inside", &[("game.pwny", main), ("small.pwny", "opening { print(\"hi\"); }")]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(run.unwrap().stdout, b"PWNYTASK");
    // A mistake in it counts, and is shown with its own file.
    let (out, _) = play_files("inside_bad", &[("game.pwny", main), ("small.pwny", "opening { x = 1; }")]);
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!out.status.success() && text.contains("small.pwny:1:11"), "{text}");
    // One that a task would carry doesn't work.
    let nested = [("game.pwny", main), ("small.pwny", "import \"game.pwny\" to GAME; opening { print(GAME); }")];
    let text = String::from_utf8_lossy(&play_files("inside_twice", &nested).0.stderr).into_owned();
    assert!(text.contains("a program for PwnSlopSy can't carry others"), "{text}");
}

#[test]
fn blunders_name_their_file() {
    let fails = |test: &str, files: &[(&str, &str)], wanted: &[&str]| {
        let (out, result) = play_files(test, files);
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(result.is_none(), "should not compile");
        for text in wanted {
            assert!(err.contains(text), "{text}\n---\n{err}");
        }
    };
    let main = "import \"lib/a.pwny\";\nplay f() {}\nopening { x = 1; }";
    fails("f_code", &[("game.pwny", main), ("lib/a.pwny", "\nplay g() { y = 1; }")],
        &["--> lib/a.pwny:2:12", "--> game.pwny:3:11", "2 blunders"]);
    fails("f_twice", &[("game.pwny", main), ("lib/a.pwny", "\nplay f() {}")],
        &["--> game.pwny:2:6", "it is first defined on line 2 of lib/a.pwny"]);
    fails("f_grammar", &[("game.pwny", main), ("lib/a.pwny", "play g() {\n")], &["expected `}`", "to close the `{` on line 1 of lib/a.pwny"]);
    fails("f_letters", &[("game.pwny", main), ("lib/a.pwny", "book white rook N = 5 @ 3;")],
        &["--> lib/a.pwny:1:23", "`@` is not part of Pwny"]);
    fails("f_missing", &[("game.pwny", main)], &["--> game.pwny:1:8", "can't import `lib/a.pwny`"]);
    fails("f_kind", &[("game.pwny", "import \"notes.txt\"; opening {}")], &["`notes.txt` is not a .pwny file"]);
    fails("f_late", &[("game.pwny", "opening {}\nimport \"a.pwny\";")], &["--> game.pwny:2:1", "wrong place"]);
    fails("f_opening", &[("game.pwny", main), ("lib/a.pwny", "opening {}")], &["only have one `opening`"]);
}
