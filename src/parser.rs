//! Opening, part two: tokens to syntax tree.

use crate::diag::{Diag, Span};
use crate::lexer::{Tok, Token};

#[derive(Debug)]
pub struct Program {
    pub opening: Vec<Stmt>,
}

#[derive(Debug)]
pub enum Stmt {
    Checkmate { value: Expr, span: Span },
}

#[derive(Debug)]
pub enum Expr {
    Int { value: u64, span: Span },
}

pub fn parse(tokens: &[Token]) -> Result<Program, Diag> {
    Parser { tokens, pos: 0 }.program()
}

/// `tokens` always ends with `Eof`, and the parser never moves past it.
struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl Parser<'_> {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn at_word(&self, word: &str) -> bool {
        matches!(&self.peek().tok, Tok::Ident(name) if name == word)
    }

    fn advance(&mut self) -> Span {
        let span = self.peek().span;
        if self.peek().tok != Tok::Eof {
            self.pos += 1;
        }
        span
    }

    fn unexpected(&self, wanted: &str) -> Diag {
        let token = self.peek();
        Diag::blunder(token.span, format!("expected {wanted}, found {}", token.tok.describe()))
    }

    fn expect(&mut self, tok: Tok) -> Result<Span, Diag> {
        if self.peek().tok == tok {
            Ok(self.advance())
        } else {
            Err(self.unexpected(&tok.describe()))
        }
    }

    fn program(&mut self) -> Result<Program, Diag> {
        if !self.at_word("opening") {
            return Err(self
                .unexpected("`opening`")
                .hint("every program starts with `opening { ... }`"));
        }
        self.advance();
        self.expect(Tok::LBrace)?;
        let mut opening = Vec::new();
        while self.peek().tok != Tok::RBrace {
            opening.push(self.statement()?);
        }
        self.advance();
        if self.at_word("opening") {
            return Err(Diag::blunder(self.peek().span, "a program can only have one `opening`"));
        }
        self.expect(Tok::Eof)?;
        Ok(Program { opening })
    }

    fn statement(&mut self) -> Result<Stmt, Diag> {
        if !self.at_word("checkmate") {
            let diag = self.unexpected("`checkmate` or `}`");
            return Err(match self.peek().tok {
                Tok::Ident(_) => diag.hint("`checkmate` is the only statement supported so far"),
                _ => diag,
            });
        }
        let span = self.advance();
        let value = self.expression()?;
        self.expect(Tok::Semi)?;
        Ok(Stmt::Checkmate { value, span })
    }

    fn expression(&mut self) -> Result<Expr, Diag> {
        match self.peek().tok {
            Tok::Int(value) => Ok(Expr::Int { value, span: self.advance() }),
            _ => Err(self.unexpected("a number")),
        }
    }
}
