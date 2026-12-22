//! All the files of a program, joined into one text so that a span fits in two numbers.

use crate::diag::{Diag, Span};
use crate::lexer::{lex, Tok, Token};
use std::path::{Path, PathBuf};

struct File {
    /// How messages name it.
    path: String,
    /// Only its own name, for messages of the finished program.
    name: String,
    start: usize,
}

/// Imported files come before the ones that import them. The main file is last.
#[derive(Default)]
pub struct Source {
    pub text: String,
    files: Vec<File>,
}

impl Source {
    fn file(&self, at: usize) -> &File {
        let i = self.files.partition_point(|f| f.start <= at);
        &self.files[i.saturating_sub(1)]
    }

    fn line_in(&self, file: &File, at: usize) -> usize {
        self.text[file.start..at].matches('\n').count() + 1
    }

    /// The path and line of a place in the text.
    pub fn path_and_line(&self, at: usize) -> (&str, usize) {
        let file = self.file(at);
        (&file.path, self.line_in(file, at))
    }

    /// The same, without folders.
    pub fn name_and_line(&self, at: usize) -> (&str, usize) {
        let file = self.file(at);
        (&file.name, self.line_in(file, at))
    }

    fn add(&mut self, path: &Path, text: &str) -> usize {
        if !self.text.is_empty() {
            self.text.push('\n');
        }
        let start = self.text.len();
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        self.files.push(File { path: path.display().to_string(), name, start });
        self.text.push_str(text);
        start
    }
}

/// Reads a file, or says why it can't.
pub type Reader<'a> = &'a dyn Fn(&Path) -> Result<String, String>;

pub struct Loaded {
    pub source: Source,
    pub tokens: Vec<Token>,
    pub blunders: Vec<Diag>,
}

/// Splits `text` and everything it imports into tokens. Each file is read once, however often it is
/// imported.
pub fn load(path: &Path, text: &str, read: Reader) -> Loaded {
    let mut loaded =
        Loaded { source: Source::default(), tokens: Vec::new(), blunders: Vec::new() };
    let mut seen = vec![same_file(path)];
    add(path, text, read, &mut seen, &mut loaded);
    let end = loaded.source.text.len();
    loaded.tokens.push(Token { tok: Tok::Eof, span: Span { start: end, end } });
    loaded
}

/// One spelling for each file, so that `a.pwny` and `./a.pwny` count as the same.
fn same_file(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn add(path: &Path, text: &str, read: Reader, seen: &mut Vec<PathBuf>, loaded: &mut Loaded) {
    let (mut tokens, mut blunders) = lex(text);
    tokens.pop(); // the end of the file
    let mut used = 0;
    while let [Token { tok: Tok::Ident(word), .. }, Token { tok: Tok::Str(name), span }, Token { tok: Tok::Punct(";"), .. }, ..] =
        &tokens[used..]
    {
        if word != "import" {
            break;
        }
        used += 3;
        let name = String::from_utf8_lossy(name).into_owned();
        if !name.ends_with(".pwny") {
            let message = format!("`{name}` is not a .pwny file");
            blunders.push(Diag::blunder(*span, message));
            continue;
        }
        let other = path.parent().unwrap_or(Path::new("")).join(&name);
        let real = same_file(&other);
        if seen.contains(&real) {
            continue;
        }
        seen.push(real);
        match read(&other) {
            Ok(text) => add(&other, &text, read, seen, loaded),
            Err(why) => blunders.push(
                Diag::blunder(*span, format!("can't import `{name}`: {why}"))
                    .hint("the path starts at the folder of this file"),
            ),
        }
    }
    let start = loaded.source.add(path, text);
    let moved = |span: Span| Span { start: span.start + start, end: span.end + start };
    loaded.tokens.extend(
        tokens.into_iter().skip(used).map(|t| Token { tok: t.tok, span: moved(t.span) }),
    );
    loaded.blunders.extend(blunders.into_iter().map(|mut diag| {
        diag.span = moved(diag.span);
        diag
    }));
}
