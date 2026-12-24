//! Finds one number in a Rust file and replaces it, or refuses.

use std::{
    collections::HashMap,
    fmt, fs, io,
    ops::{Range, RangeInclusive},
    path::{Path, PathBuf},
    time::SystemTime,
};

use syn::{Expr, ExprMethodCall, Lit, spanned::Spanned, visit::Visit};

/// Where an element was made in the source. Line and column start at 1.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Place {
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug)]
pub enum Error {
    OutsideProject,
    FileChanged,
    NoPadding,
    OutsideLimits(RangeInclusive<u16>),
    Io(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::OutsideProject => write!(f, "This is outside the project, so it was left alone."),
            Self::FileChanged => write!(
                f,
                "The code changed since the app was built. Restart the app, then try again."
            ),
            Self::NoPadding => write!(f, "Side padding can't be changed here."),
            Self::OutsideLimits(limits) => {
                write!(f, "Choose from {} to {} px.", limits.start(), limits.end())
            }
            Self::Io(e) => write!(f, "The file could not be opened or saved: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

struct Source {
    /// The text the app was built from. Element places refer to this.
    built: String,
    /// The text we expect to find on disk now.
    current: String,
}

/// Edits files inside one project folder.
pub struct Editor {
    root: PathBuf,
    built_at: SystemTime,
    limits: RangeInclusive<u16>,
    sources: HashMap<PathBuf, Source>,
    undo: Vec<(PathBuf, String)>,
}

impl Editor {
    /// `built_at` is when the running app was built. Newer files are refused.
    /// `limits` is the side padding the design system allows, in pixels.
    pub fn new(
        root: impl AsRef<Path>,
        built_at: SystemTime,
        limits: RangeInclusive<u16>,
    ) -> io::Result<Self> {
        Ok(Self {
            root: root.as_ref().canonicalize()?,
            built_at,
            limits,
            sources: HashMap::new(),
            undo: Vec::new(),
        })
    }

    pub fn limits(&self) -> RangeInclusive<u16> {
        self.limits.clone()
    }

    /// The side padding written in the source, in pixels.
    pub fn side_padding(&mut self, place: &Place) -> Result<f32, Error> {
        let (path, number) = self.find(place)?;
        let text = &self.sources[&path].current[number];
        text.parse().map_err(|_| Error::NoPadding)
    }

    /// Replaces the side padding. Every other byte stays the same.
    pub fn set_side_padding(&mut self, place: &Place, pixels: u16) -> Result<(), Error> {
        if !self.limits.contains(&pixels) {
            return Err(Error::OutsideLimits(self.limits.clone()));
        }
        let (path, number) = self.find(place)?;
        let before = self.sources[&path].current.clone();
        let old = &before[number.clone()];
        if old.parse() == Ok(f32::from(pixels)) {
            return Ok(());
        }
        // Keep the way the number was written: `8.` becomes `16.`, `8.0` becomes `16.0`.
        let decimals = old.split_once('.').map_or("", |(_, decimals)| decimals);
        let decimals = if decimals.bytes().all(|b| b == b'0') { decimals } else { "" };
        let mut after = before.clone();
        after.replace_range(number, &format!("{pixels}.{decimals}"));
        self.write(&path, after)?;
        self.undo.push((path, before));
        Ok(())
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Puts the last changed file back exactly as it was.
    pub fn undo(&mut self) -> Result<(), Error> {
        let Some((path, before)) = self.undo.last().cloned() else {
            return Ok(());
        };
        self.check_unchanged(&path)?;
        self.write(&path, before)?;
        self.undo.pop();
        Ok(())
    }

    fn find(&mut self, place: &Place) -> Result<(PathBuf, Range<usize>), Error> {
        let path = self.root.join(&place.file).canonicalize()?;
        if !path.starts_with(&self.root) {
            return Err(Error::OutsideProject);
        }
        self.check_unchanged(&path)?;
        let source = &self.sources[&path];
        // An edit can move later code along its line, so match by order, not by column.
        let index = paddings(&source.built)
            .iter()
            .position(|p| (p.line, p.column) == (place.line, place.column))
            .ok_or(Error::NoPadding)?;
        let number = paddings(&source.current).swap_remove(index).number;
        Ok((path, number.ok_or(Error::NoPadding)?))
    }

    fn check_unchanged(&mut self, path: &Path) -> Result<(), Error> {
        let text = fs::read_to_string(path)?;
        if let Some(source) = self.sources.get(path) {
            return if source.current == text { Ok(()) } else { Err(Error::FileChanged) };
        }
        if fs::metadata(path)?.modified()? > self.built_at {
            return Err(Error::FileChanged);
        }
        let source = Source { built: text.clone(), current: text };
        self.sources.insert(path.to_owned(), source);
        Ok(())
    }

    /// Writes a new file beside the old one, then swaps them, so a crash can't leave half a file.
    fn write(&mut self, path: &Path, text: String) -> Result<(), Error> {
        let temporary = path.with_extension("rs.rustline");
        fs::write(&temporary, &text)?;
        fs::set_permissions(&temporary, fs::metadata(path)?.permissions())?;
        fs::rename(&temporary, path)?;
        if let Some(source) = self.sources.get_mut(path) {
            source.current = text;
        }
        Ok(())
    }
}

/// One element, such as `div()`, and the number in its `.px(px(8.))` if there is exactly one.
struct Padding {
    line: usize,
    column: usize,
    number: Option<Range<usize>>,
}

fn paddings(text: &str) -> Vec<Padding> {
    let mut finder = Finder { text, found: Vec::new() };
    if let Ok(file) = syn::parse_file(text) {
        finder.visit_file(&file);
    }
    finder.found
}

struct Finder<'a> {
    text: &'a str,
    found: Vec<Padding>,
}

impl<'ast> Visit<'ast> for Finder<'_> {
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        let mut numbers = Vec::new();
        let mut next = call;
        let base = loop {
            if next.method == "px" {
                numbers.push(self.number(next));
            }
            for argument in &next.args {
                self.visit_expr(argument);
            }
            match &*next.receiver {
                Expr::MethodCall(inner) => next = inner,
                base => break base,
            }
        };
        let start = base.span().start();
        self.found.push(Padding {
            line: start.line,
            column: start.column + 1,
            number: if numbers.len() == 1 { numbers.remove(0) } else { None },
        });
        self.visit_expr(base);
    }
}

impl Finder<'_> {
    /// Accepts only `.px(px(8.))`, with a plain decimal number.
    fn number(&self, call: &ExprMethodCall) -> Option<Range<usize>> {
        let Some(Expr::Call(inner)) = call.args.first() else { return None };
        let Expr::Path(function) = &*inner.func else { return None };
        if function.path.segments.last()?.ident != "px" {
            return None;
        }
        let Some(Expr::Lit(literal)) = inner.args.first() else { return None };
        let Lit::Float(number) = &literal.lit else { return None };
        let range = number.span().byte_range();
        let text = self.text.get(range.clone())?;
        let plain =
            text == number.to_string() && text.bytes().all(|b| b.is_ascii_digit() || b == b'.');
        plain.then_some(range)
    }
}
