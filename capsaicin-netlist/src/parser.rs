//! The deck parser.
//!
//! [`Parser`] reads a top-level file (or a string), follows `.include` and
//! `.lib` through a [`FileResolver`], and produces a [`Deck`]. Files are
//! read through a trait so tests can supply an in-memory tree, and every
//! size and depth limit is an error, never a panic.
//!
//! Everything outside the supported subset is an error that names its file,
//! line and column: an unknown element letter is
//! [`ErrorKind::UnsupportedElement`], an unknown dot card is
//! [`ErrorKind::UnsupportedCard`]. Nothing is skipped silently, except the
//! text after `.end`, which SPICE defines as no longer part of the deck.

use std::collections::HashMap;
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::ast::*;
use crate::error::{Error, ErrorKind, Result};
use crate::expr::{self, Expr, ExprKind};
use crate::lexer::{self, Token, TokenKind};
use crate::source::{FileId, SourceFile, SourceMap, Span};

/// What a [`FileResolver`] finds at the path of an include candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    /// Nothing that can be read or entered.
    Missing,
    /// A file.
    File,
    /// A directory. It ends the search for a relative include and
    /// provides no cards.
    Directory,
}

/// Reads a file for the parser. [`FsResolver`] reads the real file system;
/// [`MemResolver`] serves an in-memory tree for tests.
pub trait FileResolver {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;

    /// What is at `path`. It decides which directory a relative include is
    /// read from, before anything is read: the search stops at the first
    /// candidate that is a file or a directory. A resolver that can tell a
    /// missing candidate from an unreadable one says so here. By default a
    /// file is there when `read` succeeds, and there are no directories.
    fn kind(&self, path: &Path) -> PathKind {
        if self.read(path).is_ok() {
            PathKind::File
        } else {
            PathKind::Missing
        }
    }

    /// Checks that a candidate classified as a directory can be opened
    /// for reading. The parser does not need its entries.
    fn open_directory(&self, path: &Path) -> io::Result<()> {
        self.read(path).map(drop)
    }

    /// Converts an include candidate to the path used by this resolver.
    /// Virtual trees use lexical keys and filesystem lookups keep the components.
    fn include_path(&self, path: PathBuf) -> PathBuf {
        normalize_path(&path)
    }

    /// The identity of a file already read, for cycle detection.
    fn file_identity(&self, path: &Path) -> PathBuf {
        normalize_path(path)
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct FsResolver;

impl FileResolver for FsResolver {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        std::fs::read(path)
    }

    fn kind(&self, path: &Path) -> PathKind {
        match std::fs::metadata(path) {
            Ok(metadata) if metadata.is_dir() => PathKind::Directory,
            Ok(metadata) if metadata.is_file() => PathKind::File,
            _ => PathKind::Missing,
        }
    }

    fn open_directory(&self, path: &Path) -> io::Result<()> {
        std::fs::read_dir(path).map(drop)
    }

    fn include_path(&self, path: PathBuf) -> PathBuf {
        path
    }

    fn file_identity(&self, path: &Path) -> PathBuf {
        std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    }
}

/// An in-memory file tree keyed by normalized path.
#[derive(Debug, Default, Clone)]
pub struct MemResolver {
    files: HashMap<PathBuf, Vec<u8>>,
}

impl MemResolver {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds (or replaces) a file under its normalized include path, so
    /// `lib/x.sp` and `./lib/x.sp` are the same key.
    pub fn add(&mut self, path: impl AsRef<Path>, content: impl Into<Vec<u8>>) -> &mut Self {
        self.files
            .insert(normalize_path(path.as_ref()), content.into());
        self
    }
}

impl FileResolver for MemResolver {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.files
            .get(path)
            .cloned()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, path.display().to_string()))
    }
}

/// Limits that keep hostile or broken input from exhausting memory or the
/// stack. The defaults are generous for real decks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseOptions {
    /// Nesting depth of `.include`/`.lib` (default 50).
    pub max_include_depth: usize,
    /// Bytes per file (default 16 MiB).
    pub max_file_bytes: usize,
    /// Bytes summed over all files of one deck (default 64 MiB).
    pub max_total_bytes: usize,
    /// Nesting depth of `.subckt` definitions (default 100).
    pub max_subckt_depth: usize,
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            max_include_depth: 50,
            max_file_bytes: 16 << 20,
            max_total_bytes: 64 << 20,
            max_subckt_depth: 100,
        }
    }
}

/// Lexically resolves `.` and `..` components for virtual paths.
pub fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    if out.as_os_str().is_empty() {
        out.push(".");
    }
    out
}

/// The file's parent path. An empty path joins targets relative to the
/// working directory.
fn directory_of(file: &Path) -> &Path {
    file.parent().unwrap_or_else(|| Path::new(""))
}

/// Where a relative include target is looked up, as ngspice 47 was
/// measured to look for it (`docs/netlist-subset.md`, "Includes and
/// libraries").
///
/// The working directory is tried first and then the directories of the
/// files the caller has entered, in the order they were entered. The
/// search ends at the first candidate that is a file or a directory: the
/// caller handles that candidate and reports any read error for its path.
/// Where no candidate exists, [`beside`](Self::beside) names the copy to
/// report.
///
/// The deck parser enters its deck first. The modelcard loader enters
/// its first library entry point first.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct IncludeSearch {
    /// Directories in the order they joined the search.
    dirs: Vec<PathBuf>,
}

impl IncludeSearch {
    pub fn new() -> Self {
        Self::default()
    }

    /// Notes that `file` has been read. The first file read from a
    /// directory puts it there, and it stays for the rest of the deck.
    pub fn enter(&mut self, file: &Path) {
        self.enter_directory(directory_of(file));
    }

    fn enter_directory(&mut self, dir: &Path) {
        if dir == Path::new("") || dir == Path::new(".") {
            return;
        }
        let dir = dir.to_path_buf();
        if !self.dirs.contains(&dir) {
            self.dirs.push(dir);
        }
    }

    /// Where a relative `target` is looked up, in order: the working
    /// directory, then each directory entered. The path keeps its
    /// components for the resolver to traverse.
    pub fn candidates(&self, target: &str) -> Vec<PathBuf> {
        let mut candidates: Vec<PathBuf> = Vec::new();
        for dir in std::iter::once(Path::new("")).chain(self.dirs.iter().map(PathBuf::as_path)) {
            let candidate = dir.join(target);
            if !candidates.contains(&candidate) {
                candidates.push(candidate);
            }
        }
        candidates
    }

    /// Where a relative `target` sits beside `file`.
    pub fn beside(file: &Path, target: &str) -> PathBuf {
        directory_of(file).join(target)
    }
}

const RESISTOR_PARAMS: &[&str] = &[
    "ac", "m", "temp", "dtemp", "tc", "tc1", "tc2", "l", "w", "noisy", "scale",
];
const REACTIVE_PARAMS: &[&str] = &["ic", "m", "temp", "dtemp", "l", "w"];

/// What the target of an include card resolved to.
enum Located {
    /// A file, read by the card.
    File(PathBuf),
    /// A directory that ended the search.
    Directory(PathBuf),
}

/// Parses decks.
pub struct Parser {
    resolver: Box<dyn FileResolver>,
    options: ParseOptions,
    deck: Deck,
    frames: Vec<SubcktDef>,
    include_stack: Vec<(PathBuf, PathBuf)>,
    /// Where a relative include is looked up.
    search: IncludeSearch,
    total_bytes: usize,
    stopped: bool,
}

impl Default for Parser {
    fn default() -> Self {
        Self::new()
    }
}

impl Parser {
    /// A parser that reads includes from the file system.
    pub fn new() -> Self {
        Self::with_resolver(Box::new(FsResolver))
    }

    pub fn with_resolver(resolver: Box<dyn FileResolver>) -> Self {
        Self {
            resolver,
            options: ParseOptions::default(),
            deck: Deck {
                title: String::new(),
                statements: Vec::new(),
                sources: SourceMap::new(),
            },
            frames: Vec::new(),
            include_stack: Vec::new(),
            search: IncludeSearch::new(),
            total_bytes: 0,
            stopped: false,
        }
    }

    pub fn options(&mut self) -> &mut ParseOptions {
        &mut self.options
    }

    /// Parses `text` as a top-level deck. The path in errors is
    /// `<string>`, and a relative include is looked up from the working
    /// directory, as it is for a deck file that sits in it.
    pub fn parse_str(&mut self, text: &str) -> Result<Deck> {
        self.reset();
        self.search.enter(Path::new("<string>"));
        let file = self.load_text("<string>", text.to_string(), Span::new(0, 0, 0))?;
        self.parse_top(file)
    }

    /// Parses the file at `path` as a top-level deck.
    pub fn parse_file(&mut self, path: impl AsRef<Path>) -> Result<Deck> {
        self.reset();
        let path = path.as_ref();
        self.search.enter(path);
        let display = path.display().to_string();
        let bytes = self.read(path, Span::new(0, 0, 0))?;
        let text = String::from_utf8(bytes).map_err(|_| {
            Error::new(
                ErrorKind::Io,
                Span::new(0, 0, 0),
                &SourceFile::new(0, &display, String::new()),
                "file is not valid UTF-8",
            )
        })?;
        let file = self.load_text(&display, text, Span::new(0, 0, 0))?;
        self.include_stack
            .push((path.to_path_buf(), self.resolver.file_identity(path)));
        self.parse_top(file)
    }

    fn reset(&mut self) {
        self.deck = Deck {
            title: String::new(),
            statements: Vec::new(),
            sources: SourceMap::new(),
        };
        self.frames.clear();
        self.include_stack.clear();
        self.search = IncludeSearch::new();
        self.total_bytes = 0;
        self.stopped = false;
    }

    fn read(&mut self, path: &Path, span: Span) -> Result<Vec<u8>> {
        let bytes = self
            .resolver
            .read(path)
            .map_err(|e| self.read_error(path, &e, span))?;
        self.account_bytes(bytes.len(), span)?;
        Ok(bytes)
    }

    fn read_error(&self, path: &Path, e: &io::Error, span: Span) -> Error {
        self.err(
            ErrorKind::Io,
            span,
            format!("cannot read '{}': {e}", path.display()),
        )
    }

    fn account_bytes(&mut self, len: usize, span: Span) -> Result<()> {
        if len > self.options.max_file_bytes {
            return Err(self.err(
                ErrorKind::FileTooLarge,
                span,
                format!(
                    "file of {len} bytes exceeds the limit of {} bytes",
                    self.options.max_file_bytes
                ),
            ));
        }
        self.total_bytes += len;
        if self.total_bytes > self.options.max_total_bytes {
            return Err(self.err(
                ErrorKind::FileTooLarge,
                span,
                format!(
                    "deck files total {} bytes, over the limit of {} bytes",
                    self.total_bytes, self.options.max_total_bytes
                ),
            ));
        }
        Ok(())
    }

    /// Adds `text` as a new source file and returns its id.
    fn load_text(&mut self, path: &str, text: String, span: Span) -> Result<FileId> {
        self.account_bytes(text.len(), span)?;
        let file = self.deck.sources.add(path, text);
        if file == 0 {
            self.deck.title = self.deck.sources.file(0).first_line().to_string();
        }
        Ok(file)
    }

    fn parse_top(&mut self, file: FileId) -> Result<Deck> {
        self.parse_source(file, true, None, Span::new(0, 0, 0))?;
        if let Some(frame) = self.frames.last() {
            return Err(self.err(
                ErrorKind::UnclosedSubckt,
                frame.span,
                format!(".subckt '{}' is never closed with .ends", frame.name),
            ));
        }
        Ok(std::mem::replace(
            &mut self.deck,
            Deck {
                title: String::new(),
                statements: Vec::new(),
                sources: SourceMap::new(),
            },
        ))
    }

    fn err(&self, kind: ErrorKind, span: Span, message: impl Into<String>) -> Error {
        match self.deck.sources.files().get(span.file as usize) {
            Some(file) => Error::new(kind, span, file, message),
            None => Error::new(
                kind,
                Span::new(0, 0, 0),
                &SourceFile::new(0, "<string>", String::new()),
                message,
            ),
        }
    }

    /// The list statements are currently appended to: the body of the
    /// innermost open `.subckt`, or the top level.
    fn sink(&mut self) -> &mut Vec<Statement> {
        match self.frames.last_mut() {
            Some(frame) => &mut frame.body,
            None => &mut self.deck.statements,
        }
    }

    /// Parses one file's tokens into the current sink.
    ///
    /// With `section`, only the lines between `.lib section` and `.endl`
    /// are parsed; everything else in the file is skipped. `request` is the
    /// span of the `.lib` card that asked for the section, where a missing
    /// section is reported. A `.lib` card that names a file but no section
    /// is an error at that card: nothing is read from the file. Inside a
    /// library, a one-word `.lib name` is a section header only where no
    /// section is open; inside the section it is that error. The name of
    /// the header is matched without regard to case.
    fn parse_source(
        &mut self,
        file: FileId,
        skip_title: bool,
        section: Option<&str>,
        request: Span,
    ) -> Result<()> {
        let tokens = lexer::lex(self.deck.sources.file(file), skip_title)?;
        let mut cur = Cursor { tokens, pos: 0 };
        let section_key = section.map(str::to_lowercase);
        let mut including = section.is_none();
        let mut found_section = false;
        loop {
            cur.skip_newlines();
            if self.stopped || matches!(cur.peek().kind, TokenKind::Eof) {
                break;
            }
            let head = cur.peek().clone();
            let card = match &head.kind {
                TokenKind::Word(w) if w.starts_with('.') => Some(w.clone()),
                _ => None,
            };
            match card.as_deref() {
                Some(".endl") => {
                    cur.bump();
                    self.card_words(&mut cur)?;
                    match section {
                        Some(_) => including = false,
                        None => {
                            return Err(self.err(
                                ErrorKind::MisplacedEndl,
                                head.span,
                                ".endl outside a library section",
                            ))
                        }
                    }
                }
                Some(".lib") => {
                    cur.bump();
                    let args = self.include_words(&mut cur)?;
                    match args.as_slice() {
                        [header] if section_key.is_some() && !including => {
                            including = Some(header.to_lowercase()) == section_key;
                            found_section |= including;
                        }
                        [file] => {
                            return Err(self.err(
                                ErrorKind::UnexpectedToken,
                                head.span,
                                format!(
                                    ".lib {file} names no section: use .lib file section, or .include file to read a whole file"
                                ),
                            ))
                        }
                        _ if including => self.include(&args, head.span)?,
                        _ => {}
                    }
                }
                _ if !including => cur.skip_statement(),
                _ => self.parse_statement(&mut cur)?,
            }
        }
        if let Some(section) = section {
            if !found_section {
                return Err(self.err(
                    ErrorKind::LibSectionNotFound,
                    request,
                    format!("library section '{section}' not found"),
                ));
            }
        }
        Ok(())
    }

    /// Reads the file an `.include` card names, or the section of it a
    /// `.lib file section` card names. A card that names a directory
    /// reads nothing from it ([`include_directory`](Self::include_directory)).
    fn include(&mut self, args: &[String], span: Span) -> Result<()> {
        let (target, section) = match args {
            [file] => (file, None),
            [file, section] => (file, Some(section.as_str())),
            _ => {
                return Err(self.err(
                    ErrorKind::UnexpectedToken,
                    span,
                    ".include needs a file name; .lib needs a file name and a section name",
                ))
            }
        };
        if self.include_stack.len() >= self.options.max_include_depth {
            return Err(self.err(
                ErrorKind::IncludeTooDeep,
                span,
                format!(
                    "includes nested deeper than {} levels",
                    self.options.max_include_depth
                ),
            ));
        }
        let path = match self.locate(target, span) {
            Located::File(path) => path,
            Located::Directory(path) => {
                return self.include_directory(&path, target, section, span)
            }
        };
        let bytes = self
            .resolver
            .read(&path)
            .map_err(|e| self.read_error(&path, &e, span))?;
        let identity = self.resolver.file_identity(&path);
        if self.include_stack.iter().any(|(_, id)| id == &identity) {
            let mut chain: Vec<String> = self
                .include_stack
                .iter()
                .map(|(p, _)| p.display().to_string())
                .collect();
            chain.push(path.display().to_string());
            return Err(self.err(
                ErrorKind::IncludeCycle,
                span,
                format!("include cycle: {}", chain.join(" -> ")),
            ));
        }
        self.account_bytes(bytes.len(), span)?;
        let display = path.display().to_string();
        let text = String::from_utf8(bytes).map_err(|_| {
            self.err(
                ErrorKind::Io,
                span,
                format!("'{display}' is not valid UTF-8"),
            )
        })?;
        let file = self.load_text(&display, text, span)?;
        self.search.enter(&path);
        self.include_stack.push((path, identity));
        let result = self.parse_source(file, false, section, span);
        self.include_stack.pop();
        result
    }

    /// Checks the directory can be opened. As measured in ngspice 47, an
    /// `.include` adds a search directory and a `.lib file section` card
    /// reports the section as missing.
    fn include_directory(
        &mut self,
        path: &Path,
        target: &str,
        section: Option<&str>,
        span: Span,
    ) -> Result<()> {
        self.resolver.open_directory(path).map_err(|e| {
            self.err(
                ErrorKind::Io,
                span,
                format!("cannot open directory '{}': {e}", path.display()),
            )
        })?;
        match section {
            None => {
                // Path::parent ignores both a trailing separator and a final dot.
                let dir = match target.rsplit(std::path::is_separator).next() {
                    Some("" | ".") => path,
                    _ => directory_of(path),
                };
                self.search.enter_directory(dir);
                Ok(())
            }
            Some(section) => Err(self.err(
                ErrorKind::LibSectionNotFound,
                span,
                format!(
                    "library section '{section}' not found: '{}' is a directory",
                    path.display()
                ),
            )),
        }
    }

    /// Where the target of an include card is: the first of the candidates
    /// [`IncludeSearch`] names that is a file or a directory, or, where
    /// none is, the copy beside the file that carries the card.
    fn locate(&self, target: &str, span: Span) -> Located {
        let carrying = Path::new(&self.deck.sources.file(span.file).path);
        self.search
            .candidates(target)
            .into_iter()
            .map(|candidate| self.resolver.include_path(candidate))
            .find_map(|candidate| match self.resolver.kind(&candidate) {
                PathKind::File => Some(Located::File(candidate)),
                PathKind::Directory => Some(Located::Directory(candidate)),
                PathKind::Missing => None,
            })
            .unwrap_or_else(|| {
                Located::File(
                    self.resolver
                        .include_path(IncludeSearch::beside(carrying, target)),
                )
            })
    }

    fn parse_statement(&mut self, cur: &mut Cursor) -> Result<()> {
        let head = cur.peek().clone();
        let TokenKind::Word(word) = &head.kind else {
            return Err(self.err(
                ErrorKind::UnexpectedToken,
                head.span,
                format!("expected a card or an element, found {}", head.describe()),
            ));
        };
        if word.starts_with('.') {
            self.parse_card(cur, word)?;
        } else {
            let element = self.parse_element(cur, word)?;
            self.sink().push(Statement::Element(element));
        }
        self.end_of_statement(cur)
    }

    fn end_of_statement(&self, cur: &Cursor) -> Result<()> {
        if cur.at_end() {
            Ok(())
        } else {
            let tok = cur.peek().clone();
            Err(self.err(
                ErrorKind::TrailingTokens,
                tok.span,
                format!("expected end of line, found {}", tok.describe()),
            ))
        }
    }

    fn parse_card(&mut self, cur: &mut Cursor, name: &str) -> Result<()> {
        let head = cur.bump();
        let span = head.span;
        let in_subckt = !self.frames.is_empty();
        let statement = match name {
            ".subckt" => return self.parse_subckt_header(cur, span),
            ".ends" => {
                let words = self.card_words(cur)?;
                if let Some(given) = words.first() {
                    match self.frames.last() {
                        Some(frame) if &frame.name == given => {}
                        Some(frame) => {
                            return Err(self.err(
                                ErrorKind::MisplacedEnds,
                                span,
                                format!(
                                    ".ends {given} does not match the open .subckt '{}'",
                                    frame.name
                                ),
                            ));
                        }
                        None => {
                            return Err(self.err(
                                ErrorKind::MisplacedEnds,
                                span,
                                format!(".ends {given} with no open .subckt"),
                            ))
                        }
                    }
                }
                let Some(def) = self.frames.pop() else {
                    return Err(self.err(
                        ErrorKind::MisplacedEnds,
                        span,
                        ".ends with no open .subckt",
                    ));
                };
                self.sink().push(Statement::SubcktDef(def));
                return Ok(());
            }
            ".include" | ".inc" => {
                let args = self.include_words(cur)?;
                return self.include(&args, span);
            }
            ".lib" | ".endl" => {
                return Err(self.err(
                    ErrorKind::MisplacedLibSection,
                    span,
                    format!("{name} needs arguments"),
                ));
            }
            ".end" => {
                self.stopped = true;
                Some(Statement::End(span))
            }
            ".param" => {
                let mut assignments = Vec::new();
                while !cur.at_end() {
                    let (name, value, _) = self.key_value(cur, ValueContext::Parameter)?;
                    assignments.push((name, value));
                }
                if assignments.is_empty() {
                    return Err(self.err(
                        ErrorKind::UnexpectedToken,
                        span,
                        ".param needs at least one name=value",
                    ));
                }
                Some(Statement::Param(ParamCard { assignments, span }))
            }
            ".global" => {
                let mut nodes = Vec::new();
                while let TokenKind::Word(_) = &cur.peek().kind {
                    nodes.push(cur.bump().kind_word());
                }
                self.end_of_statement(cur)?;
                if nodes.is_empty() {
                    return Err(self.err(
                        ErrorKind::UnexpectedToken,
                        span,
                        ".global needs at least one node",
                    ));
                }
                Some(Statement::Global(GlobalCard { nodes, span }))
            }
            ".ic" | ".nodeset" => {
                let mut items = Vec::new();
                while !cur.at_end() {
                    let tok = self.expect_word(cur, "'v' as in v(node)=value")?;
                    if tok.kind_word() != "v" {
                        return Err(self.err(
                            ErrorKind::UnsupportedSyntax,
                            tok.span,
                            "only v(node)=value is supported in .ic and .nodeset",
                        ));
                    }
                    self.expect(cur, &TokenKind::LParen, "'(' after 'v'")?;
                    let node = self.expect_word(cur, "a node name")?.kind_word();
                    self.expect(cur, &TokenKind::RParen, "')' after the node name")?;
                    self.expect(cur, &TokenKind::Equal, "'=' after v(node)")?;
                    let value = self.value(cur)?;
                    items.push((node, value));
                }
                if items.is_empty() {
                    return Err(self.err(
                        ErrorKind::UnexpectedToken,
                        span,
                        format!("{name} needs at least one v(node)=value"),
                    ));
                }
                let card = IcCard { items, span };
                Some(if name == ".ic" {
                    Statement::Ic(card)
                } else {
                    Statement::Nodeset(card)
                })
            }
            ".temp" => Some(Statement::Temp(TempCard {
                value: self.value(cur)?,
                span,
            })),
            ".option" | ".options" | ".opt" => {
                let mut options = Vec::new();
                while !cur.at_end() {
                    let oname = self.expect_word(cur, "an option name")?;
                    let value = if cur.peek().kind == TokenKind::Equal {
                        cur.bump();
                        Some(self.value(cur)?)
                    } else {
                        None
                    };
                    options.push((oname.kind_word(), value));
                }
                if options.is_empty() {
                    return Err(self.err(
                        ErrorKind::UnexpectedToken,
                        span,
                        format!("{name} needs at least one option"),
                    ));
                }
                Some(Statement::Option(OptionCard { options, span }))
            }
            ".op" => Some(Statement::Analysis(AnalysisCard {
                analysis: Analysis::Op,
                span,
            })),
            ".dc" => {
                let mut sweeps = Vec::new();
                while !cur.at_end() {
                    let source = self.expect_word(cur, "a source name")?.kind_word();
                    let start = self.value(cur)?;
                    let stop = self.value(cur)?;
                    let step = self.value(cur)?;
                    sweeps.push(DcSweep {
                        source,
                        start,
                        stop,
                        step,
                    });
                }
                if sweeps.is_empty() {
                    return Err(self.err(
                        ErrorKind::UnexpectedToken,
                        span,
                        ".dc needs a source, start, stop and step",
                    ));
                }
                Some(Statement::Analysis(AnalysisCard {
                    analysis: Analysis::Dc(sweeps),
                    span,
                }))
            }
            ".ac" => {
                let kind_tok = self.expect_word(cur, "'dec', 'oct' or 'lin'")?;
                let kind = match kind_tok.kind_word().as_str() {
                    "dec" => AcSweepKind::Dec,
                    "oct" => AcSweepKind::Oct,
                    "lin" => AcSweepKind::Lin,
                    other => {
                        return Err(self.err(
                            ErrorKind::UnexpectedToken,
                            kind_tok.span,
                            format!("expected 'dec', 'oct' or 'lin', found '{other}'"),
                        ));
                    }
                };
                let points = self.value(cur)?;
                let fstart = self.value(cur)?;
                let fstop = self.value(cur)?;
                Some(Statement::Analysis(AnalysisCard {
                    analysis: Analysis::Ac(AcSweep {
                        kind,
                        points,
                        fstart,
                        fstop,
                    }),
                    span,
                }))
            }
            ".tran" => {
                let tstep = self.value(cur)?;
                let tstop = self.value(cur)?;
                let mut extra = Vec::new();
                let mut uic = false;
                while !cur.at_end() {
                    if matches!(&cur.peek().kind, TokenKind::Word(w) if w == "uic") {
                        cur.bump();
                        uic = true;
                        continue;
                    }
                    let value = self.value(cur)?;
                    if extra.len() == 2 {
                        return Err(self.err(
                            ErrorKind::TrailingTokens,
                            value.span,
                            ".tran takes tstep tstop [tstart [tmax]] [uic]",
                        ));
                    }
                    extra.push(value);
                }
                let mut extra = extra.into_iter();
                Some(Statement::Analysis(AnalysisCard {
                    analysis: Analysis::Tran(Tran {
                        tstep,
                        tstop,
                        tstart: extra.next(),
                        tmax: extra.next(),
                        uic,
                    }),
                    span,
                }))
            }
            ".save" => {
                let mut vectors = Vec::new();
                while !cur.at_end() {
                    if cur.peek().kind == TokenKind::Comma {
                        cur.bump();
                        continue;
                    }
                    let head = self.expect_word(cur, "'all', v(name) or i(name)")?;
                    let form = head.kind_word();
                    match form.as_str() {
                        "all" => vectors.push(SaveVector::All),
                        "v" | "i" => {
                            self.expect(cur, &TokenKind::LParen, &format!("'(' after '{form}'"))?;
                            let name = self.expect_word(cur, "a node or source name")?.kind_word();
                            self.expect(cur, &TokenKind::RParen, "')' after the name")?;
                            vectors.push(if form == "v" {
                                SaveVector::Voltage(name)
                            } else {
                                SaveVector::Current(name)
                            });
                        }
                        other if cur.peek().kind == TokenKind::LParen => {
                            return Err(self.err(
                                ErrorKind::UnsupportedSyntax,
                                head.span,
                                format!(
                                    "only v(name) and i(name) are supported in .save, not '{other}(...)'"
                                ),
                            ));
                        }
                        other => {
                            return Err(self.err(
                                ErrorKind::UnexpectedToken,
                                head.span,
                                format!(
                                    "expected 'all', v(name) or i(name) in .save, found '{other}'"
                                ),
                            ));
                        }
                    }
                }
                if vectors.is_empty() {
                    return Err(self.err(
                        ErrorKind::UnexpectedToken,
                        span,
                        ".save needs at least one vector: all, v(name) or i(name)",
                    ));
                }
                Some(Statement::Save(SaveCard { vectors, span }))
            }
            other => {
                return Err(self.err(
                    ErrorKind::UnsupportedCard,
                    span,
                    format!("unsupported card '{other}': it is not part of the linear subset"),
                ));
            }
        };
        if in_subckt && !matches!(statement, Some(Statement::Param(_))) {
            return Err(self.err(
                ErrorKind::CardNotAllowedInSubckt,
                span,
                format!("{name} is not allowed inside a .subckt"),
            ));
        }
        self.sink().push(statement.unwrap());
        Ok(())
    }

    fn parse_subckt_header(&mut self, cur: &mut Cursor, span: Span) -> Result<()> {
        if self.frames.len() >= self.options.max_subckt_depth {
            return Err(self.err(
                ErrorKind::NestingTooDeep,
                span,
                format!(
                    ".subckt definitions nested deeper than {} levels",
                    self.options.max_subckt_depth
                ),
            ));
        }
        let name = self.expect_word(cur, "a subcircuit name")?.kind_word();
        let mut nodes = Vec::new();
        while let TokenKind::Word(w) = &cur.peek().kind {
            if w == "param:" || w == "params:" {
                break;
            }
            nodes.push(cur.bump().kind_word());
        }
        if matches!(&cur.peek().kind, TokenKind::Word(w) if w == "param:" || w == "params:") {
            cur.bump();
        }
        let mut params = Vec::new();
        let mut seen = std::collections::HashSet::new();
        while !cur.at_end() {
            let (key, value, key_span) = self.key_value(cur, ValueContext::Parameter)?;
            if !seen.insert(key.clone()) {
                return Err(self.err(
                    ErrorKind::DuplicateName,
                    key_span,
                    format!("parameter '{key}' is given twice in .subckt {name}"),
                ));
            }
            params.push((key, value));
        }
        self.frames.push(SubcktDef {
            name,
            nodes,
            params,
            body: Vec::new(),
            span,
        });
        Ok(())
    }

    fn parse_element(&mut self, cur: &mut Cursor, word: &str) -> Result<Element> {
        let head = cur.bump();
        let span = head.span;
        let name = head.kind_word();
        let Some(letter) = word.chars().next() else {
            return Err(self.err(
                ErrorKind::UnsupportedElement,
                span,
                "element with an empty name",
            ));
        };
        let element = match letter {
            'r' => Element::Resistor(self.two_terminal(cur, name, span, RESISTOR_PARAMS)?),
            'l' => Element::Inductor(self.two_terminal(cur, name, span, REACTIVE_PARAMS)?),
            'c' => Element::Capacitor(self.two_terminal(cur, name, span, REACTIVE_PARAMS)?),
            'v' => Element::VoltageSource(self.source(cur, name, span)?),
            'i' => Element::CurrentSource(self.source(cur, name, span)?),
            'e' => self.controlled(cur, name, span, false)?,
            'g' => self.controlled(cur, name, span, true)?,
            'f' => self.sensed(cur, name, span, false)?,
            'h' => self.sensed(cur, name, span, true)?,
            'k' => {
                let inductor1 = self.node(cur)?;
                let inductor2 = self.node(cur)?;
                let k = self.value(cur)?;
                Element::Coupling(Coupling {
                    name,
                    inductor1,
                    inductor2,
                    k,
                    span,
                })
            }
            'x' => {
                let mut positional = Vec::new();
                while let TokenKind::Word(_) = &cur.peek().kind {
                    if cur.peek_at(1) == &TokenKind::Equal {
                        break;
                    }
                    positional.push(cur.bump().kind_word());
                }
                if positional.len() < 2 {
                    let found = cur.peek().clone();
                    return Err(self.err(
                        ErrorKind::UnexpectedToken,
                        found.span,
                        format!("subcircuit instance {name} needs at least one node and a subcircuit name, found {}", found.describe()),
                    ));
                }
                let subckt = positional.pop().unwrap_or_default();
                let params = self.key_values(cur, None)?;
                Element::SubcktInstance(SubcktInstance {
                    name,
                    nodes: positional,
                    subckt,
                    params,
                    span,
                })
            }
            other => {
                let kind = if other.is_ascii_alphabetic() {
                    "element type"
                } else {
                    "name starting with"
                };
                return Err(self.err(
                    ErrorKind::UnsupportedElement,
                    span,
                    format!("unsupported element '{word}': {kind} '{other}' is outside the linear subset (r l c v i k e f g h x)"),
                ));
            }
        };
        Ok(element)
    }

    fn two_terminal(
        &mut self,
        cur: &mut Cursor,
        name: String,
        span: Span,
        allowed: &[&str],
    ) -> Result<TwoTerminal> {
        let n_plus = self.node(cur)?;
        let n_minus = self.node(cur)?;
        let value = self.value(cur)?;
        let params = self.key_values(cur, Some(allowed))?;
        Ok(TwoTerminal {
            name,
            n_plus,
            n_minus,
            value,
            params,
            span,
        })
    }

    fn source(&mut self, cur: &mut Cursor, name: String, span: Span) -> Result<Source> {
        let n_plus = self.node(cur)?;
        let n_minus = self.node(cur)?;
        let mut dc = None;
        let mut ac = None;
        let mut waveform = None;
        while !cur.at_end() {
            let tok = cur.peek().clone();
            match &tok.kind {
                TokenKind::Word(w) if (w == "dc" || w == "ac") && !cur.is_value_at(1) => {
                    return Err(self.err(
                        ErrorKind::UnexpectedToken,
                        cur.span_at(1),
                        format!("'{w}' needs a value after it"),
                    ));
                }
                TokenKind::Word(w) if w == "dc" => {
                    cur.bump();
                    let value = self.value(cur)?;
                    dc = Some(value);
                }
                TokenKind::Word(w) if w == "ac" => {
                    cur.bump();
                    let magnitude = self.value(cur)?;
                    let phase = if cur.is_value_at(0) {
                        Some(self.value(cur)?)
                    } else {
                        None
                    };
                    ac = Some(AcSpec { magnitude, phase });
                }
                TokenKind::Word(w) if cur.peek_at(1) == &TokenKind::LParen => {
                    let w = w.clone();
                    cur.bump();
                    waveform = Some(self.waveform(cur, &w, tok.span)?);
                }
                TokenKind::Word(_) | TokenKind::Expr(_) => {
                    if dc.is_some() {
                        return Err(self.err(
                            ErrorKind::TrailingTokens,
                            tok.span,
                            format!("a source has one DC value; unexpected {}", tok.describe()),
                        ));
                    }
                    dc = Some(self.value(cur)?);
                }
                _ => {
                    return Err(self.err(
                        ErrorKind::UnexpectedToken,
                        tok.span,
                        format!(
                            "expected 'dc', 'ac', a waveform or end of line, found {}",
                            tok.describe()
                        ),
                    ));
                }
            }
        }
        Ok(Source {
            name,
            n_plus,
            n_minus,
            dc,
            ac,
            waveform,
            span,
        })
    }

    fn waveform(&mut self, cur: &mut Cursor, name: &str, span: Span) -> Result<Waveform> {
        self.expect(cur, &TokenKind::LParen, "'(' after the waveform name")?;
        let mut values = Vec::new();
        while cur.is_value_at(0) {
            values.push(self.value(cur)?);
        }
        self.expect(
            cur,
            &TokenKind::RParen,
            "')' or a value inside the waveform",
        )?;
        let count = values.len();
        let bad_count = |this: &Self, takes: &str| {
            this.err(
                ErrorKind::UnexpectedToken,
                span,
                format!("{name} takes {takes}; {count} given"),
            )
        };
        let wave = match name {
            "pulse" => {
                if !(2..=7).contains(&count) {
                    return Err(bad_count(self, "2 to 7 values: v1 v2 td tr tf pw per"));
                }
                let mut v = values.into_iter();
                Waveform::Pulse {
                    v1: v.next().unwrap(),
                    v2: v.next().unwrap(),
                    td: v.next(),
                    tr: v.next(),
                    tf: v.next(),
                    pw: v.next(),
                    per: v.next(),
                }
            }
            "sin" | "sine" => {
                if !(2..=6).contains(&count) {
                    return Err(bad_count(self, "2 to 6 values: vo va freq td theta phase"));
                }
                let mut v = values.into_iter();
                Waveform::Sin {
                    vo: v.next().unwrap(),
                    va: v.next().unwrap(),
                    freq: v.next(),
                    td: v.next(),
                    theta: v.next(),
                    phase: v.next(),
                }
            }
            "pwl" => {
                if count == 0 || count % 2 != 0 {
                    return Err(bad_count(
                        self,
                        "an even number of values: time voltage pairs",
                    ));
                }
                let mut v = values.into_iter();
                let mut points = Vec::new();
                while let (Some(t), Some(value)) = (v.next(), v.next()) {
                    points.push((t, value));
                }
                Waveform::Pwl { points }
            }
            "exp" | "ex" => {
                if !(2..=6).contains(&count) {
                    return Err(bad_count(self, "2 to 6 values: v1 v2 td1 tau1 td2 tau2"));
                }
                let mut v = values.into_iter();
                Waveform::Exp {
                    v1: v.next().unwrap(),
                    v2: v.next().unwrap(),
                    td1: v.next(),
                    tau1: v.next(),
                    td2: v.next(),
                    tau2: v.next(),
                }
            }
            other => {
                return Err(self.err(
                    ErrorKind::UnsupportedWaveform,
                    span,
                    format!(
                        "unsupported waveform '{other}': supported are pulse, sin, pwl and exp"
                    ),
                ));
            }
        };
        Ok(wave)
    }

    fn controlled(
        &mut self,
        cur: &mut Cursor,
        name: String,
        span: Span,
        current_output: bool,
    ) -> Result<Element> {
        let n_plus = self.node(cur)?;
        let n_minus = self.node(cur)?;
        if matches!(&cur.peek().kind, TokenKind::Word(w) if w == "poly")
            && cur.peek_at(1) == &TokenKind::LParen
        {
            return Err(self.err(
                ErrorKind::UnsupportedSyntax,
                cur.peek().span,
                "poly(...) controlled sources are not supported",
            ));
        }
        let control_plus = self.node(cur)?;
        let control_minus = self.node(cur)?;
        let gain = self.value(cur)?;
        let controlled = Controlled {
            name,
            n_plus,
            n_minus,
            control_plus,
            control_minus,
            gain,
            span,
        };
        Ok(if current_output {
            Element::Vccs(controlled)
        } else {
            Element::Vcvs(controlled)
        })
    }

    fn sensed(
        &mut self,
        cur: &mut Cursor,
        name: String,
        span: Span,
        voltage_output: bool,
    ) -> Result<Element> {
        let n_plus = self.node(cur)?;
        let n_minus = self.node(cur)?;
        let sensing = self.node(cur)?;
        let gain = self.value(cur)?;
        let sensed = Sensed {
            name,
            n_plus,
            n_minus,
            sensing,
            gain,
            span,
        };
        Ok(if voltage_output {
            Element::Ccvs(sensed)
        } else {
            Element::Cccs(sensed)
        })
    }

    /// Reads the words of a card up to the end of its line.
    fn card_words(&mut self, cur: &mut Cursor) -> Result<Vec<String>> {
        let mut words = Vec::new();
        while let TokenKind::Word(w) | TokenKind::Str(w) = &cur.peek().kind {
            words.push(w.clone());
            cur.bump();
        }
        self.end_of_statement(cur)?;
        Ok(words)
    }

    /// Reads the words of an `.include`, `.inc` or `.lib` card up to the
    /// end of its line. The first word is a file name and keeps the case
    /// it is written with: names are case-insensitive and a path is not,
    /// and ngspice reads it as spelled. The section selector keeps the
    /// lexer's spelling for diagnostics and is lowercased when matched.
    fn include_words(&mut self, cur: &mut Cursor) -> Result<Vec<String>> {
        let mut words = Vec::new();
        while let TokenKind::Word(w) | TokenKind::Str(w) = &cur.peek().kind {
            let tok = cur.peek().clone();
            let word = if words.is_empty() {
                let file = self.deck.sources.file(tok.span.file);
                tok.written_text(file).to_owned()
            } else {
                w.clone()
            };
            words.push(word);
            cur.bump();
        }
        self.end_of_statement(cur)?;
        Ok(words)
    }

    /// Reads `key=value` pairs until the end of the line. With `allowed`,
    /// every key must be in that list.
    fn key_values(
        &mut self,
        cur: &mut Cursor,
        allowed: Option<&[&str]>,
    ) -> Result<Vec<(String, Expr)>> {
        let mut pairs = Vec::new();
        // Element keywords take card values. Subcircuit arguments are
        // parameter expressions, like the defaults on a .subckt card.
        let context = if allowed.is_some() {
            ValueContext::Card
        } else {
            ValueContext::Parameter
        };
        while matches!(&cur.peek().kind, TokenKind::Word(_)) && cur.peek_at(1) == &TokenKind::Equal
        {
            let (key, value, key_span) = self.key_value(cur, context)?;
            if let Some(allowed) = allowed {
                if !allowed.contains(&key.as_str()) {
                    return Err(self.err(
                        ErrorKind::UnknownParameter,
                        key_span,
                        format!("unknown parameter '{key}'; allowed: {}", allowed.join(" ")),
                    ));
                }
            }
            if pairs.iter().any(|(k, _): &(String, Expr)| *k == key) {
                return Err(self.err(
                    ErrorKind::DuplicateName,
                    key_span,
                    format!("parameter '{key}' is given twice"),
                ));
            }
            pairs.push((key, value));
        }
        Ok(pairs)
    }

    fn key_value(
        &mut self,
        cur: &mut Cursor,
        context: ValueContext,
    ) -> Result<(String, Expr, Span)> {
        let key = self.expect_word(cur, "a 'name=value' parameter")?;
        self.expect(cur, &TokenKind::Equal, "'=' after the parameter name")?;
        let value = self.value_in(cur, context)?;
        let file = self.deck.sources.file(key.span.file);
        Ok((
            expr::normalize_param_name(key.written_text(file)),
            value,
            key.span,
        ))
    }

    fn expect(&mut self, cur: &mut Cursor, kind: &TokenKind, what: &str) -> Result<Token> {
        if cur.peek().kind == *kind {
            Ok(cur.bump())
        } else {
            let found = cur.peek().clone();
            Err(self.err(
                ErrorKind::UnexpectedToken,
                found.span,
                format!("expected {what}, found {}", found.describe()),
            ))
        }
    }

    fn expect_word(&mut self, cur: &mut Cursor, what: &str) -> Result<Token> {
        let tok = cur.peek().clone();
        match tok.kind {
            TokenKind::Word(_) => Ok(cur.bump()),
            _ => Err(self.err(
                ErrorKind::UnexpectedToken,
                tok.span,
                format!("expected {what}, found {}", tok.describe()),
            )),
        }
    }

    fn node(&mut self, cur: &mut Cursor) -> Result<String> {
        Ok(self.expect_word(cur, "a node name")?.kind_word())
    }

    /// Reads one value: a `{...}` expression, a number with an optional
    /// sign and scale factor, or a parameter name.
    fn value(&mut self, cur: &mut Cursor) -> Result<Expr> {
        self.value_in(cur, ValueContext::Card)
    }

    fn value_in(&mut self, cur: &mut Cursor, context: ValueContext) -> Result<Expr> {
        let tok = cur.bump();
        let file = self.deck.sources.file(tok.span.file);
        // Numeric suffixes and parameter names each interpret the original
        // spelling according to their own rules.
        match &tok.kind {
            TokenKind::Expr(_) => {
                expr::parse(tok.written_text(file), file, tok.span.start as usize + 1)
            }
            TokenKind::Word(_) => {
                let written = tok.written_text(file);
                let (negate, body) = match written.as_bytes().first() {
                    Some(b'-') => (true, &written[1..]),
                    Some(b'+') => (false, &written[1..]),
                    _ => (false, written),
                };
                let numeric = body
                    .as_bytes()
                    .first()
                    .is_some_and(|b| b.is_ascii_digit() || *b == b'.');
                let number = match context {
                    ValueContext::Card => expr::parse_card_number(body),
                    ValueContext::Parameter => expr::parse_number(body),
                };
                match number {
                    // An overflowing literal is infinity, as in ngspice; an
                    // element that receives it is `non_finite_value`.
                    Some(v) => {
                        let span = tok.span;
                        let kind = if negate {
                            ExprKind::Unary(
                                expr::UnaryOp::Neg,
                                Box::new(Expr {
                                    kind: ExprKind::Num(v),
                                    span,
                                    card_literal: None,
                                }),
                            )
                        } else {
                            ExprKind::Num(v)
                        };
                        Ok(Expr {
                            kind,
                            span,
                            card_literal: matches!(context, ValueContext::Card)
                                .then(|| written.into()),
                        })
                    }
                    None if numeric || negate => Err(self.err(
                        ErrorKind::MalformedNumber,
                        tok.span,
                        format!("'{written}' looks like a number but is not a valid one"),
                    )),
                    None if expr::is_identifier(written) => Ok(Expr {
                        card_literal: None,
                        kind: ExprKind::Ident(expr::normalize_param_name(written)),
                        span: tok.span,
                    }),
                    None => Err(self.err(
                        ErrorKind::UnexpectedToken,
                        tok.span,
                        format!("expected a value, found {}", tok.describe()),
                    )),
                }
            }
            _ => Err(self.err(
                ErrorKind::UnexpectedToken,
                tok.span,
                format!("expected a value, found {}", tok.describe()),
            )),
        }
    }
}

#[derive(Clone, Copy)]
enum ValueContext {
    Card,
    Parameter,
}

struct Cursor {
    tokens: Vec<Token>,
    pos: usize,
}

impl Cursor {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn peek_at(&self, k: usize) -> &TokenKind {
        &self.tokens[(self.pos + k).min(self.tokens.len() - 1)].kind
    }

    fn span_at(&self, k: usize) -> Span {
        self.tokens[(self.pos + k).min(self.tokens.len() - 1)].span
    }

    fn bump(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn at_end(&self) -> bool {
        matches!(self.peek().kind, TokenKind::Newline | TokenKind::Eof)
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek().kind, TokenKind::Newline) {
            self.pos += 1;
        }
    }

    fn skip_statement(&mut self) {
        while !self.at_end() {
            self.pos += 1;
        }
    }

    /// Whether the token `k` positions ahead can start a value: a number,
    /// a parameter name or a `{...}` expression, but not a waveform name,
    /// which is a word followed by `(`, and not the `dc`, `ac` or `uic`
    /// keywords.
    fn is_value_at(&self, k: usize) -> bool {
        match (self.peek_at(k), self.peek_at(k + 1)) {
            (TokenKind::Expr(_), _) => true,
            (TokenKind::Word(_), TokenKind::LParen) => false,
            (TokenKind::Word(w), _) => !matches!(w.as_str(), "dc" | "ac" | "uic"),
            _ => false,
        }
    }
}

impl Token {
    fn kind_word(&self) -> String {
        match &self.kind {
            TokenKind::Word(w) => w.clone(),
            TokenKind::Str(s) => s.clone(),
            _ => String::new(),
        }
    }

    /// The text before case folding, excluding braces or quotes.
    fn written_text<'a>(&'a self, file: &'a SourceFile) -> &'a str {
        let start = self.span.start as usize;
        let end = self.span.end as usize;
        match &self.kind {
            TokenKind::Word(_) => &file.text[start..end],
            TokenKind::Expr(_) => &file.text[start + 1..end - 1],
            TokenKind::Str(s) => s,
            _ => "",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Deck> {
        Parser::new().parse_str(text)
    }

    #[test]
    fn title_is_first_line_verbatim_and_not_lowercased() {
        let deck = parse("RC Low-Pass Filter\nR1 1 2 1k\n.end\nJunk After End\n").unwrap();
        assert_eq!(deck.title, "RC Low-Pass Filter");
        assert_eq!(deck.statements.len(), 2);
    }

    #[test]
    fn every_element_parses_with_its_fields() {
        let deck = parse(
            "t\nR1 1 2 1k tc=0.001 m=2\nL1 2 3 1m ic=1m\nC1 3 0 1u\nV1 1 0 DC 5 AC 1 90 SIN(0 1 1k 1m 10 45)\n\
             V2 4 0 0 AC 1 PULSE(0 5 1u 1u 1u 10u 20u)\nI1 0 5 PWL(0 0 1m 1 2m 0)\nV3 6 0 EXP(0 1 1m 500u 5m 1m)\n\
             E1 7 0 1 2 2\nG1 0 7 1 2 0.5\nV4 8 0 0\nF1 0 8 V4 2\nH1 9 0 V4 3\nK1 L1 L2 0.9\nL2 10 0 1m\nX1 a b sub r={2*3} c=2u\n.end\n",
        )
        .unwrap();
        assert_eq!(deck.statements.len(), 16);
        let Statement::Element(Element::VoltageSource(v1)) = &deck.statements[3] else {
            panic!()
        };
        assert!(v1.dc.is_some());
        assert!(v1.ac.is_some());
        assert!(matches!(v1.waveform, Some(Waveform::Sin { .. })));
        let Statement::Element(Element::SubcktInstance(x1)) = &deck.statements[14] else {
            panic!()
        };
        assert_eq!(
            (x1.nodes.clone(), x1.subckt.as_str()),
            (vec!["a".to_string(), "b".to_string()], "sub")
        );
        let Statement::Element(Element::Resistor(r1)) = &deck.statements[0] else {
            panic!()
        };
        assert_eq!(r1.params.len(), 2);
    }

    #[test]
    fn unsupported_element_and_card_are_errors_with_positions() {
        let err = parse("t\nM1 d g s b mosmod W=1u L=0.1u\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnsupportedElement);
        assert_eq!(err.to_string(), "<string>:2:1: error[unsupported_element]: unsupported element 'm1': element type 'm' is outside the linear subset (r l c v i k e f g h x)");
        let err = parse("t\n.model mosmod nmos\n").unwrap_err();
        assert_eq!(err.to_string(), "<string>:2:1: error[unsupported_card]: unsupported card '.model': it is not part of the linear subset");
        let err = parse("t\nQ1 c b e mod\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnsupportedElement);
        let err = parse("t\nR1 1 0 1k\n.print v(1)\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnsupportedCard);
        let err = parse("t\nV1 1 0 AM(1 2 3)\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnsupportedWaveform);
        let err = parse("t\nE1 1 0 poly(2) 1 0 2 0 1 2\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnsupportedSyntax);
    }

    #[test]
    fn save_keeps_its_vectors_in_their_written_forms() {
        let deck = parse(
            "t\nV1 in 0 1\nR1 in out 1k\n.SAVE All V(Out), i(v1) v(x1.m) v(vdd#branch) all\n.tran 1u 2u\n",
        )
        .unwrap();
        assert_eq!(deck.statements.len(), 4);
        let Statement::Save(card) = &deck.statements[2] else {
            panic!()
        };
        assert_eq!(
            card.vectors,
            [
                SaveVector::All,
                SaveVector::Voltage("out".into()),
                SaveVector::Current("v1".into()),
                SaveVector::Voltage("x1.m".into()),
                SaveVector::Voltage("vdd#branch".into()),
                SaveVector::All,
            ]
        );
        assert_eq!(
            (card.span.file, card.span.start, card.span.end),
            (0, 25, 30)
        );
        let printed = deck.to_string();
        assert!(
            printed.contains(".save all v(out) i(v1) v(x1.m) v(vdd#branch) all\n"),
            "{printed}"
        );
        assert_eq!(parse(&printed).unwrap(), deck);
    }

    #[test]
    fn signed_scaled_numbers_and_parameters_are_values() {
        let deck = parse("t\n.dc V1 -5.5 5 0.5\n.ic v(1)=-1 v(2)={2*3}\nR1 1 2 1k\n").unwrap();
        let Statement::Analysis(card) = &deck.statements[0] else {
            panic!()
        };
        let Analysis::Dc(sweeps) = &card.analysis else {
            panic!()
        };
        assert_eq!(
            sweeps[0].start.kind,
            ExprKind::Unary(
                expr::UnaryOp::Neg,
                Box::new(Expr {
                    card_literal: None,
                    kind: ExprKind::Num(5.5),
                    span: sweeps[0].start.span
                })
            )
        );
        assert!(matches!(sweeps[0].step.kind, ExprKind::Num(0.5)));
        let err = parse("t\nR1 1 2 1k5\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::MalformedNumber);
        assert!(parse("t\nR1 1 2 1e999\n").is_ok());
    }

    #[test]
    fn subckt_nesting_and_param_cards() {
        let deck = parse("t\n.param a=1 b={a*2}\n.subckt s p n param: x=1 y={x+1}\n.param z={y*2}\nR1 p n {x}\nX1 p 0 inner\n.ends s\n.subckt inner a b\n.ends\n").unwrap();
        assert_eq!(deck.statements.len(), 3);
        let Statement::SubcktDef(s) = &deck.statements[1] else {
            panic!()
        };
        assert_eq!(s.params.len(), 2);
        assert_eq!(s.body.len(), 3);
        let err = parse("t\n.subckt s a param: x=1 x=2\n.ends\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::DuplicateName);
        let err = parse("t\n.subckt s a\n.global g\n.ends\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::CardNotAllowedInSubckt);
        let err = parse("t\n.subckt s a\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnclosedSubckt);
        let err = parse("t\n.ends\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::MisplacedEnds);
        let err = parse("t\n.subckt s a\n.ends other\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::MisplacedEnds);
    }

    #[test]
    fn include_and_lib_sections_through_a_resolver() {
        let mut resolver = MemResolver::new();
        resolver.add("lib/parts.sp", "R1 1 0 1k\nC1 1 0 1u\n").add(
            "lib/corners.sp",
            ".lib fast\n.param speed=2\n.endl fast\n.lib slow\n.param speed=0.5\n.endl slow\n",
        );
        let mut parser = Parser::with_resolver(Box::new(resolver));
        let deck = parser
            .parse_str("t\n.include lib/parts.sp\n.lib lib/corners.sp slow\nR2 1 0 {speed}\n")
            .unwrap();
        assert_eq!(deck.statements.len(), 4);
        assert_eq!(deck.sources.files().len(), 3);
        let Statement::Param(card) = &deck.statements[2] else {
            panic!()
        };
        assert_eq!(card.assignments[0].0, "speed");

        let mut parser = Parser::with_resolver(Box::new(MemResolver::new()));
        let err = parser.parse_str("t\n.include missing.sp\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::Io);
        let mut resolver = MemResolver::new();
        resolver
            .add("a.sp", ".include b.sp\n")
            .add("b.sp", ".include a.sp\n");
        let mut parser = Parser::with_resolver(Box::new(resolver));
        let err = parser.parse_str("t\n.include a.sp\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::IncludeCycle);
        let mut resolver = MemResolver::new();
        resolver.add("c.sp", ".lib fast\n.ends fast\n");
        let mut parser = Parser::with_resolver(Box::new(resolver));
        let err = parser.parse_str("t\n.lib c.sp slow\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::LibSectionNotFound);
    }

    #[test]
    fn an_include_search_lists_the_working_directory_then_where_files_were_read() {
        let mut search = IncludeSearch::new();
        assert_eq!(
            search.candidates("more.sp"),
            ["more.sp"].map(Path::new),
            "the working directory alone before any file is read"
        );
        for file in [
            "top/dx.sp",
            "top/lib/a.sp",
            "top/lib/sub/b.sp",
            "top/lib/c.sp",
            "top/dx.sp",
        ] {
            search.enter(Path::new(file));
        }
        assert_eq!(
            search.candidates("more.sp"),
            [
                "more.sp",
                "top/more.sp",
                "top/lib/more.sp",
                "top/lib/sub/more.sp",
            ]
            .map(Path::new),
            "each directory once, in the order it was first read"
        );
        assert_eq!(
            search.candidates("../more.sp"),
            [
                "../more.sp",
                "top/../more.sp",
                "top/lib/../more.sp",
                "top/lib/sub/../more.sp",
            ]
            .map(Path::new),
            "parent components are kept for filesystem lookup"
        );
        assert_eq!(
            search.candidates("/abs/more.sp"),
            ["/abs/more.sp"].map(Path::new),
            "an absolute target is reached from every directory"
        );
        assert_eq!(
            IncludeSearch::beside(Path::new("top/lib/sub/b.sp"), "more.sp"),
            PathBuf::from("top/lib/sub/more.sp")
        );
        assert_eq!(
            IncludeSearch::beside(Path::new("b.sp"), "more.sp"),
            PathBuf::from("more.sp"),
            "a bare file name sits in the working directory"
        );
    }

    #[test]
    fn include_errors_report_the_included_file() {
        let mut resolver = MemResolver::new();
        resolver.add("inc/bad.sp", "R1 1 0 1k\nM1 d g s b m\n");
        let mut parser = Parser::with_resolver(Box::new(resolver));
        let err = parser.parse_str("t\n.include inc/bad.sp\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnsupportedElement);
        assert_eq!(err.to_string(), "inc/bad.sp:2:1: error[unsupported_element]: unsupported element 'm1': element type 'm' is outside the linear subset (r l c v i k e f g h x)");
    }

    #[test]
    fn size_limits_are_errors() {
        let mut parser = Parser::new();
        parser.options().max_file_bytes = 10;
        let err = parser.parse_str("t\nR1 1 0 1k\nR2 1 0 1k\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::FileTooLarge);
        let mut resolver = MemResolver::new();
        resolver.add("x.sp", ".include x.sp\n");
        let mut parser = Parser::with_resolver(Box::new(resolver));
        parser.options().max_include_depth = 2;
        let err = parser.parse_str("t\n.include y.sp\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::Io);
    }

    #[test]
    fn trailing_and_missing_tokens_report_positions() {
        let err = parse("t\nR1 1 0 1k 2k\n").unwrap_err();
        assert_eq!(
            err.to_string(),
            "<string>:2:11: error[trailing_tokens]: expected end of line, found '2k'"
        );
        let err = parse("t\nR1 1 0\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnexpectedToken);
        let err = parse("t\nR1 1 0 1k m=2 m=3\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::DuplicateName);
        let err = parse("t\nR1 1 0 1k bogus=2\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnknownParameter);
        let err = parse("t\n.param a 1\n").unwrap_err();
        assert_eq!(err.to_string(), "<string>:2:10: error[unexpected_token]: expected '=' after the parameter name, found '1'");
        let err = parse("t\n+ 1k\n").unwrap_err();
        assert_eq!(err.kind, ErrorKind::UnexpectedContinuation);
    }
}
