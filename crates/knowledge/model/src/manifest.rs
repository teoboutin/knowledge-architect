//! What a project declares in `knowledge-architect.toml`: its components, its registers and what is
//! exempt from the checks.
//!
//! Nothing about a particular repository is compiled in, per
//! `design@model@nothing-of-a-project-is-compiled-in`. A directory is a project root because it
//! holds this file.
//!
//! A wrong declaration is a complaint, and what follows acts as if it were absent, per
//! `design@model@a-wrong-declaration-is-a-finding`. So a new rule has to do both: push the
//! complaint, and remove the declaration or put its default in its place.
//!
//! The registers are in `registers`, per `design@model@registers-are-declared`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::citation_free::CitationFree;
use crate::finding::{Found, ModelFinding};

mod finding;
mod pin;
mod registers;
mod toml_key;

pub use finding::{
    Anchor, CategoryRefusal, ChangelogList, ComponentRefusal, Declaration, GlobRefusal,
    ManifestFinding, PathRefusal, PreambleKey,
};

pub use pin::another_version;
pub(crate) use registers::RegisterDecl;
use registers::{build_registers, resolve_registers};
pub use registers::{Register, Registers, Scope, Shape};
pub(crate) use toml_key::{keyed_table, toml_key};

/// The file that marks a project root and holds its declarations.
pub const MANIFEST_NAME: &str = "knowledge-architect.toml";

/// The documents a component owes beside its registers, relative to its own directory.
///
/// Compiled in, because a project that could shorten the list could make any component pass. See
/// `design@model@components-carry-the-same-documents`. The homes of registers are not here. `tree`
/// asks for them from the register list.
pub const COMPONENT_DOCUMENTS: [&str; 1] = ["README.md"];

/// The file that held agent instructions in the layout of version 0.12.0. A project may delete it
/// at any point of its upgrade, so nothing requires it.
pub const AGENT_DOCUMENT: &str = "CLAUDE.md";

/// Claude's machine-local instruction file. In the layout of version 0.12.0, no commit may hold it
/// and the project's `.gitignore` files have to cover it.
pub const LOCAL_AGENT_DOCUMENT: &str = "CLAUDE.local.md";

/// The command printed when the manifest declares none: the binary that `knowledge-architect`
/// installs. See `design@check@declared-command`.
pub(crate) const DEFAULT_COMMAND: &str = "klarch";

/// The agent harnesses a manifest may declare, per `design@check@agents-table`. A new one also
/// needs its form of agent definitions in the `methodology` crate.
pub const HARNESSES: [&str; 2] = ["claude", "codex"];

/// The prefix of the skills, agents and workflows that version 0.12.0 installed. See
/// [`owned_path`].
pub const OWNED_PREFIX: &str = "knowledge-architect-";

/// The built-in issue register. It is the only built-in one that accepts a key, `kinds`.
pub const ISSUE_REGISTER: &str = "issue";

/// The built-in register of what the project is for. The root alone carries it, so a citation names
/// no anchor. See `design@model@goal-register-carried-by-the-root-alone`.
pub const GOAL_REGISTER: &str = "goal";

/// Reserved citation kind for principles embedded in design subjects.
pub const PRINCIPLE_REGISTER: &str = "principle";

/// Reserved citation kind for operating assumptions embedded in design subjects.
pub const ASSUMPTION_REGISTER: &str = "assumption";

/// The retired register of evidence that would flip a decision. Its name stays reserved, so that an
/// old citation cannot take a new meaning.
pub(crate) const TRIPWIRE_REGISTER: &str = "tripwire";

/// The retired register of designs a project did not keep. Its name stays reserved, so that an old
/// citation cannot take a new meaning.
pub const REJECTED_REGISTER: &str = "rejected";

/// The built-in register of working documents, each a directory with a README.md. The root alone
/// carries it, so a citation names no anchor.
pub const WORK_REGISTER: &str = "work";

/// The named headings of one working document. A citation spells one `work@<id>@<slug>`, so nobody
/// writes this name. Its space keeps a declared register from taking it.
pub(crate) const WORK_HEADING: &str = "work heading";

/// The home of [`WORK_REGISTER`], relative to the project root. Fixed, so that shared instructions
/// can name it, per `design@model@plans-dir-fixed`.
pub(crate) const WORK_DIR: &str = "docs/work";

/// Where version 0.12.0 kept what now lives at [`WORK_DIR`].
pub(crate) const FORMER_WORK_DIR: &str = "docs/plans";

/// The `dir` of a register whose home is its carrier's own directory, per
/// `design@model@home-at-the-carrier-path`.
pub(crate) const CARRIER_DIR: &str = ".";

/// The kinds of issue, unless `[registers.issue] kinds` replaces them. The handbook's recording
/// method explains each to contributors.
pub(crate) const ISSUE_KINDS: [&str; 5] =
    ["defect", "observation", "question", "opportunity", "task"];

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

/// A row of `[project] components`: the directory, which [`normalise_paths`] spells as git lists
/// it, and the row as the manifest writes it, which a complaint shows.
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "ComponentInput")]
pub(crate) struct ComponentRow {
    pub description: String,
    /// The directory.
    pub path: PathBuf,
    /// The row as written.
    pub written: String,
}

// A bare path is the form of older manifests. It still parses, so that old commits can be read and
// an upgrade reports all its work together. `missing_descriptions` then asks for the description.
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
/// The root is a component too. It is not listed, and `name` names it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Project {
    /// Explicit grant of ownership over the root entry and handbook.
    #[serde(default)]
    pub handbook: Option<HandbookLayout>,
    /// What a reference names the component at the root by.
    pub name: String,
    /// One row per component below the root, in declaration order.
    pub components: Vec<ComponentRow>,
    /// The command by which this project runs the checker, printed in messages, in the header of
    /// the assembled changelog and in the handbook. [`DEFAULT_COMMAND`] when absent.
    #[serde(default)]
    pub command: Option<String>,
    /// The version of the checker the project pins, as written. [`resolve_checker`] reads it into a
    /// [`Pin`]. Optional here, so that a missing key is a complaint with a repair and no parse
    /// error.
    #[serde(default)]
    pub checker_version: Option<String>,
    /// The revision that branches merge into, such as `origin/main`. The history commands and
    /// `commits` take it as the base where no `--base` is given, per
    /// `design@knowledge-architect@the-branch-base-is-one-project-key`. `None` where it is absent
    /// or refused.
    #[serde(default)]
    pub base: Option<String>,
}

/// What `[project] checker-version` says, per `design@check@installed-binary-version-check`.
///
/// `Fixture` and `OwnBuild` are claims about the tree that parsing does not confirm.
/// `refuse_another_version` of the checker does, from where the running binary was built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pin {
    /// `"<MAJOR.MINOR.PATCH>"`, compared as text with the binary's version.
    Version(String),
    /// `"fixture"`: a mock project inside the directory of a library.
    Fixture,
    /// `"self"`: the tree the checker is built from. `Self` is a Rust keyword.
    OwnBuild,
}

/// Whether a value is three decimal integers joined by dots, with no leading zero and no
/// pre-release or build suffix. Each has to fit in a `u64`, so that [`another_version`] can say
/// which of two versions is older.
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
    /// The harnesses, each one of [`HARNESSES`]. An empty list asks for no agent definitions.
    pub harness: Vec<String>,
}

/// The `[commits]` table: what `commits` judges beyond the rules every message is held to.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct CommitsDecl {
    /// Refuse a message or a document that cites a commit of the branch by its SHA, per
    /// `design@check@branch-shas-are-refused`. Off when absent.
    #[serde(default)]
    pub refuse_branch_shas: bool,
}

/// The `[history]` table, which holds no key today. An unknown key is a parse error.
///
/// Version 0.12 kept the base here. That key is a complaint and no parse error, because a program
/// that cannot read the manifest cannot print the changelog that explains the move. See
/// `design@knowledge-architect@adopter-upgrades`.
///
/// Keep the table while it is empty. The owner plans further keys, such as the default size of
/// `issue@history@list-large-paths-lacks-lfs-pointers-and-a-manifest-default`. Without it, a
/// manifest that holds the table would be refused until they arrive.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct HistoryDecl {
    #[serde(default)]
    base: Option<toml::Value>,
}

/// One component: a directory with its own documents, every component register, and each `opt-in`
/// register attached to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    /// Which concerns belong here. Empty for the root and in older declarations.
    pub description: String,
    /// The word by which a reference names it: the last segment of its path, or the project's name
    /// for the root.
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

/// Every component of a project: the root first, then the declared ones in declaration order.
#[derive(Debug, Clone)]
pub struct Components(Vec<Component>);

impl Components {
    /// Every component, the root first, then the declared ones in declaration order.
    pub fn all(&self) -> &[Component] {
        &self.0
    }

    /// The component that owns a project-relative path, whether or not the tree holds it: the
    /// deepest declared one above it, or the root.
    ///
    /// Spell the path as git lists it. With `./`, a `..` segment or as an absolute path, it can be
    /// given another component, such as the root.
    ///
    /// # Panics
    ///
    /// Never on a value that [`Manifest::components`] returns, since that holds the root.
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

/// The manifest's `[walk]` table: which paths the walk leaves out and, in `[walk.citation-free]`,
/// which files are declared free of citations.
///
/// Only a parsed manifest gives one, through [`Manifest::walk`], since a field is private to this
/// crate. A pattern over it needs `..`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Walk {
    /// Directories left out, by project-relative path. Never match a row as a bare name at any
    /// depth. One row would then hide every directory of that name, and no check would report what
    /// they hold.
    pub skip_dirs: Vec<PathBuf>,
    /// Files left out, by project-relative path. Never match a row as a bare name, for the reason
    /// given at `skip_dirs`.
    pub skip_files: Vec<PathBuf>,
    /// Files and directories left out, by project-relative path. The walk treats a row as it does
    /// one of `skip_dirs`.
    #[serde(default)]
    pub exclude: Vec<PathBuf>,
    /// The subtable `[walk.citation-free]` as written, which [`Manifest::citation_free`] returns
    /// resolved.
    #[serde(default)]
    pub(crate) citation_free: crate::citation_free::Declared,
}

#[cfg(test)]
impl Walk {
    /// A walk configuration for a unit test, and not the one of this project.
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
/// A new built-in table needs a field here. Any other top-level table lands in `tables` for an
/// extension to claim, and phase 1 refuses one that nobody claims, per
/// `design@model@an-extension-claims-its-manifest-tables`. `serde(flatten)` cannot be combined with
/// `deny_unknown_fields`, so this struct refuses nothing itself.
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
    /// `[changelog]`, opt-in. [`Manifest::changelog`] returns it resolved.
    #[serde(default)]
    changelog: Option<crate::changelogs::Declared>,
    /// `[history]`, opt-in and holding no key.
    #[serde(default)]
    history: Option<HistoryDecl>,
    #[serde(flatten)]
    tables: BTreeMap<String, toml::Value>,
}

/// Why [`Manifest::find_typed`] found no manifest to read. [`Manifest::find`] returns its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FindError {
    /// No directory at or above `start` holds the manifest file.
    NotFound {
        /// Where the search started, as an absolute path.
        start: PathBuf,
    },
    /// A manifest may lie at or above the start and cannot be read. The text names the path and the
    /// reason. It can be the one found that does not load, a place that could not be looked at, or
    /// a relative start whose working directory cannot be read.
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

/// Whether the search may go past `path`, whose stat failed with `error`, because no manifest is
/// there: nothing exists, a file stands above it, or it is a symbolic link that leads nowhere or in
/// a loop.
///
/// Stable Rust names no error kind for such a loop, so any other failure on a symbolic link counts
/// as one. A denied access does not, since a manifest may lie behind it.
fn holds_no_manifest(path: &Path, error: &std::io::Error) -> bool {
    match error.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory => true,
        std::io::ErrorKind::PermissionDenied => false,
        _ => std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()),
    }
}

/// The nearest directory at or above `start` that holds a manifest. The manifest is not read, so a
/// caller can ask whether the project is its own before it depends on what the file says.
///
/// # Errors
///
/// Those of [`Manifest::find_typed`], apart from a manifest that cannot be loaded.
pub fn nearest_root(start: &Path) -> Result<PathBuf, FindError> {
    // The ancestors of a relative path end at its first component. From `.` the search would miss
    // every directory above the working directory.
    let start = std::path::absolute(start).map_err(|e| {
        FindError::Unreadable(format!("cannot make {} absolute: {e}", start.display()))
    })?;
    for dir in start.ancestors() {
        let path = dir.join(MANIFEST_NAME);
        match std::fs::metadata(&path) {
            Ok(meta) if meta.is_file() => {
                return Ok(dir.to_path_buf());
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

/// A project: where its root is, and what it declares.
#[derive(Debug, Clone)]
pub struct Manifest {
    root: PathBuf,
    declared: Declared,
    registers: Registers,
    /// Every declaration this tool refused.
    ///
    /// What was refused is absent from the configuration or replaced by its default. So whoever uses
    /// the configuration has to report these too, or a project with a part missing looks complete.
    /// An extension's complaints about its own tables join them later.
    complaints: Vec<ModelFinding>,
    /// The paths each extension declares, under the label by which a finding names them. Phase 2
    /// asks that they exist.
    extension_paths: Vec<(String, Vec<PathBuf>)>,
    /// The files each extension generates. The walk leaves them out, and the `generated` check
    /// compares them.
    extension_generated: Vec<PathBuf>,
    /// What `[project] checker-version` says. `None` always comes with a complaint about the key,
    /// which `refuse_another_version` of the checker relies on.
    pin: Option<Pin>,
    /// `[walk.citation-free]`, its refused globs removed.
    citation_free: CitationFree,
    /// `[changelog]`, resolved, where the manifest declares it.
    changelog: Option<crate::changelogs::ChangelogTable>,
}

impl Manifest {
    /// The nearest project root at or above `start`, and its manifest. A mock project inside
    /// another carries its own manifest, so it is found first.
    ///
    /// # Errors
    ///
    /// The text of [`Manifest::find_typed`]'s error.
    pub fn find(start: &Path) -> Result<Self, String> {
        Self::find_typed(start).map_err(|e| e.to_string())
    }

    /// As [`Manifest::find`], for a caller that has to tell "no manifest" from "a manifest that
    /// cannot be read", such as `history`, which also runs where there is none.
    ///
    /// `start` may be relative, a file, or lie under one. The search goes up from its absolute
    /// form, with symbolic links unresolved. It passes a path that is no regular file, and a
    /// symbolic link that cannot be followed unless access is denied. Any other failure to look
    /// stops it, such as a directory that cannot be searched, since a manifest may lie there.
    ///
    /// # Errors
    ///
    /// [`FindError::NotFound`] where no directory at or above `start` holds the file.
    /// [`FindError::Unreadable`] where one may exist and could not be read, or was found and cannot
    /// be loaded, as [`Manifest::load`] says.
    pub fn find_typed(start: &Path) -> Result<Self, FindError> {
        Self::load(&nearest_root(start)?).map_err(FindError::Unreadable)
    }

    /// Read the manifest of a known root.
    ///
    /// # Errors
    ///
    /// The reason as text, with the manifest's path, when the file cannot be read or parsed, as
    /// [`Manifest::parse`] says. If the file pins another version than this library's, the text
    /// says so first.
    pub fn load(root: &Path) -> Result<Self, String> {
        let path = root.join(MANIFEST_NAME);
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(root, &text).map_err(|e| {
            let unread = format!("{}: {e}", path.display());
            // Every crate of the workspace has one version, so this is the program's.
            match pin::unread_manifest_of_another_version(&text, env!("CARGO_PKG_VERSION")) {
                Some(refusal) => {
                    format!("{refusal}\n       this version cannot read the manifest: {unread}")
                }
                None => unread,
            }
        })
    }

    /// Parse a declaration from text. `root` is not read, so a test needs no checkout.
    ///
    /// # Errors
    ///
    /// The TOML parser's message, when the text is no TOML, a value has the wrong type, a required
    /// key is missing or a table that refuses unknown keys holds one. A declaration that parses and
    /// is then refused is no error. Read [`Manifest::complaints`] for those.
    pub fn parse(root: &Path, text: &str) -> Result<Self, String> {
        let mut declared: Declared = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut complaints = Vec::new();
        if declared.history.as_ref().is_some_and(|h| h.base.is_some()) {
            complaints.push(ManifestFinding::RetiredHistoryBase.on_manifest());
        }
        let mut registers = build_registers(&declared.registers, &mut complaints);
        resolve_registers(&mut registers, &mut complaints);
        resolve_discovery(&mut declared, &mut complaints);
        normalise_paths(&mut declared, &mut complaints)?;
        resolve_components(&declared, &mut registers, &mut complaints);
        resolve_anchors(&mut declared, &registers, &mut complaints);
        resolve_agents(&mut declared, &mut complaints);
        resolve_command(&mut declared, &mut complaints);
        resolve_base(&mut declared, &mut complaints);
        let pin = resolve_checker(&declared, &mut complaints);
        let citation_free =
            crate::citation_free::resolve(&declared.walk.citation_free, &mut complaints);
        // Runs after the Components are resolved, since `components` and `category-components` name
        // them.
        let changelog = declared.changelog.as_ref().map(|table| {
            crate::changelogs::resolve(table, &component_names(&declared), &mut complaints)
        });
        let mut manifest = Self {
            root: root.to_path_buf(),
            declared,
            registers,
            complaints,
            extension_paths: Vec::new(),
            extension_generated: Vec::new(),
            pin,
            citation_free,
            changelog,
        };
        // The installer of version 0.12.0 deleted what it did not know in its namespace. A
        // changelog there would be deleted and written again for ever, per
        // `design@model@assembled-changelog-location`. The question needs the built manifest, which
        // knows whether the project has that layout.
        let assembled = manifest
            .changelog
            .as_ref()
            .map(|t| t.assembled().to_path_buf());
        if let Some(path) = assembled.filter(|p| manifest.owned(p)) {
            manifest
                .complaints
                .push(ManifestFinding::AssembledInNamespace { path }.on_manifest());
        }
        // Put the complaints in the order a run prints them. An extension's come later, in
        // `record_extensions`.
        crate::finding::sort_by_source(&mut manifest.complaints, ModelFinding::source);
        Ok(manifest)
    }

    /// Parse a changed declaration for the same tree.
    ///
    /// # Errors
    ///
    /// Those of [`Self::parse`].
    pub fn reparse(&self, text: &str) -> Result<Self, String> {
        Self::parse(&self.root, text)
    }

    /// Whether the project declares the generated handbook layout.
    pub fn handbook(&self) -> bool {
        self.declared.project.handbook.is_some()
    }

    /// Whether this tree has the files that version 0.12.0 and earlier installed for Claude: the
    /// project serves `claude` and has not adopted the handbook.
    pub fn installed_suite(&self) -> bool {
        !self.handbook() && self.serves_claude()
    }

    /// The project's root: the directory where `find` found the manifest, or the one that `load` or
    /// `parse` was given.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The `[walk]` table, its paths normalised and its refused rows removed.
    pub fn walk(&self) -> &Walk {
        &self.declared.walk
    }

    /// The files that `[walk.citation-free]` declares free of citations, without the globs that
    /// were refused. A glob that matches no file is still here, and phase 2 reports it.
    pub fn citation_free(&self) -> &CitationFree {
        &self.citation_free
    }

    /// `[changelog]`, resolved. `None` where the manifest has no such table, and no changelog is
    /// checked then.
    pub fn changelog(&self) -> Option<&crate::changelogs::ChangelogTable> {
        self.changelog.as_ref()
    }

    /// `[project] base`: the revision that the history commands and `commits` take as the base
    /// where no `--base` is given. `None` where the manifest declares none.
    pub fn base(&self) -> Option<&str> {
        self.declared.project.base.as_deref()
    }

    /// What `[project] checker-version` says, or `None` while its complaint stands.
    pub fn pin(&self) -> Option<&Pin> {
        self.pin.as_ref()
    }

    /// The complaint about `[project] checker-version`, while it stands.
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

    /// Whether `commits` refuses a citation of a commit of the branch by SHA, per
    /// `design@check@branch-shas-are-refused`. Off unless `[commits]` turns it on. Without a
    /// [`Manifest::base`] it stays off, and a complaint says so.
    pub fn refuses_branch_shas(&self) -> bool {
        self.declared
            .commits
            .as_ref()
            .is_some_and(|c| c.refuse_branch_shas)
    }

    /// The harnesses the project declares, or `claude` without an `[agents]` table. An unknown name
    /// is a complaint and is left out.
    pub fn harnesses(&self) -> Vec<&str> {
        match &self.declared.agents {
            None => vec!["claude"],
            Some(agents) => agents.harness.iter().map(String::as_str).collect(),
        }
    }

    /// Whether the project serves the `claude` harness, which is the default without an `[agents]`
    /// table.
    pub fn serves_claude(&self) -> bool {
        self.harnesses().contains(&"claude")
    }

    /// Whether version 0.12.0's installer owned this project-relative path. Never true in a project
    /// that has adopted the handbook or does not serve Claude. See
    /// `design@check@installed-files-outside-the-walk`.
    pub fn owned(&self, rel: &Path) -> bool {
        self.installed_suite() && owned_path(rel)
    }

    /// A top-level table that is not built in, as written, for the extension that claims it.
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

    /// Record what configuring the extensions produced. A second call adds again.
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

    /// Every declaration the tool refused. Report them wherever you act on the configuration, since
    /// a refused declaration is missing from it.
    pub fn complaints(&self) -> &[ModelFinding] {
        &self.complaints
    }

    /// The locations this project declares, by name.
    pub fn locations(&self) -> &BTreeMap<String, LocationDecl> {
        &self.declared.locations
    }

    /// Rows for the handbook's knowledge table, one per advertised register. They come from the
    /// declarations, so a register is shown before its first entry.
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
                // A register that only locations carry already appears in the project map. With a
                // `discovery` row it gets a route here, which then has to name every place that
                // carries it.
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

    /// The components and locations whose one-line purpose is missing or holds a control character,
    /// each with whether it is a component. They still parse, so that older commits can be read.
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

    /// Every component, the root first, then the declared ones in declaration order.
    pub fn components(&self) -> Components {
        let mut all = vec![Component {
            description: String::new(),
            name: self.declared.project.name.clone(),
            path: PathBuf::new(),
        }];
        all.extend(self.declared.project.components.iter().map(|row| {
            let path = &row.path;
            Component {
                // A path with no last segment, `.` or an empty string, gives an empty name.
                // `resolve_anchors` refuses it.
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

/// Spell the paths of the Components, the locations and `[walk]` the way git lists them, since they
/// are compared with git's listing. See `design@model@declared-path-spelled-as-git-lists-it`. Run
/// this before the Components and the anchors are resolved, which compare the paths too.
///
/// A new key that holds a path has to be added here, or call [`normalise_one`] where it is
/// resolved, as `[changelog] assembled` does. Nothing notices one that is missing, and a row that
/// starts with a dot segment would then match nothing.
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

/// Normalise every path of one list, and drop the rows that are refused.
pub fn normalise_list(list: &str, paths: &mut Vec<PathBuf>, complaints: &mut Vec<ModelFinding>) {
    paths.retain_mut(|path| normalise_one(list, path, complaints));
}

/// Normalise one path in place, or refuse it.
///
/// A `.` segment and an empty one are dropped, so `.` alone becomes the empty path, which names the
/// project's root. For a `..` segment, a leading `/` or a Windows prefix, `path` stays as written,
/// a complaint naming `list` is pushed and the result is `false`. The caller then has to drop the
/// path.
///
/// Segments are read by the rules of the running system. See
/// `issue@model@a-backslash-or-a-drive-prefix-in-a-pointer-is-read-by-the-system`.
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

// Drop a discovery row that would break the Markdown table, and keep its register.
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

/// Keep in each `opt-in` register the Components that can carry it, and complain of the others. See
/// `design@model@a-component-carries-what-a-project-attaches`.
///
/// Run this before the anchors are resolved. Their collisions are judged by the homes each
/// Component carries.
fn resolve_components(
    declared: &Declared,
    registers: &mut Registers,
    complaints: &mut Vec<ModelFinding>,
) {
    let root = declared.project.name.clone();
    let names = component_names(declared);
    // The directories in use, as Component, directory and register. Attached registers join in name
    // order, so of two at one directory the later is refused.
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
    // Goals have a home at the root alone, and the tree refuses one under any other Component. So
    // their directory counts as taken in every Component. Otherwise a project could attach a
    // register there and then be told to remove its files. Another Component may use docs/work/,
    // whose name is an ordinary word, so that directory is taken at the root alone.
    for register in registers.entries.iter().filter(|r| r.scope == Scope::Root) {
        for component in names
            .iter()
            .filter(|c| register.shape == Shape::Heading || **c == root)
        {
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
            // An unknown name is a misspelling or a row to drop. In the other cases the component
            // is right and the register's directory has to move.
            let why = if !names.contains(&component) {
                Some(ComponentRefusal::NoComponent { root: root.clone() })
            } else if dir == CARRIER_DIR {
                Some(ComponentRefusal::AtCarrierDir)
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

/// An anchor before it is accepted.
struct Candidate {
    /// The anchor, as a finding names it.
    anchor: Anchor,
    /// The home directory of each register it would carry, with the register's name.
    homes: Vec<(String, PathBuf)>,
}

impl Candidate {
    fn depth(&self) -> usize {
        self.anchor.path.components().count()
    }
}

/// Refuse the anchors that no reference can name and those that would give one path two meanings.
/// See `design@model@anchor-collisions-refused` for which and why.
///
/// A refused anchor leaves the configuration, so what follows from it is not reported as defects of
/// the tree. Candidates are judged from the shallowest, each against those already accepted, so of
/// two that collide the deeper is refused. At equal depth components come first, in declaration
/// order, then locations by name, since the table does not keep their order.
fn resolve_anchors(
    declared: &mut Declared,
    registers: &Registers,
    complaints: &mut Vec<ModelFinding>,
) {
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
        // A name that is no register is reported. Otherwise the location would lack it with nothing
        // said.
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
            // A citation of such a register names no anchor, so nothing could tell a second home
            // from the root's.
            if known.scope == Scope::Root {
                complaints.push(
                    ManifestFinding::LocationRootRegister { location, register }.on_manifest(),
                );
                return false;
            }
            // The same collision that is refused for component registers.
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
        // The home of any other register would sit inside the location's own, per
        // `design@model@home-at-the-carrier-path`. The first such register keeps the location.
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
    // The sort is stable, so the order in which candidates were pushed decides among equals.
    candidates.sort_by_key(|c| (c.depth(), !c.anchor.is_component()));

    let mut accepted: Vec<Candidate> = Vec::new();
    for candidate in candidates {
        let mut refuse = |kind: ManifestFinding| complaints.push(kind.on_manifest());
        let anchor = &candidate.anchor;
        if !crate::entity::is_anchor_name(&anchor.name) {
            refuse(ManifestFinding::UnspellableAnchorName {
                anchor: anchor.clone(),
            });
            continue;
        }
        // Every citation of such an anchor would be read with the reserved meaning.
        if crate::entity::is_reserved_anchor(&anchor.name) {
            refuse(ManifestFinding::ReservedAnchorName {
                anchor: anchor.clone(),
            });
            continue;
        }
        // The head of a reference is read as a kind before an anchor, so the kind would hide this
        // anchor.
        if crate::entity::is_kind_name(&anchor.name, registers) {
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
            .any(|a| !a.anchor.is_component() && a.anchor.name == *name)
    });
}

/// Why `inner` cannot be an anchor beside `outer`. `inner` has to be at least as deep, or a
/// collision goes unseen.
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

/// Whether version 0.12.0's installer owned this path: everything under
/// .claude/knowledge-architect/, and the skills, agents and workflows whose name starts with
/// [`OWNED_PREFIX`].
///
/// This looks at the path alone. Ask [`Manifest::owned`] whether the project has that layout.
pub fn owned_path(rel: &Path) -> bool {
    // The installer wrote no name that is not UTF-8. Skipping such a component would let the rest
    // of the path match.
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

/// Refuse a command that cannot be printed, and keep the default. It appears in every repair and in
/// generated headers, where a line break would split a finding and a backtick would end its code
/// span.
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

/// Refuse a `[project] base` that names no revision, and `[commits] refuse-branch-shas` without a
/// base.
///
/// A base that is empty, opens with `-` or holds white space would pass `check` and then stop every
/// run of `commits` and of the history commands. Without a base, `commits` cannot tell which
/// commits belong to the branch. Falling back to the range it was given would miss a citation of an
/// earlier commit, per `design@check@branch-shas-are-refused`.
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

/// Read `[project] checker-version` into a [`Pin`], or refuse it.
///
/// A missing key is a complaint and no parse error, so it carries a repair and an old commit
/// without the key stops in phase 1 with a line that names it. `refuse_another_version` of the
/// checker prints the same text.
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
