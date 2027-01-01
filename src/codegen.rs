//! Endgame: intermediate form to x86-64 assembly in NASM syntax, for Linux or for a bare PC.
//!
//! Callers push arguments right to left and remove them afterwards; results come back in `rax`.

use crate::ir::{Func, Global, Inst, Module, Operand};
use crate::parser::Type;
use crate::Target;
use std::fmt::Write;

/// Writes to a Linux file, and resigning on Linux.
const LINUX_RUNTIME: &str = "
; write rdx bytes at rsi to file rdi
rt_write:
    test rdx, rdx
    jz .done
    mov eax, 1 ; write
    syscall
    cmp rax, -4 ; interrupted: try again
    je rt_write
    test rax, rax
    jle .done
    add rsi, rax
    sub rdx, rax
    jmp rt_write
.done:
    ret

; print the message at rsi, rdx bytes long, to stderr and exit with 1
rt_resign:
    mov edi, 2
    call rt_write
    mov edi, 1
    mov eax, 60 ; exit
    syscall

";

/// Printing numbers and strings, the same everywhere.
const PRINTING: &str = "
; print the zero-terminated string at rsi
rt_print_at:
    xor edx, edx
.next:
    cmp byte [rsi + rdx], 0
    je .write
    inc rdx
    jmp .next
.write:
    mov edi, 1
    jmp rt_write

; print rax as a signed number
rt_print_int:
    sub rsp, 24
    lea rsi, [rsp + 24]
    mov r8, rax
    mov ecx, 10
    test rax, rax
    jns .digit
    neg rax
.digit:
    xor edx, edx
    div rcx
    add dl, '0'
    dec rsi
    mov [rsi], dl
    test rax, rax
    jnz .digit
    test r8, r8
    jns .write
    dec rsi
    mov byte [rsi], '-'
.write:
    lea rdx, [rsp + 24]
    sub rdx, rsi
    mov edi, 1
    call rt_write
    add rsp, 24
    ret
";

/// Printing without an operating system. `rt_put` sends one byte, in `rax`, and may change any
/// register except `rbp` and `rsp`.
const BARE_RUNTIME: &str = "
; write rdx bytes at rsi
rt_write:
    test rdx, rdx
    jz .done
    movzx eax, byte [rsi]
    push rsi
    push rdx
    call rt_put
    pop rdx
    pop rsi
    inc rsi
    dec rdx
    jmp rt_write
.done:
    ret

; print the message at rsi, rdx bytes long
rt_resign:
    ; if printing the message itself resigns, leave out the second one
    cmp byte [rt_resigning], 0
    jne rt_resigned
    mov byte [rt_resigning], 1
    call rt_write
    mov byte [rt_resigning], 0
    jmp rt_resigned
rt_halt:
    cli
    hlt
    jmp rt_halt
rt_resigning: db 0
";

/// The same for a task of PwnSlopSy, with its system calls: 0 ends the task, and 1 shows text.
const TASK_RUNTIME: &str = "
; write rdx bytes at rsi
rt_write:
    test rdx, rdx
    jz .done
    mov rdi, rsi
    mov rsi, rdx
.more:
    mov eax, 1
    int 48 ; gives back how many it took
    add rdi, rax
    sub rsi, rax
    jnz .more
.done:
    ret

; print the message at rsi, rdx bytes long, and end
rt_resign:
    call rt_write
    mov edi, 1
    jmp rt_end
rt_halt:
    xor edi, edi
rt_end:
    xor eax, eax
    int 48
";

/// A task's file starts with this. Then come the code and what never changes, and on pages of their own the variables.
const TASK_HEADER: &str = "
section .text start=0 vstart=TASK_START
header:
    db 'PWNYTASK'
    dq _start
    dq data_start - header
    dq image_end - header
    dq zeros_end - header
";

const PUT_CONSOLE: &str = "
rt_put:
    push rax
    call fn_console
    add rsp, 8
    ret
";

const PUT_SERIAL: &str = "
; send al to the first serial port
rt_put:
    mov ecx, eax
    mov edx, 0x3fd
.wait:
    in al, dx
    test al, 0x20 ; ready for another byte?
    jz .wait
    mov edx, 0x3f8
    mov eax, ecx
    out dx, al
    ret
";

/// The first sector of the disk. The BIOS loads it at 0x7c00 in 16-bit mode. It loads the rest of
/// the program at 0x900000, maps the first 4 GiB of memory, switches to 64-bit mode and jumps in.
const BOOT_SECTOR: &str = "
section .boot start=0 vstart=0x7c00
bits 16
    jmp short boot
    times 62 - ($ - $$) db 0 ; some BIOSes write disk details here
boot:
    cli
    xor ax, ax
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov sp, 0x7c00
    jmp 0:.load
.load:
    cld
    sti
    in al, 0x92 ; make memory above 1 MiB reachable
    or al, 2
    and al, 0xfe
    out 0x92, al
    mov cx, (program_end - _start + 511) / 512
.read:
    mov ax, 64 ; sectors at a time
    cmp cx, ax
    jae .sized
    mov ax, cx
.sized:
    mov [.count], ax
    pusha
    mov si, .packet
    mov ah, 0x42 ; read from the disk we started from, still in dl
    int 0x13
    popa
    jc .failed
    ; The BIOS only reaches the first MiB, so each piece is copied up from 0x10000. In 32-bit mode, segments
    ; are set to all 4 GiB, and they stay that large after the switch back until the BIOS changes them.
    cli
    push cx
    lgdt [.gdt_size]
    mov eax, cr0
    inc ax
    mov cr0, eax
    mov bx, 16
    mov ds, bx
    mov es, bx
    dec ax
    mov cr0, eax
    xor bx, bx
    mov ds, bx
    mov es, bx
    mov esi, 0x10000
    mov edi, [.to]
    mov ecx, 64 * 512 / 4
    a32 rep movsd
    mov [.to], edi
    pop cx
    sti
    mov ax, [.count]
    add [.sector], ax
    sub cx, ax
    jnz .read

    mov ax, 3 ; 80x25 text screen
    int 0x10
    cli

    ; page tables from 0x1000 to 0x7000: 4 GiB in 2 MiB pages, each address mapped to itself
    xor eax, eax
    mov di, 0x1000
    mov cx, 0x6000 / 4
    rep stosd
    mov word [0x1000], 0x2003
    mov word [0x2000], 0x3003
    mov word [0x2008], 0x4003
    mov word [0x2010], 0x5003
    mov word [0x2018], 0x6003
    mov di, 0x3000
    mov eax, 0x83
    mov cx, 2048
.page:
    mov [di], eax
    add eax, 0x200000
    add di, 8
    loop .page

    mov eax, 0x20 ; 64-bit page tables
    mov cr4, eax
    mov eax, 0x1000
    mov cr3, eax
    mov ecx, 0xc0000080
    rdmsr
    or eax, 0x100 ; 64-bit mode
    wrmsr
    mov eax, cr0
    or eax, 0x80000001 ; paging and protection
    mov cr0, eax
    jmp 8:.long_mode

.failed:
    mov si, .message
.letter:
    lodsb
    test al, al
    jz .stop
    mov ah, 0x0e
    xor bx, bx
    int 0x10
    jmp .letter
.stop:
    hlt
    jmp .stop
.message: db 'disk error', 0

bits 64
.long_mode:
    mov eax, 16
    mov ds, eax
    mov es, eax
    mov ss, eax
    mov esp, 0x900000 ; the stack grows down from 9 MiB to 1 MiB
    mov eax, _start
    jmp rax

    align 8
.packet:
    dw 16
.count: dw 0
    dw 0
    dw 0x1000
.sector: dq 1
.to: dd 0x900000
.gdt:
    dq 0
    dq 0x00af9a000000ffff ; code
    dq 0x00cf92000000ffff ; data
.gdt_size:
    dw 23
    dd .gdt
    times 510 - ($ - $$) db 0
    dw 0xaa55

section .text start=512 vstart=0x900000
";

/// `programs` is how many others this one carries.
pub fn generate(module: &Module, target: Target, programs: usize) -> String {
    let mut asm = match target {
        Target::Linux => String::from("section .text\nglobal _start\n"),
        Target::Bare => String::from(BOOT_SECTOR),
        Target::Task => TASK_HEADER.replace("TASK_START", &format!("{:#x}", crate::TASK_START)),
    };
    asm.push_str("bits 64\ndefault rel\n");
    // The opening comes first, so a bare-metal program starts at its first byte.
    for function in module.functions.iter().rev() {
        Generator { asm: &mut asm, function, target, divisions: 0 }.function();
    }
    match target {
        Target::Linux => {
            asm.push_str(LINUX_RUNTIME);
            asm.push_str(PRINTING);
            asm.push_str("\nsection .rodata\n");
        }
        Target::Task => {
            asm.push_str(TASK_RUNTIME);
            asm.push_str(PRINTING);
        }
        Target::Bare => {
            asm.push_str(BARE_RUNTIME);
            let has = |name| module.functions.iter().any(|f| f.name.as_deref() == Some(name));
            asm.push_str(if has("console") { PUT_CONSOLE } else { PUT_SERIAL });
            // What comes after the message of `resign`: the program's own function, or the end.
            asm.push_str("rt_resigned:\n");
            if has("resigned") {
                asm.push_str("    call fn_resigned\n");
            }
            asm.push_str("    jmp rt_halt\n");
            asm.push_str(PRINTING);
            asm.push('\n');
        }
    }
    for (id, bytes) in module.strings.iter().enumerate() {
        let _ = writeln!(asm, "str_{id}:");
        write_bytes(&mut asm, bytes);
        let _ = writeln!(asm, "str_{id}_len equ $ - str_{id}\n    db 0");
    }
    for (id, bytes) in module.data.iter().enumerate() {
        let _ = writeln!(asm, "    align 8, db 0\ndata_{id}:");
        write_bytes(&mut asm, bytes);
    }
    for id in 0..programs {
        let _ = writeln!(asm, "    align 8, db 0\nprogram_{id}: incbin \"program_{id}\"");
    }
    if target == Target::Linux && !module.globals.is_empty() {
        asm.push_str("\nsection .data\n");
    }
    if target == Target::Task {
        asm.push_str("    align 4096, db 0\ndata_start:\n");
    }
    let empty = |g: &Global| matches!(g, Global::Bytes(b) if b.iter().all(|b| *b == 0));
    for (id, global) in module.globals.iter().enumerate().filter(|(_, g)| !empty(g)) {
        let _ = writeln!(asm, "    align 8, db 0\nglobal_{id}:");
        match global {
            Global::Bytes(bytes) => write_bytes(&mut asm, bytes),
            Global::Text(text) => {
                let _ = writeln!(asm, "    dq str_{text}");
            }
        }
    }
    let mut zeros = String::new();
    for (id, global) in module.globals.iter().enumerate().filter(|(_, g)| empty(g)) {
        if let Global::Bytes(bytes) = global {
            let _ = writeln!(zeros, "    alignb 8\nglobal_{id}: resb {}", bytes.len());
        }
    }
    if target == Target::Linux && !zeros.is_empty() {
        let _ = writeln!(asm, "\nsection .bss\n{zeros}");
    }
    asm.push_str(match target {
        Target::Linux => "\nsection .note.GNU-stack noalloc noexec nowrite progbits\n",
        Target::Task => "image_end:\n",
        Target::Bare => "program_end:\n    times (512 - ($ - $$) % 512) % 512 db 0\nimage_end:\n",
    });
    if target != Target::Linux {
        // Not in the image: a bare program clears this memory when it starts, and a task gets it empty.
        let _ = writeln!(asm, "absolute image_end\nzeros:\n{zeros}zeros_end:");
    }
    asm
}

fn write_bytes(asm: &mut String, bytes: &[u8]) {
    // Eight at a time where possible, since nasm needs seconds for a list of a million.
    let eights = bytes.chunks_exact(8);
    let rest = eights.remainder();
    // The same number many times is only one line.
    let mut numbers = eights.map(|chunk| u64::from_le_bytes(chunk.try_into().unwrap())).peekable();
    while let Some(number) = numbers.next() {
        let mut times = 1;
        while numbers.next_if_eq(&number).is_some() {
            times += 1;
        }
        let _ = match times {
            1 => writeln!(asm, "    dq {number:#x}"),
            _ => writeln!(asm, "    times {times} dq {number:#x}"),
        };
    }
    for chunk in rest.chunks(16) {
        let list: Vec<String> = chunk.iter().map(u8::to_string).collect();
        let _ = writeln!(asm, "    db {}", list.join(", "));
    }
}

struct Generator<'a> {
    asm: &'a mut String,
    function: &'a Func,
    target: Target,
    divisions: usize,
}

impl Generator<'_> {
    fn line(&mut self, text: impl AsRef<str>) {
        self.asm.push_str("    ");
        self.asm.push_str(text.as_ref());
        self.asm.push('\n');
    }

    fn address(&self, slot: usize) -> String {
        let params = self.function.params;
        if slot < params {
            // Above the saved rbp and the return address.
            format!("[rbp + {}]", 16 + 8 * slot)
        } else {
            format!("[rbp - {}]", 8 * (slot - params + 1))
        }
    }

    fn load(&mut self, register: &str, operand: Operand) {
        match operand {
            Operand::Const(value) => self.line(format!("mov {register}, {value}")),
            Operand::Slot(slot) => self.line(format!("mov {register}, {}", self.address(slot))),
        }
    }

    fn store(&mut self, slot: usize) {
        self.line(format!("mov {}, rax", self.address(slot)));
    }

    fn function(&mut self) {
        match &self.function.name {
            Some(name) => {
                let _ = writeln!(self.asm, "\nfn_{name}:");
                self.line("push rbp");
            }
            None => {
                self.asm.push_str("\n_start:\n");
                if self.target == Target::Bare {
                    self.line("mov edi, zeros");
                    self.line("mov ecx, zeros_end - zeros");
                    self.line("xor eax, eax");
                    self.line("rep stosb");
                }
            }
        }
        self.line("mov rbp, rsp");
        let locals = self.function.slots - self.function.params;
        if locals > 0 {
            self.line(format!("sub rsp, {}", 8 * locals));
        }
        for inst in &self.function.code {
            self.inst(inst);
        }
    }

    fn inst(&mut self, inst: &Inst) {
        match inst {
            Inst::Copy { dst, src } => {
                self.load("rax", *src);
                self.store(*dst);
            }
            Inst::Binary { op, ty, dst, a, b } => {
                self.load("rax", *a);
                self.load("rcx", *b);
                self.binary(op, ty);
                self.store(*dst);
            }
            Inst::Truncate { ty, dst, src } => {
                self.load("rax", *src);
                self.extend(ty);
                self.store(*dst);
            }
            Inst::Squares { op, dst, board } => {
                self.load("rax", *board);
                self.line(if *op == "count" { "popcnt rax, rax" } else { "bsf rax, rax" });
                self.store(*dst);
            }
            Inst::Address { dst, slot } => {
                self.line(format!("lea rax, {}", self.address(*slot)));
                self.store(*dst);
            }
            Inst::StringAddress { dst, id } => {
                self.line(format!("lea rax, [str_{id}]"));
                self.store(*dst);
            }
            Inst::ProgramAddress { dst, id } => {
                self.line(format!("lea rax, [program_{id}]"));
                self.store(*dst);
            }
            Inst::DataAddress { dst, id } => {
                self.line(format!("lea rax, [data_{id}]"));
                self.store(*dst);
            }
            Inst::GlobalAddress { dst, id } => {
                self.line(format!("lea rax, [global_{id}]"));
                self.store(*dst);
            }
            Inst::Asm { code, file, line, inputs, ty, dst } => {
                for (register, value) in inputs {
                    self.load(register, *value);
                }
                // Makes nasm report mistakes in this code at its place in the Pwny source.
                let file = file.replace(char::is_control, "?");
                let _ = writeln!(self.asm, "%line {line}+0 {file}\n{code}");
                self.extend(ty);
                self.store(*dst);
            }
            Inst::Load { ty, dst, address, offset } => {
                self.load("rcx", *address);
                self.line(match width(ty) {
                    (8, true) => format!("movsx rax, byte [rcx + {offset}]"),
                    (8, false) => format!("movzx eax, byte [rcx + {offset}]"),
                    (16, true) => format!("movsx rax, word [rcx + {offset}]"),
                    (16, false) => format!("movzx eax, word [rcx + {offset}]"),
                    (32, true) => format!("movsxd rax, dword [rcx + {offset}]"),
                    (32, false) => format!("mov eax, [rcx + {offset}]"),
                    _ => format!("mov rax, [rcx + {offset}]"),
                });
                self.store(*dst);
            }
            Inst::Store { ty, address, offset, src } => {
                self.load("rcx", *address);
                self.load("rax", *src);
                let register = match width(ty).0 {
                    8 => "al",
                    16 => "ax",
                    32 => "eax",
                    _ => "rax",
                };
                self.line(format!("mov [rcx + {offset}], {register}"));
            }
            Inst::CopyMemory { dst, src, bytes } => {
                self.load("rdi", *dst);
                self.load("rsi", *src);
                self.line(format!("mov ecx, {bytes}"));
                self.line("rep movsb");
            }
            Inst::Label(label) => {
                let _ = writeln!(self.asm, ".L{label}:");
            }
            Inst::Jump(label) => self.line(format!("jmp .L{label}")),
            Inst::JumpIfFalse(cond, label) => {
                self.load("rax", *cond);
                self.line("test rax, rax");
                self.line(format!("jz .L{label}"));
            }
            Inst::Call { function, args, dst } => {
                for arg in args.iter().rev() {
                    self.load("rax", *arg);
                    self.line("push rax");
                }
                self.line(format!("call fn_{function}"));
                if !args.is_empty() {
                    self.line(format!("add rsp, {}", 8 * args.len()));
                }
                self.store(*dst);
            }
            Inst::Print(id) => {
                self.message(*id);
                self.line("mov edi, 1");
                self.line("call rt_write");
            }
            Inst::PrintInt(value) => {
                self.load("rax", *value);
                self.line("call rt_print_int");
            }
            Inst::PrintAt(address) => {
                self.load("rsi", *address);
                self.line("call rt_print_at");
            }
            Inst::Return(value) => {
                self.load("rax", *value);
                self.line("leave");
                self.line("ret");
            }
            Inst::Exit(_) if self.target != Target::Linux => self.line("jmp rt_halt"),
            Inst::Exit(status) => {
                self.load("rdi", *status);
                self.line("mov eax, 60 ; exit");
                self.line("syscall");
            }
            Inst::Resign(id) => {
                self.message(*id);
                self.line("jmp rt_resign");
            }
        }
    }

    fn message(&mut self, id: usize) {
        self.line(format!("lea rsi, [str_{id}]"));
        self.line(format!("mov edx, str_{id}_len"));
    }

    /// Computes `rax op rcx` into `rax`.
    fn binary(&mut self, op: &str, ty: &Type) {
        let (bits, signed) = width(ty);
        if op == "in" {
            self.line("bt rcx, rax");
            self.line("setc al");
            self.line("movzx eax, al");
            return;
        }
        let condition = match (op, signed) {
            ("==", _) => "e",
            ("!=", _) => "ne",
            ("<", true) => "l",
            ("<=", true) => "le",
            (">", true) => "g",
            (">=", true) => "ge",
            ("<", false) => "b",
            ("<=", false) => "be",
            (">", false) => "a",
            (">=", false) => "ae",
            _ => return self.math(op, ty, signed, bits),
        };
        self.line("cmp rax, rcx");
        self.line(format!("set{condition} al"));
        self.line("movzx eax, al");
    }

    fn math(&mut self, op: &str, ty: &Type, signed: bool, bits: u32) {
        match op {
            "+" => self.line("add rax, rcx"),
            "-" => self.line("sub rax, rcx"),
            "*" => self.line("imul rax, rcx"),
            "&" => self.line("and rax, rcx"),
            "|" => self.line("or rax, rcx"),
            "^" => self.line("xor rax, rcx"),
            "<<" | ">>" => {
                self.line(format!("and ecx, {}", bits - 1));
                self.line(match (op, signed) {
                    ("<<", _) => "shl rax, cl",
                    (_, true) => "sar rax, cl",
                    (_, false) => "shr rax, cl",
                });
            }
            "/" | "%" => self.divide(op == "/", signed),
            _ => unreachable!("unknown operator {op}"),
        }
        self.extend(ty);
    }

    /// The divisor is known not to be zero.
    fn divide(&mut self, quotient: bool, signed: bool) {
        if signed {
            // The CPU faults on the lowest number divided by -1, so handle -1 separately.
            let id = self.divisions;
            self.divisions += 1;
            self.line("cmp rcx, -1");
            self.line(format!("jne .D{id}"));
            self.line(if quotient { "neg rax" } else { "xor eax, eax" });
            self.line(format!("jmp .E{id}"));
            let _ = writeln!(self.asm, ".D{id}:");
            self.line("cqo");
            self.line("idiv rcx");
            if !quotient {
                self.line("mov rax, rdx");
            }
            let _ = writeln!(self.asm, ".E{id}:");
        } else {
            self.line("xor edx, edx");
            self.line("div rcx");
            if !quotient {
                self.line("mov rax, rdx");
            }
        }
    }

    /// Wraps `rax` to the width of `ty`, then extends it back to 64 bits.
    fn extend(&mut self, ty: &Type) {
        match width(ty) {
            (8, true) => self.line("movsx rax, al"),
            (8, false) => self.line("movzx eax, al"),
            (16, true) => self.line("movsx rax, ax"),
            (16, false) => self.line("movzx eax, ax"),
            (32, true) => self.line("movsxd rax, eax"),
            (32, false) => self.line("mov eax, eax"),
            _ => {}
        }
    }
}

/// How many bits of a one-slot value are stored in memory, and whether it is signed.
fn width(ty: &Type) -> (u32, bool) {
    match ty {
        Type::Int { signed, bits } => (*bits, *signed),
        Type::King => (8, false),
        _ => (64, false),
    }
}
