//! Opening, part two: tokens to syntax tree.

use crate::diag::{translation_hint, Diag, Span};
use crate::lexer::{Tok, Token};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    Int { signed: bool, bits: u32 },
    King,
    Board,
    Queen(Box<Type>),
    Array(Box<Type>, u64),
    Piece(String),
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (signed, bits) = match self {
            Type::Int { signed, bits } => (signed, bits),
            Type::King => return f.write_str("king"),
            Type::Board => return f.write_str("board"),
            Type::Queen(target) => return write!(f, "queen<{target}>"),
            Type::Piece(name) => return f.write_str(name),
            Type::Array(..) => {
                // `T[2][3]` is 2 rows of 3, so the outer length is written first.
                let (mut element, mut lengths) = (self, String::new());
                while let Type::Array(inner, length) = element {
                    lengths += &format!("[{length}]");
                    element = inner;
                }
                return write!(f, "{element}{lengths}");
            }
        };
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
    pub pieces: Vec<Piece>,
    /// Book values and global variables, in source order.
    pub books: Vec<Book>,
    /// Every mention of a piece as a type, to check that it exists.
    pub piece_uses: Vec<Name>,
    pub functions: Vec<Function>,
    pub opening: Body,
}

#[derive(Debug)]
pub struct Piece {
    pub name: Name,
    pub fields: Vec<(Type, Name)>,
}

/// A named value that is worked out while compiling.
#[derive(Debug)]
pub struct Book {
    /// True for a global variable, which only starts with this value.
    pub global: bool,
    pub ty: Type,
    pub name: Name,
    pub value: Expr,
}

#[derive(Debug)]
pub struct Body {
    pub stmts: Vec<Stmt>,
    /// Names of variables that `&` is used on.
    pub addressed: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

#[derive(Debug)]
pub struct Function {
    pub name: Name,
    pub params: Vec<(Type, Name)>,
    pub result: Option<Type>,
    pub body: Body,
}

#[derive(Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Debug)]
pub enum StmtKind {
    Declare { ty: Type, name: Name, value: Expr },
    Assign { target: Expr, value: Expr },
    Castle(Expr, Expr),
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
    /// A program that this one carries inside.
    Program(usize),
    Var(String),
    /// A square or a letter.
    Byte(u8),
    Vacant,
    Board(Vec<Expr>),
    Array(Vec<Expr>),
    /// `[value; length]`
    Fill(Box<Expr>, u64),
    Piece(Name, Vec<(Name, Expr)>),
    Index(Box<Expr>, Box<Expr>),
    Field(Box<Expr>, Name),
    Deref(Box<Expr>),
    AddressOf(Box<Expr>),
    /// Assembly text, the registers to set first, and the type to read from `rax`.
    Asm { code: String, inputs: Vec<(Name, Expr)>, result: Option<Type> },
    Unary(&'static str, Box<Expr>),
    Binary(&'static str, Box<Expr>, Box<Expr>),
    Call(Name, Vec<Expr>),
    Convert { widen: bool, value: Box<Expr>, to: Type },
}

const RESERVED: &[&str] = &[
    "opening", "play", "piece", "book", "import", "asm", "check", "else", "perpetual", "draw", "tempo", "checkmate",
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
        "==" | "!=" | "<" | "<=" | ">" | ">=" | "in" => COMPARISON,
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

/// Returns the whole program, or every blunder found.
pub fn parse(tokens: Vec<Token>) -> Result<Program, Vec<Diag>> {
    let mut parser = Parser {
        tokens,
        pos: 0,
        depth: 0,
        piece_uses: Vec::new(),
        addressed: Vec::new(),
        blunders: Vec::new(),
    };
    match parser.program() {
        Some(program) if parser.blunders.is_empty() => Ok(program),
        _ => Err(parser.blunders),
    }
}

/// `tokens` always ends with `Eof`, and the parser never moves past it.
struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
    piece_uses: Vec<Name>,
    addressed: Vec<String>,
    blunders: Vec<Diag>,
}

impl Parser {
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
            return Ok(self.advance());
        }
        let mut diag = self.unexpected(&format!("`{punct}`"));
        if punct == ";" && self.pos > 0 {
            // Point just after the statement, not at whatever comes next.
            let end = self.tokens[self.pos - 1].span.end;
            diag.span = Span { start: end, end };
        }
        Err(diag)
    }

    /// Records a blunder, unless the parser is still stuck where it reported the last one.
    fn report(&mut self, diag: Diag) {
        if self.blunders.last().is_none_or(|last| last.span.start != diag.span.start) {
            self.blunders.push(diag);
        }
    }

    /// True where a new function, piece or opening starts. These words are valid nowhere else.
    fn at_item(&self) -> bool {
        matches!(self.word(), Some("play" | "piece" | "book" | "opening"))
    }

    /// After a blunder, skips to where the next statement probably starts.
    fn skip_statement(&mut self) {
        let mut depth = 0;
        while self.peek().tok != Tok::Eof && !self.at_item() {
            if self.at("}") && depth == 0 {
                return;
            }
            let (opens, closes, ends) = (self.at("{"), self.at("}"), self.at(";"));
            self.advance();
            depth += usize::from(opens);
            depth -= usize::from(closes);
            if depth == 0 && (ends || closes && self.word() != Some("else") && !self.at(";")) {
                return;
            }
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

    /// Returns `None` only after reporting a blunder.
    fn program(&mut self) -> Option<Program> {
        let (mut pieces, mut books, mut functions) = (Vec::new(), Vec::new(), Vec::new());
        let mut opening = None;
        let mut first_opening: Option<Span> = None;
        while self.peek().tok != Tok::Eof {
            let word = self.word().unwrap_or("").to_string();
            let result = match word.as_str() {
                "play" => {
                    self.advance();
                    self.function().map(|f| functions.push(f))
                }
                "opening" => {
                    let span = self.advance();
                    if let Some(first) = first_opening {
                        let message = "a program can only have one `opening`";
                        self.report(Diag::blunder(span, message).see(first, "the first one is"));
                    }
                    first_opening.get_or_insert(span);
                    self.body().map(|body| opening = Some(body))
                }
                "piece" => {
                    self.advance();
                    self.piece().map(|p| pieces.push(p))
                }
                "book" => {
                    self.advance();
                    self.book(false).map(|b| books.push(b))
                }
                "import" => {
                    let diag = Diag::blunder(self.peek().span, "this `import` is in the wrong place");
                    Err(diag.hint("write `import \"file.pwny\";` before everything else in the file"))
                }
                _ if translation_hint(&word).is_none() && self.at_declaration() => self.book(true).map(|b| books.push(b)),
                _ => {
                    let wanted = match first_opening {
                        Some(_) => "`play`, `piece`, `book`, a global variable or the end of the file",
                        None => "`opening`, `play`, `piece`, `book` or a global variable",
                    };
                    let mut diag = self.unexpected(wanted);
                    diag.hint = translation_hint(&word);
                    Err(diag)
                }
            };
            if let Err(diag) = result {
                self.report(diag);
                while self.peek().tok != Tok::Eof && !self.at_item() {
                    self.advance();
                }
                // Anything collected from the broken part must not leak into the next.
                self.addressed.clear();
            }
        }
        if first_opening.is_none() && self.blunders.is_empty() {
            let diag = self.unexpected("`opening`");
            self.report(diag.hint("every program starts with `opening { ... }`"));
        }
        let piece_uses = std::mem::take(&mut self.piece_uses);
        Some(Program { pieces, books, piece_uses, functions, opening: opening? })
    }

    fn piece(&mut self) -> Result<Piece, Diag> {
        let name = self.name("a name for the piece")?;
        self.expect("{")?;
        let mut fields = Vec::new();
        while !self.eat("}") {
            fields.push((self.ty()?, self.name("a field name")?));
            self.expect(";")?;
        }
        if fields.is_empty() {
            return Err(Diag::blunder(name.span, "a piece needs at least one field"));
        }
        Ok(Piece { name, fields })
    }

    fn book(&mut self, global: bool) -> Result<Book, Diag> {
        let ty = self.ty()?;
        let name = self.name(if global { "a variable name" } else { "a name for the book value" })?;
        if global && self.at(";") {
            return Err(self.unexpected("`=`").hint("variables need a starting value"));
        }
        self.expect("=")?;
        let value = self.expression()?;
        self.expect(";")?;
        self.addressed.clear();
        Ok(Book { global, ty, name, value })
    }

    fn asm(&mut self) -> Result<ExprKind, Diag> {
        self.expect("(")?;
        let mut lines = Vec::new();
        while let Tok::Str(line) = self.peek().tok.clone() {
            if line.contains(&0) {
                return Err(Diag::blunder(self.peek().span, "assembly can't contain `\\0`"));
            }
            self.advance();
            lines.push(String::from_utf8_lossy(&line).into_owned());
        }
        if lines.is_empty() {
            return Err(self.unexpected("a string with assembly code"));
        }
        let mut inputs = Vec::new();
        while self.eat(",") && !self.at(")") {
            let register = self.name("a register")?;
            self.expect(":")?;
            inputs.push((register, self.expression()?));
        }
        self.expect(")")?;
        let result = if self.eat_word("to") { Some(self.ty()?) } else { None };
        Ok(ExprKind::Asm { code: lines.join("\n"), inputs, result })
    }

    fn body(&mut self) -> Result<Body, Diag> {
        let stmts = self.block()?;
        Ok(Body { stmts, addressed: std::mem::take(&mut self.addressed) })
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
        let body = self.body()?;
        Ok(Function { name, params, result, body })
    }

    fn ty(&mut self) -> Result<Type, Diag> {
        let element = self.nested(Self::element_type)?;
        let mut lengths = Vec::new();
        while self.eat("[") {
            let span = self.peek().span;
            let length = self.length()?;
            if length == 0 {
                return Err(Diag::blunder(span, "an array needs at least one value"));
            }
            lengths.push(length);
            self.expect("]")?;
        }
        Ok(lengths.into_iter().rev().fold(element, |ty, n| Type::Array(Box::new(ty), n)))
    }

    fn length(&mut self) -> Result<u64, Diag> {
        let Tok::Int(length) = self.peek().tok else {
            return Err(self.unexpected("a length"));
        };
        self.advance();
        Ok(length)
    }

    /// True at a declaration that starts with a piece's name, like `Move m` or `Move[4] list`.
    fn at_piece_type(&self) -> bool {
        let tok = |i: usize| self.tokens.get(self.pos + i).map(|t| &t.tok);
        let mut i = 1;
        while tok(i) == Some(&Tok::Punct("[")) && matches!(tok(i + 1), Some(Tok::Int(_))) {
            i += 3;
        }
        self.word().is_some() && matches!(tok(i), Some(Tok::Ident(w)) if w != "in")
    }

    /// True where a variable is declared.
    fn at_declaration(&self) -> bool {
        match self.word() {
            Some(
                "white" | "black" | "king" | "pawn" | "knight" | "bishop" | "rook" | "board" | "queen",
            ) => true,
            Some(word) => !RESERVED.contains(&word) && self.at_piece_type(),
            None => false,
        }
    }

    fn element_type(&mut self) -> Result<Type, Diag> {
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
            Some("board") => {
                self.advance();
                return Ok(Type::Board);
            }
            Some("queen") => {
                self.advance();
                self.expect("<")?;
                let target = Box::new(self.ty()?);
                if self.at(">>") {
                    // Two closing brackets: use up the first and leave the second.
                    self.tokens[self.pos].tok = Tok::Punct(">");
                    self.tokens[self.pos].span.start += 1;
                } else {
                    self.expect(">")?;
                }
                return Ok(Type::Queen(target));
            }
            _ => {
                let name = self.name("a type")?;
                self.piece_uses.push(name.clone());
                return Ok(Type::Piece(name.text));
            }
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
        let start = self.expect("{")?;
        let mut stmts = Vec::new();
        while !self.eat("}") {
            if self.peek().tok == Tok::Eof || self.at_item() {
                return Err(self.unexpected("`}`").see(start, "to close the `{`"));
            }
            let first = self.peek().clone();
            match self.nested(Self::statement) {
                Ok(stmt) => stmts.push(stmt),
                Err(mut diag) => {
                    if let Tok::Ident(word) = &first.tok {
                        if let Some(hint) = translation_hint(word) {
                            diag = Diag::blunder(first.span, format!("`{word}` is not a Pwny word"))
                                .hint(hint);
                        }
                    }
                    self.report(diag);
                    self.skip_statement();
                }
            }
        }
        Ok(stmts)
    }

    fn condition(&mut self) -> Result<Expr, Diag> {
        self.expect("(")?;
        let cond = self.expression()?;
        if self.at("=") {
            return Err(self.unexpected("`)`").hint("use `==` to compare"));
        }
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
            _ if self.at_declaration() => {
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
                let a = self.expression()?;
                self.expect(",")?;
                let b = self.expression()?;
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
                } else {
                    self.advance();
                    StmtKind::Assign { target: expr, value: self.expression()? }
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
            let op = match self.peek().tok {
                Tok::Punct(op) => op,
                _ if self.word() == Some("in") => "in",
                _ => return Ok(left),
            };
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

    /// Expressions separated by commas, up to and including `close`.
    fn list(&mut self, close: &str) -> Result<(Vec<Expr>, usize), Diag> {
        let mut items = Vec::new();
        while !self.at(close) {
            items.push(self.expression()?);
            if !self.eat(",") {
                break;
            }
        }
        Ok((items, self.expect(close)?.end))
    }

    /// A value with its prefix operators, indexes and fields. Indexes and fields bind tighter.
    fn unary(&mut self) -> Result<Expr, Diag> {
        let prefix = matches!(self.peek().tok, Tok::Punct("-" | "!" | "~" | "*" | "&"));
        let mut expr = self.primary()?;
        while !prefix {
            let start = expr.span.start;
            let (kind, end) = if self.eat("[") {
                let index = self.expression()?;
                let end = self.expect("]")?.end;
                (ExprKind::Index(Box::new(expr), Box::new(index)), end)
            } else if self.eat(".") {
                let field = self.name("a field name")?;
                let end = field.span.end;
                (ExprKind::Field(Box::new(expr), field), end)
            } else {
                break;
            };
            expr = Expr { kind, span: Span { start, end } };
        }
        Ok(expr)
    }

    fn primary(&mut self) -> Result<Expr, Diag> {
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
            Tok::Program(id) => {
                self.advance();
                expr(ExprKind::Program(id), span.end)
            }
            Tok::Letter(letter) => {
                self.advance();
                expr(ExprKind::Byte(letter), span.end)
            }
            Tok::Punct(op @ ("-" | "!" | "~")) => {
                self.advance();
                let value = self.nested(Self::unary)?;
                let end = value.span.end;
                expr(ExprKind::Unary(op, Box::new(value)), end)
            }
            Tok::Punct(op @ ("*" | "&")) => {
                self.advance();
                let value = Box::new(self.nested(Self::unary)?);
                let end = value.span.end;
                if op == "*" {
                    return expr(ExprKind::Deref(value), end);
                }
                let mut root = &value;
                while let ExprKind::Index(base, _) | ExprKind::Field(base, _) = &root.kind {
                    root = base;
                }
                if let ExprKind::Var(name) = &root.kind {
                    self.addressed.push(name.clone());
                }
                expr(ExprKind::AddressOf(value), end)
            }
            Tok::Punct("{") => {
                self.advance();
                let (squares, end) = self.list("}")?;
                expr(ExprKind::Board(squares), end)
            }
            Tok::Punct("[") => {
                self.advance();
                if self.at("]") {
                    return Err(self.unexpected("a value"));
                }
                let first = self.expression()?;
                if self.eat(";") {
                    let length = self.length()?;
                    let end = self.expect("]")?.end;
                    return expr(ExprKind::Fill(Box::new(first), length), end);
                }
                let mut values = vec![first];
                let mut end = self.peek().span.end;
                if self.eat(",") {
                    let (rest, rest_end) = self.list("]")?;
                    values.extend(rest);
                    end = rest_end;
                } else {
                    self.expect("]")?;
                }
                expr(ExprKind::Array(values), end)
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
                "asm" => {
                    self.advance();
                    let kind = self.asm()?;
                    expr(kind, self.tokens[self.pos - 1].span.end)
                }
                "vacant" => {
                    self.advance();
                    expr(ExprKind::Vacant, span.end)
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
                    self.advance();
                    let (file, rank) = (word.as_bytes()[0] - b'a', word.as_bytes()[1] - b'1');
                    expr(ExprKind::Byte(rank * 8 + file), span.end)
                }
                _ => {
                    let name = self.name("a value")?;
                    if self.eat("{") {
                        let mut fields = Vec::new();
                        while !self.at("}") {
                            let field = self.name("a field name")?;
                            self.expect(":")?;
                            fields.push((field, self.expression()?));
                            if !self.eat(",") {
                                break;
                            }
                        }
                        let end = self.expect("}")?.end;
                        self.piece_uses.push(name.clone());
                        return expr(ExprKind::Piece(name, fields), end);
                    }
                    if !self.eat("(") {
                        return expr(ExprKind::Var(name.text), span.end);
                    }
                    let (args, end) = self.list(")")?;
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
