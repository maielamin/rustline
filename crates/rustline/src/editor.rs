//! Finds one number in a Rust file and replaces it, or refuses.
//!
//! An element can have several properties with a number each: `.px(px(16.))` is its side padding,
//! `.h(px(40.))` its height, `.gap(px(8.))` its gap and `.rounded(px(12.))` its corner radius.
//! The number may be written in place or come from a token, as in
//! `.px(px(button_small::LEADING_SPACE))`. A token can be changed for this one element, by
//! writing a number in its place, or for every element that uses it, by changing its definition.

use std::{
    collections::HashMap,
    fmt, fs, io,
    ops::{Range, RangeInclusive},
    path::{Path, PathBuf},
    time::SystemTime,
};

use syn::{Expr, ExprMethodCall, ItemConst, ItemMod, Lit, spanned::Spanned, visit::Visit};

/// Where an element was made in the source. Line and column start at 1.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Place {
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
}

/// One thing about an element that holds a number, in the order a designer reads them.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Property {
    /// `.px(px(16.))`: the space on each side.
    SidePadding,
    /// `.h(px(40.))`.
    Height,
    /// `.gap(px(8.))`: the space between children.
    Gap,
    /// `.rounded(px(12.))`. A fully round element, `.rounded_full()`, has no number to change.
    CornerRadius,
}

impl Property {
    pub const ALL: [Property; 4] =
        [Property::SidePadding, Property::Height, Property::Gap, Property::CornerRadius];

    /// The GPUI method that sets it.
    fn method(self) -> &'static str {
        match self {
            Property::SidePadding => "px",
            Property::Height => "h",
            Property::Gap => "gap",
            Property::CornerRadius => "rounded",
        }
    }

    fn of_method(name: &str) -> Option<Property> {
        Property::ALL.into_iter().find(|p| p.method() == name)
    }

    /// What the panel calls it.
    pub fn label(self) -> &'static str {
        match self {
            Property::SidePadding => "Side padding",
            Property::Height => "Height",
            Property::Gap => "Gap",
            Property::CornerRadius => "Corner radius",
        }
    }

    /// What an app allows when it sets no limits of its own. Hypothesis, from Material 3's
    /// scales: button heights 32 to 56, spacing 0 to 24, corners 0 to 28.
    pub fn default_limits(self) -> RangeInclusive<u16> {
        match self {
            Property::SidePadding => 0..=48,
            Property::Height => 32..=56,
            Property::Gap => 0..=24,
            Property::CornerRadius => 0..=28,
        }
    }
}

/// A named value the padding comes from, such as `button_small::LEADING_SPACE`.
#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    /// The name as written where the padding is.
    pub name: String,
    /// The file that defines it, relative to the project.
    pub file: PathBuf,
    /// Its value in pixels, followed through any tokens it points to.
    pub value: f32,
}

#[derive(Debug)]
pub enum Error {
    OutsideProject,
    FileChanged,
    /// The element has no number for that property, or none Rustline can change safely.
    NoPadding,
    OutsideLimits(RangeInclusive<u16>),
    /// The padding comes from this token. Choose `detach` or `set_token`.
    Token(String),
    /// The token is defined nowhere Rustline can see, or not as a plain number.
    UnknownToken(String),
    /// The token is defined in more than one place.
    ManyTokens(String),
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
            Self::NoPadding => write!(f, "Nothing here can be changed safely."),
            Self::OutsideLimits(limits) => {
                write!(f, "Choose from {} to {} px.", limits.start(), limits.end())
            }
            Self::Token(name) => {
                write!(
                    f,
                    "This padding comes from {name}. Choose this one, or everything that uses it."
                )
            }
            Self::UnknownToken(name) => {
                write!(f, "{name} is set somewhere Rustline can't see, so it was left alone.")
            }
            Self::ManyTokens(name) => {
                write!(f, "{name} is set in more than one place, so it was left alone.")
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
    /// The elements in the text the app was built from. Element places refer to these.
    built_elements: Vec<Element>,
    /// The text we expect to find on disk now, and its elements.
    current: String,
    current_elements: Vec<Element>,
}

impl Source {
    fn new(text: String) -> Self {
        let elements = elements(&text);
        Self { built_elements: elements.clone(), current: text, current_elements: elements }
    }
}

/// Edits files inside one project folder.
pub struct Editor {
    root: PathBuf,
    built_at: SystemTime,
    limits: HashMap<Property, RangeInclusive<u16>>,
    sources: HashMap<PathBuf, Source>,
    undo: Vec<(PathBuf, String)>,
    /// Every `const` in the project, read when first needed and dropped after any save.
    definitions: Option<Vec<Definition>>,
}

impl Editor {
    /// `built_at` is when the running app was built. Newer files are refused.
    /// `limits` is the side padding the design system allows, in pixels. Other properties take
    /// their defaults until `with_limits` sets them.
    pub fn new(
        root: impl AsRef<Path>,
        built_at: SystemTime,
        limits: RangeInclusive<u16>,
    ) -> io::Result<Self> {
        Ok(Self {
            root: root.as_ref().canonicalize()?,
            built_at,
            limits: HashMap::from([(Property::SidePadding, limits)]),
            sources: HashMap::new(),
            undo: Vec::new(),
            definitions: None,
        })
    }

    /// What the design system allows for one property, in pixels.
    pub fn with_limits(mut self, property: Property, limits: RangeInclusive<u16>) -> Self {
        self.limits.insert(property, limits);
        self
    }

    pub fn limits(&self) -> RangeInclusive<u16> {
        self.limits_of(Property::SidePadding)
    }

    pub fn limits_of(&self, property: Property) -> RangeInclusive<u16> {
        self.limits.get(&property).cloned().unwrap_or_else(|| property.default_limits())
    }

    /// The properties this element has a changeable number for, in reading order. One whose
    /// token cannot be followed is left out, as if it were not written.
    pub fn properties(&mut self, place: &Place) -> Result<Vec<Property>, Error> {
        let (_, element) = self.element(place)?;
        let mut found = Vec::new();
        for property in Property::ALL {
            if matches!(element.values.get(&property), Some(Some(_)))
                && self.value(place, property).is_ok()
            {
                found.push(property);
            }
        }
        Ok(found)
    }

    /// The side padding in pixels, whether written in place or through a token.
    pub fn side_padding(&mut self, place: &Place) -> Result<f32, Error> {
        self.value(place, Property::SidePadding)
    }

    /// A property's value in pixels, whether written in place or through a token.
    pub fn value(&mut self, place: &Place, property: Property) -> Result<f32, Error> {
        match self.locate(place, property)? {
            (path, Value::Number(range)) => parse(&self.sources[&path].current[range]),
            (_, Value::Token { path, .. }) => Ok(self.resolve(&path)?.1),
        }
    }

    /// The token the side padding comes from, if it comes from one.
    pub fn token(&mut self, place: &Place) -> Result<Option<Token>, Error> {
        self.token_of(place, Property::SidePadding)
    }

    /// The token a property comes from, if it comes from one.
    pub fn token_of(&mut self, place: &Place, property: Property) -> Result<Option<Token>, Error> {
        let (_, Value::Token { path, .. }) = self.locate(place, property)? else {
            return Ok(None);
        };
        let (definition, value) = self.resolve(&path)?;
        let file = definition.file.strip_prefix(&self.root).unwrap_or(&definition.file).to_owned();
        Ok(Some(Token { name: path.join("::"), file, value }))
    }

    /// Replaces a side padding written in place. Every other byte stays the same.
    /// A padding that comes from a token is refused: use `detach` or `set_token`.
    pub fn set_side_padding(&mut self, place: &Place, pixels: u16) -> Result<(), Error> {
        self.set(place, Property::SidePadding, pixels)
    }

    /// Replaces a property's number written in place. One that comes from a token is refused:
    /// use `detach_property` or `set_token_of`.
    pub fn set(&mut self, place: &Place, property: Property, pixels: u16) -> Result<(), Error> {
        self.check_limits(property, pixels)?;
        match self.locate(place, property)? {
            (path, Value::Number(range)) => self.replace(&path, range, pixels),
            (_, Value::Token { path, .. }) => {
                self.resolve(&path)?;
                Err(Error::Token(path.join("::")))
            }
        }
    }

    /// Writes a number in place of the side padding's token, so only this element changes.
    pub fn detach(&mut self, place: &Place, pixels: u16) -> Result<(), Error> {
        self.detach_property(place, Property::SidePadding, pixels)
    }

    /// Writes a number in place of the token, so only this element changes.
    pub fn detach_property(
        &mut self,
        place: &Place,
        property: Property,
        pixels: u16,
    ) -> Result<(), Error> {
        self.check_limits(property, pixels)?;
        let (path, value) = self.locate(place, property)?;
        match value {
            Value::Number(range) | Value::Token { range, .. } => self.replace(&path, range, pixels),
        }
    }

    /// Changes the side padding's token, so everything that uses it changes.
    pub fn set_token(&mut self, place: &Place, pixels: u16) -> Result<(), Error> {
        self.set_token_of(place, Property::SidePadding, pixels)
    }

    /// Changes the token's definition, so everything that uses it changes.
    /// If the token points to another token, it now holds the number instead.
    pub fn set_token_of(
        &mut self,
        place: &Place,
        property: Property,
        pixels: u16,
    ) -> Result<(), Error> {
        self.check_limits(property, pixels)?;
        let (_, Value::Token { path, .. }) = self.locate(place, property)? else {
            return Err(Error::NoPadding);
        };
        let (definition, _) = self.resolve(&path)?;
        let (file, range) = (definition.file.clone(), definition.value.range().clone());
        self.check_unchanged(&file)?;
        self.replace(&file, range, pixels)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether this element's file, or any of its tokens' files, has been changed in this session.
    pub fn has_changes(&mut self, place: &Place) -> bool {
        self.files_of(place).iter().any(|file| self.undo.iter().any(|(path, _)| path == file))
    }

    /// Puts this element's file, and its tokens' files, back as they were when the app was built.
    pub fn reset(&mut self, place: &Place) -> Result<(), Error> {
        for file in self.files_of(place) {
            let Some(first) = self.undo.iter().position(|(path, _)| *path == file) else {
                continue;
            };
            let before = self.undo[first].1.clone();
            self.check_unchanged(&file)?;
            self.write(&file, before)?;
            self.undo.retain(|(path, _)| *path != file);
        }
        Ok(())
    }

    /// The element's own file, then the files that define the tokens it read when the app was
    /// built. The built source is the truth here: after "This one only" the element reads a
    /// number, but the token's file may still carry an earlier change.
    fn files_of(&mut self, place: &Place) -> Vec<PathBuf> {
        let mut files = Vec::new();
        let Ok(path) = self.root.join(&place.file).canonicalize() else { return files };
        files.push(path.clone());
        if self.check_unchanged(&path).is_err() {
            return files;
        }
        let built = self.sources[&path]
            .built_elements
            .iter()
            .find(|e| (e.line, e.column) == (place.line, place.column))
            .map(|e| e.values.clone())
            .unwrap_or_default();
        for value in built.into_values() {
            if let Some(Value::Token { path, .. }) = value
                && let Ok((definition, _)) = self.resolve(&path)
                && !files.contains(&definition.file)
            {
                files.push(definition.file);
            }
        }
        files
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

    fn check_limits(&self, property: Property, pixels: u16) -> Result<(), Error> {
        let limits = self.limits_of(property);
        if limits.contains(&pixels) { Ok(()) } else { Err(Error::OutsideLimits(limits)) }
    }

    /// Replaces one range of one file with the number, keeping how the old number was written:
    /// `8.` becomes `16.`, `8.0` becomes `16.0`, and a token name becomes `16.`.
    fn replace(&mut self, path: &Path, range: Range<usize>, pixels: u16) -> Result<(), Error> {
        let before = self.sources[path].current.clone();
        let old = &before[range.clone()];
        if old.parse() == Ok(f32::from(pixels)) {
            return Ok(());
        }
        let decimals = old.split_once('.').map_or("", |(_, decimals)| decimals);
        let decimals = if decimals.bytes().all(|b| b == b'0') { decimals } else { "" };
        let mut after = before.clone();
        after.replace_range(range, &format!("{pixels}.{decimals}"));
        self.write(path, after)?;
        self.undo.push((path.to_owned(), before));
        Ok(())
    }

    fn locate(&mut self, place: &Place, property: Property) -> Result<(PathBuf, Value), Error> {
        let (path, mut element) = self.element(place)?;
        let value = element.values.remove(&property).flatten();
        Ok((path, value.ok_or(Error::NoPadding)?))
    }

    /// The element at a place, as it is in the file now.
    fn element(&mut self, place: &Place) -> Result<(PathBuf, Element), Error> {
        let path = self.root.join(&place.file).canonicalize()?;
        if !path.starts_with(&self.root) {
            return Err(Error::OutsideProject);
        }
        self.check_unchanged(&path)?;
        let source = &self.sources[&path];
        // An edit can move later code along its line, so match by order, not by column.
        let index = source
            .built_elements
            .iter()
            .position(|e| (e.line, e.column) == (place.line, place.column))
            .ok_or(Error::NoPadding)?;
        Ok((path, source.current_elements[index].clone()))
    }

    /// Finds the token's own definition, and the number it comes to.
    /// A token may point to another token, as `LEADING_SPACE` points to `SPACE_200`. The
    /// definition returned is the token's own, so a change to it leaves `SPACE_200` alone.
    fn resolve(&mut self, path: &[String]) -> Result<(Definition, f32), Error> {
        let name = path.join("::");
        let mut path = path.to_vec();
        let mut own = None;
        for _ in 0..8 {
            let found: Vec<Definition> =
                self.definitions()?.iter().filter(|d| d.is(&path)).cloned().collect();
            let definition = match found.as_slice() {
                [one] => one.clone(),
                [] => return Err(Error::UnknownToken(name)),
                _ => return Err(Error::ManyTokens(name)),
            };
            let own = own.get_or_insert_with(|| definition.clone());
            match &definition.value {
                Value::Number(_) => {
                    let value = definition.number.ok_or(Error::UnknownToken(name))?;
                    return Ok((own.clone(), value));
                }
                Value::Token { path: next, .. } => path = next.clone(),
            }
        }
        Err(Error::UnknownToken(name))
    }

    fn definitions(&mut self) -> Result<&[Definition], Error> {
        if self.definitions.is_none() {
            let mut found = Vec::new();
            let mut files = Vec::new();
            rust_files(&self.root, &mut files)?;
            for file in files {
                let text = fs::read_to_string(&file)?;
                found.extend(definitions(&file, &text));
            }
            self.definitions = Some(found);
        }
        Ok(self.definitions.as_deref().unwrap_or_default())
    }

    fn check_unchanged(&mut self, path: &Path) -> Result<(), Error> {
        let text = fs::read_to_string(path)?;
        if let Some(source) = self.sources.get(path) {
            return if source.current == text { Ok(()) } else { Err(Error::FileChanged) };
        }
        if fs::metadata(path)?.modified()? > self.built_at {
            return Err(Error::FileChanged);
        }
        self.sources.insert(path.to_owned(), Source::new(text));
        Ok(())
    }

    /// Writes a new file beside the old one, then swaps them, so a crash can't leave half a file.
    fn write(&mut self, path: &Path, text: String) -> Result<(), Error> {
        let temporary = path.with_extension("rs.rustline");
        fs::write(&temporary, &text)?;
        fs::set_permissions(&temporary, fs::metadata(path)?.permissions())?;
        fs::rename(&temporary, path)?;
        if let Some(source) = self.sources.get_mut(path) {
            source.current_elements = elements(&text);
            source.current = text;
        }
        // A save may have moved or changed a definition, so read them again when next needed.
        self.definitions = None;
        Ok(())
    }
}

fn parse(text: &str) -> Result<f32, Error> {
    text.parse().map_err(|_| Error::NoPadding)
}

/// Every `.rs` file under a folder, leaving out build output and hidden folders.
fn rust_files(folder: &Path, found: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_dir() {
            if name != "target" && !name.starts_with('.') {
                rust_files(&path, found)?;
            }
        } else if name.ends_with(".rs") {
            found.push(path);
        }
    }
    Ok(())
}

/// What is inside `px(...)`, or on the right of a `const`.
#[derive(Clone, Debug)]
enum Value {
    /// A plain decimal number, such as `16.`.
    Number(Range<usize>),
    /// A name, such as `button_small::LEADING_SPACE`, split at `::`.
    Token { range: Range<usize>, path: Vec<String> },
}

impl Value {
    fn range(&self) -> &Range<usize> {
        match self {
            Value::Number(range) | Value::Token { range, .. } => range,
        }
    }

    /// Accepts a plain decimal number or a name. Anything else is unsafe to change.
    fn of(expr: &Expr, text: &str) -> Option<Value> {
        match expr {
            Expr::Lit(literal) => {
                let Lit::Float(number) = &literal.lit else { return None };
                let range = number.span().byte_range();
                let written = text.get(range.clone())?;
                let plain = written == number.to_string()
                    && written.bytes().all(|b| b.is_ascii_digit() || b == b'.');
                plain.then_some(Value::Number(range))
            }
            Expr::Path(path) if path.qself.is_none() => {
                let names: Vec<String> = path
                    .path
                    .segments
                    .iter()
                    .map(|segment| segment.ident.to_string())
                    .filter(|name| !matches!(name.as_str(), "crate" | "self" | "super"))
                    .collect();
                let last = names.last()?;
                // Tokens are written in capitals. A lowercase name is a variable, left alone.
                let constant =
                    last.bytes().all(|b| b.is_ascii_uppercase() || b == b'_' || b.is_ascii_digit());
                constant.then(|| Value::Token { range: path.span().byte_range(), path: names })
            }
            _ => None,
        }
    }
}

/// One element, such as `div()`, and the value of each property set on its chain.
/// A property set twice is kept with no value, because changing one would be a guess.
#[derive(Clone)]
struct Element {
    line: usize,
    column: usize,
    values: HashMap<Property, Option<Value>>,
}

fn elements(text: &str) -> Vec<Element> {
    let mut finder = Finder { text, found: Vec::new() };
    if let Ok(file) = syn::parse_file(text) {
        finder.visit_file(&file);
    }
    finder.found
}

struct Finder<'a> {
    text: &'a str,
    found: Vec<Element>,
}

impl<'ast> Visit<'ast> for Finder<'_> {
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        let mut values: HashMap<Property, Option<Value>> = HashMap::new();
        let mut next = call;
        let base = loop {
            if let Some(property) = Property::of_method(&next.method.to_string()) {
                let value = self.value(next);
                values.entry(property).and_modify(|first| *first = None).or_insert(value);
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
        self.found.push(Element { line: start.line, column: start.column + 1, values });
        self.visit_expr(base);
    }
}

impl Finder<'_> {
    /// Accepts only `.method(px(...))` holding a plain number or a name.
    fn value(&self, call: &ExprMethodCall) -> Option<Value> {
        let Some(Expr::Call(inner)) = call.args.first() else { return None };
        let Expr::Path(function) = &*inner.func else { return None };
        if function.path.segments.last()?.ident != "px" {
            return None;
        }
        Value::of(inner.args.first()?, self.text)
    }
}

/// A `const` somewhere in the project, such as `pub const LEADING_SPACE: f32 = SPACE_200;`.
#[derive(Clone, Debug)]
struct Definition {
    file: PathBuf,
    /// The modules around it: the file's own name, then any `mod` blocks, outermost first.
    modules: Vec<String>,
    name: String,
    value: Value,
    /// The number, when the value is one, read when the file was.
    number: Option<f32>,
}

impl Definition {
    /// `button_small::LEADING_SPACE` matches a `LEADING_SPACE` whose modules end in `button_small`.
    fn is(&self, path: &[String]) -> bool {
        let Some((name, modules)) = path.split_last() else { return false };
        *name == self.name && self.modules.ends_with(modules)
    }
}

fn definitions(file: &Path, text: &str) -> Vec<Definition> {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let modules = if matches!(stem.as_str(), "lib" | "main" | "mod") { vec![] } else { vec![stem] };
    let mut definer = Definer { text, file, modules, found: Vec::new() };
    if let Ok(parsed) = syn::parse_file(text) {
        definer.visit_file(&parsed);
    }
    definer.found
}

struct Definer<'a> {
    text: &'a str,
    file: &'a Path,
    modules: Vec<String>,
    found: Vec<Definition>,
}

impl<'ast> Visit<'ast> for Definer<'_> {
    fn visit_item_mod(&mut self, module: &'ast ItemMod) {
        self.modules.push(module.ident.to_string());
        syn::visit::visit_item_mod(self, module);
        self.modules.pop();
    }

    fn visit_item_const(&mut self, constant: &'ast ItemConst) {
        if let Some(value) = Value::of(&constant.expr, self.text) {
            let number = match &value {
                Value::Number(range) => self.text[range.clone()].parse().ok(),
                Value::Token { .. } => None,
            };
            self.found.push(Definition {
                file: self.file.to_owned(),
                modules: self.modules.clone(),
                name: constant.ident.to_string(),
                value,
                number,
            });
        }
    }
}
