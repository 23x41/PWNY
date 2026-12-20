//! Middlegame: check the syntax tree and lower it to a simple intermediate form.

use crate::diag::Diag;
use crate::parser::{Expr, Program, Stmt};

#[derive(Debug, PartialEq, Eq)]
pub enum Inst {
    /// End the program with this status.
    Exit(i32),
}

/// Returns the instructions, always ending in `Exit`, plus any warnings.
pub fn lower(program: &Program) -> Result<(Vec<Inst>, Vec<Diag>), Diag> {
    let mut code = Vec::new();
    let mut warnings = Vec::new();
    for stmt in &program.opening {
        let Stmt::Checkmate { value, span } = stmt;
        let Expr::Int { value, span: value_span } = value;
        let status = i32::try_from(*value).map_err(|_| {
            Diag::blunder(*value_span, format!("{value} does not fit in a `white bishop`"))
                .hint(format!("the largest value is {}", i32::MAX))
        })?;
        // Unreachable statements are still checked, but not compiled.
        if !code.is_empty() {
            if warnings.iter().all(|w: &Diag| !w.message.starts_with("this never runs")) {
                warnings.push(Diag::dubious(*span, "this never runs: the game already ended"));
            }
            continue;
        }
        if status > 255 {
            warnings.push(Diag::dubious(
                *value_span,
                format!("Linux keeps only 8 bits, so the exit status will be {}", status & 255),
            ));
        }
        code.push(Inst::Exit(status));
    }
    if code.is_empty() {
        code.push(Inst::Exit(0));
    }
    Ok((code, warnings))
}
