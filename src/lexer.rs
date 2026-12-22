//! Opening, part one: source text to tokens.

use crate::diag::{Diag, Span};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tok {
    Ident(String),
    Int(u64),
    Str(Vec<u8>),
    Letter(u8),
    /// Another program, by its index in `Source::programs`. Only `source.rs` makes these.
    Program(usize),
    Punct(&'static str),
    Eof,
}

impl Tok {
    pub fn describe(&self) -> String {
        match self {
            Tok::Ident(name) => format!("`{name}`"),
            Tok::Int(value) => format!("`{value}`"),
            Tok::Str(_) => "a string".into(),
            Tok::Letter(_) => "a letter".into(),
            Tok::Program(_) => "a program".into(),
            Tok::Punct(text) => format!("`{text}`"),
            Tok::Eof => "the end of the file".into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Token {
    pub tok: Tok,
    pub span: Span,
}

/// Longer symbols come first so that `<=` is not read as `<` then `=`.
const PUNCT: &[&str] = &[
    "->", "&&", "||", "==", "!=", "<=", ">=", "<<", ">>", "{", "}", "(", ")", ";", ",", "=", "<",
    ">", "+", "[", "]", ".", ":", "-", "*", "/", "%", "&", "|", "^", "~", "!",
];

/// Always returns usable tokens, along with any blunders found on the way.
pub fn lex(source: &str) -> (Vec<Token>, Vec<Diag>) {
    let (mut tokens, mut blunders) = (Vec::new(), Vec::new());
    let mut pos = 0;
    while let Some(c) = source[pos..].chars().next() {
        let start = pos;
        let rest = &source[start..];
        if c.is_whitespace() {
            pos += c.len_utf8();
            continue;
        }
        if rest.starts_with("//") {
            pos += rest.find('\n').unwrap_or(rest.len());
            continue;
        }
        let tok = if c.is_ascii_alphanumeric() || c == '_' {
            let len = rest
                .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .unwrap_or(rest.len());
            pos += len;
            let word = &rest[..len];
            if c.is_ascii_digit() {
                let value = integer(word, Span { start, end: pos });
                Tok::Int(value.unwrap_or_else(|diag| {
                    blunders.push(diag);
                    0
                }))
            } else {
                Tok::Ident(word.to_string())
            }
        } else if c == '"' {
            let (bytes, len) = string(rest, start, &mut blunders);
            pos += len;
            Tok::Str(bytes)
        } else if c == '\'' {
            // 'a' or '\n'
            let mut chars = rest.chars().skip(1);
            let (value, len) = match chars.next() {
                Some('\\') => (chars.next().and_then(escape), 4),
                Some(c) if c.is_ascii() && !c.is_ascii_control() && c != '\'' => (Some(c as u8), 3),
                _ => (None, 1),
            };
            match value {
                Some(value) if rest.as_bytes().get(len - 1) == Some(&b'\'') => {
                    pos += len;
                    Tok::Letter(value)
                }
                _ => {
                    pos += 1;
                    blunders.push(
                        Diag::blunder(Span { start, end: pos }, "this is not a letter")
                            .hint("write one plain character between two `'`, like 'a' or '\\n'"),
                    );
                    continue;
                }
            }
        } else if let Some(punct) = PUNCT.iter().find(|p| rest.starts_with(**p)) {
            pos += punct.len();
            Tok::Punct(punct)
        } else {
            // Report a run of symbols or foreign letters once.
            let len = rest
                .find(|c: char| c.is_ascii() || c.is_whitespace())
                .map_or(rest.len(), |len| len.max(c.len_utf8()));
            pos += len;
            let message = format!("`{}` is not part of Pwny", &rest[..len]);
            blunders.push(Diag::blunder(Span { start, end: pos }, message));
            continue;
        };
        tokens.push(Token { tok, span: Span { start, end: pos } });
    }
    tokens.push(Token { tok: Tok::Eof, span: Span { start: pos, end: pos } });
    (tokens, blunders)
}

/// Reads the string literal that `text` starts with. Returns its bytes and its length in the source.
fn string(text: &str, start: usize, blunders: &mut Vec<Diag>) -> (Vec<u8>, usize) {
    let mut bytes = Vec::new();
    let mut chars = text.char_indices().skip(1);
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return (bytes, i + 1),
            '\n' => break,
            '\\' => {
                let Some((j, escape)) = chars.next() else { break };
                match self::escape(escape) {
                    Some(byte) => bytes.push(byte),
                    None => {
                        let span = Span { start: start + i, end: start + j + escape.len_utf8() };
                        blunders.push(
                            Diag::blunder(span, "unknown escape in string")
                                .hint("the escapes are \\n \\t \\\\ \\\" \\' \\0"),
                        );
                    }
                }
            }
            _ => bytes.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes()),
        }
    }
    let span = Span { start, end: start + 1 };
    blunders.push(
        Diag::blunder(span, "this string is never closed").hint("add `\"` on the same line"),
    );
    (bytes, text.find('\n').unwrap_or(text.len()))
}

/// The byte meant by a backslash followed by `c`.
fn escape(c: char) -> Option<u8> {
    Some(match c {
        'n' => b'\n',
        't' => b'\t',
        '0' => 0,
        '\\' | '"' | '\'' => c as u8,
        _ => return None,
    })
}

fn integer(word: &str, span: Span) -> Result<u64, Diag> {
    let (digits, radix) = match word.strip_prefix("0x") {
        Some(hex) => (hex, 16),
        None => (word, 10),
    };
    let well_formed = !digits.is_empty()
        && digits.split('_').all(|g| !g.is_empty() && g.chars().all(|c| c.is_digit(radix)));
    if !well_formed {
        return Err(Diag::blunder(span, format!("`{word}` is not a valid number")));
    }
    u64::from_str_radix(&digits.replace('_', ""), radix)
        .map_err(|_| Diag::blunder(span, format!("`{word}` does not fit in 64 bits")))
}
