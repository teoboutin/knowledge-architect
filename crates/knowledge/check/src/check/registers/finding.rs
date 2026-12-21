//! The findings of the family `registers`: one variant per kind, its bricks as fields, and the texts
//! each renders, per `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! Internal, as the text a variant renders is: a consumer reads a finding through
//! [`Finding`](crate::Finding)'s methods, and an extension builds only its `Custom`.

use std::path::{Path, PathBuf};

use crate::model::{slashed, Judged, RenderContext, MANIFEST_NAME};

/// The removal of a directory standing at a file's path: git lists no empty directory, so it
/// holds a file the same run may judge, which is moved out before the directory goes.
const MOVE_OUT: &str = "move out what the directory holds, then remove it";

/// A finding of the family `registers`, one variant per kind: a home's shape, its options, what
/// it holds, and the shape of each entry it holds.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum RegistersFinding {
    /// A design register still lives in a single document.
    SingleDesignFile,
    /// An area needs a typed reference in its reading map.
    UnmappedDesignArea {
        /// Full reference to add.
        reference: String,
    },
    /// A second navigation row would make the intended order ambiguous.
    RepeatedDesignArea {
        /// Area cited at the start of the row.
        reference: String,
        /// Earlier navigation row.
        first: u32,
    },
    /// A design group still lacks its own identifier.
    UnnamedDesignGroup,
    /// A design subject has no internal heading.
    UnstructuredDesignSubject,
    /// A register.toml beside a heading register, which has no per-instance option.
    ConfigBesideHeadingRegister {
        /// The options file.
        config: PathBuf,
        /// The register.
        register: String,
    },
    /// A subdocument of a heading register's directory home that its README does not link.
    UnlinkedSubdocument {
        /// The subdocument.
        subdocument: PathBuf,
        /// The register.
        register: String,
    },
    /// A directory of a home that is no group its register.toml declares.
    UndeclaredGroup {
        /// The directory's name.
        name: String,
        /// The register.
        register: String,
        /// What the home's groups hold.
        members: Members,
    },
    /// A group a register.toml declares, with no directory.
    AbsentGroup {
        /// The group's name.
        group: String,
        /// The group's directory, where it would be.
        dir: PathBuf,
        /// The register.
        register: String,
        /// What the home's groups hold.
        members: Members,
    },
    /// A directory at the path of a file, directory or plan register's optional introduction.
    ReadmeIsDirectory {
        /// The register.
        register: String,
        /// The README's path.
        readme: PathBuf,
    },
    /// Something at the reserved path of a file, directory or plan register's retired index.
    RetiredIndex {
        /// The register.
        register: String,
        /// The index's path.
        index: PathBuf,
        /// A directory stands there, which no migration removes.
        directory: bool,
    },
    /// A register.toml whose bytes are not UTF-8.
    ConfigNotText {
        /// The register.
        register: String,
    },
    /// A register.toml that does not parse.
    ConfigUnparsed {
        /// The register.
        register: String,
        /// The cause, as the TOML parser states it.
        error: String,
    },
    /// A group directory inside a group directory.
    NestedGroup {
        /// The inner directory.
        path: PathBuf,
    },
    /// A file in a home that is no entry, its README nor its register.toml.
    NotAnEntry {
        /// The file.
        path: PathBuf,
        /// The register.
        register: String,
    },
    /// An entry's frontmatter that does not parse.
    FrontmatterUnparsed {
        /// The register.
        register: String,
        /// The cause, as the parse of the document states it.
        why: String,
        /// The register declares metadata keys.
        keys_declared: bool,
        /// The register is built in, so a declaration cannot give it a key.
        built_in: bool,
    },
    /// An entry carries frontmatter, and its register declares no key.
    FrontmatterNotDeclared {
        /// The register.
        register: String,
        /// The register is built in, so a declaration cannot give it a key.
        built_in: bool,
    },
    /// An entry carries no frontmatter, and its register declares keys.
    NoFrontmatter {
        /// The register.
        register: String,
        /// The keys the register declares, in their declared order.
        keys: Vec<String>,
    },
    /// A frontmatter key the register does not declare.
    UnknownKey {
        /// The key.
        key: String,
        /// The register.
        register: String,
        /// The keys the register declares, in their declared order.
        declared: Vec<String>,
        /// The register is built in, so a declaration cannot give it a key.
        built_in: bool,
    },
    /// A frontmatter value the register does not accept for its key.
    UnacceptedValue {
        /// The key.
        key: String,
        /// The value.
        value: String,
        /// The register.
        register: String,
        /// The values the register accepts for the key.
        accepted: Vec<String>,
    },
    /// A declared key the entry's frontmatter does not carry.
    MissingKey {
        /// The key.
        key: String,
        /// The register.
        register: String,
    },
    /// An entry whose first heading is no level-one title.
    NoTitle {
        /// The register.
        register: String,
    },
    /// An issue with no prose before its first section.
    MissingIntroduction,
    /// An owed heading absent, or out of the declared order.
    HeadingMissing {
        /// The register.
        register: String,
        /// A level-two section or a level-three subsection.
        level: OwedLevel,
        /// The heading's title.
        name: String,
        /// Every owed heading of the level, in the declared order.
        owed: Vec<String>,
        /// The section the owed headings sit under, where the level is a subsection's.
        under: Option<String>,
    },
    /// An issue entry whose `## Supplement` is followed by a heading of level two or one.
    SupplementNotLast {
        /// The register.
        register: String,
        /// The first such heading after it, its marks included.
        next: String,
    },
}

/// What a home's groups hold: the entries of a file register.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Members {
    /// Entries of a file register.
    Entries,
}

/// The level of an owed heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OwedLevel {
    /// A level-two section.
    Section,
    /// A level-three subsection.
    Subsection,
}

/// The one shape of a frontmatter block that is read.
const SUBSET: &str = "a block opened and closed by a line holding only `---`, at the very top of \
                      the file, of `key: value` lines with scalar values, each key once";

impl RegistersFinding {
    /// What is wrong, and what to do about it, as the run that judged `context`'s tree prints
    /// them.
    pub fn texts(&self, context: &RenderContext) -> (String, String) {
        match self {
            RegistersFinding::SingleDesignFile => (
                "the design register still uses a single file".into(),
                format!("preview the directory conversion with `{} migration design`, then repeat with --apply",context.command)
            ),
            RegistersFinding::UnmappedDesignArea {reference} => (
                format!("the design map is missing `{reference}`"),
                format!("add a bullet starting with `{reference}` in reading order with a description, or convert an existing link with `{} migration design --apply`",context.command)
            ),
            RegistersFinding::RepeatedDesignArea { reference, first } => (
                format!("duplicate navigation entry for `{reference}` (first on line {first})"),
                "keep one navigation row and put ordinary mentions after some introductory text".into()
            ),
            RegistersFinding::UnnamedDesignGroup => (
                "a design group has no identifier".into(),
                "end the heading with a unique marker such as `group:storage`. Reserve area names and existing group names in this component".into()
            ),
            RegistersFinding::UnstructuredDesignSubject => (
                "a design subject has no internal heading".into(),
                "use a level-four to level-six heading to help readers locate a meaningful part of the explanation".into()
            ),
            RegistersFinding::ConfigBesideHeadingRegister { config, register } => (
                format!(
                    "`{}` sits beside the {register} register, which is a heading register",
                    s(config)
                ),
                "delete it; per-instance options belong to a file register, and a heading \
                 register has none"
                    .to_string(),
            ),
            RegistersFinding::UnlinkedSubdocument {
                subdocument,
                register,
            } => (
                format!("`{}` is not linked from its {register} README", s(subdocument)),
                "link it — [title](file.md), relative to the README — or delete the \
                 subdocument; a subdocument nobody links is a home nobody finds"
                    .to_string(),
            ),
            RegistersFinding::UndeclaredGroup {
                name,
                register,
                members,
            } => (
                format!("`{name}` is a subdirectory of the {register} register and is no declared group"),
                format!(
                    "declare it in the instance's register.toml, or move its {} up; a grouping \
                     nobody announced is one nobody reviewed",
                    members.plural()
                ),
            ),
            RegistersFinding::AbsentGroup {
                group,
                dir,
                register,
                members,
            } => (
                format!("the {register} register declares the group `{group}` and there is no directory"),
                // Git lists no empty directory, so the group's first member is what creates it.
                format!(
                    "move or write the group's first {} under `{}/`, or remove the group from \
                     the instance's register.toml; the declaration is the grouping, so changing \
                     it is its own decision",
                    members.singular(),
                    s(dir)
                ),
            ),
            RegistersFinding::ReadmeIsDirectory { register, readme } => (
                format!(
                    "`{}` is a directory where the {register} register's introduction would be",
                    s(readme)
                ),
                // Git lists no empty directory, so the directory holds a file the same run may
                // judge; its removal alone would delete what it holds.
                format!(
                    "{MOVE_OUT}; an introduction is optional, and where the register needs one it \
                     is a file at that path"
                ),
            ),
            RegistersFinding::RetiredIndex {
                register,
                index,
                directory,
            } => (
                format!(
                    "`{}` sits at the reserved path of the {register} register's retired index",
                    s(index)
                ),
                if *directory {
                    format!("{MOVE_OUT}; no register keeps anything at that path")
                } else {
                    let command = &context.command;
                    let stage = match context.judged {
                        Judged::Index => ", then stage the removal",
                        Judged::WorkingTree | Judged::Commit => "",
                    };
                    format!(
                        "preview with `{command} migration registers`, then run `{command} \
                         migration registers --apply`{stage}. Only clean committed listings are removed."
                    )
                },
            ),
            RegistersFinding::ConfigNotText { register } => (
                format!(
                    "the {register} register's options are not UTF-8 text, so the groups they \
                     declare are read by no check"
                ),
                "re-encode the file as UTF-8".to_string(),
            ),
            RegistersFinding::ConfigUnparsed { register, error } => (
                format!("the {register} register's options do not parse: {error}"),
                // One repair fits every cause the parser reports, a key other than `groups`, a
                // value of another type or the key missing: the file's one valid shape.
                "rewrite it as the one key `groups = [\"<group>\", ...]`, naming each group \
                 directory of the instance"
                    .to_string(),
            ),
            RegistersFinding::NestedGroup { path } => (
                format!("`{}` nests a group inside a group", s(path)),
                "groups are one level deep; move the entries into a group of their own beside \
                 this one"
                    .to_string(),
            ),
            RegistersFinding::NotAnEntry { path, register } => (
                format!("`{}` is not an entry of the {register} register", s(path)),
                // An entry written with another extension is read as no entry, so its repair is
                // a rename, where any other file's is a move.
                "if it is an entry, rename it to end in `.md`; otherwise move it out, since an \
                 instance holds one markdown file per entry, an optional README and its \
                 register.toml"
                    .to_string(),
            ),
            RegistersFinding::FrontmatterUnparsed {
                register,
                why,
                keys_declared,
                built_in,
            } => (
                format!("the frontmatter of this {register} entry does not parse: {why}"),
                // Where the register declares no key, a block that parses is still refused, so
                // the repair that clears both is the deletion, or the declaration of its keys.
                match (keys_declared, built_in) {
                    (true, _) => format!("rewrite it as {SUBSET}"),
                    (false, true) => "delete the block".to_string(),
                    (false, false) => format!(
                        "delete the block{}, and rewrite it as {SUBSET}",
                        or_declare("its keys", register)
                    ),
                },
            ),
            RegistersFinding::FrontmatterNotDeclared { register, built_in } => (
                format!("this {register} entry carries frontmatter and the register declares none"),
                format!(
                    "delete the block{}",
                    declaration(*built_in, "its keys", register)
                ),
            ),
            // The parser reads a block with a blank line in it, or with no closing line, as none:
            // its opening `---` is a thematic break. So the repair names the shape that is read.
            RegistersFinding::NoFrontmatter { register, keys } => (
                format!(
                    "this {register} entry carries no frontmatter and the register declares {}",
                    keys.join(", ")
                ),
                "open the file with a block: a first line `---`, one `key: value` line per \
                 declared key with no blank line between them, and a closing `---`; a block with \
                 a blank line or no closing line is read as none"
                    .to_string(),
            ),
            RegistersFinding::UnknownKey {
                key,
                register,
                declared,
                built_in,
            } => (
                format!("`{key}` is no frontmatter key of the {register} register"),
                if *built_in {
                    format!(
                        "rename it to a declared key ({}), or delete it",
                        declared.join(", ")
                    )
                } else {
                    format!(
                        "rename it to a declared key ({}), delete it{}",
                        declared.join(", "),
                        or_declare("it", register)
                    )
                },
            ),
            RegistersFinding::UnacceptedValue {
                key,
                value,
                register,
                accepted,
            } => (
                format!("`{key}: {value}` is no accepted value of the {register} register"),
                format!("the accepted values are {}", accepted.join(", ")),
            ),
            RegistersFinding::MissingKey { key, register } => (
                format!("this {register} entry declares no `{key}`"),
                "every declared metadata key is carried by every entry, so a listing can be \
                 built without reading the bodies"
                    .to_string(),
            ),
            RegistersFinding::MissingIntroduction => (
                "this issue has no introduction below its title".into(),
                "Explain the issue and why it matters before the first section. For an old issue, move the Summary text there.".into(),
            ),
            RegistersFinding::NoTitle { register } => (
                format!("this {register} entry opens with no level-one title"),
                "the first heading is the entry's title, on one line; a listing prints it and a \
                 reader reads it before the body"
                    .to_string(),
            ),
            RegistersFinding::HeadingMissing {
                register,
                level,
                name,
                owed,
                under,
            } => {
                let what = match level {
                    OwedLevel::Section => "level-two section",
                    OwedLevel::Subsection => "level-three subsection",
                };
                // A heading found under another section is reported as absent, so the repair
                // names where they go.
                let place = under
                    .as_ref()
                    .map_or(String::new(), |section| format!(", under `## {section}`"));
                (
                    format!(
                        "this {register} entry carries no {what} `{name}` after the ones before it"
                    ),
                    format!(
                        "the owed {what}s, in this order{place}: {}",
                        owed.join(", ")
                    ),
                )
            }
            RegistersFinding::SupplementNotLast { register, next } => (
                format!("this {register} entry's `## Supplement` is followed by `{next}`"),
                "move `## Supplement` to the end of the entry: the record search and `show \
                 --without-supplement` give the entry up to that heading alone, so what follows \
                 it is cut with it"
                    .to_string(),
            ),
        }
    }
}

impl Members {
    /// What one group holds, as a repair names one.
    fn singular(self) -> &'static str {
        match self {
            Members::Entries => "entry",
        }
    }

    /// What a group holds, as a repair names them.
    fn plural(self) -> &'static str {
        match self {
            Members::Entries => "entries",
        }
    }
}

/// The declaration of `what` a register admits, as the tail of a repair: none for a built-in
/// register, whose metadata is compiled in and whose declaration is refused, per
/// `design@model@registers-are-declared`.
fn declaration(built_in: bool, what: &str, register: &str) -> String {
    if built_in {
        String::new()
    } else {
        or_declare(what, register)
    }
}

/// The declaration of `what` in a declared register, as the tail of a repair.
fn or_declare(what: &str, register: &str) -> String {
    format!(", or declare {what} in {MANIFEST_NAME} under [registers.{register}.metadata]")
}

/// A path as a finding prints it.
fn s(path: &Path) -> String {
    slashed(path)
}
