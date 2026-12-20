//! Endgame: intermediate form to x86-64 Linux assembly in NASM syntax.
//!
//! Callers push arguments right to left and remove them afterwards; results come back in `rax`.

use crate::ir::{Func, Inst, Module, Operand};
use crate::parser::Type;
use std::fmt::Write;

/// Support code for printing and resigning.
const RUNTIME: &str = "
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

; print the message at rsi, rdx bytes long, to stderr and exit with 1
rt_resign:
    mov edi, 2
    call rt_write
    mov edi, 1
    mov eax, 60 ; exit
    syscall
";

pub fn generate(module: &Module) -> String {
    let mut asm = String::from("bits 64\ndefault rel\n\nsection .text\nglobal _start\n");
    for function in &module.functions {
        Generator { asm: &mut asm, function, divisions: 0 }.function();
    }
    asm.push_str(RUNTIME);
    asm.push_str("\nsection .rodata\n");
    for (id, bytes) in module.strings.iter().enumerate() {
        let _ = writeln!(asm, "str_{id}:");
        for chunk in bytes.chunks(16) {
            let list: Vec<String> = chunk.iter().map(u8::to_string).collect();
            let _ = writeln!(asm, "    db {}", list.join(", "));
        }
        let _ = writeln!(asm, "str_{id}_len equ $ - str_{id}\n    db 0");
    }
    asm.push_str("\nsection .note.GNU-stack noalloc noexec nowrite progbits\n");
    asm
}

struct Generator<'a> {
    asm: &'a mut String,
    function: &'a Func,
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
            None => self.asm.push_str("\n_start:\n"),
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
