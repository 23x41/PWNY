//! Opening, part one: source text to tokens.

use crate::diag::{Diag, Span};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tok {
    Ident(String),
    Int(u64),
    Str(Vec<u8>),
    Punct(&'static str),
    Eof,
}

impl Tok {
    pub fn describe(&self) -> String {
        match self {
            Tok::Ident(name) => format!("`{name}`"),
            Tok::Int(value) => format!("`{value}`"),
            Tok::Str(_) => "a string".into(),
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

pub fn lex(source: &str) -> Result<Vec<Token>, Diag> {
    let mut tokens = Vec::new();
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
                Tok::Int(integer(word, Span { start, end: pos })?)
            } else {
                Tok::Ident(word.to_string())
            }
        } else if c == '"' {
            let (bytes, len) = string(rest, start)?;
            pos += len;
            Tok::Str(bytes)
        } else if let Some(punct) = PUNCT.iter().find(|p| rest.starts_with(**p)) {
            pos += punct.len();
            Tok::Punct(punct)
        } else {
            let span = Span { start, end: pos + c.len_utf8() };
            return Err(Diag::blunder(span, format!("`{c}` is not part of Pwny")));
        };
        tokens.push(Token { tok, span: Span { start, end: pos } });
    }
    tokens.push(Token { tok: Tok::Eof, span: Span { start: pos, end: pos } });
    Ok(tokens)
}

/// Reads the string literal that `text` starts with. Returns its bytes and its length in the source.
fn string(text: &str, start: usize) -> Result<(Vec<u8>, usize), Diag> {
    let mut bytes = Vec::new();
    let mut chars = text.char_indices().skip(1);
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Ok((bytes, i + 1)),
            '\n' => break,
            '\\' => {
                let Some((j, escape)) = chars.next() else { break };
                bytes.push(match escape {
                    'n' => b'\n',
                    't' => b'\t',
                    '0' => 0,
                    '\\' => b'\\',
                    '"' => b'"',
                    _ => {
                        let span = Span { start: start + i, end: start + j + escape.len_utf8() };
                        return Err(Diag::blunder(span, "unknown escape in string")
                            .hint("the escapes are \\n \\t \\\\ \\\" \\0"));
                    }
                });
            }
            _ => bytes.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes()),
        }
    }
    let span = Span { start, end: start + 1 };
    Err(Diag::blunder(span, "this string is never closed").hint("add `\"` on the same line"))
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
