//! Compiler messages, marked with chess annotations.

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
}

impl Diag {
    pub fn blunder(span: Span, message: impl Into<String>) -> Self {
        Diag { severity: Severity::Blunder, span, message: message.into(), hint: None }
    }

    pub fn dubious(span: Span, message: impl Into<String>) -> Self {
        Diag { severity: Severity::Dubious, ..Diag::blunder(span, message) }
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn render(&self, file: &str, source: &str) -> String {
        let line_start = source[..self.span.start].rfind('\n').map_or(0, |i| i + 1);
        let line_no = source[..line_start].matches('\n').count() + 1;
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
        let gutter = " ".repeat(line_no.to_string().len());
        let mut out = format!(
            "{label}: {}\n{gutter}--> {file}:{line_no}:{column}\n{line_no} | {line}\n{gutter} | {pad}{}\n",
            self.message,
            "^".repeat(width)
        );
        if let Some(hint) = &self.hint {
            out.push_str(&format!("{gutter} ! {hint}\n"));
        }
        out
    }
}
