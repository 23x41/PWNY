//! The Pwny compiler. `src/main.rs` is the command that uses it.

mod codegen;
mod diag;
mod ir;
mod lexer;
mod parser;
mod source;

pub use diag::{Diag, Severity, Span};
pub use source::Source;

use std::path::Path;

/// The assembly and any warnings, or all blunders in source order.
pub type Compiled = Result<(String, Vec<Diag>), Vec<Diag>>;

/// Compiles source text to assembly. `read` is called for each imported file. The `Source` that
/// comes back is needed to show messages, and has the paths of the programs that this one carries. The assembly includes
/// each as `program_NUMBER`, so they have to be compiled too.
///
/// Deeply nested source uses a lot of stack, so call this from a thread with `STACK_SIZE` bytes.
pub fn compile(
    path: &Path,
    text: &str,
    target: Target,
    read: &dyn Fn(&Path) -> Result<String, String>,
) -> (Source, Compiled) {
    let source::Loaded { source, tokens, blunders } = source::load(path, text, read);
    let result = compile_tokens(&source, tokens, blunders, target);
    (source, result)
}

fn compile_tokens(
    source: &Source,
    tokens: Vec<lexer::Token>,
    mut blunders: Vec<Diag>,
    target: Target,
) -> Compiled {
    let program = match parser::parse(tokens) {
        Ok(program) if blunders.is_empty() => program,
        Ok(_) => {
            blunders.sort_by_key(|d| d.span.start);
            return Err(blunders);
        }
        Err(more) => {
            // A bad token often confuses the rest of its line, so one message per line is enough.
            let line = |d: &Diag| source.text[..d.span.start].matches('\n').count();
            let bad_lines: Vec<usize> = blunders.iter().map(line).collect();
            blunders.extend(more.into_iter().filter(|d| !bad_lines.contains(&line(d))));
            blunders.sort_by_key(|d| d.span.start);
            return Err(blunders);
        }
    };
    let (module, mut warnings) = ir::lower(&program, source, target).map_err(|mut blunders| {
        blunders.sort_by_key(|d| d.span.start);
        blunders
    })?;
    warnings.sort_by_key(|d| d.span.start);
    Ok((codegen::generate(&module, target, source.programs.len()), warnings))
}

/// What the program will run on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Linux,
    /// A PC with no operating system. The assembly is a whole disk image, boot sector included.
    Bare,
    /// A task of PwnSlopSy. The assembly is a file for its `start_task`.
    Task,
}

/// Where a task's memory begins. The first 512 GiB belong to the system.
pub const TASK_START: u64 = 0x80_0000_0000;

/// The largest bare-metal program the boot sector can load, in bytes. It counts sectors in 16 bits, so one more would be too many.
pub const MAX_BARE_SIZE: u64 = (32 << 20) - 512;

pub const STACK_SIZE: usize = 256 << 20;
