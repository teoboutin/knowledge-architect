//! What every check reads of a file: its **prose regions** and its **scopes**.
//!
//! The Markdown analysis in `md` runs over a whole Markdown file and over each comment of a Rust,
//! TOML or YAML file. There the grammar decides which bytes are prose, for the reasons in
//! `design@model@parsers-find-the-prose-in-source-files`.
//!
//! A scope is the innermost section of a document, or the innermost item of a Rust file, around a
//! line. An extension that asks for a rule to be quoted beside a claim looks for the quote in the
//! claim's scope and nowhere further out.

pub(crate) mod config;
pub(crate) mod md;
pub(crate) mod rs;

use std::path::Path;

/// A Markdown file's opening frontmatter block: its keys in the order they are written, or why the
/// block was refused.
///
/// What a block may hold is explained in `design@model@frontmatter-subset`. Its lines count as
/// fenced, so that no value is read as a heading, a definition or a link. A reference in a value
/// is still a reference.
pub type Frontmatter = Result<Vec<(String, String)>, String>;

/// How a Rust file's string literals are read.
///
/// The caller decides from where the file sits. In the checker's own source every literal is an
/// example, per `design@check@checker-source-literals-are-data`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Literals {
    /// A string literal bound to a name is data and every other one is prose. `rs::BINDINGS` lists
    /// what binds.
    #[default]
    Prose,
    /// No string literal is prose. Comments are read as in every other file.
    Data,
}

/// A run of prose from consecutive lines of a file.
///
/// A Markdown file has exactly one, holding the whole text. A Rust file has one per run of comment
/// lines and one per string literal read as prose, without the markers. A TOML or YAML
/// file has one per run of comment lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prose {
    /// Markdown. Outside a Markdown file this is a comment's content, not its source line.
    pub text: String,
    /// For each line of `text`, the one-based file line it came from.
    pub lines: Vec<u32>,
    /// Whether this run can hold headings, and so define an entry. Only a Markdown file's can,
    /// since an entry belongs to a document of the record, per
    /// `design@model@an-entity-belongs-to-its-anchor`.
    pub structural: bool,
    /// Byte ranges in `text` that are inline code spans, sorted and disjoint. [`Prose::is_code`]
    /// searches them and gives wrong answers in any other order.
    ///
    /// The built-in checks recognise a reference inside a span. Outside spans they look for links,
    /// and for references that lack their backticks. An extension may read a number in a span as an
    /// example.
    pub code: Vec<(usize, usize)>,
    /// The target of each inline link, inline image and link definition, with the file line where it
    /// starts, in the order of the lines. Of two definitions with the same label, only the first is
    /// here. The parser has removed the angle brackets, the title and the backslash escapes.
    pub(crate) links: Vec<(u32, String)>,
    /// Byte offset of each line of `text`, built once on first use.
    pub(crate) line_starts: std::sync::OnceLock<Vec<usize>>,
}

impl Prose {
    /// The file line a zero-based line of `text` came from.
    ///
    /// An index past the end gives the last line and does not panic, since an offset at the very
    /// end of a text that ends in a newline is one line past it.
    pub fn file_line(&self, line0: usize) -> u32 {
        match self.lines.get(line0) {
            Some(n) => *n,
            None => self.lines.last().copied().unwrap_or(1),
        }
    }

    /// Whether a byte offset in `text` falls inside an inline code span.
    pub fn is_code(&self, offset: usize) -> bool {
        self.code_span_at(offset).is_some()
    }

    /// The inline code span around a byte offset in `text`. The scan asks once per token, so trying
    /// every span would be quadratic.
    pub(crate) fn code_span_at(&self, offset: usize) -> Option<(usize, usize)> {
        let i = self.code.partition_point(|&(a, _)| a <= offset);
        let span = *self.code[..i].last()?;
        (offset < span.1).then_some(span)
    }

    /// The file line a byte offset into `text` falls on.
    ///
    /// It searches the line starts. Counting newlines from the beginning made the analysis of a
    /// large file quadratic.
    pub fn file_line_at(&self, offset: usize) -> u32 {
        self.file_line(self.line_index(offset))
    }

    /// The zero-based line of `text` a byte offset falls on.
    fn line_index(&self, offset: usize) -> usize {
        let offset = offset.min(self.text.len());
        let starts = self.line_starts.get_or_init(|| {
            let mut v = vec![0usize];
            v.extend(
                self.text
                    .bytes()
                    .enumerate()
                    .filter(|(_, b)| *b == b'\n')
                    .map(|(i, _)| i + 1),
            );
            v
        });
        starts.partition_point(|&s| s <= offset).saturating_sub(1)
    }
}

/// What a scope is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeKind {
    /// A Markdown section, at its heading level.
    Section(u8),
    /// A Rust item, with its body and the comments and attributes above it.
    Item,
    /// The lines of a document before its first heading, or a whole file of another kind.
    /// The items of a Rust file are then narrower.
    Preamble,
}

/// A region of a file that a line belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    /// What the scope is: a section, an item or a preamble.
    pub kind: ScopeKind,
    /// The heading text, or the item's name. Empty for a preamble.
    pub name: String,
    /// The scope's first one-based file line, inclusive.
    pub first: u32,
    /// The scope's last one-based file line, inclusive.
    pub last: u32,
}

impl Scope {
    /// Whether a one-based file line falls within the scope, both ends included.
    pub fn holds(&self, line: u32) -> bool {
        self.first <= line && line <= self.last
    }

    /// How narrow this scope is, for picking the innermost one around a line. A deeper section is
    /// narrower and an item is narrower than the preamble. Every item has the same depth, so for
    /// nested items the order of [`Parsed::scopes`] decides.
    pub fn depth(&self) -> u8 {
        match self.kind {
            ScopeKind::Preamble => 0,
            ScopeKind::Section(level) => level,
            ScopeKind::Item => u8::MAX,
        }
    }
}

/// A parsed file: its prose, its scopes and what else the grammar gave.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parsed {
    /// The file's prose regions. See [`Prose`].
    pub prose: Vec<Prose>,
    /// The file's sections or items, and its preamble where it has one. A nested item comes after
    /// the one that holds it, and [`Parsed::scope_at`] depends on that.
    pub scopes: Vec<Scope>,
    /// The file lines inside a Markdown code block, fence lines included. In another file these
    /// are blocks inside comments and string literals. The lines of a frontmatter block count too.
    ///
    /// A definition or a link there is an illustration. A reference there is still read, per
    /// `design@model@parsers-find-the-prose-in-source-files`.
    pub fenced: Vec<u32>,
    /// Source lines opening Markdown list items in a document, in order. Empty for another
    /// file, whose comments declare nothing.
    pub list_items: Vec<u32>,
    /// Names declared in Rust code, with the line of each: functions, constants, statics, modules,
    /// macros, `let` bindings and parameters. The declaration of a type or a field gives none.
    /// Every identifier of a `let` pattern or of a closure's parameters is taken, so `Some` and the
    /// type of a parameter can be among them. Empty for Markdown.
    ///
    /// No built-in check reads them. They are for extensions, per
    /// `design@model@rust-names-count-only-where-declared`.
    pub names: Vec<(u32, String)>,
    /// Lines inside an HTML comment of a Markdown document. No reader sees them, so nothing in
    /// them is read.
    pub inert: Vec<u32>,
    /// The frontmatter block at the very top of a Markdown file.
    ///
    /// `None` where the file opens with no block, which includes one that opens with a thematic
    /// break. `Some(Err)` where the block holds something the accepted form does not. See
    /// [`Frontmatter`].
    pub frontmatter: Option<Frontmatter>,
    /// Why this parse cannot be trusted, where it cannot. A caller that ignores it takes a file
    /// nobody read for a clean one, per `design@model@a-failed-parse-is-loud`.
    pub trouble: Option<Trouble>,
}

/// Why a parse cannot be trusted. Each cause needs its own repair, so each is a variant, and
/// [`Trouble::texts`] gives the words.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Trouble {
    /// A markdown HTML comment that opens and never closes, parking the rest of the file.
    UnclosedComment {
        /// The one-based line it opens at.
        line: u32,
    },
    /// A Rust source nested deeper than the parser walks.
    TooDeep,
    /// A Rust source the grammar could not parse.
    RustSyntax,
    /// A TOML file with a string that never closes.
    TomlString {
        /// The one-based line where the string begins.
        line: u32,
    },
    /// A YAML file that could hold a comment and that the grammar could not parse.
    YamlSyntax,
    /// A file git lists that the working tree does not hold.
    Missing,
    /// A file git lists that the working tree holds as a directory.
    DirectoryInPlace,
    /// A file of the working tree whose bytes are not UTF-8.
    NotText {
        /// The reading error's text.
        error: String,
    },
    /// A file of a commit or of the index whose bytes are not UTF-8.
    NotUtf8,
    /// A file the working tree refused for another reason, such as a permission.
    Unreadable {
        /// The reading error's text.
        error: String,
    },
    /// A tree entry whose blob git's object store does not hold.
    NoBlob,
}

/// The repair of a file whose bytes are not UTF-8, wherever the bytes were read.
const NOT_UTF8_REPAIR: &str =
    "re-encode it as UTF-8; where it is not text, name it in [walk] skip-files";

impl Trouble {
    /// What is wrong, then how to repair it. The wording may change in any release, per
    /// `design@knowledge-architect@printed-output-internal-unless-named`.
    pub fn texts(&self) -> (String, String) {
        let (what, action): (String, &str) = match self {
            Trouble::UnclosedComment { line } => (
                format!(
                    "an HTML comment opens at line {line} and never closes, so the rest of this \
                     file is parked"
                ),
                "close the comment with `-->` where the text it parks ends",
            ),
            Trouble::TooDeep => (
                "the source nests deeper than the parser walks, so part of it was not read".into(),
                "nest it less deeply, such as by moving an inner expression into a function of \
                 its own; or name it in [walk] skip-files to keep it unchecked",
            ),
            Trouble::RustSyntax => (
                "the Rust grammar could not parse this file, so what it cites may be unread".into(),
                "correct the syntax the compiler reports; where the file compiles, or is meant \
                 not to, name it in [walk] skip-files to keep it unchecked",
            ),
            Trouble::TomlString { line } => (
                format!("the string on line {line} never closes, so a comment below may be unread"),
                "close the string; where the file is a template or is broken on purpose, name it \
                 in [walk] skip-files to keep it unchecked",
            ),
            Trouble::YamlSyntax => (
                "this YAML file could not be parsed, so a comment in it may be unread".into(),
                "correct the syntax; where the file is a template, is broken on purpose or has \
                 more than 32,767 lines, name it in [walk] skip-files to keep it unchecked",
            ),
            Trouble::Missing => (
                "git lists this file and the working tree does not hold it".into(),
                "stage the deletion, or restore the file",
            ),
            // Both repairs start by moving the directory aside. Restoring the file over it would
            // lose what it holds. Staging the deletion alone would leave an empty directory, which
            // Git does not list, in the way of a file created there later.
            Trouble::DirectoryInPlace => (
                "git lists this file and the working tree holds a directory in its place".into(),
                "move the directory aside, then restore the file or stage its deletion",
            ),
            Trouble::NotText { error } => (
                format!("this file could not be read as text: {error}"),
                NOT_UTF8_REPAIR,
            ),
            Trouble::NotUtf8 => (
                "this file's bytes are not UTF-8, so no check reads it".into(),
                NOT_UTF8_REPAIR,
            ),
            Trouble::Unreadable { error } => (
                format!("this file could not be read: {error}"),
                "make it readable to the user running the check, or name it in [walk] skip-files \
                 to keep it unchecked",
            ),
            Trouble::NoBlob => (
                "git's object store holds no blob for this tree entry".into(),
                NO_BLOB_REPAIR,
            ),
        };
        (what, action.to_string())
    }
}

/// The repair of [`Trouble::NoBlob`]. `tree` also prints it for a file outside the walk.
pub(crate) const NO_BLOB_REPAIR: &str = "restore the missing object, which `git fsck` names, \
     from a remote or another clone that holds it";

impl Parsed {
    /// The section whose heading is on this line, and `None` in a Rust file. The search relies on
    /// Markdown sections being in source order.
    pub(crate) fn section_starting_at(&self, line: u32) -> Option<&Scope> {
        let i = self
            .scopes
            .binary_search_by_key(&line, |scope| scope.first)
            .ok()?;
        let scope = &self.scopes[i];
        matches!(scope.kind, ScopeKind::Section(_)).then_some(scope)
    }

    /// The innermost scope holding a line. Of several items around it this takes the last, since a
    /// nested item is listed after the one holding it.
    pub fn scope_at(&self, line: u32) -> Option<&Scope> {
        self.scopes
            .iter()
            .filter(|s| s.holds(line))
            .max_by_key(|s| s.depth())
    }
}

/// Parse a file by its suffix.
pub(crate) fn parse(path: &Path, text: &str, literals: Literals) -> Parsed {
    match path.extension().and_then(|e| e.to_str()) {
        Some("md") => md::parse(text),
        Some("rs") => rs::parse(text, literals),
        Some("toml") => config::toml(text),
        Some("yml" | "yaml") => config::yaml(text),
        // A suffix added to `walk::LIVE_SUFFIXES` needs an arm here. Without one its files are
        // walked and read as empty, and no check says so.
        _ => Parsed::default(),
    }
}
