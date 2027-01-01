//! Starts bare-metal programs on a virtual PC and reads what they send to the serial port.
//! Needs `qemu-system-x86_64`.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use std::{fs, thread};

/// Compiles and boots `source`, and waits until it has printed exactly `want`.
fn boot(test: &str, source: &str, want: &str) {
    boot_on(&["-cpu", "max"], test, source, want);
}

/// The same, on a virtual PC with the processor that `cpu` asks QEMU for.
fn boot_on(cpu: &[&str], test: &str, source: &str, want: &str) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let (file, image, serial) = (dir.join("game.pwny"), dir.join("game.img"), dir.join("serial"));
    fs::write(&file, source).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg("--bare").arg(&file).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    let mut pc = Command::new("qemu-system-x86_64")
        .args(cpu)
        .args(["-display", "none", "-monitor", "none", "-no-reboot"])
        .arg("-drive")
        .arg(format!("format=raw,file={}", image.display()))
        .arg("-serial")
        .arg(format!("file:{}", serial.display()))
        .stdin(Stdio::null())
        .spawn()
        .expect("these tests need qemu-system-x86_64");
    let start = Instant::now();
    let mut got = String::new();
    // If the program crashes, the virtual PC would restart, and `-no-reboot` makes it stop instead.
    while start.elapsed() < Duration::from_secs(50) && pc.try_wait().unwrap().is_none() {
        got = String::from_utf8_lossy(&fs::read(&serial).unwrap_or_default()).into_owned();
        if got.len() >= want.len() {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    // Leave a moment for anything printed that shouldn't be.
    thread::sleep(Duration::from_millis(200));
    let running = pc.try_wait().unwrap().is_none();
    let _ = pc.kill();
    let _ = pc.wait();
    if running {
        got = String::from_utf8_lossy(&fs::read(&serial).unwrap_or_default()).into_owned();
    }
    assert_eq!(got, want);
    assert!(running, "the virtual PC stopped");
}

#[test]
fn draws_a_chessboard() {
    // Read the screen back after drawing.
    let source = include_str!("../examples/14_bare.pwny");
    let end = source.rfind('}').unwrap();
    let check = r#"
        white bishop i = 0;
        perpetual (i < 8) {
            black pawn[2] letter = [SCREEN[WIDTH * 22 + 4 + i * 6].letter, 0];
            print(&letter[0]);
            i = i + 1;
        }
        check (SCREEN[WIDTH * 22 + 4].color != DARK + WHITE_PIECE) { resign "a1 should be dark"; }
        check (SCREEN[4].color != LIGHT) { resign "a8 should be light"; }
        print("\n");
    }"#;
    boot("chessboard", &format!("{}{check}", &source[..end]), "board drawn\nRNBQKBNR\n");
}

#[test]
fn move_generator_runs_without_linux() {
    let source = include_str!("../examples/13_perft.pwny");
    let last = "    verify(\"start\", start, 5, 4865609);\n";
    assert!(source.contains(last));
    let want = "start, depth 1: 20\nstart, depth 2: 400\nstart, depth 3: 8902\n\
        start, depth 4: 197281\ncastling, depth 3: 97862\nen passant, depth 4: 43238\n\
        promotion, depth 3: 9467\npins, depth 3: 62379\n";
    boot("bare_perft", &source.replace(last, ""), want);
}

#[test]
fn large_programs_load_completely() {
    // Big enough to be read from the disk in several parts.
    let source = r#"
        book black rook[40000] BIG = [0x1122334455667788; 40000];
        opening {
            white bishop i = 0;
            perpetual (i < 40000) {
                check (BIG[i] != 0x1122334455667788) { resign "not loaded"; }
                i = i + 1;
            }
            print("loaded");
        }"#;
    boot("large", source, "loaded");
}

#[test]
fn resigning_and_custom_console() {
    let source = "opening {\n print_int(-42);\n black pawn s = 99;\n board b = {s};\n}";
    boot("bare_resign", source, "-42resigns at game.pwny:4: not a square\n");
    let source = r#"
        play console(black pawn letter) {
            check (letter == '!') { resign "inside console"; }
            perpetual (asm("in al, dx", rdx: 0x3fd) to black pawn & 32 == 0) { }
            asm("out dx, al", rdx: 0x3f8, rax: letter + 1);
        }
        opening { print("HAL"); print("!"); print("never"); }"#;
    boot("console", source, "IBMsftjhot!bu!hbnf/qxoz;4;!jotjef!dpotpmf\u{b}");
    // A program can go on after `resign`, each time.
    let source = r#"
        white rook times = 0;
        play resigned() {
            times = times + 1;
            check (times < 3) { again(); }
            print("enough");
        }
        play again() { print_int(times); resign "again"; }
        opening { again(); }"#;
    let line = "resigns at game.pwny:8: again\n";
    boot("resigned", source, &format!("0{line}1{line}2{line}enough"));
}

#[test]
fn global_variables_without_linux() {
    let source = r#"
        white rook moves = 40;
        white rook[100000] zeros = [0; 100000];
        opening {
            white rook i = 0;
            perpetual (i < 100000) {
                check (zeros[i] != 0) { resign "leftovers"; }
                zeros[i] = i;
                i = i + 1;
            }
            moves = moves + zeros[2];
            print_int(moves);
        }"#;
    boot("bare_globals", source, "42");
}

const HLT_GUEST: &str = include_str!("../examples/15_hlt_guest.pwny");
const HLT_STOPPED: &str = "AMD-V is on\nthe guest stopped: exit 0x78, hlt at 0x0\n";

/// Replaces the guest's only instruction, `hlt`, with other bytes.
fn guest_with(code: &[u8]) -> String {
    let line = "    *(underpromote GUEST to queen<black pawn>) = 0xf4; // hlt\n";
    assert!(HLT_GUEST.contains(line));
    let store = |(i, byte): (usize, &u8)| {
        format!("    *(underpromote GUEST + {i} to queen<black pawn>) = {byte};\n")
    };
    HLT_GUEST.replace(line, &code.iter().enumerate().map(store).collect::<String>())
}

#[test]
fn notices_that_a_guest_halts() {
    boot("hlt_guest", HLT_GUEST, HLT_STOPPED);
}

/// Most tests use QEMU's imitation of AMD-V. The ones that ask this use the real thing.
fn real_amd_v() -> bool {
    let nested = fs::read_to_string("/sys/module/kvm_amd/parameters/nested").unwrap_or_default();
    let kvm = fs::OpenOptions::new().read(true).write(true).open("/dev/kvm");
    if !matches!(nested.trim(), "1" | "Y") || kvm.is_err() {
        eprintln!("skipped: needs an AMD processor, nested virtualization and access to /dev/kvm");
        return false;
    }
    true
}

const KVM: &[&str] = &["-enable-kvm", "-cpu", "host"];

#[test]
fn notices_that_a_guest_halts_on_real_amd_v() {
    if real_amd_v() {
        boot_on(KVM, "hlt_guest_kvm", HLT_GUEST, HLT_STOPPED);
    }
}

#[test]
fn notices_where_and_why_a_guest_stops() {
    // Two `nop` before the `hlt`: the guest really runs, one instruction after the other.
    let want = "AMD-V is on\nthe guest stopped: exit 0x78, hlt at 0x2\n";
    boot("nop_guest", &guest_with(&[0x90, 0x90, 0xf4]), want);
    // `ud2`, which no processor accepts. The guest crashes, but the hypervisor doesn't.
    let want = "AMD-V is on\nthe guest stopped: exit 0x7f, crashed at 0x0\n";
    boot("crashing_guest", &guest_with(&[0x0f, 0x0b]), want);
}

#[test]
fn says_when_there_is_no_amd_v() {
    let line = 1 + HLT_GUEST.lines().position(|l| l.contains("& 4 == 0")).unwrap() + 1;
    let want = format!("resigns at game.pwny:{line}: this processor has no AMD-V\n");
    boot_on(&["-cpu", "max,-svm,xlevel=0x8000000a"], "no_amd_v", HLT_GUEST, &want);
}

const SERIAL_GUEST: &str = include_str!("../examples/16_serial_guest.pwny");
const SERIAL_PRINTED: &str = "AMD-V is on\nguest: Hello from inside!\nguest: I think this is COM1.\n\
    the guest stopped: exit 0x78, hlt at 0x2e, stop number 91\n";

/// An example with another guest, written in 16-bit assembly.
fn with_guest(example: &str, code: &str) -> String {
    let start = example.find("        \".start:\"").unwrap();
    let end = example.find("        \".end:\"").unwrap();
    let lines: String = code.lines().map(|l| format!("\"{}\"\n", l.trim())).collect();
    format!("{}\".start:\"\n{lines}{}", &example[..start], &example[end..])
}

fn serial_guest(code: &str) -> String {
    with_guest(SERIAL_GUEST, code)
}

#[test]
fn guest_prints_through_an_imitated_serial_port() {
    boot("serial_guest", SERIAL_GUEST, SERIAL_PRINTED);
}

#[test]
fn guest_prints_through_an_imitated_serial_port_on_real_amd_v() {
    if real_amd_v() {
        boot_on(KVM, "serial_guest_kvm", SERIAL_GUEST, SERIAL_PRINTED);
    }
}

#[test]
fn guest_registers_and_ports_behave_like_a_pc() {
    // Prints a letter for each check that passes, and halts at the first one that doesn't.
    let guest = "
        mov ebx, 0x11111111
        mov ecx, 0x22222222
        mov esi, 0x33333333
        mov edi, 0x44444444
        mov ebp, 0x55555555
        mov esp, 0x66666666
        mov dx, 0x60
        mov eax, 0x12345678
        in al, dx
        cmp eax, 0x123456ff
        jne .stop
        mov dx, 0x3f8
        mov al, 'a'
        out dx, al
        mov dx, 0x60
        mov eax, 0x12345678
        in ax, dx
        cmp eax, 0x1234ffff
        jne .stop
        in eax, dx
        cmp eax, 0xffffffff
        jne .stop
        mov dx, 0x3f8
        mov al, 'b'
        out dx, al
        mov dx, 0x3fb
        mov al, 0x83
        out dx, al
        mov dx, 0x3f8
        mov ax, 0x1234
        out dx, ax
        xor ax, ax
        in ax, dx
        cmp ax, 0x1234
        jne .stop
        mov dx, 0x3fb
        in al, dx
        cmp al, 0x83
        jne .stop
        mov al, 3
        out dx, al
        mov dx, 0x3f8
        mov al, 'c'
        out dx, al
        cmp ebx, 0x11111111
        jne .stop
        cmp ecx, 0x22222222
        jne .stop
        cmp edx, 0x3f8
        jne .stop
        cmp esi, 0x33333333
        jne .stop
        cmp edi, 0x44444444
        jne .stop
        cmp ebp, 0x55555555
        jne .stop
        cmp esp, 0x66666666
        jne .stop
        mov al, 'd'
        out dx, al
        .stop: hlt";
    // 16-bit code can't use r8 to r15, so the hypervisor sets and checks them.
    let source = serial_guest(guest);
    let (before, after) = ("    black rook reason = 0;\n", "    print(\"the guest stopped");
    assert!(source.contains(before) && source.contains(after));
    let source = source
        .replace(before, &format!("{before}
            white rook r = 6;
            perpetual (r < 14) {{
                REGISTERS[r] = 0x0123456789abcde0 + underpromote r to black rook;
                r = r + 1;
            }}"))
        .replace(after, &format!("
            r = 6;
            perpetual (r < 14) {{
                check (REGISTERS[r] != 0x0123456789abcde0 + underpromote r to black rook) {{
                    resign \"lost a register\";
                }}
                r = r + 1;
            }}
            {after}"))
        .replace("print_hex(get64(0x578))", "print(\"the end\")");
    let want = "AMD-V is on\nguest: abcd\nthe guest stopped: exit 0x78, hlt at the end, stop number 13\n";
    boot("guest_registers", &source, want);
}

#[test]
fn long_guest_lines_are_split() {
    let guest = "mov cx, 170\nmov dx, 0x3f8\nmov al, 'x'\n.again: out dx, al\nloop .again\nhlt";
    let (full, rest) = ("x".repeat(80), "x".repeat(10));
    let want = format!(
        "AMD-V is on\nguest: {full}\nguest: {full}\nguest: {rest}\n\
        the guest stopped: exit 0x78, hlt at 0xb, stop number 171\n"
    );
    boot("long_line", &serial_guest(guest), &want);
}

#[test]
fn logs_every_stop_when_asked() {
    let guest = "mov dx, 0x3f8\nmov al, 'x'\nout dx, al\nin ax, 0x60\nhlt";
    let source = serial_guest(guest).replace("LOG = false", "LOG = true");
    let want = "AMD-V is on\n  out 0x3f8, 0x78\n  in 0x60, 0xffff\nguest: x\n\
        the guest stopped: exit 0x78, hlt at 0x8, stop number 3\n";
    boot("log", &source, want);
}

#[test]
fn stops_a_guest_it_cannot_serve() {
    let want = "AMD-V is on\nthe guest stopped: exit 0x7b, unknown port instruction at 0x3, \
        stop number 1\n";
    boot("outs", &serial_guest("mov dx, 0x3f8\noutsb\nhlt"), want);
    let want = "AMD-V is on\nthe guest stopped: exit 0x7f, crashed at 0x0, stop number 1\n";
    boot("serial_crash", &serial_guest("ud2"), want);
}

const LOCKED_GUEST: &str = include_str!("../examples/17_locked_guest.pwny");
const LOCKED_PRINTED: &str = "AMD-V is on\nguest: I have a PC of my own.\n\
    guest: Now I will break out.\nthe guest stopped: exit 0x400, \
    outside its memory: 0xa00000 at 0x7c2a, stop number 46\n";

/// Lets the guest reach 32-bit addresses. `at(.label)` is where a label is for the guest.
const PROTECTED: &str = "
    lgdt [at(.table)]
    mov eax, cr0
    or al, 1
    mov cr0, eax
    mov ax, 8
    mov ds, ax
    jmp .ready
    .table: dw 15
    dd at(.segments)
    .segments: dq 0, 0x00cf92000000ffff
    .ready:";

fn locked_guest(code: &str) -> String {
    let code = code.replace("at(.", "(0x7c00 - .start + .");
    with_guest(LOCKED_GUEST, &code)
}

/// Boots the locked guest, and leaves out the last line's numbers of where and when.
fn locked(test: &str, source: &str, want: &str) {
    let tail = "    print(\" at \");";
    let cut = source.find(tail).unwrap();
    let source = format!("{}    print(\"\\n\");\n}}\n", &source[..cut]);
    boot(test, &source, &format!("AMD-V is on\n{want}\n"));
}

#[test]
fn guest_cannot_reach_the_hypervisor() {
    boot("locked_guest", LOCKED_GUEST, LOCKED_PRINTED);
}

#[test]
fn guest_cannot_reach_the_hypervisor_on_real_amd_v() {
    if real_amd_v() {
        boot_on(KVM, "locked_guest_kvm", LOCKED_GUEST, LOCKED_PRINTED);
    }
}

#[test]
fn guest_memory_ends_where_it_should() {
    for (name, attack, address) in [
        ("write_past", "mov byte [dword 0x200000], 1", "0x200000"),
        ("read_past", "mov al, [dword 0x200000]", "0x200000"),
        ("read_across", "mov eax, [dword 0x1ffffe]", "0x200000"),
        ("read_hypervisor", "mov eax, [dword 0x10000]\nmov eax, [dword 0x900000]", "0x900000"),
        ("read_top", "mov eax, [dword 0xfffffffc]", "0xfffffffc"),
    ] {
        let source = locked_guest(&format!("{PROTECTED}\n{attack}\nhlt"));
        let want = format!("the guest stopped: exit 0x400, outside its memory: {address}");
        locked(name, &source, &want);
    }
}

#[test]
fn guest_addresses_are_its_own() {
    // The same address is free memory for the hypervisor. Both write to it.
    let guest = "cmp dword [0x8000], 0\njne .stop\nmov dword [0x8000], 1337\nmov dx, 0x3f8\n\
        mov al, 'y'\nout dx, al\n.stop: hlt";
    let before = "    black rook reason = 0;\n";
    let after = "    print(\"the guest stopped";
    let source = locked_guest(guest)
        .replace(before, &format!("{before}
            queen<black bishop> ours = underpromote 0x8000 to queen<black bishop>;
            queen<black bishop> theirs = underpromote 0x1008000 to queen<black bishop>;
            *ours = 42;"))
        .replace(after, &format!("
            check (*ours != 42 || *theirs != 1337) {{ resign \"mixed up\"; }}
            {after}"));
    locked("own_addresses", &source, "guest: y\nthe guest stopped: exit 0x78, hlt");
}

#[test]
fn guest_cannot_use_amd_v_itself() {
    // Without the lock, `vmsave` would write to the hypervisor's program at 0x900000.
    let codes = ["vmsave", "vmload", "vmrun", "vmmcall", "stgi", "clgi",
        "db 0x0f, 0x01, 0xde", "db 0x0f, 0x01, 0xdf"]; // `skinit` and `invlpga`
    thread::scope(|scope| {
        for (i, code) in codes.into_iter().enumerate() {
            scope.spawn(move || {
                let source = locked_guest(&format!("{PROTECTED}\nmov eax, 0x900000\n{code}\nhlt"));
                locked(&format!("guest_amd_v_{i}"), &source, "the guest stopped: exit 0x7f, crashed");
            });
        }
    });
}

#[test]
fn guest_has_its_own_special_registers() {
    // Has handlers for errors 6 and 13 that print `u` and `g` and skip the instruction. It turns PAE
    // on (cr4) before 64-bit mode: in the other order, stopping the guest breaks the hypervisor in
    // QEMU's imitation of AMD-V, though not in the real one.
    let guest = "
        xor sp, sp
        mov word [6 * 4], at(.unknown)
        mov word [13 * 4], at(.refused)
        lidt [at(.interrupts)]
        mov eax, 0x20
        mov cr4, eax
        mov ecx, 0xc0000080
        rdmsr
        or eax, edx
        jnz .stop
        mov eax, 0x901
        wrmsr
        rdmsr
        cmp eax, 0x901
        jne .stop
        mov al, 'e'
        call .put
        mov ecx, 0xc0000080
        mov eax, 0x1000
        wrmsr
        mov ecx, 0xc0010117
        wrmsr
        rdmsr
        mov ecx, 0x1b
        rdmsr
        invd
        mov al, 'i'
        call .put
        ud2
        sti
        mov ecx, 1000000
        .wait: a32 loop .wait
        mov al, 's'
        call .put
        .stop: hlt
        .put: mov dx, 0x3f8
        out dx, al
        ret
        .unknown: push ax
        mov al, 'u'
        jmp .report
        .refused: push ax
        mov al, 'g'
        .report: push dx
        call .put
        pop dx
        pop ax
        mov bp, sp
        add word [bp], 2
        iret
        .interrupts: dw 0x3ff
        dd 0";
    let want = "guest: eggggius\nthe guest stopped: exit 0x78, hlt";
    // g: EFER with AMD-V, writing and reading VM_HSAVE_PA, and reading 0x1b
    locked("special_registers", &locked_guest(guest), want);
    if real_amd_v() {
        let want = "AMD-V is on\nguest: eggggius\nthe guest stopped: exit 0x78, hlt at 0x7c7c, stop number 17\n";
        boot_on(KVM, "special_registers_kvm", &locked_guest(guest), want);
    }
}

#[test]
fn says_when_there_is_no_nested_paging() {
    let line = 1 + LOCKED_GUEST.lines().position(|l| l.contains("rax: 0x8000000a")).unwrap() + 1;
    let want = format!("resigns at game.pwny:{line}: this processor has no nested paging\n");
    boot_on(&["-cpu", "max,-npt"], "no_nested_paging", LOCKED_GUEST, &want);
}

/// More than the BIOS can reach. The global variables that start with 0 come after it.
#[test]
fn loads_a_large_program() {
    boot("two_megabytes", include_str!("large.pwny"), "first last zeros\n");
}

/// Nearly as much as the boot sector can load
#[test]
fn loads_a_huge_program() {
    let mut source: String = (1..=31).map(|i| format!("book black rook[131072] A{i} = [{i}; 131072];\n")).collect();
    let sum: Vec<String> = (1..=31).map(|i| format!("A{i}[0] + A{i}[131071]")).collect();
    source += &format!("opening {{ check ({} == 992) {{ print(\"all of it\"); }} }}", sum.join(" + "));
    boot("huge", &source, "all of it");
}

#[test]
fn refuses_what_cannot_boot() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("refused");
    fs::create_dir_all(&dir).unwrap();
    let big: String = (0..32).map(|i| format!("book black rook[131072] A{i} = [1; 131072];\n")).collect();
    let big = big + "opening {}";
    for (source, message) in [
        (big.as_str(), "too big to boot"),
        ("play console() {} opening {}", "`console` has the wrong parameters"),
        ("play resigned() -> king { checkmate true; } opening {}", "`resigned` has the wrong"),
    ] {
        let file = dir.join("game.pwny");
        fs::write(&file, source).unwrap();
        let out =
            Command::new(env!("CARGO_BIN_EXE_pwnyc")).arg("--bare").arg(&file).output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success() && err.contains(message), "{err}");
    }
}

/// Hashes, ciphers and X25519 need the same number of instructions for every key. With `-icount`, that is what the clock shows.
/// Number 0 is a function that does depend on it, so the test shows that it would notice.
#[test]
fn time_says_nothing_about_keys() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/os/");
    let source = include_str!("crypto/steady.pwny").replace("../../os/", folder);
    let want: String = (1..=6).map(|what| format!("{what} always the same\n")).collect();
    let options = ["-cpu", "max", "-icount", "shift=0,sleep=off"];
    boot_on(&options, "steady", &source, &format!("0 depends on the key\n{want}"));
}
