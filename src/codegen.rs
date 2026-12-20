//! Endgame: intermediate form to x86-64 Linux assembly in NASM syntax.

use crate::ir::Inst;

pub fn generate(code: &[Inst]) -> String {
    let mut asm = String::from("bits 64\ndefault rel\n\nsection .text\nglobal _start\n_start:\n");
    for inst in code {
        match inst {
            Inst::Exit(status) => {
                asm.push_str(&format!("    mov edi, {status}\n    mov eax, 60 ; exit\n    syscall\n"));
            }
        }
    }
    asm
}
