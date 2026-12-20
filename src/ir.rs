//! Middlegame: check the syntax tree and lower it to a simple intermediate form.
//!
//! Each function becomes a flat list of instructions working on numbered 8-byte slots. A slot
//! always holds its value extended to 64 bits according to its type.

use crate::diag::{Diag, Span};
use crate::parser::{Expr, ExprKind, Function, Name, Program, Stmt, StmtKind, Type};

#[derive(Clone, Copy, Debug)]
pub enum Operand {
    Slot(usize),
    /// Black values above `i64::MAX` are stored as the same 64 bits.
    Const(i64),
}

pub type Label = usize;
/// Index into `Module::strings`.
pub type StrId = usize;

#[derive(Debug)]
pub enum Inst {
    Copy { dst: usize, src: Operand },
    Binary { op: &'static str, ty: Type, dst: usize, a: Operand, b: Operand },
    /// Cut `src` down to the width of `ty`, then extend it back to 64 bits.
    Truncate { ty: Type, dst: usize, src: Operand },
    Swap(usize, usize),
    Label(Label),
    Jump(Label),
    JumpIfFalse(Operand, Label),
    Call { function: String, args: Vec<Operand>, dst: usize },
    Print(StrId),
    PrintInt(Operand),
    Return(Operand),
    Exit(Operand),
    /// Print the message to stderr and exit with status 1.
    Resign(StrId),
}

/// Parameters use the first `params` slots.
#[derive(Debug)]
pub struct Func {
    /// `None` is the opening.
    pub name: Option<String>,
    pub params: usize,
    pub slots: usize,
    pub code: Vec<Inst>,
}

#[derive(Debug)]
pub struct Module {
    pub functions: Vec<Func>,
    pub strings: Vec<Vec<u8>>,
}

const BUILTINS: &[&str] = &["print", "print_int", "count", "first"];
const WHITE_BISHOP: Type = Type::Int { signed: true, bits: 32 };
const WHITE_ROOK: Type = Type::Int { signed: true, bits: 64 };

/// Checks and lowers a whole program. Also returns any warnings.
pub fn lower(program: &Program, file: &str, source: &str) -> Result<(Module, Vec<Diag>), Diag> {
    for (i, f) in program.functions.iter().enumerate() {
        let name = &f.name;
        if BUILTINS.contains(&name.text.as_str()) {
            return Err(Diag::blunder(name.span, format!("`{}` is built in", name.text)));
        }
        if program.functions[..i].iter().any(|g| g.name.text == name.text) {
            return Err(Diag::blunder(name.span, format!("`{}` is already defined", name.text)));
        }
    }
    let mut module = Module { functions: Vec::new(), strings: Vec::new() };
    let mut warnings = Vec::new();
    for function in program.functions.iter().map(Some).chain([None]) {
        let mut lowerer = Lowerer {
            all: &program.functions,
            function,
            file,
            source,
            strings: &mut module.strings,
            warnings: &mut warnings,
            vars: Vec::new(),
            scope_start: 0,
            loops: Vec::new(),
            next_slot: 0,
            max_slots: 0,
            next_label: 0,
            code: Vec::new(),
        };
        lowerer.body(function.map_or(&program.opening, |f| &f.body))?;
        let (slots, code) = (lowerer.max_slots, lowerer.code);
        module.functions.push(Func {
            name: function.map(|f| f.name.text.clone()),
            params: function.map_or(0, |f| f.params.len()),
            slots,
            code,
        });
    }
    Ok((module, warnings))
}

struct Var {
    name: String,
    ty: Type,
    slot: usize,
}

struct Loop {
    next_turn: Label,
    end: Label,
    has_draw: bool,
}

struct Lowerer<'a> {
    all: &'a [Function],
    function: Option<&'a Function>,
    file: &'a str,
    source: &'a str,
    strings: &'a mut Vec<Vec<u8>>,
    warnings: &'a mut Vec<Diag>,
    vars: Vec<Var>,
    /// Variables from this index on belong to the innermost block.
    scope_start: usize,
    loops: Vec<Loop>,
    next_slot: usize,
    max_slots: usize,
    next_label: usize,
    code: Vec<Inst>,
}

impl Lowerer<'_> {
    fn body(&mut self, stmts: &[Stmt]) -> Result<(), Diag> {
        for (ty, name) in self.function.map_or(&[][..], |f| &f.params) {
            self.declare(name, *ty)?;
        }
        let ended = self.block(stmts)?;
        match self.function {
            None => self.code.push(Inst::Exit(Operand::Const(0))),
            Some(Function { result: None, .. }) => self.code.push(Inst::Return(Operand::Const(0))),
            Some(Function { name, .. }) if !ended => {
                let message = format!("`{}` can end without a result", name.text);
                return Err(Diag::blunder(name.span, message)
                    .hint("every path needs a `checkmate value;`"));
            }
            Some(_) => {}
        }
        Ok(())
    }

    fn slot(&mut self) -> usize {
        self.next_slot += 1;
        self.max_slots = self.max_slots.max(self.next_slot);
        self.next_slot - 1
    }

    fn label(&mut self) -> Label {
        self.next_label += 1;
        self.next_label - 1
    }

    fn string(&mut self, bytes: Vec<u8>) -> StrId {
        self.strings.iter().position(|s| *s == bytes).unwrap_or_else(|| {
            self.strings.push(bytes);
            self.strings.len() - 1
        })
    }

    fn resign(&mut self, span: Span, reason: &[u8]) {
        let line = self.source[..span.start].matches('\n').count() + 1;
        let mut message = format!("resigns at {}:{line}: ", self.file).into_bytes();
        message.extend_from_slice(reason);
        message.push(b'\n');
        let id = self.string(message);
        self.code.push(Inst::Resign(id));
    }

    fn declare(&mut self, name: &Name, ty: Type) -> Result<usize, Diag> {
        if self.vars[self.scope_start..].iter().any(|v| v.name == name.text) {
            let message = format!("`{}` is already declared in this block", name.text);
            return Err(Diag::blunder(name.span, message));
        }
        let slot = self.slot();
        self.vars.push(Var { name: name.text.clone(), ty, slot });
        Ok(slot)
    }

    fn lookup(&self, name: &str) -> Option<&Var> {
        self.vars.iter().rev().find(|v| v.name == name)
    }

    fn var(&self, name: &str, span: Span) -> Result<(usize, Type), Diag> {
        self.lookup(name).map(|v| (v.slot, v.ty)).ok_or_else(|| {
            let known = self.vars.iter().map(|v| v.name.as_str());
            suggest(Diag::blunder(span, format!("no variable named `{name}`")), name, known)
        })
    }

    /// Returns true if execution can't continue past the end of the block.
    fn block(&mut self, stmts: &[Stmt]) -> Result<bool, Diag> {
        let (vars, slots) = (self.vars.len(), self.next_slot);
        let outer_start = std::mem::replace(&mut self.scope_start, vars);
        // Parameters and the function's outermost block share one scope.
        if outer_start == 0 && self.loops.is_empty() && self.code.is_empty() {
            self.scope_start = 0;
        }
        let (mut ended, mut warned) = (false, false);
        for stmt in stmts {
            if ended && !warned {
                warned = true;
                self.warnings
                    .push(Diag::dubious(stmt.span, "this never runs: the code above always leaves"));
            }
            let before = self.next_slot;
            ended |= self.statement(stmt)?;
            // Free temporaries, but keep the slot of a newly declared variable.
            let declared = matches!(stmt.kind, StmtKind::Declare { .. });
            self.next_slot = before + declared as usize;
        }
        self.vars.truncate(vars);
        self.next_slot = slots;
        self.scope_start = outer_start;
        Ok(ended)
    }

    /// Returns true if execution can't continue after the statement.
    fn statement(&mut self, stmt: &Stmt) -> Result<bool, Diag> {
        match &stmt.kind {
            StmtKind::Declare { ty, name, value } => {
                let before = self.next_slot;
                let src = self.typed(value, *ty)?;
                self.next_slot = before;
                let dst = self.declare(name, *ty)?;
                self.code.push(Inst::Copy { dst, src });
            }
            StmtKind::Assign { name, value } => {
                let (dst, ty) = self.var(&name.text, name.span)?;
                let src = self.typed(value, ty)?;
                self.code.push(Inst::Copy { dst, src });
            }
            StmtKind::Castle(a, b) => {
                let (slot_a, ty_a) = self.var(&a.text, a.span)?;
                let (slot_b, ty_b) = self.var(&b.text, b.span)?;
                if ty_a != ty_b {
                    let message = format!("can't castle a `{ty_a}` with a `{ty_b}`");
                    return Err(Diag::blunder(b.span, message));
                }
                self.code.push(Inst::Swap(slot_a, slot_b));
            }
            StmtKind::Check { cond, then, otherwise } => {
                let (no, end) = (self.label(), self.label());
                let cond = self.typed(cond, Type::King)?;
                self.code.push(Inst::JumpIfFalse(cond, no));
                let then_ended = self.block(then)?;
                self.code.push(Inst::Jump(end));
                self.code.push(Inst::Label(no));
                let else_ended = self.block(otherwise)?;
                self.code.push(Inst::Label(end));
                return Ok(then_ended && else_ended);
            }
            StmtKind::Perpetual { cond, body } => {
                let (next_turn, end) = (self.label(), self.label());
                self.code.push(Inst::Label(next_turn));
                let forever = matches!(cond.kind, ExprKind::Bool(true));
                let cond = self.typed(cond, Type::King)?;
                self.code.push(Inst::JumpIfFalse(cond, end));
                self.loops.push(Loop { next_turn, end, has_draw: false });
                self.block(body)?;
                let has_draw = self.loops.pop().is_some_and(|l| l.has_draw);
                self.code.push(Inst::Jump(next_turn));
                self.code.push(Inst::Label(end));
                return Ok(forever && !has_draw);
            }
            StmtKind::Draw | StmtKind::Tempo => {
                let draw = matches!(stmt.kind, StmtKind::Draw);
                let Some(current) = self.loops.last_mut() else {
                    let word = if draw { "draw" } else { "tempo" };
                    let message = format!("`{word}` only works inside `perpetual`");
                    return Err(Diag::blunder(stmt.span, message));
                };
                current.has_draw |= draw;
                let target = if draw { current.end } else { current.next_turn };
                self.code.push(Inst::Jump(target));
                return Ok(true);
            }
            StmtKind::Checkmate(value) => {
                self.checkmate(value.as_ref(), stmt.span)?;
                return Ok(true);
            }
            StmtKind::Resign(reason) => {
                self.resign(stmt.span, reason);
                return Ok(true);
            }
            StmtKind::Expr(expr) => {
                let ExprKind::Call(name, args) = &expr.kind else {
                    return Err(Diag::blunder(expr.span, "this value is never used"));
                };
                self.call(name, args)?;
            }
        }
        Ok(false)
    }

    fn checkmate(&mut self, value: Option<&Expr>, span: Span) -> Result<(), Diag> {
        let result = self.function.map_or(Some(WHITE_BISHOP), |f| f.result);
        let value = match (value, result) {
            (Some(value), Some(ty)) => {
                let operand = self.typed(value, ty)?;
                if let (None, ExprKind::Int(status @ 256..)) = (self.function, &value.kind) {
                    let message = format!(
                        "Linux keeps only 8 bits, so the exit status will be {}",
                        status & 255
                    );
                    self.warnings.push(Diag::dubious(value.span, message));
                }
                operand
            }
            (None, None) => Operand::Const(0),
            (Some(value), None) => {
                return Err(Diag::blunder(value.span, "this function has no result")
                    .hint("add `-> type` after its parameters"))
            }
            (None, Some(ty)) => {
                return Err(Diag::blunder(span, format!("`checkmate` needs a `{ty}` here")))
            }
        };
        self.code.push(match self.function {
            None => Inst::Exit(value),
            Some(_) => Inst::Return(value),
        });
        Ok(())
    }

    /// Lowers an expression that must have type `want`.
    fn typed(&mut self, expr: &Expr, want: Type) -> Result<Operand, Diag> {
        let (operand, ty) = self.expr(expr, Some(want))?;
        if ty == want {
            return Ok(operand);
        }
        let diag = Diag::blunder(expr.span, format!("expected a `{want}`, found a `{ty}`"));
        Err(if widens(ty, want) {
            diag.hint(format!("write `promote ... to {want}`"))
        } else if narrows(ty, want) {
            diag.hint(format!("`underpromote ... to {want}` would drop any extra bits"))
        } else {
            diag
        })
    }

    /// The type an expression has by itself. `None` if it is made only of numbers.
    fn natural(&self, expr: &Expr) -> Option<Type> {
        match &expr.kind {
            ExprKind::Int(_) | ExprKind::Str(_) => None,
            ExprKind::Bool(_) | ExprKind::Unary("!", _) => Some(Type::King),
            ExprKind::Var(name) => self.lookup(name).map(|v| v.ty),
            ExprKind::Unary(_, value) => self.natural(value),
            ExprKind::Binary(op, a, b) => match kind(op) {
                Kind::Compare | Kind::Logic => Some(Type::King),
                Kind::Math => self.natural(a).or_else(|| self.natural(b)),
            },
            ExprKind::Call(name, _) => {
                self.all.iter().find(|f| f.name.text == name.text).and_then(|f| f.result)
            }
            ExprKind::Convert { to, .. } => Some(*to),
        }
    }

    /// Lowers an expression. `want` gives numbers a type; the caller checks the one returned.
    fn expr(&mut self, expr: &Expr, want: Option<Type>) -> Result<(Operand, Type), Diag> {
        let number_type = want.filter(|t| *t != Type::King).unwrap_or(WHITE_ROOK);
        match &expr.kind {
            ExprKind::Int(value) => constant(i128::from(*value), number_type, expr.span),
            ExprKind::Bool(value) => Ok((Operand::Const(i64::from(*value)), Type::King)),
            ExprKind::Str(_) => {
                Err(Diag::blunder(expr.span, "strings only work in `print` and `resign` so far"))
            }
            ExprKind::Var(name) => {
                let (slot, ty) = self.var(name, expr.span)?;
                Ok((Operand::Slot(slot), ty))
            }
            ExprKind::Unary("-", value) if matches!(value.kind, ExprKind::Int(_)) => {
                let ExprKind::Int(value) = value.kind else { unreachable!() };
                constant(-i128::from(value), number_type, expr.span)
            }
            ExprKind::Unary("!", value) => {
                let a = self.typed(value, Type::King)?;
                Ok((self.binary("==", Type::King, a, Operand::Const(0)), Type::King))
            }
            ExprKind::Unary(op, value) => {
                let (a, ty) = self.expr(value, want)?;
                match (ty, *op) {
                    (Type::Int { signed: true, .. }, "-") => {
                        Ok((self.binary("-", ty, Operand::Const(0), a), ty))
                    }
                    (Type::Int { .. }, "~") => {
                        Ok((self.binary("^", ty, a, Operand::Const(-1)), ty))
                    }
                    _ => Err(Diag::blunder(expr.span, format!("`{op}` doesn't work on a `{ty}`"))),
                }
            }
            ExprKind::Binary(op, a, b) => match kind(op) {
                Kind::Logic => {
                    let (dst, end) = (self.slot(), self.label());
                    let src = self.typed(a, Type::King)?;
                    self.code.push(Inst::Copy { dst, src });
                    let mut test = Operand::Slot(dst);
                    if *op == "||" {
                        test = self.binary("==", Type::King, test, Operand::Const(0));
                    }
                    self.code.push(Inst::JumpIfFalse(test, end));
                    let src = self.typed(b, Type::King)?;
                    self.code.push(Inst::Copy { dst, src });
                    self.code.push(Inst::Label(end));
                    Ok((Operand::Slot(dst), Type::King))
                }
                Kind::Compare => {
                    let ty =
                        self.natural(a).or_else(|| self.natural(b)).unwrap_or(WHITE_ROOK);
                    if ty == Type::King && !matches!(*op, "==" | "!=") {
                        let message = format!("`{op}` doesn't work on a `king`");
                        return Err(Diag::blunder(expr.span, message));
                    }
                    let (a, b) = (self.typed(a, ty)?, self.typed(b, ty)?);
                    Ok((self.binary(op, ty, a, b), Type::King))
                }
                Kind::Math => {
                    let ty = self
                        .natural(a)
                        .or_else(|| self.natural(b))
                        .unwrap_or(number_type);
                    if ty == Type::King {
                        let message = format!("`{op}` doesn't work on a `king`");
                        return Err(Diag::blunder(expr.span, message));
                    }
                    let (a, b) = (self.typed(a, ty)?, self.typed(b, ty)?);
                    if matches!(*op, "/" | "%") {
                        let (zero, ok) = (self.label(), self.label());
                        self.code.push(Inst::JumpIfFalse(b, zero));
                        self.code.push(Inst::Jump(ok));
                        self.code.push(Inst::Label(zero));
                        self.resign(expr.span, b"division by zero");
                        self.code.push(Inst::Label(ok));
                    }
                    Ok((self.binary(op, ty, a, b), ty))
                }
            },
            ExprKind::Call(name, args) => match self.call(name, args)? {
                Some(result) => Ok(result),
                None => {
                    Err(Diag::blunder(expr.span, format!("`{}` has no result to use", name.text)))
                }
            },
            ExprKind::Convert { widen, value, to } => {
                let (src, from) = self.expr(value, None)?;
                if *widen {
                    if !widens(from, *to) {
                        let diag = Diag::blunder(
                            expr.span,
                            format!("a `{from}` can't be promoted to a `{to}`"),
                        );
                        return Err(if narrows(from, *to) {
                            diag.hint("use `underpromote`, which may change the value")
                        } else {
                            diag
                        });
                    }
                    // Slots are already extended to 64 bits, so there is nothing to do.
                    return Ok((src, *to));
                }
                if !narrows(from, *to) {
                    let diag = Diag::blunder(
                        expr.span,
                        format!("a `{from}` can't be underpromoted to a `{to}`"),
                    );
                    return Err(if widens(from, *to) { diag.hint("use `promote`") } else { diag });
                }
                let dst = self.slot();
                self.code.push(Inst::Truncate { ty: *to, dst, src });
                Ok((Operand::Slot(dst), *to))
            }
        }
    }

    fn binary(&mut self, op: &'static str, ty: Type, a: Operand, b: Operand) -> Operand {
        let dst = self.slot();
        self.code.push(Inst::Binary { op, ty, dst, a, b });
        Operand::Slot(dst)
    }

    fn call(&mut self, name: &Name, args: &[Expr]) -> Result<Option<(Operand, Type)>, Diag> {
        let count = |wanted: usize| {
            if args.len() == wanted {
                return Ok(());
            }
            let s = if wanted == 1 { "" } else { "s" };
            let message =
                format!("`{}` takes {wanted} argument{s}, not {}", name.text, args.len());
            Err(Diag::blunder(name.span, message))
        };
        match name.text.as_str() {
            "print" => {
                count(1)?;
                let ExprKind::Str(bytes) = &args[0].kind else {
                    return Err(Diag::blunder(args[0].span, "`print` needs a string in quotes")
                        .hint("use `print_int` for numbers"));
                };
                let id = self.string(bytes.clone());
                self.code.push(Inst::Print(id));
                return Ok(None);
            }
            "print_int" => {
                count(1)?;
                let value = self.typed(&args[0], WHITE_ROOK)?;
                self.code.push(Inst::PrintInt(value));
                return Ok(None);
            }
            "count" | "first" => {
                let message = format!("`{}` is not supported yet", name.text);
                return Err(Diag::blunder(name.span, message));
            }
            _ => {}
        }
        let all = self.all;
        let Some(function) = all.iter().find(|f| f.name.text == name.text) else {
            let known = all.iter().map(|f| f.name.text.as_str()).chain(BUILTINS[..2].iter().copied());
            let diag = Diag::blunder(name.span, format!("no function named `{}`", name.text));
            return Err(suggest(diag, &name.text, known));
        };
        count(function.params.len())?;
        let mut operands = Vec::new();
        for (arg, (ty, _)) in args.iter().zip(&function.params) {
            operands.push(self.typed(arg, *ty)?);
        }
        let dst = self.slot();
        self.code.push(Inst::Call { function: name.text.clone(), args: operands, dst });
        Ok(function.result.map(|ty| (Operand::Slot(dst), ty)))
    }
}

enum Kind {
    Logic,
    Compare,
    Math,
}

fn kind(op: &str) -> Kind {
    match op {
        "&&" | "||" => Kind::Logic,
        "==" | "!=" | "<" | "<=" | ">" | ">=" => Kind::Compare,
        _ => Kind::Math,
    }
}

/// True if every value of `from` fits in the larger type `to`.
fn widens(from: Type, to: Type) -> bool {
    match (from, to) {
        (Type::Int { signed: s1, bits: b1 }, Type::Int { signed: s2, bits: b2 }) => {
            b1 < b2 && (s1 == s2 || s2)
        }
        _ => false,
    }
}

/// True for a smaller type, or the other color at the same size.
fn narrows(from: Type, to: Type) -> bool {
    match (from, to) {
        (Type::Int { bits: b1, .. }, Type::Int { bits: b2, .. }) => b2 <= b1 && from != to,
        _ => false,
    }
}

fn constant(value: i128, ty: Type, span: Span) -> Result<(Operand, Type), Diag> {
    let Type::Int { signed, bits } = ty else { unreachable!("numbers always get a number type") };
    let (min, max) = match signed {
        true => (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1),
        false => (0, (1i128 << bits) - 1),
    };
    if value < min || value > max {
        return Err(Diag::blunder(span, format!("{value} does not fit in a `{ty}`"))
            .hint(format!("it holds {min} to {max}")));
    }
    Ok((Operand::Const(value as i64), ty))
}

/// Adds a "did you mean" hint if a known name is close to the one written.
fn suggest<'a>(diag: Diag, name: &str, known: impl Iterator<Item = &'a str>) -> Diag {
    let best = known.map(|k| (distance(name, k), k)).min();
    match best {
        Some((d, k)) if d <= 2 && d < name.len() => diag.hint(format!("did you mean `{k}`?")),
        _ => diag,
    }
}

/// Edit distance: how many letters to add, drop or change to turn `a` into `b`.
fn distance(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.bytes().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.bytes().enumerate() {
            let changed = diagonal + usize::from(x != y);
            diagonal = row[j + 1];
            row[j + 1] = changed.min(row[j] + 1).min(diagonal + 1);
        }
    }
    row[b.len()]
}
