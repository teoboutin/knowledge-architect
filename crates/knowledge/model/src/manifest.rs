//! `knowledge-architect.toml` — what a project declares must stay conformant, and what is exempt.
//!
//! Nothing about any particular repository is compiled into this tool, per
//! `design@model@nothing-of-a-project-is-compiled-in`. Every list a check reads comes from here,
//! or, for the changelog crates, from the `Cargo.toml` of each Component declared here, so the
//! same binary checks this repository and a copy of a mock project with no special case anywhere,
//! and a path that should not be checked has to say so in one file with a reason beside it.
//!
//! The file's presence is also what makes a directory a project root. That is one mechanism
//! rather than two: a directory either declares itself a project or it does not, and the tool
//! refuses to run outside one instead of guessing a root from its own location.
//!
//! **Built-in and project registers.** Every component carries `design`, `grounding`
//! and `issue`. Only the root carries the `goal` register. Components can declare
//! principles and operating assumptions in their design subjects. These declarations
//! have project-wide identities, as explained in `design@model@foundations-read-typed`.
//! The `plan` and `item` registers describe plans and named headings carried by plan anchors,
//! which the tool constructs at [`PLANS_DIR`]. `[registers.<name>]` declares further ones, and
//! `[locations.<name>]` names a directory that carries a subset of them. The argument is
//! `design@model@registers-are-declared`, and for `goal`
//! `design@model@goal-register-carried-by-the-root-alone`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::citation_free::CitationFree;
use crate::finding::{Found, ModelFinding};

mod finding;
mod registers;
mod toml_key;

pub use finding::{
    Anchor, CategoryRefusal, ChangelogList, ComponentRefusal, Declaration, GlobRefusal,
    ManifestFinding, PathRefusal, PreambleKey,
};

pub(crate) use registers::RegisterDecl;
use registers::{build_registers, resolve_registers};
pub use registers::{Register, Registers, Scope, Shape};
pub(crate) use toml_key::{keyed_table, toml_key};

/// The file that both marks a project root and declares its conformance surface.
pub const MANIFEST_NAME: &str = "knowledge-architect.toml";

/// The documents a component carries beside its registers, relative to its own directory; which
/// of them a project owes is [`Manifest::required_documents`].
///
/// Compiled in, unlike every other list a check reads. WHICH components a project has is that
/// project's own knowledge and is declared in `[project]`; WHAT a component is, is this tool's
/// definition of one. A project free to declare its own set could be conformant with anything,
/// which is the same as being checked against nothing.
///
/// The register homes are not in this list. Each is a register's own storage, in whichever
/// shape that register accepts, and `tree` asserts them from the register list. So no
/// document of this list lies under `docs/`, where the component registers keep their homes.
pub(crate) const COMPONENT_DOCUMENTS: [&str; 2] = ["README.md", "CLAUDE.md"];

/// The document of `COMPONENT_DOCUMENTS` that holds agent instructions, required only while the
/// project declares the `claude` harness, per `design@check@agents-table`.
pub const AGENT_DOCUMENT: &str = "CLAUDE.md";

/// The machine-local instruction file the `claude` harness loads beside the root
/// [`AGENT_DOCUMENT`], which no commit may hold: under that harness, git's ignore rules must cover
/// it at the project's root, per `design@check@agents-table`.
pub const LOCAL_AGENT_DOCUMENT: &str = "CLAUDE.local.md";

/// The command a project runs the checker by when its manifest declares none: the name of the
/// binary the package `knowledge-architect` installs, per `design@check@declared-command`.
pub(crate) const DEFAULT_COMMAND: &str = "klarch";

/// The agent harnesses a manifest may declare, per `design@check@agents-table`.
pub(crate) const HARNESSES: [&str; 2] = ["claude", "codex"];

/// The prefix that owns a namespace in a project's agent configuration, per
/// `design@check@installed-files-outside-the-walk`. Every skill directory, agent file and saved workflow file
/// whose name starts with it, and every file under .claude/knowledge-architect/, belongs to the
/// installer.
pub const OWNED_PREFIX: &str = "knowledge-architect-";

/// The name of the built-in issue register, which is the one register that accepts a key.
pub const ISSUE_REGISTER: &str = "issue";

/// The built-in heading register of what the project is for, carried by the project's root alone
/// and cited with no anchor, per `design@model@goal-register-carried-by-the-root-alone`.
pub const GOAL_REGISTER: &str = "goal";

/// Reserved citation kind for principles embedded in design subjects.
pub const PRINCIPLE_REGISTER: &str = "principle";

/// Reserved citation kind for operating assumptions embedded in design subjects.
pub const ASSUMPTION_REGISTER: &str = "assumption";

/// The built-in heading register of evidence that would flip a decision, by the name a
/// reference spells in kind position.
pub const TRIPWIRE_REGISTER: &str = "tripwire";

/// The built-in heading register of designs a project did not keep, each cited by the design
/// entries whose argument covers it, per `design@check@rejected-register`.
pub const REJECTED_REGISTER: &str = "rejected";

/// Plans identified by the directory holding their README.
pub const PLAN_REGISTER: &str = "plan";

/// Optional named headings shared across the documents of one plan.
pub const ITEM_REGISTER: &str = "item";

/// Where the tool constructs the anchor `plans`, relative to the project root.
///
/// Fixed rather than declared: a built-in register's storage is what the tool defines, and a
/// declared plans directory would be the only declared path in that family.
pub(crate) const PLANS_DIR: &str = "docs/plans";

/// The `dir` of a register whose home is its carrier's own directory rather than a directory
/// under it, per `design@model@home-at-the-carrier-path`.
pub(crate) const CARRIER_DIR: &str = ".";

/// The issue register's compiled kind list. Closed: an unknown kind is a finding naming it.
pub(crate) const ISSUE_KINDS: [&str; 5] =
    ["defect", "observation", "question", "opportunity", "task"];

/// Obsolete built-in names retain their original meaning during migration.
pub(crate) const LEGACY_ISSUE_KINDS: [&str; 6] = [
    "defect",
    "observation",
    "question",
    "todo",
    "deferred",
    "design",
];

/// The level-three subsections an issue owes under `## Details`, in order.
pub(crate) const ISSUE_SUBSECTIONS: [&str; 3] = ["What", "Why it matters", "What would close it"];

/// The same for a `deferred` entry, which states its trigger where the others state closure.
pub(crate) const DEFERRED_SUBSECTIONS: [&str; 3] = ["What", "Why it matters", "Trigger"];

/// A named directory carrying a declared subset of the registers.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct LocationDecl {
    /// What a contributor will find here. Empty in older declarations.
    #[serde(default)]
    pub description: String,
    /// Project-relative.
    pub path: PathBuf,
    /// The registers it carries, by name.
    pub registers: Vec<String>,
}

/// A row of `[project] components`: the directory, project-relative, which [`normalise_paths`]
/// spells as git lists it, and the row as the manifest writes it, the TOML string's content, which
/// a complaint about the row shows, per `design@knowledge-architect@printed-paths-with-slashes`. The two travel
/// together, so no list of written rows has to stay aligned with the list of directories.
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "ComponentInput")]
pub(crate) struct ComponentRow {
    pub description: String,
    /// The directory.
    pub path: PathBuf,
    /// The row as written.
    pub written: String,
}

// Retain earlier paths for history and for reporting all migration work together.
#[derive(Deserialize)]
#[serde(
    untagged,
    deny_unknown_fields,
    expecting = "a component table with path and description, e.g. { path = 'io', description = 'Read measurements' }"
)]
enum ComponentInput {
    Path(String),
    Described {
        path: String,
        #[serde(default)]
        description: String,
    },
}

impl From<ComponentInput> for ComponentRow {
    fn from(input: ComponentInput) -> Self {
        let (written, description) = match input {
            ComponentInput::Path(path) => (path, String::new()),
            ComponentInput::Described { path, description } => (path, description),
        };
        ComponentRow {
            description,
            path: PathBuf::from(&written),
            written,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) enum HandbookLayout {
    #[serde(rename = "v1")]
    V1,
}

/// What the project is called, and which directories are its components.
///
/// The project itself is a component — the one at the root — and it is not listed here: it
/// exists whatever this says, and it is named by `name` rather than by a basename it has none
/// of.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Project {
    /// Explicit grant of ownership over the root entry and handbook.
    #[serde(default)]
    pub handbook: Option<HandbookLayout>,
    /// Temporary compatibility for records being migrated, independent of instruction layout.
    #[serde(default)]
    pub legacy_records: Option<bool>,
    /// What a reference names the component at the root by.
    pub name: String,
    /// One row per component below the root, in declaration order.
    pub components: Vec<ComponentRow>,
    /// The command this project runs the checker by, printed in messages, in the assembled changelog
    /// header and in the managed introduction. [`DEFAULT_COMMAND`] when absent.
    #[serde(default)]
    pub command: Option<String>,
    /// The version of the checker the project pins, as written; [`resolve_checker`] reads it
    /// into a [`Pin`]. Optional here so that an absent key is a complaint with a repair rather
    /// than a deserialisation error.
    #[serde(default)]
    pub checker_version: Option<String>,
    /// The revision a branch is cut from and merges into, such as `origin/main`, as written: the
    /// base the history commands and the citation scan of `commits` read where no `--base` is
    /// given, per `design@history@range-and-base`. `None` where the key is absent, or refused.
    #[serde(default)]
    pub base: Option<String>,
}

/// What `[project] checker-version` says, per `design@check@installed-binary-version-check`.
///
/// A version is the `check` library's version the project runs. The two sentinels are claims
/// about the tree that the running binary's build confirms or refuses: a mock project inside a
/// library directory, and the tree the checker is built from. Which build confirms which claim
/// is `cli::refuse_another_version`'s; a manifest only parsed is never confirmed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pin {
    /// `"<MAJOR.MINOR.PATCH>"`, compared as text with the binary's version.
    Version(String),
    /// `"fixture"`.
    Fixture,
    /// `"self"`; `Self` is a Rust keyword.
    OwnBuild,
}

/// Whether a value is a version as the key takes one: three decimal integers that each fit in a
/// `u64`, dot-separated, with no leading zero except a lone `0`, and no pre-release or build
/// suffix. A part too large for a `u64` is refused, so every pin compares as three integers.
pub(crate) fn is_plain_version(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| {
            !p.is_empty()
                && p.bytes().all(|b| b.is_ascii_digit())
                && (p.len() == 1 || !p.starts_with('0'))
                && p.parse::<u64>().is_ok()
        })
}

/// The `[agents]` table: which agent harnesses the project serves.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct AgentsDecl {
    /// The harnesses, each one of [`HARNESSES`]. Empty declares no agent configuration.
    pub harness: Vec<String>,
}

/// The `[commits]` table: what `commits` judges beyond the rules every message is held to.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct CommitsDecl {
    /// Refuse a message or a document that cites a commit of the branch by its SHA,
    /// per `design@check@branch-shas-are-refused`. Off when absent.
    #[serde(default)]
    pub refuse_branch_shas: bool,
}

/// The `[history]` table: what the commands of `knowledge-architect-history` read of the manifest,
/// beside `[project] base`. A built-in table, so no extension claims the name; it holds no key yet,
/// and refuses every key. It is kept while empty because the owner reported further keys of it
/// planned, such as the default size of
/// `issue@history@list-large-paths-lacks-lfs-pointers-and-a-manifest-default`: removing it would
/// refuse, until they land, a table those keys bring back.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct HistoryDecl {}

/// One component: a directory carrying its own documents, every component register, and each
/// `opt-in` register attached to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    /// Which concerns belong here. Empty for the implicit root and old declarations.
    pub description: String,
    /// The one word a reference names it by: the basename of its path, or the project's
    /// name for the component at the root.
    pub name: String,
    /// Project-relative, and empty for the component at the root.
    pub path: PathBuf,
}

impl Component {
    /// Whether this is the component at the project root.
    #[cfg(test)]
    pub(crate) fn is_root(&self) -> bool {
        self.path.as_os_str().is_empty()
    }
}

/// Every component of a project: the one at the root first, then the declared ones in
/// declaration order.
///
/// Built rather than stored, because the root component is not declared anywhere and the name
/// of a declared one is derived from its path.
#[derive(Debug, Clone)]
pub struct Components(Vec<Component>);

impl Components {
    /// Every component, the one at the root first, then the declared ones in declaration order.
    pub fn all(&self) -> &[Component] {
        &self.0
    }

    /// The component a project-relative path belongs to, whether or not the tree holds it: the
    /// deepest declared path that holds it, and the component at the root where none does. The
    /// path is compared by its components, so it is spelled as git lists it: relative, with no
    /// `.` and no `..` segment. Spelled otherwise, as `./<dir>/...`, with a `..` segment or as an
    /// absolute path, it can be given a component other than its own, such as the root. The
    /// components enclosing that one are those of [`Components::all`] whose path holds the
    /// returned component's path.
    ///
    /// # Panics
    ///
    /// Never on a value [`Manifest::components`] returns: it holds the component at the root,
    /// whose empty path every path starts with.
    pub fn owning(&self, rel: &Path) -> &Component {
        self.0
            .iter()
            .filter(|c| rel.starts_with(&c.path))
            .max_by_key(|c| c.path.components().count())
            .expect("the component at the root is a prefix of every path")
    }

    /// The component a reference names, or `None` where nothing declares that name.
    #[cfg(test)]
    pub(crate) fn by_name(&self, name: &str) -> Option<&Component> {
        self.0.iter().find(|c| c.name == name)
    }
}

/// The manifest's `[walk]` table: which paths the walk leaves out, and, in its subtable
/// `[walk.citation-free]`, which files are declared free of citations, which leaves nothing out.
///
/// A `Walk` comes from a parsed manifest alone, through [`Manifest::walk`]: the subtable is held
/// in a field this crate keeps, so no struct literal outside it builds one. Its public fields may
/// be read, and a pattern names them with `..`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Walk {
    /// Directories skipped by their project-relative PATH.
    ///
    /// **Not by name.** A bare name matched at any depth, so a component-local `past/` or
    /// `build/` was skipped by the walk AND dropped from the inverse assertion — invisible in
    /// both directions, which is where a fabricated quote goes unread.
    pub skip_dirs: Vec<PathBuf>,
    /// Files skipped by their project-relative PATH.
    ///
    /// **Not by name.** A bare name matched anywhere in the tree, so declaring the two
    /// generated indexes exempted every file called `index.md` — from the walk AND from the
    /// inverse assertion that an unwalked file may not name a rule. A fabricated rule quote in
    /// a hand-written index elsewhere in the tree was read by nothing and reported by nothing.
    pub skip_files: Vec<PathBuf>,
    /// Project-relative paths skipped by location rather than by name.
    #[serde(default)]
    pub exclude: Vec<PathBuf>,
    /// The subtable `[walk.citation-free]` as written, which [`Manifest::citation_free`] returns
    /// resolved.
    #[serde(default)]
    pub(crate) citation_free: crate::citation_free::Declared,
}

#[cfg(test)]
impl Walk {
    /// A walk configuration for a unit test. It is not this project's — a test that cares
    /// about this project's declaration reads the real manifest.
    pub(crate) fn sample() -> Self {
        Self {
            skip_dirs: vec![PathBuf::from(".git")],
            skip_files: Vec::new(),
            exclude: Vec::new(),
            citation_free: Default::default(),
        }
    }
}

/// What the manifest declares, as written.
///
/// **Every other top-level table is kept, as written, for an extension to claim**, per
/// `design@model@an-extension-claims-its-manifest-tables`. That is why this struct refuses no
/// unknown field: `serde(flatten)` cannot be combined with that refusal, and phase 1 refuses a
/// table no registered extension claims instead, so a misspelt table is still reported.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Declared {
    project: Project,
    #[serde(default)]
    locations: BTreeMap<String, LocationDecl>,
    #[serde(default)]
    registers: BTreeMap<String, RegisterDecl>,
    walk: Walk,
    #[serde(default)]
    agents: Option<AgentsDecl>,
    #[serde(default)]
    commits: Option<CommitsDecl>,
    /// `[changelog]`, opt-in, which [`Manifest::changelog`] returns resolved. A built-in table, so
    /// no extension claims the name.
    #[serde(default)]
    changelog: Option<crate::changelogs::Declared>,
    /// `[history]`, opt-in and holding no key. A built-in table, so no extension claims the name.
    #[serde(default)]
    #[expect(
        dead_code,
        reason = "parsed so the table is accepted and an unknown key in it refused; no key is read yet"
    )]
    history: Option<HistoryDecl>,
    #[serde(flatten)]
    tables: BTreeMap<String, toml::Value>,
}

/// Why [`Manifest::find_typed`] found no manifest to read. Its text, through `Display`, is the
/// text [`Manifest::find`] returns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FindError {
    /// No directory at or above `start` holds the manifest file.
    NotFound {
        /// The path the walk started from, in its absolute form.
        start: PathBuf,
    },
    /// A manifest may lie at or above the start, and cannot be read: a relative start that cannot
    /// be made absolute, as when the working directory cannot be read; a stat that failed other
    /// than with "not found", "not a directory", or on a symbolic link that cannot be followed,
    /// which the walk passes over; or a manifest found that cannot be loaded. The text names the
    /// path and the reason.
    Unreadable(String),
}

impl std::fmt::Display for FindError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FindError::NotFound { start } => write!(
                f,
                "no {MANIFEST_NAME} at or above {}\n       \
                 a project declares its conformance surface in that file; \
                 run this from inside one",
                start.display()
            ),
            FindError::Unreadable(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for FindError {}

/// Whether `path`, whose stat failed with `error`, holds no manifest, so the walk of
/// [`Manifest::find_typed`] goes past it: a path that does not exist; one under a file, which
/// `start` itself may be; and a symbolic link that cannot be followed, dangling or in a loop,
/// whose error kind for a loop the standard library does not name on stable Rust, unless
/// following it is denied, since a manifest may lie behind the denial.
fn holds_no_manifest(path: &Path, error: &std::io::Error) -> bool {
    match error.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory => true,
        std::io::ErrorKind::PermissionDenied => false,
        _ => std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()),
    }
}

/// A project: where its root is, and what it declares.
#[derive(Debug, Clone)]
pub struct Manifest {
    /// Whether this tree uses the shared root entry instead of an installed suite.
    shared_entry: bool,
    root: PathBuf,
    declared: Declared,
    registers: Registers,
    /// Whether the anchor `plans` the tool constructs at [`PLANS_DIR`] was accepted beside the
    /// declared anchors. `false` only when a declaration collides with it, which is a complaint.
    plans: bool,
    /// Every declaration this tool refused, in the shape `check` reports.
    ///
    /// **A refused declaration is absent from the configuration**, so nothing acts on it: a
    /// refused register is not a register, a refused anchor is not an anchor, a refused row is
    /// not in its list. Held rather than returned, because a manifest that would not load
    /// reports nothing at all, and nothing at all is what a session reads as conformance. An
    /// extension's complaints about its own tables join them when it is configured.
    complaints: Vec<ModelFinding>,
    /// The paths each extension declares, by the label a finding names them with, asserted to
    /// exist in phase 2 with `check`'s own declared paths.
    extension_paths: Vec<(String, Vec<PathBuf>)>,
    /// The files each extension generates, which the walk leaves out and the `generated` check
    /// reads as committed.
    extension_generated: Vec<PathBuf>,
    /// What `[project] checker-version` says; `None` only when the key is absent or holds none
    /// of the three forms, which is then a complaint.
    pin: Option<Pin>,
    /// `[walk.citation-free]`, its refused globs removed.
    citation_free: CitationFree,
    /// `[changelog]`, resolved, where the manifest declares it.
    changelog: Option<crate::changelogs::ChangelogTable>,
}

impl Manifest {
    /// The nearest project root at or above `start`, and its manifest.
    ///
    /// Walking up rather than reading a compiled-in path is what lets the tool be pointed at
    /// a mock project: the mock carries its own manifest and is therefore its own root.
    ///
    /// # Errors
    ///
    /// Returns the text of [`Manifest::find_typed`]'s error: no directory at or above `start`
    /// holds the manifest file, a relative `start` cannot be made absolute, a directory's entry
    /// for it cannot be read for a reason other than those that walk past it, or the one found
    /// cannot be loaded, as [`Manifest::load`] says.
    pub fn find(start: &Path) -> Result<Self, String> {
        Self::find_typed(start).map_err(|e| e.to_string())
    }

    /// The nearest project root at or above `start`, and its manifest, telling "no manifest
    /// found" from "a manifest found that cannot be read", which a caller that runs where no
    /// manifest exists, as `history` does, needs apart.
    ///
    /// A relative `start` is taken from the working directory, and the walk goes up from its
    /// absolute form, symbolic links unresolved, so `.` reaches every directory above the working
    /// directory. `start` may be a file, or lie under one: the walk goes up from it.
    ///
    /// Each directory is asked by a stat of the manifest's path: a path that names no regular file
    /// is no manifest there, and the walk goes up. So is a path that does not exist, one under a
    /// file, and a symbolic link that cannot be followed, dangling or in a loop, unless following
    /// it is denied. Any other failure of the stat, such as a directory that cannot be searched,
    /// stops the walk, since a manifest may lie behind it.
    ///
    /// # Errors
    ///
    /// [`FindError::NotFound`] where no directory at or above `start` holds the manifest file,
    /// `start` given in its absolute form; [`FindError::Unreadable`] where a relative `start`
    /// cannot be made absolute, as when the working directory cannot be read, where a stat fails
    /// for another reason, or where the manifest found cannot be loaded, as [`Manifest::load`]
    /// says.
    pub fn find_typed(start: &Path) -> Result<Self, FindError> {
        // A relative path's own ancestors end at its first component: from `.` the walk would
        // ask `.` and the empty path alone, and miss a manifest above the working directory.
        let start = std::path::absolute(start).map_err(|e| {
            FindError::Unreadable(format!("cannot make {} absolute: {e}", start.display()))
        })?;
        for dir in start.ancestors() {
            let path = dir.join(MANIFEST_NAME);
            match std::fs::metadata(&path) {
                Ok(meta) if meta.is_file() => {
                    return Self::load(dir).map_err(FindError::Unreadable);
                }
                Ok(_) => {}
                Err(e) if holds_no_manifest(&path, &e) => {}
                Err(e) => {
                    return Err(FindError::Unreadable(format!("{}: {e}", path.display())));
                }
            }
        }
        Err(FindError::NotFound { start })
    }

    /// Read a manifest from a known root.
    ///
    /// The ignore rules are not read here and are not this tool's to parse: git answers what it
    /// ignores, per `design@model@git-supplies-the-walk`.
    ///
    /// # Errors
    ///
    /// Returns the reason as text, prefixed with the manifest's path, when the file cannot be
    /// read, or when its text cannot be parsed, as [`Manifest::parse`] says.
    pub fn load(root: &Path) -> Result<Self, String> {
        let path = root.join(MANIFEST_NAME);
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(root, &text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Parse a declaration from text, against a root that is not read.
    ///
    /// The half of `load` that touches no filesystem, so a test over what a project declares
    /// needs no checkout — the same reason a check is a pure function over the model.
    ///
    /// # Errors
    ///
    /// Returns the TOML parser's message when the text does not deserialise: a syntax error, a
    /// value of the wrong type, a required table or key missing, or an unknown key in a table
    /// that refuses one. A declaration that deserialises and is then refused is no error: it is
    /// held as a complaint, which [`Manifest::complaints`] returns.
    pub fn parse(root: &Path, text: &str) -> Result<Self, String> {
        Self::parse_layout(root, text, true, false)
    }

    /// Reconstruct an earlier declaration from a committed tree predating
    /// the managed root introduction. Never infer ownership in a live tree.
    ///
    /// # Errors
    ///
    /// The same declaration errors as [`Self::parse`].
    pub fn parse_legacy(root: &Path, text: &str) -> Result<Self, String> {
        Self::parse_layout(root, text, false, false)
    }

    /// Reparse a changed declaration for the same tree and instruction layout.
    ///
    /// # Errors
    ///
    /// The same declaration errors as [`Self::parse`].
    pub fn reparse(&self, text: &str) -> Result<Self, String> {
        Self::parse_layout(&self.root, text, self.shared_entry, false)
    }

    /// Whether retired instruction references need a migration finding.
    pub fn shared_entry(&self) -> bool {
        self.shared_entry
    }

    /// The project explicitly selected the generated handbook layout.
    pub fn handbook(&self) -> bool {
        self.declared.project.handbook.is_some()
    }

    /// Whether this tree declares the historical installed Claude suite.
    pub fn installed_suite(&self) -> bool {
        !self.shared_entry && self.serves_claude()
    }

    /// Whether this tree explicitly opts into the record migration window.
    pub fn legacy_records(&self) -> bool {
        self.declared.project.legacy_records.unwrap_or(false)
    }

    /// Recover old register definitions solely for message lookup in the parent
    /// of an upgrade. This never grants a checked tree compatibility by default.
    ///
    /// # Errors
    ///
    /// The same declaration errors as [`Self::parse`].
    pub fn parse_upgrade_parent(
        root: &Path,
        text: &str,
        shared_entry: bool,
    ) -> Result<Self, String> {
        Self::parse_layout(root, text, shared_entry, true)
    }

    fn parse_layout(
        root: &Path,
        text: &str,
        shared_entry: bool,
        upgrade_parent: bool,
    ) -> Result<Self, String> {
        let mut declared: Declared = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut complaints = Vec::new();
        let mut registers = build_registers(
            &declared.registers,
            declared.project.legacy_records.unwrap_or(upgrade_parent),
            &mut complaints,
        );
        resolve_registers(&mut registers, &mut complaints);
        resolve_discovery(&mut declared, &mut complaints);
        normalise_paths(&mut declared, &mut complaints)?;
        resolve_components(&declared, &mut registers, &mut complaints);
        let plans = resolve_anchors(&mut declared, &registers, &mut complaints);
        resolve_agents(&mut declared, &mut complaints);
        resolve_command(&mut declared, &mut complaints);
        resolve_base(&mut declared, &mut complaints);
        let pin = resolve_checker(&declared, &mut complaints);
        let citation_free =
            crate::citation_free::resolve(&declared.walk.citation_free, &mut complaints);
        // After the Components are resolved, since `components` and `category-components` name
        // them.
        let changelog = declared.changelog.as_ref().map(|table| {
            crate::changelogs::resolve(table, &component_names(&declared), &mut complaints)
        });
        let mut manifest = Self {
            shared_entry: shared_entry || declared.project.handbook.is_some(),
            root: root.to_path_buf(),
            declared,
            registers,
            plans,
            complaints,
            extension_paths: Vec::new(),
            extension_generated: Vec::new(),
            pin,
            citation_free,
            changelog,
        };
        // The assembled changelog may not sit in the installer's namespace: the install deletes
        // what it does not ship there, and the writers write it again, so `check --fix` would
        // never pass, per `design@model@assembled-changelog-location`. Whether the project
        // serves the harness is known once it is built.
        let assembled = manifest
            .changelog
            .as_ref()
            .map(|t| t.assembled().to_path_buf());
        if let Some(path) = assembled.filter(|p| manifest.owned(p)) {
            manifest
                .complaints
                .push(ManifestFinding::AssembledInNamespace { path }.on_manifest());
        }
        // The family `manifest` is collected here, so it is put in the order a run prints it.
        crate::finding::sort_by_source(&mut manifest.complaints, ModelFinding::source);
        Ok(manifest)
    }

    /// The project's root: the directory `find` or `load` read the manifest from, or the root
    /// `parse` was given.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The `[walk]` table, its paths normalised and its refused rows removed.
    pub fn walk(&self) -> &Walk {
        &self.declared.walk
    }

    /// The files `[walk.citation-free]` declares free of citations, each glob whose spelling the
    /// resolve refused removed. A glob that matches no file is still here: phase 2 reports it.
    pub fn citation_free(&self) -> &CitationFree {
        &self.citation_free
    }

    /// `[changelog]`, resolved, or `None` where the manifest declares no such table: the changelog
    /// checks are opt-in, so a project that declares none is asked nothing of its changelogs.
    pub fn changelog(&self) -> Option<&crate::changelogs::ChangelogTable> {
        self.changelog.as_ref()
    }

    /// `[project] base`, the revision the commands of `knowledge-architect-history` take as the
    /// base, and `commits` as the base of the branch whose SHAs it refuses, where no `--base` is
    /// given; `None` where the manifest declares no such key.
    pub fn base(&self) -> Option<&str> {
        self.declared.project.base.as_deref()
    }

    /// What `[project] checker-version` says, or `None` while its complaint stands.
    pub fn pin(&self) -> Option<&Pin> {
        self.pin.as_ref()
    }

    /// Whether the complaint about `[project] checker-version` stands, and its text.
    pub fn pin_complaint(&self) -> Option<&ModelFinding> {
        self.complaints.iter().find(|f| {
            matches!(
                f,
                ModelFinding::Manifest(Found {
                    kind: ManifestFinding::PinAbsent | ManifestFinding::PinNotAVersion { .. },
                    ..
                })
            )
        })
    }

    /// The command this project runs the checker by, per `design@check@declared-command`.
    pub fn command(&self) -> &str {
        self.declared
            .project
            .command
            .as_deref()
            .unwrap_or(DEFAULT_COMMAND)
    }

    /// Whether `commits` refuses a citation of a commit of the branch by SHA: off unless the
    /// `[commits]` table turns it on, per `design@check@branch-shas-are-refused`. Where the table
    /// turns it on and [`Manifest::base`] is `None`, it is off, and the manifest holds the
    /// complaint [`ManifestFinding::BranchShasWithoutBase`].
    pub fn refuses_branch_shas(&self) -> bool {
        self.declared
            .commits
            .as_ref()
            .is_some_and(|c| c.refuse_branch_shas)
    }

    /// The harnesses the project declares, or `claude` without an `[agents]`
    /// table. An unknown name is reported when the manifest is checked and
    /// still appears here.
    pub fn harnesses(&self) -> Vec<&str> {
        match &self.declared.agents {
            None => vec!["claude"],
            Some(agents) => agents.harness.iter().map(String::as_str).collect(),
        }
    }

    /// Whether the project serves the `claude` harness: the default when no `[agents]` table
    /// is declared, per `design@check@agents-table`.
    pub fn serves_claude(&self) -> bool {
        self.harnesses().contains(&"claude")
    }

    /// Whether the project explicitly enables Codex workers, per
    /// `design@check@agents-table`. Local history is independent of this choice.
    pub fn serves_codex(&self) -> bool {
        self.harnesses().contains(&"codex")
    }

    /// The documents every component is required to carry: `COMPONENT_DOCUMENTS`, without
    /// [`AGENT_DOCUMENT`] when the project serves no harness that reads it.
    pub fn required_documents(&self) -> Vec<&'static str> {
        COMPONENT_DOCUMENTS
            .iter()
            .copied()
            .filter(|d| *d != AGENT_DOCUMENT || self.installed_suite())
            .collect()
    }

    /// Whether a project-relative path belongs to the installer's namespace, per
    /// `design@check@installed-files-outside-the-walk`. Nothing does when the project serves no harness.
    pub fn owned(&self, rel: &Path) -> bool {
        self.installed_suite() && owned_path(rel)
    }

    /// A top-level table that is not a built-in one, as written, for the extension that claims it.
    pub fn table(&self, name: &str) -> Option<&toml::Value> {
        self.declared.tables.get(name)
    }

    /// The names of every top-level table that is not a built-in one.
    pub(crate) fn extension_tables(&self) -> impl Iterator<Item = &str> {
        self.declared.tables.keys().map(String::as_str)
    }

    /// The paths each configured extension declares, by the label a finding names them with.
    pub(crate) fn extension_paths(&self) -> &[(String, Vec<PathBuf>)] {
        &self.extension_paths
    }

    /// The files each configured extension generates.
    pub fn extension_generated(&self) -> &[PathBuf] {
        &self.extension_generated
    }

    /// Record what configuring the extensions produced: complaints, declared paths, generated
    /// files. Only `contribution::contribute` calls this.
    pub(crate) fn record_extensions(
        &mut self,
        complaints: Vec<ModelFinding>,
        paths: Vec<(String, Vec<PathBuf>)>,
        generated: Vec<PathBuf>,
    ) {
        self.complaints.extend(complaints);
        self.extension_paths.extend(paths);
        self.extension_generated.extend(generated);
    }

    /// Every register this project has, the built-in ones first.
    pub(crate) fn registers(&self) -> &Registers {
        &self.registers
    }

    /// Whether the anchor `plans` exists: the tool constructs it at [`PLANS_DIR`] in every
    /// project, unless a declaration collides with it, which is a complaint.
    pub(crate) fn plans(&self) -> bool {
        self.plans
    }

    /// Every declaration the tool refused, for `check` to report first.
    pub fn complaints(&self) -> &[ModelFinding] {
        &self.complaints
    }

    /// The locations this project declares, by name.
    pub fn locations(&self) -> &BTreeMap<String, LocationDecl> {
        &self.declared.locations
    }

    /// Extra rows for the handbook's knowledge table, one per advertised
    /// register. Derive routes from the declarations even before the first entry.
    pub fn discovery_rows(&self) -> String {
        let mut rows = String::new();
        for register in self.registers().all().iter().filter(|r| !r.built_in) {
            let name = &register.name;
            let row = self
                .declared
                .registers
                .get(name)
                .and_then(|d| d.discovery.as_ref());
            let destination = if register.scope == Scope::Component {
                format!("Every component · `register@*@{name}`")
            } else {
                // Location-only collections already appear in the map. Once
                // we give a route here, readers need every attachment.
                if row.is_none() && register.components.is_empty() {
                    continue;
                }
                let routes = register
                    .components
                    .iter()
                    .chain(
                        self.locations()
                            .iter()
                            .filter_map(|(anchor, l)| l.registers.contains(name).then_some(anchor)),
                    )
                    .map(|anchor| format!("`register@{anchor}@{name}`"))
                    .collect::<Vec<_>>();
                if routes.is_empty() {
                    continue;
                }
                routes.join(", ")
            };
            if let Some(row) = row {
                rows.push_str(&format!(
                    "| {} | {} | {} | {} |\n",
                    row.question.trim(),
                    row.name.trim(),
                    destination,
                    row.revisit.as_deref().unwrap_or("—").trim()
                ));
            } else {
                rows.push_str(&format!("| — | `{name}` | {destination} | — |\n"));
            }
        }
        rows
    }

    /// Entries needing a one-line purpose, with whether each is a component.
    /// Older declarations remain readable for history and diagnosis.
    pub fn missing_descriptions(&self) -> impl Iterator<Item = (bool, &str)> {
        let components = self.declared.project.components.iter().map(|row| {
            (
                true,
                row.path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&row.written),
                &row.description,
            )
        });
        let locations = self
            .locations()
            .iter()
            .map(|(name, l)| (false, name.as_str(), &l.description));
        components
            .chain(locations)
            .filter(|(_, _, text)| text.trim().is_empty() || text.chars().any(char::is_control))
            .map(|(component, name, _)| (component, name))
    }

    /// Every component, the one at the root first, then the declared ones in declaration order,
    /// each named as a reference names it.
    pub fn components(&self) -> Components {
        let mut all = vec![Component {
            description: String::new(),
            name: self.declared.project.name.clone(),
            path: PathBuf::new(),
        }];
        all.extend(self.declared.project.components.iter().map(|row| {
            let path = &row.path;
            Component {
                // The basename, which is what a reference spells. A path with no basename — `.`,
                // or an empty string — yields an empty name, which the check over the declaration
                // reports as a name no reference can be written with.
                name: path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                path: path.clone(),
                description: row.description.clone(),
            }
        }));
        Components(all)
    }
}

/// Every path the manifest declares, spelled the way git lists it.
///
/// **A declared path is compared against git's listing, and git spells a path with no `.`
/// segment, no `..` segment and no leading `/`.** A row spelled otherwise matched nothing, so
/// a location declared with `path = "./docs"` was reported absent while `docs` existed, and
/// a `..` segment was read by the nesting check as one more component of the path. A `.`
/// segment and an empty segment are dropped, so a dot-spelled and a plain `docs` are one
/// declaration, as are a path spelled with a doubled `/` and the same path with a single one; a
/// `..` segment and an absolute path are refused, because what they name depends on where the
/// manifest sits rather than on the tree. A refused row leaves its list and is reported, so it is
/// acted on by nothing.
fn normalise_paths(
    declared: &mut Declared,
    complaints: &mut Vec<ModelFinding>,
) -> Result<(), String> {
    declared
        .project
        .components
        .retain_mut(|row| normalise_one("[project] components", &mut row.path, complaints));
    declared.locations.retain(|name, decl| {
        normalise_one(
            &format!("{} path", keyed_table("locations", name)),
            &mut decl.path,
            complaints,
        )
    });
    let walk = &mut declared.walk;
    normalise_list("[walk] skip-dirs", &mut walk.skip_dirs, complaints);
    normalise_list("[walk] skip-files", &mut walk.skip_files, complaints);
    normalise_list("[walk] exclude", &mut walk.exclude, complaints);
    Ok(())
}

/// Normalise every path of one list, dropping the rows that are refused.
pub fn normalise_list(list: &str, paths: &mut Vec<PathBuf>, complaints: &mut Vec<ModelFinding>) {
    paths.retain_mut(|path| normalise_one(list, path, complaints));
}

/// Normalise one path in place, or record why it is refused and say so with `false`.
///
/// The path is spelled again from its segments as git lists a path: a `.` segment and an empty
/// one, as in `./a`, `a//b` or `a/`, are dropped, so `.` alone becomes the empty path, which names
/// the project's root. A path holding a `..` segment, or one that is not project-relative, a
/// leading `/` or a Windows prefix, is refused: `path` is left as written, `false` is returned,
/// and one complaint naming `list` is pushed onto `complaints`.
pub fn normalise_one(list: &str, path: &mut PathBuf, complaints: &mut Vec<ModelFinding>) -> bool {
    use std::path::Component as Segment;
    let mut out = PathBuf::new();
    for segment in path.components() {
        let why = match segment {
            Segment::CurDir => continue,
            Segment::Normal(name) => {
                out.push(name);
                continue;
            }
            Segment::ParentDir => PathRefusal::ParentSegment,
            Segment::RootDir | Segment::Prefix(_) => PathRefusal::NotProjectRelative,
        };
        complaints.push(
            ManifestFinding::PathRefused {
                list: list.to_string(),
                path: path.clone(),
                why,
            }
            .on_manifest(),
        );
        return false;
    }
    *path = out;
    true
}

/// The name of every Component, the root's first, then the declared ones in declaration order.
fn component_names(declared: &Declared) -> Vec<String> {
    std::iter::once(declared.project.name.clone())
        .chain(declared.project.components.iter().map(|row| {
            row.path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        }))
        .collect()
}

// Keep the register usable if a discovery row would break the Markdown table.
fn resolve_discovery(declared: &mut Declared, complaints: &mut Vec<ModelFinding>) {
    for (name, decl) in &mut declared.registers {
        if let Some(row) = &decl.discovery {
            let mut valid = true;
            for (field, value) in [
                ("question", Some(&row.question)),
                ("name", Some(&row.name)),
                ("revisit", row.revisit.as_ref()),
            ] {
                let Some(value) = value else { continue };
                if value.trim().is_empty()
                    || value.contains(['|', '`', '\n', '\r'])
                    || value.contains("{{")
                    || value.contains("](handbook:")
                {
                    complaints.push(
                        ManifestFinding::DiscoveryCell {
                            register: name.clone(),
                            field,
                        }
                        .on_manifest(),
                    );
                    valid = false;
                }
            }
            if !valid {
                decl.discovery = None;
            }
        }
    }
}

/// The Components an `opt-in` register names carry it, each under its own `docs/`, per
/// `design@model@a-component-carries-what-a-project-attaches`.
///
/// A name that is no declared Component carries nothing and is reported. A Component keeps the
/// homes of the registers it carries under one `docs/`, so a home there at its `docs/` itself, at
/// the root's plans directory, or at the directory of another register it carries would give one
/// directory two meanings: that Component leaves the list, and the finding says why. Run before
/// the anchors are resolved, so a Component's homes are known when its collisions are judged.
fn resolve_components(
    declared: &Declared,
    registers: &mut Registers,
    complaints: &mut Vec<ModelFinding>,
) {
    let root = declared.project.name.clone();
    let names = component_names(declared);
    // The directories each Component keeps a home at so far: every component register's, then
    // those of the opt-in registers already attached, in name order.
    let mut taken: Vec<(String, String, String)> = Vec::new();
    for register in registers.component_scoped() {
        for component in &names {
            taken.push((
                component.clone(),
                register.dir.clone(),
                register.name.clone(),
            ));
        }
    }
    // A root-scoped register's directory is taken in every Component, not only at the root: an
    // `opt-in` register attached to another Component at that directory would hold a file the
    // tree refuses as a home of the root's register there, so each repair would undo the other.
    for register in registers.entries.iter().filter(|r| r.scope == Scope::Root) {
        for component in &names {
            taken.push((
                component.clone(),
                register.dir.clone(),
                register.name.clone(),
            ));
        }
    }
    for register in registers
        .entries
        .iter_mut()
        .filter(|r| !r.components.is_empty())
    {
        let name = register.name.clone();
        let dir = register.dir.clone();
        let mut kept = Vec::new();
        for component in std::mem::take(&mut register.components) {
            // Each refusal carries the repair its own cause needs: an unknown name is a
            // misspelling or a row to drop, and the other three keep the component and move the
            // home.
            let why = if !names.contains(&component) {
                Some(ComponentRefusal::NoComponent { root: root.clone() })
            } else if dir == CARRIER_DIR {
                Some(ComponentRefusal::AtCarrierDir)
            } else if component == root && Path::new("docs").join(&dir) == Path::new(PLANS_DIR) {
                Some(ComponentRefusal::AtPlansDir)
            } else if let Some((_, _, other)) =
                taken.iter().find(|(c, d, _)| *c == component && *d == dir)
            {
                Some(ComponentRefusal::DirTaken {
                    other: other.clone(),
                    dir: dir.clone(),
                })
            } else {
                None
            };
            match why {
                Some(why) => complaints.push(
                    ManifestFinding::ComponentRefused {
                        register: name.clone(),
                        component,
                        why,
                    }
                    .on_manifest(),
                ),
                None => {
                    taken.push((component.clone(), dir.clone(), name.clone()));
                    kept.push(component);
                }
            }
        }
        register.components = kept;
    }
}

/// One anchor as the declaration names it, before it is accepted.
struct Candidate {
    /// The anchor, as a finding on it names it.
    anchor: Anchor,
    /// Every register directory the anchor would carry, with the register's name.
    homes: Vec<(String, PathBuf)>,
}

impl Candidate {
    fn depth(&self) -> usize {
        self.anchor.path.components().count()
    }
}

/// No two anchors give one path two meanings, and every anchor is one a reference can name.
///
/// An anchor is a directory, and its register homes sit under it. The deepest anchor owns
/// every document under its path, per `design@check@deepest-anchor-wins`, so an
/// anchor inside another's directory is the ordinary case — thaum's two locations
/// both sit inside the root component. What that rule cannot absorb is refused here, per
/// `design@model@anchor-collisions-refused`, and **the refused anchor is not an
/// anchor**: it owns nothing, carries nothing and is asserted against nothing, so the
/// consequences of the declaration are not reported as defects of the tree.
///
/// Candidates are taken shallowest first, a component before a location at equal depth,
/// declaration order among components and name order among locations after that — a
/// location's declaration order is not kept, the table being keyed by name — and each is
/// judged against the anchors already accepted. So of two anchors that collide, the deeper
/// one, or the later one in that order, is the one refused:
///
/// - **a name no reference can spell, or a reserved one, or one an accepted anchor already
///   has**: every pointer at it would miss or read as the other, the last per
///   `design@model@anchor-names-unique`. `plans` is reserved for the anchor the tool constructs.
/// - **the root's path, spelled by a component or a location**: the root is a component, which
///   carries the component registers and every register attached to it with `components`.
/// - **a component inside a location**: it nests a full register set inside a partial one.
/// - **the same path as an accepted anchor**: nothing decides which owns the documents under it.
/// - **inside, or at, an accepted anchor's register directory**: every file under it would
///   be read as an entry or a subdocument of that register.
/// - **holding an accepted anchor's register directory**: being deeper, it would own every
///   document in that home, and each slug defined there would be misplaced.
///
/// **The anchor `plans` is judged like a location**, after the declared ones of its depth, so
/// a declared anchor at [`PLANS_DIR`] or inside one of its homes is the one refused. A declared
/// location naming a plan register is refused that register: `plans` alone carries them.
/// Returns whether `plans` was accepted.
fn resolve_anchors(
    declared: &mut Declared,
    registers: &Registers,
    complaints: &mut Vec<ModelFinding>,
) -> bool {
    let component_homes = |name: &str, path: &Path| -> Vec<(String, PathBuf)> {
        registers
            .carried_by_component(name, path.as_os_str().is_empty())
            .map(|r| (r.name.clone(), r.home_in(&path.join("docs"))))
            .collect()
    };
    let mut candidates: Vec<Candidate> = vec![Candidate {
        anchor: Anchor {
            name: declared.project.name.clone(),
            path: PathBuf::new(),
            declared: Declaration::Root,
        },
        homes: component_homes(&declared.project.name, Path::new("")),
    }];
    // Pushed right after the root, so the stable sort below puts it first among the anchors
    // of its depth: a declared anchor at the plans directory is then the one refused, and the
    // repair a complaint names is the declaration a project can change.
    let plans_dir = PathBuf::from(PLANS_DIR);
    candidates.push(Candidate {
        homes: vec![(PLAN_REGISTER.into(), plans_dir.clone())],
        anchor: Anchor {
            name: crate::entity::PLANS_ANCHOR.to_string(),
            path: plans_dir,
            declared: Declaration::Plans,
        },
    });
    for row in &declared.project.components {
        let path = &row.path;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        candidates.push(Candidate {
            homes: component_homes(&name, path),
            anchor: Anchor {
                name,
                path: path.clone(),
                declared: Declaration::ComponentRow {
                    written: row.written.clone(),
                },
            },
        });
    }
    for (name, decl) in &mut declared.locations {
        // A location carries the registers it names, and a name that is no register is a
        // complaint against the row rather than a register the location silently lacks.
        let mut dirs: Vec<(String, String)> = Vec::new();
        decl.registers.retain(|register| {
            let location = name.clone();
            let register = register.clone();
            let Some(known) = registers.by_name(&register) else {
                complaints.push(
                    ManifestFinding::LocationUnknownRegister {
                        location,
                        register,
                        known: registers.listed(),
                    }
                    .on_manifest(),
                );
                return false;
            };
            if Registers::is_plan_register(&register) {
                complaints.push(
                    ManifestFinding::LocationPlanRegister { location, register }.on_manifest(),
                );
                return false;
            }
            // The root carries a root-scoped register by a rule no declaration changes, per
            // `design@model@goal-register-carried-by-the-root-alone`, so a location naming one would hold a second
            // home of a register cited with no anchor, which no reference could tell apart.
            if known.scope == Scope::Root {
                complaints.push(
                    ManifestFinding::LocationRootRegister { location, register }.on_manifest(),
                );
                return false;
            }
            // Two of its registers at one directory: the same collision the component
            // registers are refused for, per location.
            if let Some((other, _)) = dirs.iter().find(|(_, dir)| *dir == known.dir) {
                complaints.push(
                    ManifestFinding::LocationRegistersShareDir {
                        location,
                        register: known.name.clone(),
                        other: other.clone(),
                        dir: known.dir.clone(),
                    }
                    .on_manifest(),
                );
                return false;
            }
            dirs.push((known.name.clone(), known.dir.clone()));
            true
        });
        // A register at the location's own path makes the location its home, so any other
        // register's home would sit inside it: one path, two meanings, per
        // `design@model@home-at-the-carrier-path`. The first such register named keeps the
        // location, and the others leave the row.
        let at_path = decl.registers.iter().find(|r| {
            registers
                .by_name(r)
                .is_some_and(|known| known.dir == CARRIER_DIR)
        });
        if let Some(at_path) = at_path.cloned() {
            decl.registers.retain(|register| {
                if *register == at_path {
                    return true;
                }
                complaints.push(
                    ManifestFinding::LocationRegisterBesideCarrier {
                        location: name.clone(),
                        carrier: at_path.clone(),
                        register: register.clone(),
                    }
                    .on_manifest(),
                );
                false
            });
        }
        candidates.push(Candidate {
            homes: decl
                .registers
                .iter()
                .filter_map(|r| registers.by_name(r))
                .map(|r| (r.name.clone(), r.home_in(&decl.path)))
                .collect(),
            anchor: Anchor {
                name: name.clone(),
                path: decl.path.clone(),
                declared: Declaration::Location,
            },
        });
    }
    // Stable, so among equals the order the candidates were pushed in decides: `plans` first,
    // then components in declaration order, then locations in name order.
    candidates.sort_by_key(|c| {
        (
            c.depth(),
            !(c.anchor.is_component() || c.anchor.tool_built()),
        )
    });

    let mut accepted: Vec<Candidate> = Vec::new();
    let mut plans = false;
    for candidate in candidates {
        let mut refuse = |kind: ManifestFinding| complaints.push(kind.on_manifest());
        let anchor = &candidate.anchor;
        if !crate::entity::is_anchor_name(&anchor.name) {
            refuse(ManifestFinding::UnspellableAnchorName {
                anchor: anchor.clone(),
            });
            continue;
        }
        // The reserved words are compiled in, so an anchor wearing one could never be the
        // target of a reference: every pointer at it would read as the reserved meaning. The
        // one candidate that wears `plans` is the anchor the tool constructs.
        if !anchor.tool_built() && crate::entity::is_reserved_anchor(&anchor.name) {
            refuse(ManifestFinding::ReservedAnchorName {
                anchor: anchor.clone(),
            });
            continue;
        }
        // A reference's head is read as a kind before an anchor, so an anchor named like a kind
        // would be shadowed in every reference's head, per `crate::entity::is_kind_name`.
        if !anchor.tool_built() && crate::entity::is_kind_name(&anchor.name, registers) {
            refuse(ManifestFinding::KindAnchorName {
                anchor: anchor.clone(),
            });
            continue;
        }
        if let Some(other) = accepted.iter().find(|a| a.anchor.name == anchor.name) {
            refuse(ManifestFinding::AnchorNameTaken {
                first: other.anchor.clone(),
                second: anchor.clone(),
            });
            continue;
        }
        if anchor.path.as_os_str().is_empty() && !accepted.is_empty() {
            refuse(ManifestFinding::AnchorAtRoot {
                anchor: anchor.clone(),
            });
            continue;
        }
        let collision = accepted
            .iter()
            .find_map(|outer| collides(outer, &candidate));
        if let Some(kind) = collision {
            refuse(kind);
            continue;
        }
        plans |= candidate.anchor.tool_built();
        accepted.push(candidate);
    }

    declared.project.components.retain(|row| {
        accepted
            .iter()
            .any(|a| a.anchor.is_component() && a.anchor.path == row.path)
    });
    declared.locations.retain(|name, _| {
        accepted
            .iter()
            .any(|a| !a.anchor.is_component() && !a.anchor.tool_built() && a.anchor.name == *name)
    });
    plans
}

/// Why `inner`, which is at least as deep as `outer`, cannot be an anchor beside it.
fn collides(outer: &Candidate, inner: &Candidate) -> Option<ManifestFinding> {
    let (o, i) = (&outer.anchor, &inner.anchor);
    if !i.path.starts_with(&o.path) {
        return None;
    }
    if i.path == o.path {
        return Some(ManifestFinding::AnchorsAtOnePath {
            path: i.path.clone(),
            outer: o.name.clone(),
            inner: i.name.clone(),
        });
    }
    if i.is_component() && !o.is_component() {
        return Some(ManifestFinding::ComponentInLocation {
            component: i.name.clone(),
            location: o.name.clone(),
        });
    }
    let mut held: Vec<String> = Vec::new();
    for (register, home) in &outer.homes {
        if i.path.starts_with(home) {
            return Some(ManifestFinding::AnchorInHome {
                inner: i.clone(),
                register: register.clone(),
                home: home.clone(),
                outer: o.name.clone(),
            });
        }
        if home.starts_with(&i.path) {
            held.push(register.clone());
        }
    }
    if held.is_empty() {
        return None;
    }
    Some(ManifestFinding::AnchorHoldsHomes {
        inner: i.clone(),
        registers: held,
        outer: o.name.clone(),
    })
}

/// The installer's namespace under the `claude` harness: .claude/knowledge-architect/ and
/// everything under it, a skill directory `.claude/skills/<OWNED_PREFIX>…/` and everything under
/// it, an agent file `.claude/agents/<OWNED_PREFIX>…`, and a saved workflow file
/// `.claude/workflows/<OWNED_PREFIX>…`.
pub fn owned_path(rel: &Path) -> bool {
    // A path is bytes: a component that is not UTF-8 belongs to no name this tool writes, so the
    // whole path is outside the namespace rather than read with that component dropped.
    let Some(parts) = rel
        .iter()
        .map(|c| c.to_str())
        .collect::<Option<Vec<&str>>>()
    else {
        return false;
    };
    match parts.as_slice() {
        [".claude", "knowledge-architect", _, ..] => true,
        [".claude", "skills", dir, _, ..] => dir.starts_with(OWNED_PREFIX),
        [".claude", "agents" | "workflows", file] => file.starts_with(OWNED_PREFIX),
        _ => false,
    }
}

/// Refuse a command that cannot be printed on one line inside a code span, and keep the default.
/// It is printed in every repair line and generated header, so a line break would split a finding
/// and a backtick would end its span early.
fn resolve_command(declared: &mut Declared, complaints: &mut Vec<ModelFinding>) {
    let Some(command) = declared.project.command.as_deref() else {
        return;
    };
    if command.trim().is_empty() || command.contains(['\n', '\r', '`']) {
        complaints.push(
            ManifestFinding::UnprintableCommand {
                command: command.to_string(),
            }
            .on_manifest(),
        );
        declared.project.command = None;
    }
}

/// Refuse a `[project] base` no command can hand git as one revision, and the option
/// `[commits] refuse-branch-shas` with no base, each a complaint whose declaration leaves the
/// configuration, per `design@model@a-wrong-declaration-is-a-finding`.
///
/// **The option needs the base of the branch whose SHAs it refuses**, per
/// `design@check@branch-shas-are-refused`: a run with no base would have no branch to refuse, and a
/// fallback to the range's own SHAs would keep, with nothing reporting it, the citation the run
/// after a commit exists to refuse. A base that is empty, opens with `-` or holds whitespace names
/// no revision git resolves, so it would pass `check` and refuse every run of `commits` and of the
/// history commands instead.
fn resolve_base(declared: &mut Declared, complaints: &mut Vec<ModelFinding>) {
    if let Some(base) = declared.project.base.as_deref() {
        if base.is_empty() || base.starts_with('-') || base.contains(char::is_whitespace) {
            complaints.push(
                ManifestFinding::UnusableBase {
                    base: base.to_string(),
                }
                .on_manifest(),
            );
            declared.project.base = None;
        }
    }
    let refuses = declared
        .commits
        .as_ref()
        .is_some_and(|c| c.refuse_branch_shas);
    if refuses && declared.project.base.is_none() {
        complaints.push(ManifestFinding::BranchShasWithoutBase.on_manifest());
        if let Some(commits) = declared.commits.as_mut() {
            commits.refuse_branch_shas = false;
        }
    }
}

/// Read `[project] checker-version` into a [`Pin`], or refuse it as a complaint.
///
/// A complaint rather than a parse error, as [`resolve_command`] does, so the finding carries a
/// repair and a historical tree that predates the key stops in phase 1 with a line naming it.
/// The text opens with `[project] checker-version`, which `cli::refuse_another_version` repeats
/// when it refuses a run over such a manifest.
fn resolve_checker(declared: &Declared, complaints: &mut Vec<ModelFinding>) -> Option<Pin> {
    let Some(value) = declared.project.checker_version.as_deref() else {
        complaints.push(ManifestFinding::PinAbsent.on_manifest());
        return None;
    };
    match value {
        "fixture" => Some(Pin::Fixture),
        "self" => Some(Pin::OwnBuild),
        v if is_plain_version(v) => Some(Pin::Version(v.to_string())),
        v => {
            complaints.push(
                ManifestFinding::PinNotAVersion {
                    value: v.to_string(),
                }
                .on_manifest(),
            );
            None
        }
    }
}

/// Refuse a harness this tool does not know, and keep the rest, per `design@check@agents-table`.
/// A refused value leaves the list, so nothing acts on it.
fn resolve_agents(declared: &mut Declared, complaints: &mut Vec<ModelFinding>) {
    let Some(agents) = declared.agents.as_mut() else {
        return;
    };
    agents.harness.retain(|h| {
        let known = HARNESSES.contains(&h.as_str());
        if !known {
            complaints.push(ManifestFinding::UnknownHarness { harness: h.clone() }.on_manifest());
        }
        known
    });
}

#[cfg(test)]
pub(crate) mod tests;
