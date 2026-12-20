//! Opening, part two: tokens to syntax tree.

use crate::diag::{Diag, Span};
use crate::lexer::{Tok, Token};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Int { signed: bool, bits: u32 },
    King,
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Type::Int { signed, bits } = self else { return f.write_str("king") };
        let piece = match bits {
            8 => "pawn",
            16 => "knight",
            32 => "bishop",
            _ => "rook",
        };
        write!(f, "{} {piece}", if *signed { "white" } else { "black" })
    }
}

#[derive(Debug)]
pub struct Program {
    pub functions: Vec<Function>,
    pub opening: Vec<Stmt>,
}

#[derive(Debug)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

#[derive(Debug)]
pub struct Function {
    pub name: Name,
    pub params: Vec<(Type, Name)>,
    pub result: Option<Type>,
    pub body: Vec<Stmt>,
}

#[derive(Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Debug)]
pub enum StmtKind {
    Declare { ty: Type, name: Name, value: Expr },
    Assign { name: Name, value: Expr },
    Castle(Name, Name),
    Check { cond: Expr, then: Vec<Stmt>, otherwise: Vec<Stmt> },
    Perpetual { cond: Expr, body: Vec<Stmt> },
    Draw,
    Tempo,
    Checkmate(Option<Expr>),
    Resign(Vec<u8>),
    Expr(Expr),
}

#[derive(Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug)]
pub enum ExprKind {
    Int(u64),
    Bool(bool),
    Str(Vec<u8>),
    Var(String),
    Unary(&'static str, Box<Expr>),
    Binary(&'static str, Box<Expr>, Box<Expr>),
    Call(Name, Vec<Expr>),
    Convert { widen: bool, value: Box<Expr>, to: Type },
}

const RESERVED: &[&str] = &[
    "opening", "play", "piece", "check", "else", "perpetual", "draw", "tempo", "checkmate",
    "resign", "castle", "promote", "underpromote", "white", "black", "pawn", "knight", "bishop",
    "rook", "queen", "king", "board", "in", "true", "false", "vacant",
];

/// How deeply blocks and expressions may nest. Keeps absurd input from overflowing the stack.
const MAX_DEPTH: usize = 1000;

fn is_square(word: &str) -> bool {
    matches!(word.as_bytes(), [b'a'..=b'h', b'1'..=b'8'])
}

fn precedence(op: &str) -> Option<u8> {
    Some(match op {
        "||" => 1,
        "&&" => 2,
        "==" | "!=" | "<" | "<=" | ">" | ">=" => COMPARISON,
        "|" => 4,
        "^" => 5,
        "&" => 6,
        "<<" | ">>" => 7,
        "+" | "-" => 8,
        "*" | "/" | "%" => 9,
        _ => return None,
    })
}
const COMPARISON: u8 = 3;

pub fn parse(tokens: &[Token]) -> Result<Program, Diag> {
    Parser { tokens, pos: 0, depth: 0 }.program()
}

/// `tokens` always ends with `Eof`, and the parser never moves past it.
struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    depth: usize,
}

impl Parser<'_> {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn word(&self) -> Option<&str> {
        match &self.peek().tok {
            Tok::Ident(name) => Some(name),
            _ => None,
        }
    }

    fn at(&self, punct: &str) -> bool {
        matches!(self.peek().tok, Tok::Punct(p) if p == punct)
    }

    fn advance(&mut self) -> Span {
        let span = self.peek().span;
        if self.peek().tok != Tok::Eof {
            self.pos += 1;
        }
        span
    }

    fn eat(&mut self, punct: &str) -> bool {
        let found = self.at(punct);
        if found {
            self.advance();
        }
        found
    }

    fn eat_word(&mut self, word: &str) -> bool {
        let found = self.word() == Some(word);
        if found {
            self.advance();
        }
        found
    }

    fn unexpected(&self, wanted: &str) -> Diag {
        let token = self.peek();
        Diag::blunder(token.span, format!("expected {wanted}, found {}", token.tok.describe()))
    }

    fn expect(&mut self, punct: &str) -> Result<Span, Diag> {
        if self.at(punct) {
            Ok(self.advance())
        } else {
            Err(self.unexpected(&format!("`{punct}`")))
        }
    }

    fn nested<T>(&mut self, f: impl FnOnce(&mut Self) -> Result<T, Diag>) -> Result<T, Diag> {
        if self.depth == MAX_DEPTH {
            return Err(Diag::blunder(self.peek().span, "this is nested too deeply"));
        }
        self.depth += 1;
        let result = f(self);
        self.depth -= 1;
        result
    }

    /// A name being used or defined, which can't be a reserved word.
    fn name(&mut self, wanted: &str) -> Result<Name, Diag> {
        let Some(word) = self.word() else { return Err(self.unexpected(wanted)) };
        if is_square(word) || RESERVED.contains(&word) {
            let what = if is_square(word) { "a square" } else { "a Pwny keyword" };
            return Err(self.unexpected(wanted).hint(format!("`{word}` is {what}")));
        }
        Ok(Name { text: word.to_string(), span: self.advance() })
    }

    fn program(&mut self) -> Result<Program, Diag> {
        let mut functions = Vec::new();
        let mut opening = None;
        loop {
            match self.word() {
                Some("play") => {
                    self.advance();
                    functions.push(self.function()?);
                }
                Some("opening") => {
                    let span = self.advance();
                    if opening.is_some() {
                        return Err(Diag::blunder(span, "a program can only have one `opening`"));
                    }
                    opening = Some(self.block()?);
                }
                Some("piece") => {
                    return Err(Diag::blunder(self.peek().span, "`piece` is not supported yet"))
                }
                _ => match opening {
                    Some(opening) if self.peek().tok == Tok::Eof => {
                        return Ok(Program { functions, opening })
                    }
                    Some(_) => return Err(self.unexpected("`play` or the end of the file")),
                    None => {
                        return Err(self
                            .unexpected("`opening`")
                            .hint("every program starts with `opening { ... }`"))
                    }
                },
            }
        }
    }

    fn function(&mut self) -> Result<Function, Diag> {
        let name = self.name("a function name")?;
        self.expect("(")?;
        let mut params = Vec::new();
        while !self.at(")") {
            params.push((self.ty()?, self.name("a parameter name")?));
            if !self.eat(",") {
                break;
            }
        }
        self.expect(")")?;
        let result = if self.eat("->") { Some(self.ty()?) } else { None };
        let body = self.block()?;
        Ok(Function { name, params, result, body })
    }

    fn ty(&mut self) -> Result<Type, Diag> {
        let signed = match self.word() {
            Some("king") => {
                self.advance();
                return Ok(Type::King);
            }
            Some("white") => true,
            Some("black") => false,
            Some(word @ ("pawn" | "knight" | "bishop" | "rook")) => {
                let hint = format!("write `white {word}` (signed) or `black {word}` (unsigned)");
                return Err(Diag::blunder(self.peek().span, "this piece needs a color").hint(hint));
            }
            Some(word @ ("board" | "queen")) => {
                let message = format!("`{word}` is not supported yet");
                return Err(Diag::blunder(self.peek().span, message));
            }
            _ => return Err(self.unexpected("a type")),
        };
        self.advance();
        let bits = match self.word() {
            Some("pawn") => 8,
            Some("knight") => 16,
            Some("bishop") => 32,
            Some("rook") => 64,
            _ => return Err(self.unexpected("`pawn`, `knight`, `bishop` or `rook`")),
        };
        self.advance();
        Ok(Type::Int { signed, bits })
    }

    fn block(&mut self) -> Result<Vec<Stmt>, Diag> {
        self.expect("{")?;
        let mut stmts = Vec::new();
        while !self.eat("}") {
            if self.peek().tok == Tok::Eof {
                return Err(self.unexpected("`}`"));
            }
            stmts.push(self.nested(Self::statement)?);
        }
        Ok(stmts)
    }

    fn condition(&mut self) -> Result<Expr, Diag> {
        self.expect("(")?;
        let cond = self.expression()?;
        self.expect(")")?;
        Ok(cond)
    }

    fn statement(&mut self) -> Result<Stmt, Diag> {
        let span = self.peek().span;
        let word = self.word().unwrap_or("").to_string();
        let kind = match word.as_str() {
            "check" => {
                self.advance();
                let cond = self.condition()?;
                let then = self.block()?;
                let otherwise = if !self.eat_word("else") {
                    Vec::new()
                } else if self.word() == Some("check") {
                    vec![self.nested(Self::statement)?]
                } else {
                    self.block()?
                };
                return Ok(Stmt { kind: StmtKind::Check { cond, then, otherwise }, span });
            }
            "perpetual" => {
                self.advance();
                let cond = self.condition()?;
                let body = self.block()?;
                return Ok(Stmt { kind: StmtKind::Perpetual { cond, body }, span });
            }
            "white" | "black" | "king" | "pawn" | "knight" | "bishop" | "rook" | "board"
            | "queen" => {
                let ty = self.ty()?;
                let name = self.name("a variable name")?;
                if self.at(";") {
                    return Err(self.unexpected("`=`").hint("variables need a starting value"));
                }
                self.expect("=")?;
                StmtKind::Declare { ty, name, value: self.expression()? }
            }
            "castle" => {
                self.advance();
                self.expect("(")?;
                let a = self.name("a variable")?;
                self.expect(",")?;
                let b = self.name("a variable")?;
                self.expect(")")?;
                StmtKind::Castle(a, b)
            }
            "draw" => {
                self.advance();
                StmtKind::Draw
            }
            "tempo" => {
                self.advance();
                StmtKind::Tempo
            }
            "checkmate" => {
                self.advance();
                let value = if self.at(";") { None } else { Some(self.expression()?) };
                StmtKind::Checkmate(value)
            }
            "resign" => {
                self.advance();
                let Tok::Str(reason) = self.peek().tok.clone() else {
                    return Err(self.unexpected("a string with the reason"));
                };
                self.advance();
                StmtKind::Resign(reason)
            }
            _ => {
                let expr = self.expression()?;
                if !self.at("=") {
                    StmtKind::Expr(expr)
                } else if let ExprKind::Var(text) = expr.kind {
                    self.advance();
                    let name = Name { text, span: expr.span };
                    StmtKind::Assign { name, value: self.expression()? }
                } else {
                    return Err(Diag::blunder(expr.span, "only a variable can be assigned to"));
                }
            }
        };
        self.expect(";")?;
        Ok(Stmt { kind, span })
    }

    fn expression(&mut self) -> Result<Expr, Diag> {
        self.binary(1)
    }

    fn binary(&mut self, min: u8) -> Result<Expr, Diag> {
        let mut left = self.nested(Self::unary)?;
        loop {
            if self.word() == Some("in") {
                return Err(Diag::blunder(self.peek().span, "`in` is not supported yet"));
            }
            let Tok::Punct(op) = self.peek().tok else { return Ok(left) };
            let Some(level) = precedence(op).filter(|p| *p >= min) else { return Ok(left) };
            let op_span = self.advance();
            if level == COMPARISON {
                if let ExprKind::Binary(first, ..) = &left.kind {
                    if precedence(first) == Some(COMPARISON) && !parenthesized(&left) {
                        return Err(Diag::blunder(op_span, "comparisons can't be chained")
                            .hint("join two comparisons with `&&`"));
                    }
                }
            }
            let right = self.binary(level + 1)?;
            let span = Span { start: left.span.start, end: right.span.end };
            left = Expr { kind: ExprKind::Binary(op, Box::new(left), Box::new(right)), span };
        }
    }

    fn unary(&mut self) -> Result<Expr, Diag> {
        let Token { tok, span } = self.peek().clone();
        let start = span.start;
        let expr = |kind, end| Ok(Expr { kind, span: Span { start, end } });
        match tok {
            Tok::Int(value) => {
                self.advance();
                expr(ExprKind::Int(value), span.end)
            }
            Tok::Str(bytes) => {
                self.advance();
                expr(ExprKind::Str(bytes), span.end)
            }
            Tok::Punct(op @ ("-" | "!" | "~")) => {
                self.advance();
                let value = self.nested(Self::unary)?;
                let end = value.span.end;
                expr(ExprKind::Unary(op, Box::new(value)), end)
            }
            Tok::Punct(op @ ("*" | "&")) => {
                Err(Diag::blunder(span, format!("pointers (`{op}`) are not supported yet")))
            }
            Tok::Punct("(") => {
                self.advance();
                let inner = self.expression()?;
                let end = self.expect(")")?.end;
                expr(inner.kind, end)
            }
            Tok::Ident(word) => match word.as_str() {
                "true" | "false" => {
                    self.advance();
                    expr(ExprKind::Bool(word == "true"), span.end)
                }
                "promote" | "underpromote" => {
                    self.advance();
                    let value = Box::new(self.expression()?);
                    if !self.eat_word("to") {
                        return Err(self.unexpected("`to`"));
                    }
                    let to = self.ty()?;
                    let end = self.tokens[self.pos - 1].span.end;
                    expr(ExprKind::Convert { widen: word == "promote", value, to }, end)
                }
                _ if is_square(&word) => {
                    Err(Diag::blunder(span, "squares are not supported yet"))
                }
                _ => {
                    let name = self.name("a value")?;
                    if !self.eat("(") {
                        return expr(ExprKind::Var(name.text), span.end);
                    }
                    let mut args = Vec::new();
                    while !self.at(")") {
                        args.push(self.expression()?);
                        if !self.eat(",") {
                            break;
                        }
                    }
                    let end = self.expect(")")?.end;
                    expr(ExprKind::Call(name, args), end)
                }
            },
            _ => Err(self.unexpected("a value")),
        }
    }
}

/// Parentheses widen an expression's span, so it then ends after its right operand does.
fn parenthesized(expr: &Expr) -> bool {
    matches!(&expr.kind, ExprKind::Binary(_, _, right) if right.span.end < expr.span.end)
}
