//! Opening, part one: source text to tokens.

use crate::diag::{Diag, Span};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tok {
    Ident(String),
    Int(u64),
    LBrace,
    RBrace,
    Semi,
    Eof,
}

impl Tok {
    pub fn describe(&self) -> String {
        match self {
            Tok::Ident(name) => format!("`{name}`"),
            Tok::Int(value) => format!("`{value}`"),
            Tok::LBrace => "`{`".into(),
            Tok::RBrace => "`}`".into(),
            Tok::Semi => "`;`".into(),
            Tok::Eof => "the end of the file".into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Token {
    pub tok: Tok,
    pub span: Span,
}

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
        } else {
            pos += c.len_utf8();
            match c {
                '{' => Tok::LBrace,
                '}' => Tok::RBrace,
                ';' => Tok::Semi,
                _ => {
                    let span = Span { start, end: pos };
                    return Err(Diag::blunder(span, format!("`{c}` is not supported yet")));
                }
            }
        };
        tokens.push(Token { tok, span: Span { start, end: pos } });
    }
    tokens.push(Token { tok: Tok::Eof, span: Span { start: pos, end: pos } });
    Ok(tokens)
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
