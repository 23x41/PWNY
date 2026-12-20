//! The Pwny compiler. `src/main.rs` is the command that uses it.

mod codegen;
mod diag;
mod ir;
mod lexer;
mod parser;

pub use diag::{Diag, Severity, Span};

/// Compiles source text to assembly, also returning any warnings. If there are blunders, returns
/// all of them in source order instead.
///
/// `file` is the name programs mention when they resign. Deeply nested source uses a lot of stack,
/// so call this from a thread with `STACK_SIZE` bytes.
pub fn compile(file: &str, source: &str) -> Result<(String, Vec<Diag>), Vec<Diag>> {
    let (tokens, mut blunders) = lexer::lex(source);
    let program = match parser::parse(tokens) {
        Ok(program) if blunders.is_empty() => program,
        Ok(_) => return Err(blunders),
        Err(more) => {
            // A bad token often confuses the rest of its line, so one message per line is enough.
            let line = |d: &Diag| source[..d.span.start].matches('\n').count();
            let bad_lines: Vec<usize> = blunders.iter().map(line).collect();
            blunders.extend(more.into_iter().filter(|d| !bad_lines.contains(&line(d))));
            blunders.sort_by_key(|d| d.span.start);
            return Err(blunders);
        }
    };
    let (module, mut warnings) = ir::lower(&program, file, source).map_err(|mut blunders| {
        blunders.sort_by_key(|d| d.span.start);
        blunders
    })?;
    warnings.sort_by_key(|d| d.span.start);
    Ok((codegen::generate(&module), warnings))
}

pub const STACK_SIZE: usize = 256 << 20;
