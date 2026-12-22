//! Middlegame: check the syntax tree and lower it to a simple intermediate form.
//!
//! Each function becomes a flat list of instructions working on numbered 8-byte slots. A slot
//! always holds its value extended to 64 bits according to its type. Arrays and pieces are laid out
//! in memory over several slots, and an operand for one is its address.

use crate::diag::{translation_hint, Diag, Span};
use crate::source::Source;
use crate::Target;
use crate::parser::{Body, Expr, ExprKind, Function, Name, Piece, Program, Stmt, StmtKind, Type};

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
    /// `op` is `count` or `first`.
    Squares { op: &'static str, dst: usize, board: Operand },
    /// The address of a slot.
    Address { dst: usize, slot: usize },
    StringAddress { dst: usize, id: StrId },
    ProgramAddress { dst: usize, id: usize },
    /// The address of an entry in `Module::data`.
    DataAddress { dst: usize, id: usize },
    /// The address of an entry in `Module::globals`.
    GlobalAddress { dst: usize, id: usize },
    Load { ty: Type, dst: usize, address: Operand, offset: u64 },
    Store { ty: Type, address: Operand, offset: u64, src: Operand },
    /// Copy bytes one at a time from the lowest address up.
    CopyMemory { dst: Operand, src: Operand, bytes: u64 },
    Label(Label),
    Jump(Label),
    JumpIfFalse(Operand, Label),
    Call { function: String, args: Vec<Operand>, dst: usize },
    Print(StrId),
    PrintInt(Operand),
    /// Print the zero-terminated string at this address.
    PrintAt(Operand),
    /// Assembly text from line `line` of `file`. Its result is left in `rax`.
    Asm { code: String, file: String, line: usize, inputs: Vec<(String, Operand)>, ty: Type, dst: usize },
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
    /// Arrays and pieces from the book, which never change.
    pub data: Vec<Vec<u8>>,
    /// Global variables, with the values they start with.
    pub globals: Vec<Global>,
}

#[derive(Debug)]
pub enum Global {
    Bytes(Vec<u8>),
    /// The address of a string.
    Text(StrId),
}

enum BookValue {
    Number(i64),
    Text(Vec<u8>),
    /// Index into `Source::programs`.
    Program(usize),
    /// Index into `Module::data`.
    Data(usize),
    /// Index into `Module::globals`. The value itself isn't known while compiling.
    Global(usize),
}

struct Book {
    name: Name,
    ty: Type,
    value: BookValue,
}

const BUILTINS: &[&str] = &["print", "print_int", "count", "first"];
const REGISTERS: &[&str] = &[
    "rax", "rbx", "rcx", "rdx", "rsi", "rdi", "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15",
];
const WHITE_BISHOP: Type = Type::Int { signed: true, bits: 32 };
const WHITE_ROOK: Type = Type::Int { signed: true, bits: 64 };
const BLACK_ROOK: Type = Type::Int { signed: false, bits: 64 };
const BLACK_PAWN: Type = Type::Int { signed: false, bits: 8 };

/// The largest array or piece, since variables live on an 8 MiB stack.
const MAX_SIZE: u64 = 1 << 20;

fn string_type() -> Type {
    Type::Queen(Box::new(BLACK_PAWN))
}

/// Size and alignment in bytes.
type Layout = (u64, u64);

struct PieceLayout {
    name: String,
    layout: Layout,
    fields: Vec<(String, Type, u64)>,
}

/// Works out a type's layout, using `piece` for the pieces inside it.
fn layout(
    ty: &Type,
    span: Span,
    piece: &mut dyn FnMut(&str) -> Result<Layout, Diag>,
) -> Result<Layout, Diag> {
    Ok(match ty {
        Type::Int { bits, .. } => (u64::from(bits / 8), u64::from(bits / 8)),
        Type::King => (1, 1),
        Type::Board | Type::Queen(_) => (8, 8),
        Type::Piece(name) => piece(name)?,
        Type::Array(element, length) => {
            let (size, align) = layout(element, span, piece)?;
            match size.checked_mul(*length) {
                Some(total) if total <= MAX_SIZE => (total, align),
                _ => return Err(too_big(ty, span)),
            }
        }
    })
}

fn too_big(ty: &Type, span: Span) -> Diag {
    Diag::blunder(span, format!("`{ty}` is too big"))
        .hint(format!("the limit is {MAX_SIZE} bytes"))
}

/// Lays out piece `index` and any pieces inside it, adding them to `done`.
fn lay_out_piece(
    pieces: &[Piece],
    index: usize,
    busy: &mut Vec<usize>,
    done: &mut Vec<PieceLayout>,
) -> Result<Layout, Diag> {
    let piece = &pieces[index];
    if let Some(finished) = done.iter().find(|p| p.name == piece.name.text) {
        return Ok(finished.layout);
    }
    if busy.contains(&index) {
        let message = format!("`{}` contains itself", piece.name.text);
        return Err(Diag::blunder(piece.name.span, message)
            .hint(format!("point to it with `queen<{}>`", piece.name.text)));
    }
    busy.push(index);
    let (mut size, mut align, mut fields) = (0u64, 1, Vec::<(String, Type, u64)>::new());
    for (ty, name) in &piece.fields {
        if fields.iter().any(|f| f.0 == name.text) {
            return Err(Diag::blunder(name.span, format!("`{}` is already a field", name.text)));
        }
        let (field_size, field_align) = layout(ty, name.span, &mut |inner| {
            let inner = pieces.iter().position(|p| p.name.text == inner).expect("checked earlier");
            lay_out_piece(pieces, inner, busy, done)
        })?;
        let offset = size.next_multiple_of(field_align);
        fields.push((name.text.clone(), ty.clone(), offset));
        size = offset + field_size;
        align = align.max(field_align);
    }
    busy.pop();
    let layout = (size.next_multiple_of(align), align);
    if layout.0 > MAX_SIZE {
        return Err(too_big(&Type::Piece(piece.name.text.clone()), piece.name.span));
    }
    done.push(PieceLayout { name: piece.name.text.clone(), layout, fields });
    Ok(layout)
}

/// True for types that don't fit in one slot and are handled by address.
fn in_memory(ty: &Type) -> bool {
    matches!(ty, Type::Array(..) | Type::Piece(_))
}

/// Checks and lowers a whole program. Returns it with any warnings, or every blunder found.
pub fn lower(
    program: &Program,
    source: &Source,
    target: Target,
) -> Result<(Module, Vec<Diag>), Vec<Diag>> {
    let mut blunders = Vec::new();
    for (i, piece) in program.pieces.iter().enumerate() {
        let name = &piece.name;
        if let Some(first) = program.pieces[..i].iter().find(|p| p.name.text == name.text) {
            blunders.push(already_defined(name, &first.name));
        }
    }
    for name in &program.piece_uses {
        if program.pieces.iter().all(|p| p.name.text != name.text) {
            let known = program.pieces.iter().map(|p| p.name.text.as_str());
            let diag = Diag::blunder(name.span, format!("no piece named `{}`", name.text));
            blunders.push(suggest(diag, &name.text, known));
        }
    }
    let mut pieces = Vec::new();
    if blunders.is_empty() {
        for index in 0..program.pieces.len() {
            let result = lay_out_piece(&program.pieces, index, &mut Vec::new(), &mut pieces);
            if let Err(diag) = result {
                // Pieces that use a broken piece report the same blunder again.
                if blunders.iter().all(|b: &Diag| b.span != diag.span) {
                    blunders.push(diag);
                }
            }
        }
    }
    for (i, f) in program.functions.iter().enumerate() {
        let params = f.params.iter().map(|(ty, name)| (ty, name));
        for (ty, name) in params.chain(f.result.iter().map(|ty| (ty, &f.name))) {
            if in_memory(ty) {
                let message = format!("functions can't take or return a whole `{ty}`");
                blunders.push(
                    Diag::blunder(name.span, message)
                        .hint(format!("pass its address as a `queen<{ty}>`")),
                );
            }
        }
        let name = &f.name;
        if BUILTINS.contains(&name.text.as_str()) {
            blunders.push(Diag::blunder(name.span, format!("`{}` is built in", name.text)));
        }
        if let Some(first) = program.functions[..i].iter().find(|g| g.name.text == name.text) {
            blunders.push(already_defined(name, &first.name));
        }
    }
    for (i, book) in program.books.iter().enumerate() {
        let name = &book.name;
        if let Some(first) = program.books[..i].iter().find(|b| b.name.text == name.text) {
            blunders.push(already_defined(name, &first.name));
        }
    }
    if target != Target::Linux {
        if let Some(f) = program.functions.iter().find(|f| f.name.text == "resigned") {
            if f.result.is_some() || !f.params.is_empty() {
                let message = "`resigned` has the wrong parameters or result";
                blunders.push(
                    Diag::blunder(f.name.span, message)
                        .hint("`resign` calls it here, so it must be `resigned()`"),
                );
            }
        }
        if let Some(f) = program.functions.iter().find(|f| f.name.text == "console") {
            if f.result.is_some() || !matches!(&f.params[..], [(ty, _)] if *ty == BLACK_PAWN) {
                let message = "`console` has the wrong parameters or result";
                blunders.push(
                    Diag::blunder(f.name.span, message)
                        .hint("`print` calls it here, so it must be `console(black pawn letter)`"),
                );
            }
        }
    }
    if !blunders.is_empty() {
        // The code can't be checked properly against broken definitions.
        return Err(blunders);
    }
    let mut module = Module { functions: Vec::new(), strings: Vec::new(), data: Vec::new(), globals: Vec::new() };
    let mut warnings = Vec::new();
    let mut books = Vec::new();
    for book in &program.books {
        let mut lowerer = Lowerer {
            all: &program.functions,
            pieces: &pieces,
            books: &books,
            addressed: &[],
            function: None,
            target,
            source,
            strings: &mut module.strings,
            blunders: &mut blunders,
            unknown: Vec::new(),
            warnings: &mut warnings,
            vars: Vec::new(),
            scope_start: 0,
            loops: Vec::new(),
            next_slot: 0,
            max_slots: 0,
            next_label: 0,
            code: Vec::new(),
        };
        let result = if book.global {
            lowerer.global(book, &mut module.globals)
        } else {
            lowerer.book(book, &mut module.data)
        };
        let value = result.unwrap_or_else(|mut diag| {
            let later = program.books.iter().any(|b| {
                diag.message == format!("no variable named `{}`", b.name.text)
            });
            if later {
                diag.hint = Some("a book value can only use ones defined above it".into());
            }
            lowerer.report(diag);
            // Define it anyway, so that uses of it don't look wrong too.
            BookValue::Number(0)
        });
        books.push(Book { name: book.name.clone(), ty: book.ty.clone(), value });
    }
    for function in program.functions.iter().map(Some).chain([None]) {
        let body = function.map_or(&program.opening, |f| &f.body);
        let mut lowerer = Lowerer {
            all: &program.functions,
            pieces: &pieces,
            books: &books,
            addressed: &body.addressed,
            function,
            target,
            source,
            strings: &mut module.strings,
            blunders: &mut blunders,
            unknown: Vec::new(),
            warnings: &mut warnings,
            vars: Vec::new(),
            scope_start: 0,
            loops: Vec::new(),
            next_slot: 0,
            max_slots: 0,
            next_label: 0,
            code: Vec::new(),
        };
        lowerer.body(body);
        let (slots, code) = (lowerer.max_slots, lowerer.code);
        module.functions.push(Func {
            name: function.map(|f| f.name.text.clone()),
            params: function.map_or(0, |f| f.params.len()),
            slots,
            code,
        });
    }
    if blunders.is_empty() {
        Ok((module, warnings))
    } else {
        Err(blunders)
    }
}

fn already_defined(name: &Name, first: &Name) -> Diag {
    Diag::blunder(name.span, format!("`{}` is already defined", name.text))
        .see(first.span, "it is first defined")
}

struct Var {
    name: String,
    span: Span,
    /// True once the value has been read, or for a parameter.
    used: bool,
    ty: Type,
    slot: usize,
}

/// Somewhere a value can be read from or written to.
#[derive(Clone, Copy)]
enum Place {
    Slot(usize),
    Memory { address: Operand, offset: u64 },
}

struct Loop {
    next_turn: Label,
    end: Label,
    has_draw: bool,
}

struct Lowerer<'a> {
    all: &'a [Function],
    pieces: &'a [PieceLayout],
    /// Variables that pointers may change behind the compiler's back.
    addressed: &'a [String],
    books: &'a [Book],
    function: Option<&'a Function>,
    target: Target,
    source: &'a Source,
    strings: &'a mut Vec<Vec<u8>>,
    blunders: &'a mut Vec<Diag>,
    /// Unknown names already reported in this function.
    unknown: Vec<String>,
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
    /// Records a blunder so that checking can go on.
    fn report(&mut self, diag: Diag) {
        // One message per unknown name is enough.
        if diag.message.starts_with("no variable named") {
            if self.unknown.contains(&diag.message) {
                return;
            }
            self.unknown.push(diag.message.clone());
        }
        self.blunders.push(diag);
    }

    fn body(&mut self, body: &Body) {
        for (ty, name) in self.function.map_or(&[][..], |f| &f.params) {
            let slot = self.slot();
            self.declare(name, ty, slot);
            if let Some(var) = self.vars.last_mut() {
                var.used = true;
            }
        }
        let ended = self.block(&body.stmts);
        match self.function {
            None => self.code.push(Inst::Exit(Operand::Const(0))),
            Some(Function { result: None, .. }) => self.code.push(Inst::Return(Operand::Const(0))),
            Some(Function { name, .. }) if !ended => {
                let message = format!("`{}` can end without a result", name.text);
                self.report(
                    Diag::blunder(name.span, message)
                        .hint("every path needs a `checkmate value;`"),
                );
            }
            Some(_) => {}
        }
    }

    /// Works out a book value by lowering it and checking that nothing is left to do at run time.
    fn book(
        &mut self,
        book: &crate::parser::Book,
        data: &mut Vec<Vec<u8>>,
    ) -> Result<BookValue, Diag> {
        let (ty, value) = (&book.ty, &book.value);
        let unknown = || {
            Diag::blunder(value.span, "this can't be worked out before the program runs")
                .hint("a book value can use numbers, squares, letters, math and other book values")
        };
        if let (ExprKind::Str(text), true) = (&value.kind, *ty == string_type()) {
            return Ok(BookValue::Text(text.clone()));
        }
        if let ExprKind::Program(id) = &value.kind {
            if self.target == Target::Task {
                return Err(Diag::blunder(value.span, "a program for PwnSlopSy can't carry others")
                    .hint("to use what is in the file, leave out `to` and the name"));
            }
            return Ok(BookValue::Program(*id));
        }
        if !in_memory(ty) {
            return match self.typed(value, ty)? {
                Operand::Const(number) if self.code.is_empty() => Ok(BookValue::Number(number)),
                _ => Err(unknown()),
            };
        }
        let (size, _) = self.layout(ty, book.name.span)?;
        // Build it at address 0, then carry out the resulting writes on these bytes.
        self.build(value, ty, Place::Memory { address: Operand::Const(0), offset: 0 })?;
        let mut bytes = vec![0; size as usize];
        for inst in &self.code {
            match inst {
                Inst::Store {
                    ty,
                    address: Operand::Const(address),
                    offset,
                    src: Operand::Const(src),
                } => {
                    let start = *address as usize + *offset as usize;
                    let (size, _) = self.layout(ty, value.span)?;
                    let src = &src.to_le_bytes()[..size as usize];
                    bytes[start..start + src.len()].copy_from_slice(src);
                }
                Inst::CopyMemory {
                    dst: Operand::Const(dst),
                    src: Operand::Const(src),
                    bytes: count,
                } => {
                    for i in 0..*count as usize {
                        bytes[*dst as usize + i] = bytes[*src as usize + i];
                    }
                }
                _ => return Err(unknown()),
            }
        }
        data.push(bytes);
        Ok(BookValue::Data(data.len() - 1))
    }

    /// Works out what a global variable starts with.
    fn global(
        &mut self,
        global: &crate::parser::Book,
        globals: &mut Vec<Global>,
    ) -> Result<BookValue, Diag> {
        let (size, _) = self.layout(&global.ty, global.name.span)?;
        let mut data = Vec::new();
        globals.push(match self.book(global, &mut data)? {
            BookValue::Number(n) => Global::Bytes(n.to_le_bytes()[..size as usize].to_vec()),
            BookValue::Text(text) => Global::Text(self.string(text)),
            _ => Global::Bytes(data.pop().expect("arrays and pieces are data")),
        });
        Ok(BookValue::Global(globals.len() - 1))
    }

    /// The book value or global variable a name means, unless a variable has the same name.
    fn find_book(&self, name: &str) -> Option<&Book> {
        if self.lookup(name).is_some() {
            return None;
        }
        self.books.iter().find(|b| b.name.text == name)
    }

    /// Book values can be read, but not written to.
    fn check_writable(&self, target: &Expr) -> Result<(), Diag> {
        let mut root = target;
        while let ExprKind::Index(base, _) | ExprKind::Field(base, _) = &root.kind {
            root = base;
        }
        match &root.kind {
            ExprKind::Var(name) => match self.find_book(name) {
                Some(Book { value: BookValue::Global(_), .. }) => Ok(()),
                // Following a pointer from the book is fine.
                Some(book) if in_memory(&book.ty) || std::ptr::eq(root, target) => {
                    Err(Diag::blunder(target.span, format!("`{name}` is a book value"))
                        .hint("book values never change"))
                }
                _ => Ok(()),
            },
            _ => Ok(()),
        }
    }

    fn slot(&mut self) -> usize {
        self.next_slot += 1;
        self.max_slots = self.max_slots.max(self.next_slot);
        self.next_slot - 1
    }

    /// Reserves memory for a value and returns the slot where it starts.
    fn memory(&mut self, size: u64) -> usize {
        self.next_slot += size.div_ceil(8) as usize;
        self.max_slots = self.max_slots.max(self.next_slot);
        // Slots count down in memory, so the last one has the lowest address.
        self.next_slot - 1
    }

    fn layout(&self, ty: &Type, span: Span) -> Result<Layout, Diag> {
        let pieces = self.pieces;
        layout(ty, span, &mut |name| Ok(piece_layout(pieces, name).layout))
    }

    fn address(&mut self, slot: usize) -> Operand {
        let dst = self.slot();
        self.code.push(Inst::Address { dst, slot });
        Operand::Slot(dst)
    }

    /// Resigns unless `ok` is true.
    fn require(&mut self, ok: Operand, span: Span, reason: &str) {
        if matches!(ok, Operand::Const(1..) | Operand::Const(..=-1)) {
            return;
        }
        let (bad, good) = (self.label(), self.label());
        self.code.push(Inst::JumpIfFalse(ok, bad));
        self.code.push(Inst::Jump(good));
        self.code.push(Inst::Label(bad));
        self.resign(span, reason.as_bytes());
        self.code.push(Inst::Label(good));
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
        let (file, line) = self.source.name_and_line(span.start);
        let mut message = format!("resigns at {file}:{line}: ").into_bytes();
        message.extend_from_slice(reason);
        message.push(b'\n');
        let id = self.string(message);
        self.code.push(Inst::Resign(id));
    }

    fn declare(&mut self, name: &Name, ty: &Type, slot: usize) {
        let mut block = self.vars[self.scope_start..].iter();
        if let Some(first) = block.find(|v| v.name == name.text) {
            let message = format!("`{}` is already declared in this block", name.text);
            let diag = Diag::blunder(name.span, message).see(first.span, "it is first declared");
            self.report(diag);
        }
        let (name, span) = (name.text.clone(), name.span);
        self.vars.push(Var { name, span, used: false, ty: ty.clone(), slot });
    }

    fn lookup(&self, name: &str) -> Option<&Var> {
        self.vars.iter().rev().find(|v| v.name == name)
    }

    fn var(&mut self, name: &str, span: Span) -> Result<(usize, Type), Diag> {
        if let Some(var) = self.vars.iter_mut().rev().find(|v| v.name == name) {
            var.used = true;
        }
        self.lookup(name).map(|v| (v.slot, v.ty.clone())).ok_or_else(|| {
            let books = self.books.iter().map(|b| b.name.text.as_str());
            let known = self.vars.iter().map(|v| v.name.as_str()).chain(books);
            suggest(Diag::blunder(span, format!("no variable named `{name}`")), name, known)
        })
    }

    /// Returns true if execution can't continue past the end of the block.
    fn block(&mut self, stmts: &[Stmt]) -> bool {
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
            ended |= self.statement(stmt).unwrap_or_else(|diag| {
                self.report(diag);
                if let StmtKind::Declare { ty, name, .. } = &stmt.kind {
                    // Declare it anyway, so that later uses don't look wrong too.
                    let slot = self.slot();
                    self.declare(name, ty, slot);
                }
                matches!(stmt.kind, StmtKind::Checkmate(_))
            });
            // Free temporaries, but keep the slots of a newly declared variable.
            let declared = match &stmt.kind {
                StmtKind::Declare { ty, .. } => {
                    self.layout(ty, stmt.span).map_or(1, |(size, _)| size.div_ceil(8))
                }
                _ => 0,
            };
            self.next_slot = before + declared as usize;
        }
        for var in self.vars.drain(vars..).filter(|v| !v.used && !v.name.starts_with('_')) {
            self.warnings.push(
                Diag::dubious(var.span, format!("`{}` is never read", var.name))
                    .hint("remove it, or start its name with `_` if that is on purpose"),
            );
        }
        self.next_slot = slots;
        self.scope_start = outer_start;
        ended
    }

    /// Returns true if execution can't continue after the statement.
    fn statement(&mut self, stmt: &Stmt) -> Result<bool, Diag> {
        match &stmt.kind {
            StmtKind::Declare { ty, name, value } => {
                let (size, _) = self.layout(ty, name.span)?;
                if in_memory(ty) {
                    let slot = self.memory(size);
                    let address = self.address(slot);
                    self.build(value, ty, Place::Memory { address, offset: 0 })?;
                    self.declare(name, ty, slot);
                } else {
                    let before = self.next_slot;
                    let src = self.typed(value, ty)?;
                    self.next_slot = before;
                    let dst = self.slot();
                    self.declare(name, ty, dst);
                    self.code.push(Inst::Copy { dst, src });
                }
            }
            StmtKind::Assign { target, value } => {
                // Setting a variable doesn't count as reading it.
                let set_only = match &target.kind {
                    ExprKind::Var(name) => self.vars.iter().rposition(|v| v.name == *name),
                    _ => None,
                }
                .filter(|i| !self.vars[*i].used);
                self.check_writable(target)?;
                let (place, ty) = self.place(target)?;
                if let Some(i) = set_only {
                    self.vars[i].used = false;
                }
                let src = self.typed(value, &ty)?;
                self.write(place, &ty, src, target.span)?;
            }
            StmtKind::Castle(a, b) => {
                self.check_writable(a)?;
                self.check_writable(b)?;
                let (place_a, ty_a) = self.place(a)?;
                let (place_b, ty_b) = self.place(b)?;
                if ty_a != ty_b {
                    let message = format!("can't castle a `{ty_a}` with a `{ty_b}`");
                    return Err(Diag::blunder(b.span, message));
                }
                let old = self.read(place_a, &ty_a);
                let keep = if in_memory(&ty_a) {
                    let (size, _) = self.layout(&ty_a, a.span)?;
                    let slot = self.memory(size);
                    let dst = self.address(slot);
                    self.code.push(Inst::CopyMemory { dst, src: old, bytes: size });
                    dst
                } else {
                    let dst = self.slot();
                    self.code.push(Inst::Copy { dst, src: old });
                    Operand::Slot(dst)
                };
                let new = self.read(place_b, &ty_b);
                self.write(place_a, &ty_a, new, a.span)?;
                self.write(place_b, &ty_b, keep, b.span)?;
            }
            StmtKind::Check { cond, then, otherwise } => {
                let (no, end) = (self.label(), self.label());
                let cond = self.condition(cond);
                self.code.push(Inst::JumpIfFalse(cond, no));
                let then_ended = self.block(then);
                self.code.push(Inst::Jump(end));
                self.code.push(Inst::Label(no));
                let else_ended = self.block(otherwise);
                self.code.push(Inst::Label(end));
                return Ok(then_ended && else_ended);
            }
            StmtKind::Perpetual { cond, body } => {
                let (next_turn, end) = (self.label(), self.label());
                self.code.push(Inst::Label(next_turn));
                let forever = matches!(cond.kind, ExprKind::Bool(true));
                let cond = self.condition(cond);
                self.code.push(Inst::JumpIfFalse(cond, end));
                self.loops.push(Loop { next_turn, end, has_draw: false });
                self.block(body);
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
                if matches!(expr.kind, ExprKind::Asm { .. }) {
                    self.asm(expr)?;
                    return Ok(false);
                }
                let ExprKind::Call(name, args) = &expr.kind else {
                    if let ExprKind::Var(name) = &expr.kind {
                        self.var(name, expr.span)?;
                    }
                    return Err(Diag::blunder(expr.span, "this value is never used"));
                };
                self.call(name, args)?;
            }
        }
        Ok(false)
    }

    /// Lowers a condition. A bad one is reported here, so the blocks after it still get checked.
    fn condition(&mut self, cond: &Expr) -> Operand {
        self.typed(cond, &Type::King).unwrap_or_else(|diag| {
            self.report(diag);
            Operand::Const(0)
        })
    }

    fn checkmate(&mut self, value: Option<&Expr>, span: Span) -> Result<(), Diag> {
        let result = self.function.map_or(Some(WHITE_BISHOP), |f| f.result.clone());
        let value = match (value, result) {
            (Some(value), Some(ty)) => {
                let operand = self.typed(value, &ty)?;
                if let ExprKind::AddressOf(target) = &value.kind {
                    if matches!(target.kind, ExprKind::Var(_)) {
                        self.warnings.push(Diag::dubious(
                            value.span,
                            "this variable is gone once the function ends",
                        ));
                    }
                }
                let linux = self.target == Target::Linux && self.function.is_none();
                if let (true, ExprKind::Int(status @ 256..)) = (linux, &value.kind) {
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
    fn typed(&mut self, expr: &Expr, want: &Type) -> Result<Operand, Diag> {
        let (operand, ty) = self.expr(expr, Some(want))?;
        if ty == *want {
            return Ok(operand);
        }
        let diag = Diag::blunder(expr.span, format!("expected a `{want}`, found a `{ty}`"));
        Err(if widens(&ty, want) {
            diag.hint(format!("write `promote ... to {want}`"))
        } else if narrows(&ty, want) && matches!((&ty, want), (Type::Int { .. }, Type::Int { .. })) {
            diag.hint(format!("`underpromote ... to {want}` would drop any extra bits"))
        } else {
            diag
        })
    }

    /// The type an expression has by itself. `None` if it depends on context, like a number's.
    fn natural(&self, expr: &Expr) -> Option<Type> {
        match &expr.kind {
            ExprKind::Int(_) | ExprKind::Vacant | ExprKind::Array(_) | ExprKind::Fill(..) => None,
            ExprKind::Str(_) | ExprKind::Program(_) => Some(string_type()),
            ExprKind::Byte(_) => Some(BLACK_PAWN),
            ExprKind::Board(_) => Some(Type::Board),
            ExprKind::Piece(name, _) => Some(Type::Piece(name.text.clone())),
            ExprKind::Index(base, _) => match self.natural(base)? {
                Type::Array(element, _) | Type::Queen(element) => Some(*element),
                _ => None,
            },
            ExprKind::Field(base, field) => {
                let mut ty = self.natural(base)?;
                if let Type::Queen(target) = ty {
                    ty = *target;
                }
                let Type::Piece(piece) = ty else { return None };
                let fields = &piece_layout(self.pieces, &piece).fields;
                fields.iter().find(|f| f.0 == field.text).map(|f| f.1.clone())
            }
            ExprKind::Deref(value) => match self.natural(value)? {
                Type::Queen(target) => Some(*target),
                _ => None,
            },
            ExprKind::AddressOf(value) => Some(Type::Queen(Box::new(self.natural(value)?))),
            ExprKind::Bool(_) | ExprKind::Unary("!", _) => Some(Type::King),
            ExprKind::Var(name) => match self.lookup(name) {
                Some(var) => Some(var.ty.clone()),
                None => self.find_book(name).map(|b| b.ty.clone()),
            },
            ExprKind::Asm { result, .. } => result.clone(),
            ExprKind::Unary(_, value) => self.natural(value),
            ExprKind::Binary(op, a, b) => match kind(op) {
                Kind::Compare | Kind::Logic => Some(Type::King),
                Kind::Math => self.natural(a).or_else(|| self.natural(b)),
            },
            ExprKind::Call(name, _) if matches!(name.text.as_str(), "count" | "first") => {
                Some(BLACK_PAWN)
            }
            ExprKind::Call(name, _) => {
                self.all.iter().find(|f| f.name.text == name.text).and_then(|f| f.result.clone())
            }
            ExprKind::Convert { to, .. } => Some(to.clone()),
        }
    }

    /// Lowers an expression. `want` gives numbers a type; the caller checks the one returned.
    fn expr(&mut self, expr: &Expr, want: Option<&Type>) -> Result<(Operand, Type), Diag> {
        let number_type = want.filter(|t| matches!(t, Type::Int { .. })).cloned().unwrap_or(WHITE_ROOK);
        match &expr.kind {
            ExprKind::Int(value) => constant(i128::from(*value), number_type, expr.span),
            ExprKind::Bool(value) => Ok((Operand::Const(i64::from(*value)), Type::King)),
            ExprKind::Str(bytes) => {
                let (dst, id) = (self.slot(), self.string(bytes.clone()));
                self.code.push(Inst::StringAddress { dst, id });
                Ok((Operand::Slot(dst), string_type()))
            }
            ExprKind::Program(_) => unreachable!("only a book value can be a program"),
            ExprKind::Asm { .. } => self
                .asm(expr)?
                .ok_or_else(|| {
                    Diag::blunder(expr.span, "this `asm` has no result to use")
                        .hint("write `asm(...) to type` to read `rax`")
                }),
            ExprKind::Var(_) | ExprKind::Index(..) | ExprKind::Field(..) | ExprKind::Deref(_) => {
                if let ExprKind::Var(name) = &expr.kind {
                    if let Some(Book { ty, value, .. }) = self.find_book(name) {
                        let ty = ty.clone();
                        match value {
                            BookValue::Number(number) => return Ok((Operand::Const(*number), ty)),
                            BookValue::Text(text) => {
                                let text = text.clone();
                                let (dst, id) = (self.slot(), self.string(text));
                                self.code.push(Inst::StringAddress { dst, id });
                                return Ok((Operand::Slot(dst), ty));
                            }
                            BookValue::Program(id) => {
                                let id = *id;
                                let dst = self.slot();
                                self.code.push(Inst::ProgramAddress { dst, id });
                                return Ok((Operand::Slot(dst), ty));
                            }
                            BookValue::Data(_) | BookValue::Global(_) => {}
                        }
                    }
                }
                let (place, ty) = self.place(expr)?;
                let value = self.read(place, &ty);
                if let ExprKind::Var(name) = &expr.kind {
                    if self.addressed.contains(name) && !in_memory(&ty) {
                        // A pointer may have changed only the variable's own bytes, and may change
                        // them again before this value is used.
                        let dst = self.slot();
                        self.code.push(Inst::Truncate { ty: ty.clone(), dst, src: value });
                        return Ok((Operand::Slot(dst), ty));
                    }
                }
                Ok((value, ty))
            }
            ExprKind::Byte(value) => Ok((Operand::Const(i64::from(*value)), BLACK_PAWN)),
            ExprKind::Vacant => match want {
                Some(ty @ Type::Queen(_)) => Ok((Operand::Const(0), ty.clone())),
                Some(ty) => {
                    Err(Diag::blunder(expr.span, format!("expected a `{ty}`, found `vacant`")))
                }
                None => Err(Diag::blunder(expr.span, "`vacant` needs a `queen` type here")),
            },
            ExprKind::AddressOf(target) => {
                let (place, ty) = self.place(target)?;
                let address = match place {
                    Place::Slot(slot) => self.address(slot),
                    Place::Memory { address, offset: 0 } => address,
                    Place::Memory { address, offset } => {
                        self.binary("+", BLACK_ROOK, address, Operand::Const(offset as i64))
                    }
                };
                Ok((address, Type::Queen(Box::new(ty))))
            }
            ExprKind::Board(squares) => {
                let (mut fixed, mut rest) = (0u64, Vec::new());
                for square in squares {
                    match self.square(square)? {
                        Operand::Const(square) => fixed |= 1 << square,
                        square => rest.push(square),
                    }
                }
                let mut board = Operand::Const(fixed as i64);
                for square in rest {
                    let bit = self.binary("<<", Type::Board, Operand::Const(1), square);
                    board = self.binary("|", Type::Board, board, bit);
                }
                Ok((board, Type::Board))
            }
            ExprKind::Array(_) | ExprKind::Fill(..) | ExprKind::Piece(..) => {
                let ty = match (self.natural(expr), want) {
                    (Some(ty), _) => ty,
                    (None, Some(ty @ Type::Array(..))) => ty.clone(),
                    (None, Some(ty)) => {
                        let message = format!("expected a `{ty}`, found an array");
                        return Err(Diag::blunder(expr.span, message));
                    }
                    (None, None) => {
                        return Err(Diag::blunder(expr.span, "an array can't be used here"))
                    }
                };
                let (size, _) = self.layout(&ty, expr.span)?;
                let slot = self.memory(size);
                let address = self.address(slot);
                self.build(expr, &ty, Place::Memory { address, offset: 0 })?;
                Ok((address, ty))
            }
            ExprKind::Unary("-", value) if matches!(value.kind, ExprKind::Int(_)) => {
                let ExprKind::Int(value) = value.kind else { unreachable!() };
                constant(-i128::from(value), number_type, expr.span)
            }
            ExprKind::Unary("!", value) => {
                let a = self.typed(value, &Type::King)?;
                Ok((self.binary("==", Type::King, a, Operand::Const(0)), Type::King))
            }
            ExprKind::Unary(op, value) => {
                let (a, ty) = self.expr(value, want)?;
                match (&ty, *op) {
                    (Type::Int { signed: true, .. }, "-") => {
                        Ok((self.binary("-", ty.clone(), Operand::Const(0), a), ty))
                    }
                    (Type::Int { .. } | Type::Board, "~") => {
                        Ok((self.binary("^", ty.clone(), a, Operand::Const(-1)), ty))
                    }
                    _ => Err(Diag::blunder(expr.span, format!("`{op}` doesn't work on a `{ty}`"))),
                }
            }
            ExprKind::Binary(op, a, b) => match kind(op) {
                Kind::Logic => {
                    let (dst, end) = (self.slot(), self.label());
                    let src = self.typed(a, &Type::King)?;
                    if let Operand::Const(left) = src {
                        let before = self.code.len();
                        let right = self.typed(b, &Type::King)?;
                        if (left == 1) == (*op == "||") {
                            // The left side decides. The right one was only checked.
                            self.code.truncate(before);
                            return Ok((src, Type::King));
                        }
                        return Ok((right, Type::King));
                    }
                    self.code.push(Inst::Copy { dst, src });
                    let mut test = Operand::Slot(dst);
                    if *op == "||" {
                        test = self.binary("==", Type::King, test, Operand::Const(0));
                    }
                    self.code.push(Inst::JumpIfFalse(test, end));
                    let src = self.typed(b, &Type::King)?;
                    self.code.push(Inst::Copy { dst, src });
                    self.code.push(Inst::Label(end));
                    Ok((Operand::Slot(dst), Type::King))
                }
                Kind::Compare if *op == "in" => {
                    let square = self.square(a)?;
                    let board = self.typed(b, &Type::Board)?;
                    Ok((self.binary("in", Type::Board, square, board), Type::King))
                }
                Kind::Compare => {
                    let ty =
                        self.natural(a).or_else(|| self.natural(b)).unwrap_or(WHITE_ROOK);
                    let equality = matches!(*op, "==" | "!=");
                    if in_memory(&ty) || !equality && !matches!(ty, Type::Int { .. }) {
                        let message = format!("`{op}` doesn't work on a `{ty}`");
                        return Err(Diag::blunder(expr.span, message));
                    }
                    let (a, b) = (self.typed(a, &ty)?, self.typed(b, &ty)?);
                    Ok((self.binary(op, ty, a, b), Type::King))
                }
                Kind::Math => {
                    let ty = self
                        .natural(a)
                        .or_else(|| self.natural(b))
                        .unwrap_or(number_type);
                    let shift = matches!(*op, "<<" | ">>");
                    let works = match ty {
                        Type::Int { .. } => true,
                        Type::Board => shift || matches!(*op, "|" | "&" | "^"),
                        _ => false,
                    };
                    if !works {
                        let message = format!("`{op}` doesn't work on a `{ty}`");
                        return Err(Diag::blunder(expr.span, message));
                    }
                    let right = if shift && ty == Type::Board { &BLACK_PAWN } else { &ty };
                    let (a, b) = (self.typed(a, &ty)?, self.typed(b, right)?);
                    if matches!(*op, "/" | "%") {
                        self.require(b, expr.span, "division by zero");
                    }
                    Ok((self.binary(op, ty.clone(), a, b), ty))
                }
            },
            ExprKind::Call(name, args) => match self.call(name, args)? {
                Some(result) => Ok(result),
                None => {
                    Err(Diag::blunder(expr.span, format!("`{}` has no result to use", name.text)))
                }
            },
            ExprKind::Convert { widen, value, to } => {
                // A plain number becomes a pointer or a board by its bits.
                let bits = !matches!(to, Type::Int { .. }) && self.natural(value).is_none();
                let (src, from) = self.expr(value, bits.then_some(&BLACK_ROOK))?;
                if *widen {
                    if !widens(&from, to) {
                        let diag = Diag::blunder(
                            expr.span,
                            format!("a `{from}` can't be promoted to a `{to}`"),
                        );
                        return Err(if narrows(&from, to) {
                            diag.hint("use `underpromote`, which may change the value")
                        } else {
                            diag
                        });
                    }
                    // Slots are already extended to 64 bits, so there is nothing to do.
                    return Ok((src, to.clone()));
                }
                if !narrows(&from, to) {
                    let diag = Diag::blunder(
                        expr.span,
                        format!("a `{from}` can't be underpromoted to a `{to}`"),
                    );
                    return Err(if widens(&from, to) { diag.hint("use `promote`") } else { diag });
                }
                if let Operand::Const(number) = src {
                    return Ok((Operand::Const(wrap(i128::from(number), to)), to.clone()));
                }
                let dst = self.slot();
                self.code.push(Inst::Truncate { ty: to.clone(), dst, src });
                Ok((Operand::Slot(dst), to.clone()))
            }
        }
    }

    /// Lowers a square, checking that it is on the board.
    fn square(&mut self, expr: &Expr) -> Result<Operand, Diag> {
        let square = self.typed(expr, &BLACK_PAWN)?;
        match square {
            Operand::Const(0..=63) => {}
            Operand::Const(value) => {
                let message = format!("{value} is not a square");
                return Err(Diag::blunder(expr.span, message).hint("squares are 0 to 63"));
            }
            Operand::Slot(_) => {
                let ok = self.binary("<", BLACK_PAWN, square, Operand::Const(64));
                self.require(ok, expr.span, "not a square");
            }
        }
        Ok(square)
    }

    /// Finds where an expression's value is stored.
    fn place(&mut self, expr: &Expr) -> Result<(Place, Type), Diag> {
        match &expr.kind {
            ExprKind::Var(name) => {
                if let Some(book) = self.find_book(name) {
                    let (ty, global, id) = match book.value {
                        BookValue::Data(id) => (book.ty.clone(), false, id),
                        BookValue::Global(id) => (book.ty.clone(), true, id),
                        _ => {
                            let message =
                                format!("`{name}` is a book value, so it isn't stored anywhere");
                            return Err(Diag::blunder(expr.span, message));
                        }
                    };
                    let dst = self.slot();
                    self.code.push(if global {
                        Inst::GlobalAddress { dst, id }
                    } else {
                        Inst::DataAddress { dst, id }
                    });
                    return Ok((Place::Memory { address: Operand::Slot(dst), offset: 0 }, ty));
                }
                let (slot, ty) = self.var(name, expr.span)?;
                if !in_memory(&ty) {
                    return Ok((Place::Slot(slot), ty));
                }
                Ok((Place::Memory { address: self.address(slot), offset: 0 }, ty))
            }
            ExprKind::Deref(pointer) => self.target(pointer),
            ExprKind::Field(base, field) => {
                let (place, ty) = self.base(base)?;
                let (Place::Memory { address, offset }, Type::Piece(piece)) = (place, &ty) else {
                    let message = format!("a `{ty}` has no fields");
                    return Err(Diag::blunder(field.span, message));
                };
                let fields = &piece_layout(self.pieces, piece).fields;
                let Some((_, field_ty, at)) = fields.iter().find(|f| f.0 == field.text) else {
                    let message = format!("`{piece}` has no field named `{}`", field.text);
                    let known = fields.iter().map(|f| f.0.as_str());
                    return Err(suggest(Diag::blunder(field.span, message), &field.text, known));
                };
                Ok((Place::Memory { address, offset: offset + at }, field_ty.clone()))
            }
            ExprKind::Index(base, index) => {
                let pointer = matches!(self.natural(base), Some(Type::Queen(_)));
                let (place, ty) = self.base(base)?;
                let (element, length) = match ty {
                    _ if pointer => (ty, None),
                    Type::Array(element, length) => (*element, Some(length)),
                    _ => {
                        let message = format!("a `{ty}` can't be indexed");
                        return Err(Diag::blunder(base.span, message));
                    }
                };
                let Place::Memory { address, offset } = place else {
                    unreachable!("arrays and pointer targets are in memory")
                };
                let (index_value, index_ty) = self.expr(index, None)?;
                if !matches!(index_ty, Type::Int { .. }) {
                    let message = format!("an index must be a number, not a `{index_ty}`");
                    return Err(Diag::blunder(index.span, message));
                }
                let (size, _) = self.layout(&element, expr.span)?;
                if let Some(length) = length {
                    match index_value {
                        // Negative numbers become huge here, so one comparison covers both ends.
                        Operand::Const(i) if i as u64 >= length => {
                            let message = format!("index {i} is outside the array");
                            return Err(Diag::blunder(index.span, message)
                                .hint(format!("its indexes are 0 to {}", length - 1)));
                        }
                        Operand::Const(i) => {
                            let offset = offset + i as u64 * size;
                            return Ok((Place::Memory { address, offset }, element));
                        }
                        Operand::Slot(_) => {
                            let length = Operand::Const(length as i64);
                            let ok = self.binary("<", BLACK_ROOK, index_value, length);
                            self.require(ok, index.span, "index outside the array");
                        }
                    }
                }
                let size = Operand::Const(size as i64);
                let distance = self.binary("*", BLACK_ROOK, index_value, size);
                let address = self.binary("+", BLACK_ROOK, address, distance);
                Ok((Place::Memory { address, offset }, element))
            }
            _ => Err(Diag::blunder(expr.span, "this value isn't stored anywhere")
                .hint("use a variable, an array element, a field or `*pointer`")),
        }
    }

    /// The place before a `.` or `[`. Pointers are followed automatically.
    fn base(&mut self, expr: &Expr) -> Result<(Place, Type), Diag> {
        match self.natural(expr) {
            Some(Type::Queen(_)) => self.target(expr),
            _ => self.place(expr),
        }
    }

    /// The place a pointer points to.
    fn target(&mut self, pointer: &Expr) -> Result<(Place, Type), Diag> {
        let (address, ty) = self.expr(pointer, None)?;
        let Type::Queen(target) = ty else {
            let message = format!("expected a `queen`, found a `{ty}`");
            return Err(Diag::blunder(pointer.span, message));
        };
        self.require(address, pointer.span, "this queen is vacant");
        Ok((Place::Memory { address, offset: 0 }, *target))
    }

    /// Reads a value. For arrays and pieces this is its address.
    fn read(&mut self, place: Place, ty: &Type) -> Operand {
        match place {
            Place::Slot(slot) => Operand::Slot(slot),
            Place::Memory { address, offset: 0 } if in_memory(ty) => address,
            Place::Memory { address, offset } if in_memory(ty) => {
                self.binary("+", BLACK_ROOK, address, Operand::Const(offset as i64))
            }
            Place::Memory { address, offset } => {
                let dst = self.slot();
                self.code.push(Inst::Load { ty: ty.clone(), dst, address, offset });
                Operand::Slot(dst)
            }
        }
    }

    fn write(&mut self, place: Place, ty: &Type, src: Operand, span: Span) -> Result<(), Diag> {
        match place {
            Place::Slot(dst) => self.code.push(Inst::Copy { dst, src }),
            Place::Memory { .. } if in_memory(ty) => {
                let dst = self.read(place, ty);
                let (bytes, _) = self.layout(ty, span)?;
                self.code.push(Inst::CopyMemory { dst, src, bytes });
            }
            Place::Memory { address, offset } => {
                self.code.push(Inst::Store { ty: ty.clone(), address, offset, src });
            }
        }
        Ok(())
    }

    /// Writes the value of `expr` to new memory, building arrays and pieces in place.
    fn build(&mut self, expr: &Expr, ty: &Type, place: Place) -> Result<(), Diag> {
        let Place::Memory { address, offset } = place else {
            unreachable!("only memory is built in place")
        };
        let at = |distance: u64| Place::Memory { address, offset: offset + distance };
        match (&expr.kind, ty) {
            (ExprKind::Array(values), Type::Array(element, length)) => {
                if values.len() as u64 != *length {
                    return Err(wrong_length(expr.span, *length, values.len() as u64));
                }
                let (size, _) = self.layout(element, expr.span)?;
                for (i, value) in values.iter().enumerate() {
                    self.build(value, element, at(i as u64 * size))?;
                }
            }
            (ExprKind::Fill(value, count), Type::Array(element, length)) => {
                if count != length {
                    return Err(wrong_length(expr.span, *length, *count));
                }
                self.build(value, element, place)?;
                // Each byte is copied from one element earlier, so the first one spreads forward.
                let (size, _) = self.layout(element, expr.span)?;
                let src = self.read(place, ty);
                let dst = self.read(at(size), ty);
                self.code.push(Inst::CopyMemory { dst, src, bytes: size * (length - 1) });
            }
            (ExprKind::Piece(name, values), Type::Piece(wanted)) if name.text == *wanted => {
                let pieces = self.pieces;
                let fields = &piece_layout(pieces, wanted).fields;
                for (i, (field, value)) in values.iter().enumerate() {
                    if values[..i].iter().any(|(earlier, _)| earlier.text == field.text) {
                        let message = format!("`{}` is set twice", field.text);
                        return Err(Diag::blunder(field.span, message));
                    }
                    let Some((_, field_ty, distance)) = fields.iter().find(|f| f.0 == field.text)
                    else {
                        let message = format!("`{wanted}` has no field named `{}`", field.text);
                        let known = fields.iter().map(|f| f.0.as_str());
                        let diag = Diag::blunder(field.span, message);
                        return Err(suggest(diag, &field.text, known));
                    };
                    self.build(value, field_ty, at(*distance))?;
                }
                let missing = fields.iter().find(|f| values.iter().all(|(v, _)| v.text != f.0));
                if let Some((missing, ..)) = missing {
                    let message = format!("`{missing}` has no value");
                    return Err(Diag::blunder(name.span, message)
                        .hint(format!("set every field of `{wanted}`")));
                }
            }
            _ => {
                let src = self.typed(expr, ty)?;
                self.write(place, ty, src, expr.span)?;
            }
        }
        Ok(())
    }

    fn binary(&mut self, op: &'static str, ty: Type, a: Operand, b: Operand) -> Operand {
        if let (Operand::Const(a), Operand::Const(b)) = (a, b) {
            if let Some(value) = fold(op, &ty, a, b) {
                return Operand::Const(value);
            }
        }
        let dst = self.slot();
        self.code.push(Inst::Binary { op, ty, dst, a, b });
        Operand::Slot(dst)
    }

    fn asm(&mut self, expr: &Expr) -> Result<Option<(Operand, Type)>, Diag> {
        let ExprKind::Asm { code, inputs, result } = &expr.kind else {
            unreachable!("only called for `asm`")
        };
        let mut operands: Vec<(String, Operand)> = Vec::new();
        for (register, value) in inputs {
            if !REGISTERS.contains(&register.text.as_str()) {
                let message = format!("`{}` is not a register to set here", register.text);
                return Err(Diag::blunder(register.span, message)
                    .hint(format!("use one of {}", REGISTERS.join(" "))));
            }
            if operands.iter().any(|(name, _)| *name == register.text) {
                let message = format!("`{}` is set twice", register.text);
                return Err(Diag::blunder(register.span, message));
            }
            let (operand, ty) = self.expr(value, None)?;
            if in_memory(&ty) {
                let message = format!("a `{ty}` doesn't fit in a register");
                return Err(Diag::blunder(value.span, message).hint("pass its address with `&`"));
            }
            operands.push((register.text.clone(), operand));
        }
        if let Some(ty) = result.as_ref().filter(|ty| in_memory(ty)) {
            return Err(Diag::blunder(expr.span, format!("a `{ty}` doesn't fit in `rax`")));
        }
        let (file, line) = self.source.name_and_line(expr.span.start);
        let file = file.to_string();
        let (dst, ty) = (self.slot(), result.clone().unwrap_or(BLACK_ROOK));
        self.code.push(Inst::Asm { code: code.clone(), file, line, inputs: operands, ty, dst });
        Ok(result.clone().map(|ty| (Operand::Slot(dst), ty)))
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
                if let ExprKind::Str(bytes) = &args[0].kind {
                    // Stop at a zero byte, as printing through a pointer does.
                    let text = bytes.split(|b| *b == 0).next().unwrap_or_default();
                    let id = self.string(text.to_vec());
                    self.code.push(Inst::Print(id));
                    return Ok(None);
                }
                if matches!(self.natural(&args[0]), None | Some(Type::Int { .. })) {
                    if let Ok((_, Type::Int { .. })) = self.expr(&args[0], None) {
                        return Err(Diag::blunder(args[0].span, "`print` needs a string")
                            .hint("use `print_int` for numbers"));
                    }
                }
                let text = self.typed(&args[0], &string_type())?;
                self.require(text, args[0].span, "this queen is vacant");
                self.code.push(Inst::PrintAt(text));
                return Ok(None);
            }
            "print_int" => {
                count(1)?;
                let value = self.typed(&args[0], &WHITE_ROOK)?;
                self.code.push(Inst::PrintInt(value));
                return Ok(None);
            }
            "count" | "first" => {
                count(1)?;
                let board = self.typed(&args[0], &Type::Board)?;
                let op = if name.text == "count" { "count" } else { "first" };
                if op == "first" {
                    self.require(board, name.span, "no first square on an empty board");
                }
                let dst = self.slot();
                self.code.push(Inst::Squares { op, dst, board });
                return Ok(Some((Operand::Slot(dst), BLACK_PAWN)));
            }
            _ => {}
        }
        let all = self.all;
        let Some(function) = all.iter().find(|f| f.name.text == name.text) else {
            let known = all.iter().map(|f| f.name.text.as_str()).chain(BUILTINS.iter().copied());
            let diag = Diag::blunder(name.span, format!("no function named `{}`", name.text));
            return Err(suggest(diag, &name.text, known));
        };
        count(function.params.len())?;
        let mut operands = Vec::new();
        for (arg, (ty, _)) in args.iter().zip(&function.params) {
            operands.push(self.typed(arg, ty)?);
        }
        let dst = self.slot();
        self.code.push(Inst::Call { function: name.text.clone(), args: operands, dst });
        Ok(function.result.clone().map(|ty| (Operand::Slot(dst), ty)))
    }
}

fn piece_layout<'a>(pieces: &'a [PieceLayout], name: &str) -> &'a PieceLayout {
    pieces.iter().find(|p| p.name == name).expect("piece names are checked first")
}

fn wrong_length(span: Span, want: u64, found: u64) -> Diag {
    Diag::blunder(span, format!("this array needs {want} values, not {found}"))
}

enum Kind {
    Logic,
    Compare,
    Math,
}

fn kind(op: &str) -> Kind {
    match op {
        "&&" | "||" => Kind::Logic,
        "==" | "!=" | "<" | "<=" | ">" | ">=" | "in" => Kind::Compare,
        _ => Kind::Math,
    }
}

/// Cuts a value to the width of `ty`, then extends it to 64 bits again.
fn wrap(value: i128, ty: &Type) -> i64 {
    match ty {
        Type::Int { signed: true, bits: 8 } => i64::from(value as i8),
        Type::Int { signed: true, bits: 16 } => i64::from(value as i16),
        Type::Int { signed: true, bits: 32 } => i64::from(value as i32),
        Type::Int { signed: false, bits: 8 } => i64::from(value as u8),
        Type::Int { signed: false, bits: 16 } => i64::from(value as u16),
        Type::Int { signed: false, bits: 32 } => i64::from(value as u32),
        _ => value as i64,
    }
}

/// Works out `a op b` while compiling, with the same result as the generated code. Dividing by zero
/// is left for run time, when it resigns.
fn fold(op: &str, ty: &Type, a: i64, b: i64) -> Option<i64> {
    let (signed, bits) = match ty {
        Type::Int { signed, bits } => (*signed, *bits),
        _ => (false, 64),
    };
    let value = |x: i64| if signed { i128::from(x) } else { i128::from(x as u64) };
    let (a, b) = (value(a), value(b));
    let shift = (b & i128::from(bits - 1)) as u32;
    let number = match op {
        "+" => a + b,
        "-" => a - b,
        "*" => a.wrapping_mul(b),
        "/" | "%" if b == 0 => return None,
        "/" => a / b,
        "%" => a % b,
        "&" => a & b,
        "|" => a | b,
        "^" => a ^ b,
        "<<" => a << shift,
        ">>" => a >> shift,
        "==" => return Some(i64::from(a == b)),
        "!=" => return Some(i64::from(a != b)),
        "<" => return Some(i64::from(a < b)),
        "<=" => return Some(i64::from(a <= b)),
        ">" => return Some(i64::from(a > b)),
        ">=" => return Some(i64::from(a >= b)),
        "in" => return Some((b >> a & 1) as i64),
        _ => return None,
    };
    Some(wrap(number, ty))
}

/// True if every value of `from` fits in the larger type `to`.
fn widens(from: &Type, to: &Type) -> bool {
    match (from, to) {
        (Type::Int { signed: s1, bits: b1 }, Type::Int { signed: s2, bits: b2 }) => {
            b1 < b2 && (s1 == s2 || *s2)
        }
        _ => false,
    }
}

/// True for a smaller type, the other color at the same size, or the same 64 bits seen as a board,
/// a pointer or a number.
fn narrows(from: &Type, to: &Type) -> bool {
    match (from, to) {
        (Type::Int { bits: b1, .. }, Type::Int { bits: b2, .. }) => b2 <= b1 && from != to,
        (Type::Queen(_), Type::Queen(_)) => from != to,
        (Type::Board | Type::Queen(_), bits) | (bits, Type::Board | Type::Queen(_)) => {
            *bits == BLACK_ROOK
        }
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
    if let Some(hint) = translation_hint(name) {
        return diag.hint(hint);
    }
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
