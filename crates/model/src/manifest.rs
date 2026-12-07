//! `knowledge-architect.toml` — what a project declares must stay conformant, and what is exempt.
//!
//! Nothing about any particular repository is compiled into this tool, per
//! `principle@nothing-of-a-project-is-compiled-in`. Every list a check reads comes from here,
//! or, for the changelog crates, from the `Cargo.toml` of each Component declared here, so the
//! same binary checks this repository and a copy of a mock project with no special case anywhere,
//! and a path that should not be checked has to say so in one file with a reason beside it.
//!
//! The file's presence is also what makes a directory a project root. That is one mechanism
//! rather than two: a directory either declares itself a project or it does not, and the tool
//! refuses to run outside one instead of guessing a root from its own location.
//!
//! **Twelve registers are compiled in and the rest are declared.** `design`, `tripwire`,
//! `rejected` and `issue` are what the word component means here, and `goal` and `principle` are
//! the root's alone, so a project neither adds nor removes them; `spec` and `milestone` are the plan documents, carried by the plan anchors,
//! which the tool constructs at [`PLANS_DIR`]. `[registers.<name>]` declares further ones, and
//! `[locations.<name>]` names a directory that carries a subset of them. The argument is
//! `design@model@registers-are-declared`, and for `goal`
//! `design@model@goal-register-carried-by-the-root-alone`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::citation_free::CitationFree;
use crate::finding::{slashed, ModelFinding};

mod registers;
mod toml_key;

pub(crate) use registers::RegisterDecl;
use registers::{build_registers, resolve_registers};
pub use registers::{PlanKind, Register, Registers, Scope, Shape};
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
pub(crate) const HARNESSES: [&str; 1] = ["claude"];

/// The prefix that owns a namespace in a project's agent configuration, per
/// `design@check@owned-namespace-check`. Every skill directory, agent file and saved workflow file
/// whose name starts with it, and every file under .claude/knowledge-architect/, belongs to the
/// installer.
pub const OWNED_PREFIX: &str = "knowledge-architect-";

/// The name of the built-in issue register, which is the one register that accepts a key.
pub const ISSUE_REGISTER: &str = "issue";

/// The built-in heading register of what the project is for, carried by the project's root alone
/// and cited with no anchor, per `design@model@goal-register-carried-by-the-root-alone`.
pub const GOAL_REGISTER: &str = "goal";

/// The built-in heading register of the rules every future design decision on their subject
/// follows, carried by the project's root alone and cited with no anchor, as [`GOAL_REGISTER`] is.
pub const PRINCIPLE_REGISTER: &str = "principle";

/// The built-in heading register of evidence that would flip a decision, by the name a
/// reference spells in kind position.
pub const TRIPWIRE_REGISTER: &str = "tripwire";

/// The built-in heading register of designs a project did not keep, each cited by the design
/// entries whose argument covers it, per `design@check@rejected-register`.
pub const REJECTED_REGISTER: &str = "rejected";

/// The built-in register of plan documents: a spec's directory under specs/, or a slice's
/// directory inside a milestone.
pub const SPEC_REGISTER: &str = "spec";

/// The built-in register of milestones, whose entries are directories.
pub const MILESTONE_REGISTER: &str = "milestone";

/// The file of a plan document's directory that holds its Threads and Arguments, beside its
/// `README.md`, which the search reads.
pub const DELIBERATION_FILE: &str = "deliberation.md";

/// The directory of a plan document's directory that holds the generated lines of its searches,
/// each a `.txt` file the walk never parses.
pub(crate) const SEARCH_DIR: &str = "search";

/// The directory of a plan document's directory that holds the trimmed transcripts of its design
/// discussions, one `.txt` file per discussion, which the walk never parses.
pub(crate) const TRANSCRIPTS_DIR: &str = "transcripts";

/// The directory of a milestone that holds its harvested slices, the one frozen location: every
/// file under it leaves the walk and is parsed for definitions only.
pub(crate) const HARVESTED_DIR: &str = "harvested";

/// Where the tool constructs the anchor `plans`, relative to the project root.
///
/// Fixed rather than declared: a built-in register's storage is what the tool defines, and a
/// declared plans directory would be the only declared path in that family.
pub(crate) const PLANS_DIR: &str = "docs/plans";

/// The home of the `spec` register under `PLANS_DIR`.
pub(crate) const SPECS_HOME: &str = "specs";

/// The home of the `milestone` register under `PLANS_DIR`.
pub(crate) const MILESTONES_HOME: &str = "milestones";

/// The `dir` of a register whose home is its carrier's own directory rather than a directory
/// under it, per `design@model@home-at-the-carrier-path`.
pub(crate) const CARRIER_DIR: &str = ".";

/// The item register of a plan's threads.
pub(crate) const THREAD_REGISTER: &str = "thread";

/// The item register of a plan's arguments.
pub(crate) const ARGUMENT_REGISTER: &str = "argument";

/// The item register of a plan's criteria.
pub(crate) const CRITERION_REGISTER: &str = "criterion";

/// The item register of a plan's acceptance criteria.
pub(crate) const ACCEPTANCE_REGISTER: &str = "acceptance";

/// The four item registers: the name a reference spells, the word the Undefined repair names
/// as the home, and the level-two section of a plan document whose level-three headings are
/// its entries.
pub(crate) const ITEM_REGISTERS: [(&str, &str, &str); 4] = [
    (THREAD_REGISTER, "threads", "Threads"),
    (ARGUMENT_REGISTER, "arguments", "Arguments"),
    (CRITERION_REGISTER, "criteria", "Criteria"),
    (
        ACCEPTANCE_REGISTER,
        "acceptance-criteria",
        "Acceptance criteria",
    ),
];

/// The level-two sections the `README.md` of a spec of specs/ and of a milestone owe, in order:
/// the plan document's sections, as the plans layout fixes them, but the Threads and the
/// Arguments, which its `deliberation.md` holds.
pub(crate) const PLAN_SECTIONS: [&str; 18] = [
    "Status and audience",
    "How the work is done",
    "Names",
    "What the work is",
    "What is already decided",
    "Criteria",
    "New names, in one place",
    "Decided design",
    "Mapping tables",
    "Losing alternatives",
    "Readings",
    "Premortem",
    "Acceptance criteria",
    "Implementation sequence",
    "Order rationale",
    "Defaults awaiting the owner",
    "Harvest",
    "Later consequences",
];

/// The level-two sections the `README.md` of a slice owes, in order. A slice's fixtures are owed
/// only where the Component drives its tests with authored content, which no check can read, and
/// its "What is already decided" only where it has entries to seed, which no check can tell, so
/// neither is checked.
pub(crate) const SLICE_SECTIONS: [&str; 5] = [
    "Builds",
    "Claims",
    "Audit subjects",
    "Fails alone on",
    "Premises that expire",
];

/// The level-two sections a plan document's `deliberation.md` owes, in order: the two sections
/// whose items record the discussion.
pub const DELIBERATION_SECTIONS: [&str; 2] = ["Threads", "Arguments"];

/// The issue register's compiled kind list. Closed: an unknown kind is a finding naming it.
pub(crate) const ISSUE_KINDS: [&str; 6] = [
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
    /// Project-relative.
    pub path: PathBuf,
    /// The registers it carries, by name.
    pub registers: Vec<String>,
}

/// A row of `[project] components`: the directory, project-relative, which [`normalise_paths`]
/// spells as git lists it, and the row as the manifest writes it, the TOML string's content, which
/// a complaint about the row shows, per `principle@printed-paths-with-slashes`. The two travel
/// together, so no list of written rows has to stay aligned with the list of directories.
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "String")]
pub(crate) struct ComponentRow {
    /// The directory.
    pub path: PathBuf,
    /// The row as written.
    pub written: String,
}

impl From<String> for ComponentRow {
    fn from(written: String) -> Self {
        ComponentRow {
            path: PathBuf::from(&written),
            written,
        }
    }
}

/// What the project is called, and which directories are its components.
///
/// The project itself is a component — the one at the root — and it is not listed here: it
/// exists whatever this says, and it is named by `name` rather than by a basename it has none
/// of.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Project {
    /// What a reference names the component at the root by.
    pub name: String,
    /// One row per component below the root, in declaration order.
    pub components: Vec<ComponentRow>,
    /// The command this project runs the checker by, printed in messages, in generated index
    /// headers and in the installed skills. [`DEFAULT_COMMAND`] when absent.
    #[serde(default)]
    pub command: Option<String>,
    /// The version of the checker the project pins, as written; [`resolve_checker`] reads it
    /// into a [`Pin`]. Optional here so that an absent key is a complaint with a repair rather
    /// than a deserialisation error.
    #[serde(default)]
    pub checker_version: Option<String>,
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
    /// Refuse a message or a document that cites a commit of the judged range by its SHA,
    /// per `design@check@branch-shas-are-refused`. Off when absent.
    #[serde(default)]
    pub refuse_branch_shas: bool,
}

/// The `[history]` table: what the commands of `knowledge-architect-history` read of the manifest.
/// A built-in table, so no extension claims the name.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct HistoryDecl {
    /// The revision a branch is cut from, which `--base` overrides. Absent where the table holds
    /// no such key.
    #[serde(default)]
    pub base: Option<String>,
}

/// One component: a directory carrying its own documents, every component register, and each
/// `opt-in` register attached to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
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
    /// `[history]`, opt-in, whose base [`Manifest::history_base`] returns. A built-in table, so no
    /// extension claims the name.
    #[serde(default)]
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
        let mut declared: Declared = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut complaints = Vec::new();
        let mut registers = build_registers(&declared.registers, &mut complaints);
        resolve_registers(&mut registers, &mut complaints);
        normalise_paths(&mut declared, &mut complaints)?;
        resolve_components(&declared, &mut registers, &mut complaints);
        resolve_search_whole_for(&declared, &mut registers, &mut complaints);
        let plans = resolve_anchors(&mut declared, &registers, &mut complaints);
        resolve_agents(&mut declared, &mut complaints);
        resolve_command(&mut declared, &mut complaints);
        let pin = resolve_checker(&declared, &mut complaints);
        let citation_free =
            crate::citation_free::resolve(&declared.walk.citation_free, &mut complaints);
        // After the Components are resolved, since `components` and `category-components` name
        // them.
        let changelog = declared.changelog.as_ref().map(|table| {
            crate::changelogs::resolve(table, &component_names(&declared), &mut complaints)
        });
        let mut manifest = Self {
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
        // never pass, per `design@model@assembled-path-taken-by-no-other-file`. Whether the project
        // serves the harness is known once it is built.
        let assembled = manifest
            .changelog
            .as_ref()
            .map(|t| t.assembled().to_path_buf());
        if let Some(path) = assembled.filter(|p| manifest.owned(p)) {
            manifest.complaints.push(ModelFinding::in_file(
                "manifest",
                "parse",
                MANIFEST_NAME,
                format!(
                    "[changelog] assembled names `{}`, in the installer's namespace",
                    slashed(&path)
                ),
                "name a path outside the installer's namespace: the install deletes a file it \
                 does not ship there",
            ));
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

    /// `[history] base`, the revision the commands of `knowledge-architect-history` take as the
    /// base where no `--base` is given, or `None` where the manifest declares no such key.
    pub fn history_base(&self) -> Option<&str> {
        self.declared.history.as_ref()?.base.as_deref()
    }

    /// What `[project] checker-version` says, or `None` while its complaint stands.
    pub fn pin(&self) -> Option<&Pin> {
        self.pin.as_ref()
    }

    /// Whether the complaint about `[project] checker-version` stands, and its text.
    pub fn pin_complaint(&self) -> Option<&ModelFinding> {
        self.complaints.iter().find(|f| {
            f.custom()
                .is_some_and(|c| c.what.starts_with("[project] checker-version"))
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

    /// Whether `commits` refuses a citation of a commit of its range by SHA: off unless the
    /// `[commits]` table turns it on, per `design@check@branch-shas-are-refused`.
    pub fn refuses_branch_shas(&self) -> bool {
        self.declared
            .commits
            .as_ref()
            .is_some_and(|c| c.refuse_branch_shas)
    }

    /// Whether the project serves the `claude` harness: the default when no `[agents]` table
    /// is declared, per `design@check@agents-table`.
    pub fn serves_claude(&self) -> bool {
        match &self.declared.agents {
            None => true,
            Some(agents) => agents.harness.iter().any(|h| h == "claude"),
        }
    }

    /// The documents every component is required to carry: `COMPONENT_DOCUMENTS`, without
    /// [`AGENT_DOCUMENT`] when the project serves no harness that reads it.
    pub fn required_documents(&self) -> Vec<&'static str> {
        COMPONENT_DOCUMENTS
            .iter()
            .copied()
            .filter(|d| *d != AGENT_DOCUMENT || self.serves_claude())
            .collect()
    }

    /// Whether a project-relative path belongs to the installer's namespace, per
    /// `design@check@owned-namespace-check`. Nothing does when the project serves no harness.
    pub fn owned(&self, rel: &Path) -> bool {
        self.serves_claude() && owned_path(rel)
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
    pub(crate) fn extension_generated(&self) -> &[PathBuf] {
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

    /// Every component, the one at the root first, then the declared ones in declaration order,
    /// each named as a reference names it.
    pub fn components(&self) -> Components {
        let mut all = vec![Component {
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
            Segment::ParentDir => "spells a `..` segment",
            Segment::RootDir | Segment::Prefix(_) => "is not project-relative",
        };
        complaints.push(ModelFinding::in_file(
            "manifest",
            "normalise_one",
            MANIFEST_NAME,
            format!("`{}` in {list} {why}", path.display()),
            "spell the path the way git lists it, relative to the manifest's directory with \
             no `..` and no leading `/`; the row is acted on by nothing until then",
        ));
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

/// Each name a register's `search-whole-for` rule holds names a Component: a name that is none
/// would select the register for no work, a miss no later step reports, so it is a finding and
/// leaves the rule.
fn resolve_search_whole_for(
    declared: &Declared,
    registers: &mut Registers,
    complaints: &mut Vec<ModelFinding>,
) {
    let root = declared.project.name.clone();
    let names = component_names(declared);
    for register in registers.0.iter_mut() {
        let table = keyed_table("registers", &register.name);
        register.search_whole_for.retain(|component| {
            if names.contains(component) {
                return true;
            }
            complaints.push(ModelFinding::in_file(
                "manifest",
                "resolve_search_whole_for",
                MANIFEST_NAME,
                format!(
                    "{table} search-whole-for names `{component}`, which is no \
                     component of this project"
                ),
                format!(
                    "name a component as a reference does, `{root}` or the last segment of a row \
                     of [project] components, or remove the name"
                ),
            ));
            false
        });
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
    for register in registers.0.iter().filter(|r| r.scope == Scope::Root) {
        for component in &names {
            taken.push((
                component.clone(),
                register.dir.clone(),
                register.name.clone(),
            ));
        }
    }
    for register in registers.0.iter_mut().filter(|r| !r.components.is_empty()) {
        let name = register.name.clone();
        let table = keyed_table("registers", &name);
        let dir = register.dir.clone();
        let mut kept = Vec::new();
        for component in std::mem::take(&mut register.components) {
            // Each refusal carries the repair its own cause needs: an unknown name is a
            // misspelling or a row to drop, and the other three keep the component and move the
            // home.
            let why: Option<(String, String)> = if !names.contains(&component) {
                Some((
                    "which is no component of this project".to_string(),
                    format!(
                        "name a component as a reference does, `{root}` or the last segment of \
                         a row of [project] components, or remove the name"
                    ),
                ))
            } else if dir == CARRIER_DIR {
                Some((
                    format!(
                        "whose home would be the component's docs/ itself, with `dir = \"{CARRIER_DIR}\"`"
                    ),
                    "give the register a directory of its own, or remove the name and carry the \
                     register by a location, which keeps it at the location's own path"
                        .to_string(),
                ))
            } else if component == root && Path::new("docs").join(&dir) == Path::new(PLANS_DIR) {
                Some((
                    format!("whose home would be the plans directory {PLANS_DIR}/"),
                    "give the register another directory; the tool constructs the anchor `plans` \
                     at that one"
                        .to_string(),
                ))
            } else if let Some((_, _, other)) =
                taken.iter().find(|(c, d, _)| *c == component && *d == dir)
            {
                Some((
                    format!("which keeps the {other} register at docs/{dir}/ already"),
                    format!(
                        "give the {name} register another directory; one directory answers for \
                         one register"
                    ),
                ))
            } else {
                None
            };
            match why {
                Some((why, action)) => complaints.push(ModelFinding::in_file(
                    "manifest",
                    "resolve_components",
                    MANIFEST_NAME,
                    format!("{table} names the component `{component}`, {why}"),
                    action,
                )),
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
    name: String,
    path: PathBuf,
    is_component: bool,
    /// Every register directory the anchor would carry, with the register's name.
    homes: Vec<(String, PathBuf)>,
    /// Where the declaration sits, as a complaint names it.
    declared_at: String,
    /// Whether this is the anchor `plans`, which the tool constructs rather than a row declares.
    tool_built: bool,
    /// Whether this is the project's root, named by `[project] name` rather than by a row.
    is_root: bool,
}

impl Candidate {
    fn depth(&self) -> usize {
        self.path.components().count()
    }

    fn kind(&self) -> &'static str {
        if self.is_component {
            "component"
        } else {
            "location"
        }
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
        name: declared.project.name.clone(),
        path: PathBuf::new(),
        is_component: true,
        homes: component_homes(&declared.project.name, Path::new("")),
        declared_at: "[project] name".to_string(),
        tool_built: false,
        is_root: true,
    }];
    // Pushed right after the root, so the stable sort below puts it first among the anchors
    // of its depth: a declared anchor at the plans directory is then the one refused, and the
    // repair a complaint names is the declaration a project can change.
    let plans_dir = PathBuf::from(PLANS_DIR);
    candidates.push(Candidate {
        name: crate::entity::PLANS_ANCHOR.to_string(),
        homes: [SPEC_REGISTER, MILESTONE_REGISTER]
            .iter()
            .filter_map(|r| registers.by_name(r))
            .map(|r| (r.name.clone(), plans_dir.join(&r.dir)))
            .collect(),
        path: plans_dir,
        is_component: false,
        declared_at: format!("the anchor `plans` the tool constructs at {PLANS_DIR}/"),
        tool_built: true,
        is_root: false,
    });
    for row in &declared.project.components {
        let path = &row.path;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        // A refused row is shown as the manifest writes it, per
        // `principle@printed-paths-with-slashes`, so the reader finds the row to edit; an empty
        // row is shown as the TOML string `""`, since an empty span shows the reader nothing.
        let shown = if row.written.is_empty() {
            "\"\""
        } else {
            &row.written
        };
        let declared_at = format!("[project] components row `{shown}`");
        candidates.push(Candidate {
            homes: component_homes(&name, path),
            name,
            path: path.clone(),
            is_component: true,
            declared_at,
            tool_built: false,
            is_root: false,
        });
    }
    for (name, decl) in &mut declared.locations {
        let table = keyed_table("locations", name);
        // A location carries the registers it names, and a name that is no register is a
        // complaint against the row rather than a register the location silently lacks.
        let mut dirs: Vec<(String, String)> = Vec::new();
        decl.registers.retain(|register| {
            let Some(known) = registers.by_name(register) else {
                complaints.push(ModelFinding::in_file(
                    "manifest",
                    "resolve_anchors",
                    MANIFEST_NAME,
                    format!("{table} carries `{register}`, which is no register"),
                    format!(
                        "declare it in {}, or name one of {}",
                        keyed_table("registers", register),
                        registers.listed()
                    ),
                ));
                return false;
            };
            if Registers::is_plan_register(register) {
                complaints.push(ModelFinding::in_file(
                    "manifest",
                    "resolve_anchors",
                    MANIFEST_NAME,
                    format!("{table} carries `{register}`, a plan register"),
                    format!(
                        "remove it from the row; the plan anchors, which the tool constructs under \
                         {PLANS_DIR}/, carry it alone"
                    ),
                ));
                return false;
            }
            // The root carries a root-scoped register by a rule no declaration changes, per
            // `design@model@goal-register-carried-by-the-root-alone`, so a location naming one would hold a second
            // home of a register cited with no anchor, which no reference could tell apart.
            if known.scope == Scope::Root {
                complaints.push(ModelFinding::in_file(
                    "manifest",
                    "resolve_anchors",
                    MANIFEST_NAME,
                    format!("{table} carries `{register}`, which the project's root alone carries"),
                    "remove it from the row; its entries go in the root's home of the register",
                ));
                return false;
            }
            // Two of its registers at one directory: the same collision the component
            // registers are refused for, per location.
            if let Some((other, _)) = dirs.iter().find(|(_, dir)| *dir == known.dir) {
                complaints.push(ModelFinding::in_file(
                    "manifest",
                    "resolve_anchors",
                    MANIFEST_NAME,
                    format!(
                        "{table} carries the {} and {other} registers at one \
                         directory, `{}`",
                        known.name, known.dir
                    ),
                    "give each register a directory of its own; one home answers for one \
                     register, and the other's references resolve to nothing",
                ));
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
                complaints.push(ModelFinding::in_file(
                    "manifest",
                    "resolve_anchors",
                    MANIFEST_NAME,
                    format!(
                        "{table} carries the {at_path} register at its own path, and \
                         `{register}` besides"
                    ),
                    "declare another location for it; the location is the home of the register \
                     it carries at its own path, and every other home would sit inside that one",
                ));
                false
            });
        }
        candidates.push(Candidate {
            name: name.clone(),
            path: decl.path.clone(),
            is_component: false,
            homes: decl
                .registers
                .iter()
                .filter_map(|r| registers.by_name(r))
                .map(|r| (r.name.clone(), r.home_in(&decl.path)))
                .collect(),
            declared_at: table,
            tool_built: false,
            is_root: false,
        });
    }
    // Stable, so among equals the order the candidates were pushed in decides: `plans` first,
    // then components in declaration order, then locations in name order.
    candidates.sort_by_key(|c| (c.depth(), !(c.is_component || c.tool_built)));

    let mut accepted: Vec<Candidate> = Vec::new();
    let mut plans = false;
    for candidate in candidates {
        let mut refuse = |what: String, action: &str| {
            complaints.push(ModelFinding::in_file(
                "manifest",
                "resolve_anchors",
                MANIFEST_NAME,
                what,
                action,
            ));
        };
        if !crate::entity::is_anchor_name(&candidate.name) {
            // Where the name comes from decides what is edited: the project's name is a key, a
            // component's is its directory's last segment, and a location's is its table's key.
            // A component row with no last segment, `.` or an empty string once normalised,
            // spells the root's path, and the root is a component already.
            let action = if candidate.is_root {
                "rename the project in [project] name, in letters, digits, `.`, `-` and `_`"
            } else if candidate.is_component && candidate.name.is_empty() {
                "delete the row; it spells the project's root, which is a component already"
            } else if candidate.is_component {
                "rename the directory and its row, its last segment in letters, digits, `.`, \
                 `-` and `_`"
            } else {
                "rename the table, in letters, digits, `.`, `-` and `_`"
            };
            // The empty name is stated in words, since an empty span shows the reader nothing,
            // with why the declaration gives none: the project's name is empty, a component row
            // with no last segment spells the root's path, and a location's key is empty.
            let what = if candidate.name.is_empty() {
                let why = if candidate.is_root {
                    "is empty"
                } else if candidate.is_component {
                    "spells the project's root"
                } else {
                    "is an empty key"
                };
                format!(
                    "{} {why}, so it gives the anchor no name, which cannot be spelled in a \
                     reference",
                    candidate.declared_at
                )
            } else {
                format!(
                    "{} gives the anchor the name `{}`, which cannot be spelled in a reference",
                    candidate.declared_at, candidate.name
                )
            };
            refuse(what, action);
            continue;
        }
        // The reserved words are compiled in, so an anchor wearing one could never be the
        // target of a reference: every pointer at it would read as the reserved meaning. The
        // one candidate that wears `plans` is the anchor the tool constructs.
        if !candidate.tool_built && crate::entity::is_reserved_anchor(&candidate.name) {
            refuse(
                format!(
                    "{} gives the anchor the reserved name `{}`",
                    candidate.declared_at, candidate.name
                ),
                &format!(
                    "rename {}; this word is reserved by the tool",
                    renamed(&candidate)
                ),
            );
            continue;
        }
        // A reference's head is read as a kind before an anchor, so an anchor named like a kind
        // would be shadowed in every reference's head, per `crate::entity::is_kind_name`.
        if !candidate.tool_built && crate::entity::is_kind_name(&candidate.name, registers) {
            refuse(
                format!(
                    "{} gives the anchor the name `{}`, which is the name of a kind",
                    candidate.declared_at, candidate.name
                ),
                &format!(
                    "rename {}; a reference's first segment is read as a kind before an anchor, \
                     so an anchor of this name could not be told apart from the kind",
                    renamed(&candidate)
                ),
            );
            continue;
        }
        if let Some(other) = accepted.iter().find(|a| a.name == candidate.name) {
            refuse(
                format!(
                    "`{}` names 2 anchors: {} and {}",
                    candidate.name,
                    place(other),
                    place(&candidate)
                ),
                &format!(
                    "rename {} or {}; a reference names its anchor by that one word, so two of \
                     them cannot share it",
                    renamed(other),
                    renamed(&candidate)
                ),
            );
            continue;
        }
        if candidate.path.as_os_str().is_empty() && !accepted.is_empty() {
            refuse(
                format!("{} names the project root", candidate.declared_at),
                "give it a directory of its own, or name the root in the `components` of each \
                 register it carries; the root is a component, which carries the component \
                 registers and those attached to it",
            );
            continue;
        }
        let collision = accepted
            .iter()
            .find_map(|outer| collides(outer, &candidate));
        if let Some((what, action)) = collision {
            refuse(what, action);
            continue;
        }
        plans |= candidate.tool_built;
        accepted.push(candidate);
    }

    declared.project.components.retain(|row| {
        accepted
            .iter()
            .any(|a| a.is_component && a.path == row.path)
    });
    declared.locations.retain(|name, _| {
        accepted
            .iter()
            .any(|a| !a.is_component && !a.tool_built && a.name == *name)
    });
    plans
}

/// How a complaint names an anchor's place: its path, or the root.
fn place(candidate: &Candidate) -> String {
    if candidate.path.as_os_str().is_empty() {
        "the project root".to_string()
    } else {
        format!("`{}`", slashed(&candidate.path))
    }
}

/// What a complaint tells the project to rename so that an anchor takes another name: the name
/// comes from the project's name, a Component's directory, whose last segment it is, or a
/// location's table key, so each is renamed where it is declared. The anchor `plans` the tool
/// constructs is never refused by its name, so it is never passed here.
fn renamed(candidate: &Candidate) -> String {
    if candidate.is_root {
        "the project in [project] name".to_string()
    } else if candidate.is_component {
        format!(
            "the directory `{}` and its row in [project] components",
            slashed(&candidate.path)
        )
    } else {
        format!("the table {}", candidate.declared_at)
    }
}

/// Why `inner`, which is at least as deep as `outer`, cannot be an anchor beside it.
fn collides(outer: &Candidate, inner: &Candidate) -> Option<(String, &'static str)> {
    if !inner.path.starts_with(&outer.path) {
        return None;
    }
    if inner.path == outer.path {
        return Some((
            format!(
                "two anchors sit at `{}`: `{}`, `{}`",
                slashed(&inner.path),
                outer.name,
                inner.name
            ),
            "move one; the deepest anchor owns every document under its path, and at one \
             path nothing decides which of the two that is",
        ));
    }
    if inner.is_component && !outer.is_component {
        return Some((
            format!(
                "the component `{}` sits inside the location `{}`",
                inner.name, outer.name
            ),
            "move one out of the other; a location carries a subset of the registers and a \
             component carries them all, so nesting gives one document two homes",
        ));
    }
    let mut held: Vec<&str> = Vec::new();
    for (register, home) in &outer.homes {
        if inner.path.starts_with(home) {
            return Some((
                format!(
                    "the {} `{}` sits inside the {register} register's directory `{}` of `{}`",
                    inner.kind(),
                    inner.name,
                    slashed(home),
                    outer.name
                ),
                "move it out; the directory is the register's home in one shape and reserved \
                 in the other, and every file under the anchor would be read as an entry or a \
                 subdocument of it",
            ));
        }
        if home.starts_with(&inner.path) {
            held.push(register);
        }
    }
    if held.is_empty() {
        return None;
    }
    Some((
        format!(
            "the {} `{}` at `{}` holds the {} of `{}`",
            inner.kind(),
            inner.name,
            slashed(&inner.path),
            list_homes(&held),
            outer.name
        ),
        "move it out; the deepest anchor owns every document under its path, so each slug \
         defined in those homes would be misplaced against an anchor that carries no such \
         register",
    ))
}

/// `design home`, `design and goal homes`, `design, goal and issue homes`.
fn list_homes(registers: &[&str]) -> String {
    match registers {
        [one] => format!("{one} home"),
        [head @ .., last] => format!("{} and {last} homes", head.join(", ")),
        [] => String::new(),
    }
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
        complaints.push(ModelFinding::in_file(
            "manifest",
            "resolve_command",
            MANIFEST_NAME,
            format!("[project] command {command:?} cannot be printed as one command"),
            "declare a non-empty command on one line, with no backtick",
        ));
        declared.project.command = None;
    }
}

/// Read `[project] checker-version` into a [`Pin`], or refuse it as a complaint.
///
/// A complaint rather than a parse error, as [`resolve_command`] does, so the finding carries a
/// repair and a historical tree that predates the key stops in phase 1 with a line naming it.
/// The text opens with `[project] checker-version`, which `cli::refuse_another_version` repeats
/// when it refuses a run over such a manifest.
fn resolve_checker(declared: &Declared, complaints: &mut Vec<ModelFinding>) -> Option<Pin> {
    let action =
        "write the version of the checker the project runs, \"fixture\" in a mock project \
                  inside a library's directory, or \"self\" where the checker is built from \
                  this tree";
    let Some(value) = declared.project.checker_version.as_deref() else {
        complaints.push(ModelFinding::in_file(
            "manifest",
            "resolve_checker",
            MANIFEST_NAME,
            "[project] checker-version is absent".to_string(),
            action,
        ));
        return None;
    };
    match value {
        "fixture" => Some(Pin::Fixture),
        "self" => Some(Pin::OwnBuild),
        v if is_plain_version(v) => Some(Pin::Version(v.to_string())),
        v => {
            complaints.push(ModelFinding::in_file(
                "manifest",
                "resolve_checker",
                MANIFEST_NAME,
                format!(
                    "[project] checker-version {v:?} is not a version, \"fixture\" or \"self\""
                ),
                action,
            ));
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
            complaints.push(ModelFinding::in_file(
                "manifest",
                "resolve_agents",
                MANIFEST_NAME,
                format!("[agents] harness `{h}` is no harness this tool knows"),
                format!(
                    "declare one of {}, or an empty list for no agent configuration",
                    HARNESSES.join(", ")
                ),
            ));
        }
        known
    });
}

#[cfg(test)]
pub(crate) mod tests;
