//! Compiler messages, marked with chess annotations.

use crate::source::Source;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Blunder,
    Dubious,
}

#[derive(Clone, Debug)]
pub struct Diag {
    pub severity: Severity,
    pub span: Span,
    pub message: String,
    pub hint: Option<String>,
    /// Another place in the source that helps explain this, and what is there.
    pub see: Option<(Span, &'static str)>,
}

impl Diag {
    pub fn blunder(span: Span, message: impl Into<String>) -> Self {
        Diag { severity: Severity::Blunder, span, message: message.into(), hint: None, see: None }
    }

    pub fn dubious(span: Span, message: impl Into<String>) -> Self {
        Diag { severity: Severity::Dubious, ..Diag::blunder(span, message) }
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn see(mut self, span: Span, what: &'static str) -> Self {
        self.see = Some((span, what));
        self
    }

    pub fn render(&self, source: &Source, color: bool) -> String {
        let (file, line_no) = source.path_and_line(self.span.start);
        let (all, source) = (source, source.text.as_str());
        let line_start = source[..self.span.start].rfind('\n').map_or(0, |i| i + 1);
        let line = source[line_start..].lines().next().unwrap_or("");
        let before = &source[line_start..self.span.start];
        let column = before.chars().count() + 1;
        let end = self.span.end.min(line_start + line.len()).max(self.span.start);
        let width = source[self.span.start..end].chars().count().max(1);
        // Keep tabs so the marker lines up however wide the terminal draws them.
        let pad: String = before.chars().map(|c| if c == '\t' { '\t' } else { ' ' }).collect();
        let label = match self.severity {
            Severity::Blunder => "?? blunder",
            Severity::Dubious => "?! dubious",
        };
        let (paint, reset) = match (color, self.severity) {
            (false, _) => ("", ""),
            (true, Severity::Blunder) => ("\x1b[1;31m", "\x1b[0m"),
            (true, Severity::Dubious) => ("\x1b[1;33m", "\x1b[0m"),
        };
        let gutter = " ".repeat(line_no.to_string().len());
        let mut out = format!(
            "{paint}{label}{reset}: {}\n{gutter}--> {file}:{line_no}:{column}\n{line_no} | {line}\n{gutter} | {pad}{paint}{}{reset}\n",
            self.message,
            "^".repeat(width)
        );
        if let Some((span, what)) = self.see {
            let (other, line) = all.path_and_line(span.start);
            let place = if other == file { String::new() } else { format!(" of {other}") };
            out.push_str(&format!("{gutter} ! {what} on line {line}{place}\n"));
        }
        if let Some(hint) = &self.hint {
            out.push_str(&format!("{gutter} ! {hint}\n"));
        }
        out
    }
}

/// The Pwny spelling of a word from another language.
pub fn translate(word: &str) -> Option<&'static str> {
    Some(match word {
        "if" => "check",
        "elif" | "elsif" | "elseif" => "else check",
        "while" | "for" | "loop" => "perpetual",
        "return" => "checkmate",
        "break" => "draw",
        "continue" => "tempo",
        "fn" | "func" | "function" | "def" => "play",
        "main" => "opening",
        "struct" | "class" => "piece",
        "const" | "constexpr" | "final" => "book",
        "null" | "NULL" | "nullptr" | "nil" | "None" => "vacant",
        "swap" => "castle",
        "panic" | "abort" => "resign",
        "bool" | "boolean" => "king",
        "char" | "byte" | "u8" => "black pawn",
        "int" | "i32" => "white bishop",
        "long" | "i64" => "white rook",
        "u64" => "black rook",
        "println" | "printf" | "puts" => "print",
        _ => return None,
    })
}

pub fn translation_hint(word: &str) -> Option<String> {
    translate(word).map(|pwny| format!("in Pwny this is `{pwny}`"))
}
