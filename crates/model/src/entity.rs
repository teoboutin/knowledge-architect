//! The entity table: everything a document can cite, and the one resolver every check reads.
//!
//! An entity has a **kind**, an **anchor**, an **id** and a **definition site**. The table is
//! built once from the model, and a reference `` `<kind>@<anchor>@<id>` `` is resolved against
//! it. Before this table five checks held five notions of a name; the argument is
//! `design@model@one-entity-table`.
//!
//! **A kind is a register's name, `path`, `planned`, `register`, or, in a historical Claude snapshot,
//! one of the four harness kinds.** Thirteen registers are compiled in and a project declares the rest, so the
//! kind set is data rather than an enum — `path@model@src/manifest/registers.rs` owns what a register is,
//! and this module owns what naming one means. A harness kind, `skill`, `agent`, `primer` or
//! `instructions`, is no register: no anchor carries it, and a reference to one names no anchor,
//! since the harness fixes where each lives, per `design@model@harness-kinds`.
//!
//! **An anchor is a named directory that carries registers.** A component carries every
//! component-scoped register with its homes under `docs/`; a location carries the subset it
//! declares, with its homes directly under its own path, or at it. Both are the same shape, which is why
//! `Anchor` holds its register list and its home base as data. Three kinds of location are
//! constructed by the tool rather than declared: `plans`, at the plans directory, one anchor per
//! entry of a declared Directory register, and one per plan document's directory, a spec's or a
//! milestone's, each read off the tree, per `crate::plan`; a slice's directory is none.
//!
//! **The `path` kind is resolved against the tree, not the table.** Its ids are paths, its
//! anchors are the same anchors but the plan anchors, plus two reserved words, and the check that
//! resolves it needs the survey. What this module gives it is the candidate rule, the
//! segmentation and the anchor lookup, so one grammar has one reader.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use regex::Regex;

use crate::finding::{slashed, Found, ModelFinding};
use crate::manifest::{
    Manifest, PlanKind, Register, Registers, Shape, CARRIER_DIR, COMPONENT_DOCUMENTS,
    ITEM_REGISTERS, MILESTONES_HOME, MILESTONE_REGISTER, PLANS_DIR, SLICE_SECTIONS, SPEC_REGISTER,
};
use crate::model::Model;
use crate::scan::{Observation, SlugSite};

mod finding;
mod sections;
pub use finding::{
    EntityFinding, EntryRefusal, HarnessKind, HeadingHome, Misplacement, SectionFile,
};
use sections::SectionHome;

/// A kind that is not a register: a file or directory, defined by the tree itself.
pub(crate) const PATH_KIND: &str = "path";

/// The kind of a path a plan's work will create: anchored like `path`, and asserted absent, per
/// `design@model@planned-path-form`.
pub(crate) const PLANNED_KIND: &str = "planned";

/// The kind naming a register's home, `register@<anchor>@<register>`: resolved against the
/// anchors, never as an entry of the table, per `design@model@register-home-reference`, so no
/// register's name becomes an entity id.
pub const REGISTER_KIND: &str = "register";

/// The kind of a skill of the harness, and of its sections.
pub(crate) const SKILL_KIND: &str = "skill";

/// The kind of a subagent of the harness, and of its sections.
pub(crate) const AGENT_KIND: &str = "agent";

/// The kind of a section of the installed primer.
pub(crate) const PRIMER_KIND: &str = "primer";

/// The kind of a section of the project's root instructions, its root CLAUDE.md.
pub const INSTRUCTIONS_KIND: &str = "instructions";

/// The four kinds a project serving the `claude` harness cites with no anchor.
pub(crate) const HARNESS_KINDS: [&str; 4] =
    [SKILL_KIND, AGENT_KIND, PRIMER_KIND, INSTRUCTIONS_KIND];

/// The path of the primer, as the installer writes it.
const PRIMER_PATH: &str = ".claude/knowledge-architect/PRIMER.md";

/// What a reference names, in its first segment: a register's name, `path`, `planned`,
/// `register`, or a harness kind.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Kind(Arc<str>);

impl Kind {
    /// The kind spelled `name`, whether or not any register has that name.
    pub fn new(name: &str) -> Kind {
        Kind(Arc::from(name))
    }

    /// The kind of a file or directory.
    pub(crate) fn path() -> Kind {
        Kind::new(PATH_KIND)
    }

    /// Whether this is the kind `path`.
    pub fn is_path(&self) -> bool {
        &*self.0 == PATH_KIND
    }

    /// The kind of a path a plan's work will create.
    pub(crate) fn planned() -> Kind {
        Kind::new(PLANNED_KIND)
    }

    /// Whether this is the kind `planned`.
    pub fn is_planned(&self) -> bool {
        &*self.0 == PLANNED_KIND
    }

    /// The kind naming a register's home.
    pub(crate) fn register() -> Kind {
        Kind::new(REGISTER_KIND)
    }

    /// Whether this is the kind `register`.
    pub fn is_register(&self) -> bool {
        &*self.0 == REGISTER_KIND
    }

    /// Whether the id is a path under the anchor, rather than an entity's id: `path` and
    /// `planned`, the two kinds the tree defines rather than a register.
    pub fn takes_a_path(&self) -> bool {
        self.is_path() || self.is_planned()
    }

    /// The word a reference spells.
    pub fn name(&self) -> &str {
        &self.0
    }

    /// Whether this is a harness kind, cited with no anchor.
    pub fn is_harness(&self) -> bool {
        HARNESS_KINDS.contains(&&*self.0)
    }

    /// Whether this kind's entities have names of their own, a skill or an agent, rather than
    /// sections alone.
    pub fn is_named(&self) -> bool {
        &*self.0 == SKILL_KIND || &*self.0 == AGENT_KIND
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The reserved anchor word for a path deliberately not resolvable in this tree.
///
/// A declared anchor may not take this name, which `manifest::resolve_anchors` asserts.
pub(crate) const ESCAPE_ANCHOR: &str = "elsewhere";

/// The reserved anchor for every component's own copy of a path.
pub const EVERY_ANCHOR: &str = "*";

/// The reserved name of the anchor the tool constructs at the plans directory.
pub(crate) const PLANS_ANCHOR: &str = "plans";

/// Whether a word is reserved by the tool, so no declared anchor and no plan may wear it: the
/// two words of the `path` kind, and the plans anchor's name.
pub fn is_reserved_anchor(word: &str) -> bool {
    word == ESCAPE_ANCHOR || word == EVERY_ANCHOR || word == PLANS_ANCHOR
}

/// Whether a word is a kind's name in a project whose registers are `registers`: `path`,
/// `planned`, `register`, a harness kind, whatever the harness, or a register's name.
///
/// No anchor may wear one. The head of a reference is asked for a kind before an anchor, so an
/// anchor named like a kind would be shadowed there, so every such name is refused for anything
/// that can be an anchor, a Component, a location or a plan, per
/// `design@model@kind-names-refused-as-anchors`.
pub(crate) fn is_kind_name(word: &str, registers: &Registers) -> bool {
    word == PATH_KIND
        || word == PLANNED_KIND
        || word == REGISTER_KIND
        || HARNESS_KINDS.contains(&word)
        || registers.by_name(word).is_some()
}

/// The shape an anchor name must have for a reference to be able to name it.
///
/// A name a reference cannot spell is one every pointer at it misses silently, so the check
/// over the declaration asks this rather than assuming it.
static ANCHOR_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\.?[A-Za-z0-9][A-Za-z0-9._-]*$").unwrap());

/// The id grammar of one or more segments, which a register's name and its directory keep: they
/// are a kind and a home a reference names, not ids a lint reads in prose.
static ENTITY_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]+(?:-[a-z0-9]+)*$").unwrap());

/// The shape an entry's id must have: two segments or more, so that no defined id is an ordinary
/// word, which the lints on ids would then report wherever the word is written.
static ENTRY_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]+(?:-[a-z0-9]+)+$").unwrap());

/// Can a reference name an anchor called this.
pub fn is_anchor_name(name: &str) -> bool {
    ANCHOR_NAME.is_match(name)
}

/// Can a register be given this name, or its home this directory.
pub fn is_entity_id(id: &str) -> bool {
    ENTITY_ID.is_match(id)
}

/// Can an entry be given this id: a register entry, a plan document or item, a skill, an agent or
/// a section.
pub fn is_entry_id(id: &str) -> bool {
    ENTRY_ID.is_match(id)
}

/// Where one register's entries live, for one anchor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    /// The single-file shape of a heading register. Not a shape a file register has.
    pub file: PathBuf,
    /// The directory shape: a heading register's subdocuments, or a file register's entries.
    pub dir: PathBuf,
    /// The head of the directory shape. It defines nothing.
    pub readme: PathBuf,
    /// A file register's generated listing.
    pub index: PathBuf,
    /// A file register's per-instance options.
    pub config: PathBuf,
    /// The register's shape, which says which of these paths the home uses.
    pub shape: Shape,
}

/// A named directory carrying registers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Anchor {
    /// The one word a reference names it by.
    pub name: String,
    /// Project-relative, and empty for the component at the root.
    pub path: PathBuf,
    /// Where its register homes sit: `<path>/docs` for a component, `<path>` for a location.
    pub home_base: PathBuf,
    /// The registers it carries, by name. `path` is carried by every anchor and is not listed.
    pub registers: Vec<String>,
    /// Whether it is a component, which owes the compiled-in documents beside its registers.
    pub is_component: bool,
    /// Which location the tool constructs this is, or `None` for a declared anchor.
    pub constructed: Option<Constructed>,
    /// For an entry of a Directory register, the register and the anchor whose home holds it.
    pub entry_of: Option<EntryOf>,
}

/// The Directory register an entry anchor is an entry of, and the anchor that carries it: what a
/// reference to the entry as a whole names, `<register>@<parent>@<entry>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryOf {
    /// The Directory register's name.
    pub register: String,
    /// The name of the anchor whose home holds the entry.
    pub parent: String,
}

/// The locations the tool constructs rather than a manifest row declares.
///
/// Each is a location in every respect but those this names, each a decision of the plans
/// layout: what `plans` owes, where a plan keeps its registers, and which kinds it carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Constructed {
    /// The anchor `plans` at the plans directory. It owes a `README.md` beside its two homes.
    Plans,
    /// One entry of a declared Directory register: a directory under the register's home holding
    /// a `README.md`. Each register it carries has its home at the anchor's own path.
    Entry,
    /// One plan document's directory: a spec of specs/, carrying the four item registers, or a
    /// milestone, carrying its slices beside them. It carries no `path` kind, since a plan
    /// document is cited by its kind. A slice's directory is no anchor: its milestone owns every
    /// file under its own directory, so it owns the slices' items.
    Plan(PlanKind),
}

/// The names of the four item registers, as an anchor lists them.
fn item_registers() -> impl Iterator<Item = String> {
    ITEM_REGISTERS.iter().map(|(name, _, _)| name.to_string())
}

impl Anchor {
    /// A component: every component-scoped register, and each `opt-in` one the project attaches
    /// to it, homes under `docs/`; the root carries each root-scoped one besides.
    pub(crate) fn component(name: &str, path: &Path, registers: &Registers) -> Self {
        Self {
            name: name.to_string(),
            path: path.to_path_buf(),
            home_base: path.join("docs"),
            registers: registers
                .carried_by_component(name, path.as_os_str().is_empty())
                .map(|r| r.name.clone())
                .collect(),
            is_component: true,
            constructed: None,
            entry_of: None,
        }
    }

    /// A location: the registers it declares, homes directly under its own path, or at it for a
    /// register declared with `dir = "."`.
    pub(crate) fn location(name: &str, path: &Path, registers: Vec<String>) -> Self {
        Self {
            name: name.to_string(),
            path: path.to_path_buf(),
            home_base: path.to_path_buf(),
            registers,
            is_component: false,
            constructed: None,
            entry_of: None,
        }
    }

    /// The anchor `plans`, carrying the two plan registers.
    pub(crate) fn plans() -> Self {
        Self {
            constructed: Some(Constructed::Plans),
            ..Self::location(
                PLANS_ANCHOR,
                Path::new(PLANS_DIR),
                vec![SPEC_REGISTER.to_string(), MILESTONE_REGISTER.to_string()],
            )
        }
    }

    /// The anchor of one entry of a Directory register held by the anchor `parent`, carrying
    /// what the register's `carries` names, each at the anchor's own path.
    pub(crate) fn entry(name: &str, path: &Path, register: &Register, parent: &str) -> Self {
        Self {
            constructed: Some(Constructed::Entry),
            entry_of: Some(EntryOf {
                register: register.name.clone(),
                parent: parent.to_string(),
            }),
            ..Self::location(name, path, register.carries.clone())
        }
    }

    /// The anchor of one spec's directory, carrying the items.
    pub(crate) fn spec(name: &str, path: &Path) -> Self {
        Self {
            constructed: Some(Constructed::Plan(PlanKind::Spec)),
            entry_of: Some(EntryOf {
                register: SPEC_REGISTER.to_string(),
                parent: PLANS_ANCHOR.to_string(),
            }),
            ..Self::location(name, path, item_registers().collect())
        }
    }

    /// The anchor of one milestone's directory, carrying its slices and the items.
    pub(crate) fn milestone(name: &str, path: &Path, register: &Register) -> Self {
        Self {
            constructed: Some(Constructed::Plan(PlanKind::Milestone)),
            entry_of: Some(EntryOf {
                register: MILESTONE_REGISTER.to_string(),
                parent: PLANS_ANCHOR.to_string(),
            }),
            ..Self::location(name, path, register.carries.clone())
        }
    }

    /// Whether this is a milestone anchor.
    pub fn is_milestone(&self) -> bool {
        self.constructed == Some(Constructed::Plan(PlanKind::Milestone))
    }

    /// Whether this is the anchor of an entry of a declared Directory register.
    pub(crate) fn is_entry(&self) -> bool {
        self.constructed == Some(Constructed::Entry)
    }

    /// Whether this is an entry anchor held directly by the home `dir` of `register`.
    pub fn is_entry_in(&self, register: &str, dir: &Path) -> bool {
        self.entry_of
            .as_ref()
            .is_some_and(|e| e.register == register)
            && self.path.parent() == Some(dir)
    }

    /// Whether this is a plan anchor, a milestone or a spec: it carries the item registers and
    /// no `path` kind.
    pub fn is_plan(&self) -> bool {
        matches!(self.constructed, Some(Constructed::Plan(_)))
    }

    /// How a reference names this anchor as a whole, where it is an entry: a milestone as
    /// `milestone@plans@<id>`, any other entry as `<register>@<parent>@<id>`.
    pub(crate) fn entry_form(&self) -> Option<String> {
        self.entry_of
            .as_ref()
            .map(|e| format!("{}@{}@{}", e.register, e.parent, self.name))
    }

    /// The level-two sections the `README.md` of an entry of `register` owes at this anchor: a
    /// slice, a `spec` entry of a milestone, owes the slice sections, and every other entry its
    /// register's own. One register owes a list per anchor here, as `home_of` gives its home.
    pub fn sections_of(&self, register: &Register) -> Vec<String> {
        if self.is_milestone() && register.name == SPEC_REGISTER {
            return SLICE_SECTIONS.iter().map(|s| s.to_string()).collect();
        }
        register.sections.clone()
    }

    /// Whether this is the component at the project root.
    pub(crate) fn is_root(&self) -> bool {
        self.path.as_os_str().is_empty()
    }

    /// Whether a reference of this kind may anchor here. Every anchor carries `path` but a
    /// plan anchor, whose documents are cited by their kind.
    pub(crate) fn carries(&self, kind: &Kind) -> bool {
        if kind.takes_a_path() {
            return !self.is_plan();
        }
        self.registers.iter().any(|r| r == kind.name())
    }

    /// The home of one register here, given that register's declaration.
    ///
    /// An entry keeps each register it carries at its own path, so a heading register's single
    /// file, and the File shape's retired one, is the `<id>.md` beside the entry directory; a
    /// register declared at its carrier's path has its home at the anchor's own directory too. A
    /// plan anchor keeps what it carries in its own directory, which has no single-file shape: an
    /// item register's home is the plan's own documents, which no check asserts, and a
    /// milestone's slices are directories of its own.
    pub fn home_of(&self, register: &Register) -> Home {
        let (dir, file) = if self.is_plan() {
            (self.path.clone(), self.path.clone())
        } else if self.is_entry() {
            (self.path.clone(), self.path.with_extension("md"))
        } else if register.dir == CARRIER_DIR {
            // A register at its carrier's own path has no single-file shape: `<path>.md` would
            // sit outside the carrier, in its parent. The directory stands in for it, and a
            // directory is never the file a check of that shape looks for.
            (self.home_base.clone(), self.home_base.clone())
        } else {
            (
                register.home_in(&self.home_base),
                self.home_base.join(format!("{}.md", register.dir)),
            )
        };
        Home {
            file,
            readme: dir.join("README.md"),
            index: dir.join("index.md"),
            config: dir.join("register.toml"),
            dir,
            shape: register.shape,
        }
    }
}

/// Every anchor of a project, and the registers they carry.
#[derive(Clone, Debug)]
pub struct Anchors {
    list: Vec<Anchor>,
    registers: Registers,
    /// Historical definitions, historical silence, or actionable migration findings.
    sections: SectionPolicy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SectionPolicy {
    Installed,
    Absent,
    Retired,
}

impl Anchors {
    /// The anchors of one tree: the components and locations its manifest declares, then the
    /// anchor `plans`, one anchor per milestone's directory and per entry directory of a declared
    /// Directory register, and one per spec's directory the tree holds. A slice's directory is
    /// none.
    ///
    /// **`paths` is the tree's listing**, files and directories or files alone: the entry and
    /// spec anchors are read off it, so every caller that builds the anchors of a tree hands in
    /// that tree's own paths, a commit's included. An entry whose name `placed_entries`
    /// refuses is no anchor, and `tree` reports it.
    pub fn of<'a>(manifest: &Manifest, paths: impl IntoIterator<Item = &'a PathBuf>) -> Self {
        let registers = manifest.registers().clone();
        let mut list: Vec<Anchor> = manifest
            .components()
            .all()
            .iter()
            .map(|c| Anchor::component(&c.name, &c.path, &registers))
            .collect();
        for (name, decl) in manifest.locations() {
            list.push(Anchor::location(name, &decl.path, decl.registers.clone()));
        }
        let paths: Vec<&PathBuf> = paths.into_iter().collect();
        if manifest.plans() {
            list.push(Anchor::plans());
        }
        // Every entry of every Directory register, a milestone first, in the order that decides
        // which of two entries of one name is the anchor; a refused one is `tree`'s
        // finding, per `design@model@a-placed-name-reads-as-nothing-else`.
        let placed = placed_entries(manifest, &paths);
        for entry in placed.iter().filter(|e| e.refusal.is_none()) {
            if let Some(register) = registers.by_name(&entry.register) {
                list.push(if entry.register == MILESTONE_REGISTER {
                    Anchor::milestone(&entry.name, &entry.path, register)
                } else {
                    Anchor::entry(&entry.name, &entry.path, register, &entry.parent)
                });
            }
        }
        if manifest.plans() {
            // A spec whose name a milestone refusal would refuse, or that a milestone also
            // holds, is no anchor: one name gives one anchor, and the milestone keeps it. The
            // collision is a finding of phase 2.
            let milestones = milestone_dirs(paths.iter().copied());
            for (name, path) in crate::plan::spec_dirs(paths.iter().copied()) {
                if milestone_refusal(&name, manifest).is_none() && !milestones.contains_key(&name) {
                    list.push(Anchor::spec(&name, &path));
                }
            }
        }
        Self {
            list,
            registers,
            sections: if manifest.shared_entry() {
                SectionPolicy::Retired
            } else if manifest.installed_suite() {
                SectionPolicy::Installed
            } else {
                SectionPolicy::Absent
            },
        }
    }

    /// The anchors of a manifest over a tree that places no milestone, for a test about the
    /// declared anchors alone.
    #[cfg(test)]
    pub(crate) fn declared(manifest: &Manifest) -> Self {
        Self::of(manifest, &[] as &[PathBuf])
    }

    /// Anchors stated directly, for a test that needs a register list no component has.
    #[cfg(test)]
    pub(crate) fn from_list(list: Vec<Anchor>, registers: Registers) -> Self {
        Self {
            list,
            registers,
            sections: SectionPolicy::Absent,
        }
    }

    /// Whether the harness kinds are kinds here: the project serves the `claude` harness.
    pub(crate) fn serves_harness(&self) -> bool {
        self.sections == SectionPolicy::Installed
    }

    /// Every anchor, in the order [`Anchors::of`] builds them.
    pub fn all(&self) -> &[Anchor] {
        &self.list
    }

    /// Every register of the manifest the anchors were built from.
    pub fn registers(&self) -> &Registers {
        &self.registers
    }

    /// The kind a word names: a declared register, `path`, `planned`, `register`, or a harness
    /// kind where the project serves the `claude` harness.
    ///
    /// Under no harness the four words name no kind, so a span headed by one is silent, as any
    /// span whose head is no kind and no anchor: the project has no agent configuration for it to
    /// point into.
    pub fn kind(&self, word: &str) -> Option<Kind> {
        if word == PATH_KIND {
            return Some(Kind::path());
        }
        if word == PLANNED_KIND {
            return Some(Kind::planned());
        }
        if word == REGISTER_KIND {
            return Some(Kind::register());
        }
        if self.serves_harness() && HARNESS_KINDS.contains(&word) {
            return Some(Kind::new(word));
        }
        self.registers.by_name(word).map(|r| Kind::new(&r.name))
    }

    /// Every kind name, comma-separated, as a finding lists them.
    pub fn kinds_listed(&self) -> String {
        let mut names: Vec<&str> = self
            .registers
            .all()
            .iter()
            .map(|r| r.name.as_str())
            .collect();
        names.push(PATH_KIND);
        names.push(PLANNED_KIND);
        names.push(REGISTER_KIND);
        if self.serves_harness() {
            names.extend(HARNESS_KINDS);
        }
        names.join(", ")
    }

    /// The anchor a document belongs to: the deepest whose path holds it, and the root where
    /// none does. The root's path is empty and is a prefix of every path, which is what makes
    /// it the fallback rather than a case.
    ///
    /// **Locations count here, and that is the point.** A location sits inside a component —
    /// as both of thaum's do — and its register homes are its own, so a document under
    /// it belongs to it and not to the component above. A component inside a location would
    /// make the two ambiguous, and `manifest::collides` refuses one.
    ///
    /// # Panics
    ///
    /// Panics when no anchor sits at the root. [`Anchors::of`] always builds the root
    /// component, whose empty path is a prefix of every path, so anchors it built never panic.
    pub fn owning(&self, rel: &Path) -> &Anchor {
        // Depth first, and a component on a tie: two anchors at one path is a declaration
        // `manifest::collides` refuses, and until it is repaired the component keeps its own
        // documents rather than every slug in them being reported as misplaced.
        self.list
            .iter()
            .filter(|a| rel.starts_with(&a.path))
            .max_by_key(|a| (a.path.components().count(), a.is_component))
            .expect("the anchor at the root is a prefix of every path")
    }

    /// The name of the anchor at the project's root, which a reference to a root-scoped register
    /// is read at.
    ///
    /// # Panics
    ///
    /// Panics when no anchor sits at the root. [`Anchors::of`] always builds the root
    /// component, so anchors it built never panic.
    pub fn root_name(&self) -> &str {
        &self
            .list
            .iter()
            .find(|a| a.is_root())
            .expect("the root is always an anchor")
            .name
    }

    /// The anchor a reference names, or `None` where nothing declares that name.
    pub fn by_name(&self, name: &str) -> Option<&Anchor> {
        self.list.iter().find(|a| a.name == name)
    }

    /// Every anchor name, comma-separated, as a finding lists them.
    pub fn listed(&self) -> String {
        self.list
            .iter()
            .map(|a| a.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Whether `word` could stand in the anchor position of some reference: a declared
    /// anchor, or a word the tool reserves.
    ///
    /// The name of an anchor the tree places, an entry or a spec, is not one: the retired form
    /// this answers for is a path written with no kind, from before any such anchor existed, so
    /// no such span ever named one. Its name comes from the tree, so counting it would turn an
    /// email address or a git remote in an unrelated document into a finding the moment an entry
    /// of that name is created.
    pub fn is_anchor_word(&self, word: &str) -> bool {
        is_reserved_anchor(word)
            || self
                .by_name(word)
                .is_some_and(|a| !a.is_plan() && !a.is_entry())
    }

    /// Whether `rel` is an entry of `anchor`'s file register: a file the anchor owns.
    ///
    /// Every filter that decides whether a file is an entry of a File register asks this, so a
    /// file an anchor nested in the home owns is never read as an entry of it.
    pub fn owns_entry(&self, anchor: &Anchor, rel: &Path) -> bool {
        self.owning(rel).path == anchor.path
    }

    /// The register home an anchor keeps one register in, or `None` where it carries none.
    pub fn home(&self, anchor: &Anchor, kind: &Kind) -> Option<Home> {
        if !anchor.carries(kind) {
            return None;
        }
        self.registers
            .by_name(kind.name())
            .map(|r| anchor.home_of(r))
    }

    /// Every register instance of the project: an anchor, the register, and its home.
    pub fn instances(&self) -> Vec<(&Anchor, &Register, Home)> {
        let mut out = Vec::new();
        for anchor in &self.list {
            for name in &anchor.registers {
                if let Some(register) = self.registers.by_name(name) {
                    out.push((anchor, register, anchor.home_of(register)));
                }
            }
        }
        out
    }

    /// Whether a component-relative path is a required document name that the generic anchor
    /// `path@*@<path>` accepts whether or not any component carries it yet, and whether it is a
    /// directory.
    ///
    /// The compiled-in document set, and a file register's README and generated index, which are
    /// files inside a home rather than the home. A register's home itself is no `path` target at
    /// all: [`Anchors::generic_home_target`] answers for it first, and the reference names it by
    /// the `register` kind, per `design@model@generic-anchor-names-every-component-copy`.
    pub(crate) fn required_kind(&self, path: &str) -> Option<bool> {
        if COMPONENT_DOCUMENTS.contains(&path) {
            return Some(false);
        }
        for register in self.registers.component_scoped() {
            let dir = &register.dir;
            if register.shape != Shape::Heading
                && (path == format!("docs/{dir}/README.md")
                    || path == format!("docs/{dir}/index.md"))
            {
                return Some(false);
            }
        }
        None
    }

    /// The anchor and the register whose home a project-relative target is, or `None`: a heading
    /// register's file, its directory or that directory's README, which is the home's head; a file
    /// or directory register's directory. A plan anchor's registers are cited by the plan
    /// document's kind, any other entry's homes are its own directory, which the entry's reference
    /// names, and an item register's home is a plan's documents, so none of them is a home target.
    ///
    /// The target is compared as a path, so a trailing slash or a suffix is the caller's to strip.
    pub(crate) fn home_target(&self, target: &Path) -> Option<(&Anchor, &Register)> {
        self.instances()
            .into_iter()
            .filter(|(a, r, _)| !a.is_plan() && !a.is_entry() && r.shape != Shape::Section)
            .find(|(_, r, home)| match r.shape {
                Shape::Heading => {
                    target == home.file || target == home.dir || target == home.readme
                }
                _ => target == home.dir,
            })
            .map(|(a, r, _)| (a, r))
    }

    /// The component-scoped register whose home a component-relative path is, under the generic
    /// anchor `*`, by the shapes [`Anchors::home_target`] reads.
    pub(crate) fn generic_home_target(&self, path: &str) -> Option<&Register> {
        // A register attached to some Components keeps its home at the same place in each, so
        // its home under `*` is a home target too; so is the home of a register the root alone
        // carries, whose `*` copy is the root's, so that a path to it is reported as a home and
        // named by the `register` form, per `design@model@path-to-a-home-is-reported`.
        self.registers
            .all()
            .iter()
            .filter(|r| r.scope != crate::manifest::Scope::OptIn || !r.components.is_empty())
            .find(|r| {
                let dir = &r.dir;
                path == format!("docs/{dir}")
                    || (r.shape == Shape::Heading
                        && (path == format!("docs/{dir}.md")
                            || path == format!("docs/{dir}/README.md")))
            })
    }
}

/// One directory under a Directory register's home that holds a `README.md`: an entry the tree
/// places, with the reason it is no anchor, or `None` when it is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlacedEntry {
    /// The Directory register whose home holds it.
    pub register: String,
    /// The anchor that carries that home.
    pub parent: String,
    /// Its basename, the entry's id and the anchor's name.
    pub name: String,
    pub path: PathBuf,
    pub refusal: Option<EntryRefusal>,
}

/// Every entry of every Directory register the tree places, in the order that decides which of
/// two of one name is the anchor: the milestones first, then the declared Directory registers by
/// name, each register's entries by path, per `design@model@a-placed-name-reads-as-nothing-else`.
///
/// A name is refused by [`entry_refusal`], or because an earlier entry or a spec already holds
/// it: one name gives one anchor, and an entry and a spec are both anchors the tree places.
/// `paths` is the tree's listing, as for [`Anchors::of`].
pub(crate) fn placed_entries(manifest: &Manifest, paths: &[&PathBuf]) -> Vec<PlacedEntry> {
    let registers = manifest.registers();
    let mut out: Vec<PlacedEntry> = Vec::new();
    if manifest.plans() {
        let home = Path::new(PLANS_DIR).join(MILESTONES_HOME);
        for (name, path) in directory_entries(&home, paths.iter().copied()) {
            let refusal = milestone_refusal(&name, manifest);
            out.push(PlacedEntry {
                register: MILESTONE_REGISTER.to_string(),
                parent: PLANS_ANCHOR.to_string(),
                name,
                path,
                refusal,
            });
        }
    }
    // A spec is placed by the plans layout beside the milestones, and keeps its name against every
    // declared entry; a spec that is no anchor, as `Anchors::of` judges it, holds no name.
    let mut specs: Vec<String> = Vec::new();
    if manifest.plans() {
        for (name, _) in crate::plan::spec_dirs(paths.iter().copied()) {
            if milestone_refusal(&name, manifest).is_none() && !out.iter().any(|e| e.name == name) {
                specs.push(name);
            }
        }
    }
    let mut declared: Vec<&Register> = registers
        .all()
        .iter()
        .filter(|r| r.shape == Shape::Directory && !r.built_in)
        .collect();
    declared.sort_by(|a, b| a.name.cmp(&b.name));
    for register in declared {
        let mut homes: Vec<(String, PathBuf)> = Vec::new();
        for component in manifest.components().all() {
            if register.scope == crate::manifest::Scope::Component
                || register.components.contains(&component.name)
            {
                let base = component.path.join("docs");
                homes.push((component.name.clone(), register.home_in(&base)));
            }
        }
        for (name, decl) in manifest.locations() {
            if decl.registers.contains(&register.name) {
                homes.push((name.clone(), register.home_in(&decl.path)));
            }
        }
        let mut found: Vec<(PathBuf, String, String)> = Vec::new();
        for (parent, home) in &homes {
            for (name, path) in directory_entries(home, paths.iter().copied()) {
                found.push((path, name, parent.clone()));
            }
        }
        found.sort();
        for (path, name, parent) in found {
            let refusal = entry_refusal(&name, manifest).or_else(|| {
                if let Some(other) = out.iter().find(|e| e.name == name && e.refusal.is_none()) {
                    Some(if other.register == MILESTONE_REGISTER {
                        EntryRefusal::MilestoneName
                    } else {
                        EntryRefusal::EntryName(other.register.clone())
                    })
                } else if specs.contains(&name) {
                    Some(EntryRefusal::SpecName)
                } else {
                    None
                }
            });
            out.push(PlacedEntry {
                register: register.name.clone(),
                parent,
                name,
                path,
                refusal,
            });
        }
    }
    out
}

/// Each directory directly under the milestones home that holds a `README.md`, by basename:
/// the milestone anchors a tree places, before [`milestone_refusal`] judges their names.
///
/// A directory with no `README.md` is no milestone, and `tree` reports it. So is one
/// whose `README.md` is a directory: a listing of files and directories holds that path too,
/// and a listing of files alone does not, so it is read off what sits under it. Every caller
/// then builds the same anchors, whichever listing it holds.
pub(crate) fn milestone_dirs<'a>(
    paths: impl IntoIterator<Item = &'a PathBuf>,
) -> BTreeMap<String, PathBuf> {
    directory_entries(&Path::new(PLANS_DIR).join(MILESTONES_HOME), paths)
}

/// Each directory directly under the Directory home `home` that holds a `README.md`, by
/// basename, as [`milestone_dirs`] reads the milestones home.
pub(crate) fn directory_entries<'a>(
    home: &Path,
    paths: impl IntoIterator<Item = &'a PathBuf>,
) -> BTreeMap<String, PathBuf> {
    let mut out = BTreeMap::new();
    let mut not_files = Vec::new();
    for path in paths {
        let Ok(inside) = path.strip_prefix(home) else {
            continue;
        };
        let parts: Vec<_> = inside.components().collect();
        match parts.as_slice() {
            [dir, readme] if readme.as_os_str() == "README.md" => {
                let name = dir.as_os_str().to_string_lossy().into_owned();
                out.insert(name, home.join(dir));
            }
            [dir, readme, _, ..] if readme.as_os_str() == "README.md" => {
                not_files.push(dir.as_os_str().to_string_lossy().into_owned());
            }
            _ => {}
        }
    }
    for name in not_files {
        out.remove(&name);
    }
    out
}

/// Why a milestone directory's name makes it no anchor, or `None` when it is one.
///
/// A milestone is cited `spec@<id>@<slice>` and `milestone@plans@<id>`, so its name is an entry
/// id, of two segments or more, and it is no other anchor's name and no reserved word, or a reference would read as the
/// other anchor, per `design@model@a-placed-name-reads-as-nothing-else`. Judged against the anchors the manifest
/// accepted.
pub(crate) fn milestone_refusal(name: &str, manifest: &Manifest) -> Option<EntryRefusal> {
    entry_refusal(name, manifest)
}

/// Why an entry directory's name makes it no anchor, whatever else the tree holds, or `None`
/// when it may be one.
///
/// An entry is cited `<register>@<parent>@<id>`, and its name stands in the anchor position of
/// every reference to what it carries, so it is an entry id, of two segments or more, and no other
/// anchor's name and no reserved word, per `design@model@a-placed-name-reads-as-nothing-else`. A
/// name another entry already holds is [`placed_entries`]' question.
pub(crate) fn entry_refusal(name: &str, manifest: &Manifest) -> Option<EntryRefusal> {
    // The grammar comes first, and it refuses every one-word name, `index` among them, which
    // would read as the home's own generated listing beside the entry's `<id>.md`.
    if !is_entry_id(name) {
        return Some(EntryRefusal::NotAnId);
    }
    // Every reserved word has one segment today, so the grammar refuses it first; the list is the
    // tool's own and may gain a word the grammar admits.
    if is_reserved_anchor(name) {
        return Some(EntryRefusal::Reserved);
    }
    if is_kind_name(name, manifest.registers()) {
        return Some(EntryRefusal::KindName);
    }
    if manifest.components().all().iter().any(|c| c.name == name) {
        return Some(EntryRefusal::ComponentName);
    }
    if manifest.locations().contains_key(name) {
        return Some(EntryRefusal::LocationName);
    }
    None
}

/// Where something was written.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Site {
    /// The document's project-relative path.
    pub file: PathBuf,
    /// The one-based line, as an editor counts.
    pub line: u32,
}

impl fmt::Display for Site {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", slashed(&self.file), self.line)
    }
}

/// The repair of a malformed span whose reason names no more specific one.
const GENERIC_REPAIR: &str = "write `<kind>@<anchor>@<id>`, and for a path `path@<anchor>@<path>`";

/// What a backticked `@` span is, under the candidate rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Candidate<'a> {
    /// A well-formed reference: kind, anchor word as written, id as written.
    Reference {
        /// The kind its first segment names.
        kind: Kind,
        /// The anchor word as written; for a register the project's root alone carries, which
        /// names no anchor, the root's name.
        anchor: &'a str,
        /// The id as written.
        id: &'a str,
    },
    /// A known kind followed by the wrong number of segments, or an empty one.
    Malformed {
        /// What is wrong with the segments, naming no repair.
        why: &'static str,
        /// The form to write instead.
        repair: &'static str,
    },
    /// The head is an anchor, or a reserved anchor, where a kind goes: the old form.
    AnchorInKindPosition {
        /// The first segment, as written.
        head: &'a str,
    },
    /// The head is neither a kind nor an anchor. Not a reference; silent.
    NotOne,
    /// A well-formed reference of a harness kind, which names no anchor. `owner` is the skill
    /// or the agent a section belongs to, and empty for a whole skill or agent and for a section
    /// of the primer or the root instructions; `id` is the name or the slug. The pair is the
    /// entity table's key below the kind.
    Harness {
        /// The harness kind its first segment names.
        kind: Kind,
        /// The skill or the agent a section belongs to; empty where there is none.
        owner: &'a str,
        /// The name, or the section's slug.
        id: &'a str,
    },
}

/// The reference that names the entry `id` of `kind` at `anchor`, as a document writes it:
/// `<kind>@<id>` where `anchor` is empty, as a whole skill's or agent's or a section of the primer
/// or the root instructions, and for a register the project's root alone carries, under its own
/// kind or as its home under `register`; `<kind>@<anchor>@<id>` for every other, a harness
/// section keyed by its skill's or agent's name included. Which registers the root alone carries
/// is read from the name, by `Registers::is_root_register_name`, so it needs no manifest.
pub fn spelled(kind: &str, anchor: &str, id: &str) -> String {
    let root_register = crate::manifest::Registers::is_root_register_name;
    if anchor.is_empty() || root_register(kind) || (kind == REGISTER_KIND && root_register(id)) {
        format!("{kind}@{id}")
    } else {
        format!("{kind}@{anchor}@{id}")
    }
}

/// The candidate rule and the segmentation, over one backticked span holding an `@`.
///
/// **Which spans are candidates.** The head — the text before the first `@` — is a known kind,
/// a declared anchor or a reserved anchor; anything else is not a reference and is silent, so
/// an email address or a git remote in backticks reports nothing unless the word before its first
/// `@` is a kind, a declared anchor or a reserved anchor. A typo inside the kind is
/// silent for the same reason, which `register@check@tripwire` guards.
///
/// **Segmentation.** Every kind but `path` and `planned` takes exactly three segments; those two
/// take an anchor and then everything after the second `@` as its id, so a path may hold an `@`.
/// An empty segment is malformed in either shape. A register the project's root alone carries,
/// and its home under `register`, take two segments and name no anchor: the reference is read at
/// the root's anchor, and the same reference written with an anchor is malformed, its repair the
/// form with none, per `design@model@root-register-reference-has-no-anchor` and
/// `design@model@anchored-root-register-reference-is-malformed`. The
/// arity is read from the kind and the register, never from the segment count alone.
pub fn candidate<'a>(span: &'a str, anchors: &'a Anchors) -> Candidate<'a> {
    let Some((head, rest)) = span.split_once('@') else {
        return Candidate::NotOne;
    };
    // An empty head in front of a path shape is the retired `@` escape, or a kind that
    // was never typed; either way a pointer that would otherwise leave every check. A
    // slashless `@word` is an annotation or a handle and stays silent.
    if head.is_empty() && rest.contains('/') {
        return Candidate::Malformed {
            why: "the kind segment is empty",
            repair: GENERIC_REPAIR,
        };
    }
    if anchors.sections == SectionPolicy::Retired && HARNESS_KINDS.contains(&head) {
        return Candidate::Malformed {
            why: "shared methodology is no longer a documentation entity",
            repair:
                "route to the relevant activity or cite a project record that makes the argument",
        };
    }
    let Some(kind) = anchors.kind(head) else {
        if anchors.is_anchor_word(head) {
            return Candidate::AnchorInKindPosition { head };
        }
        return Candidate::NotOne;
    };
    if kind.is_harness() {
        return harness_candidate(kind, rest);
    }
    if anchors.registers.is_root_register(kind.name()) {
        return root_register_candidate(kind, rest, anchors);
    }
    if kind.is_register() {
        // A line suffix or a fragment after the register's name is the resolver's to judge, which
        // tells the writer to drop it: tested as written, the span would read as two segments.
        let named = crate::resolver::without_suffix(rest).0;
        match rest.split_once('@') {
            None if anchors.registers.is_root_register(named) => {
                return Candidate::Reference {
                    kind,
                    anchor: anchors.root_name(),
                    id: rest,
                };
            }
            Some((_, id)) if anchors.registers.is_root_register(id) => {
                return Candidate::Malformed {
                    why: "an anchor segment before a register the project's root alone carries",
                    repair: "write `register@<register>` with no anchor: the root alone carries \
                             it, so its home is named by the register alone",
                };
            }
            _ => {}
        }
    }
    let Some((anchor, id)) = rest.split_once('@') else {
        return Candidate::Malformed {
            why: "two segments; a reference has three",
            repair: GENERIC_REPAIR,
        };
    };
    if anchor.is_empty() {
        return Candidate::Malformed {
            why: "the anchor segment is empty",
            repair: GENERIC_REPAIR,
        };
    }
    if id.is_empty() {
        // An empty id is most often a form named in prose, or, under a path kind, an anchor's
        // own directory, which has no spelling under its own name; each has a checked form to
        // name. The project root has no anchor above it, so the ancestor spelling excludes it.
        let repair = if kind.is_register() {
            "write the register's name, as `register@<anchor>@design`"
        } else if kind.takes_a_path() {
            "write the path: an illustration of a form writes it as a placeholder in angle \
             brackets, as `path@*@<path>`, and the directory of an anchor other than the root is \
             named from the anchor above it, as `path@<parent-anchor>@<dir>/`"
        } else {
            "write the entry's id: an illustration of a form writes it as a placeholder in angle \
             brackets, as `<kind>@<anchor>@<id>`"
        };
        return Candidate::Malformed {
            why: "the id segment is empty",
            repair,
        };
    }
    if !kind.takes_a_path() && id.contains('@') {
        return Candidate::Malformed {
            why: "four or more segments; a reference has three",
            repair: GENERIC_REPAIR,
        };
    }
    Candidate::Reference { kind, anchor, id }
}

/// The segmentation of a reference to a register the project's root alone carries, `rest` being
/// the span after the kind: one segment, the id, read at the root's anchor.
fn root_register_candidate<'a>(kind: Kind, rest: &'a str, anchors: &'a Anchors) -> Candidate<'a> {
    if rest.is_empty() {
        return Candidate::Malformed {
            why: "the id segment is empty",
            repair:
                "write the entry's id: an illustration of a form writes it as a placeholder in \
                     angle brackets, as `<kind>@<id>`",
        };
    }
    if rest.contains('@') {
        return Candidate::Malformed {
            why: "an anchor segment, where the register names none",
            repair: "write `<kind>@<id>` with no anchor: the project's root alone carries the \
                     register, so its entries are named by their id alone",
        };
    }
    Candidate::Reference {
        kind,
        anchor: anchors.root_name(),
        id: rest,
    }
}

/// The segmentation of a harness kind's reference, `rest` being the span after the kind.
///
/// A skill or an agent takes its name, and its name and a section's slug: two or three
/// segments. The primer and the root instructions take a slug alone: two segments. Any other
/// arity, or an empty segment, is malformed, with the forms the kind takes as its repair.
fn harness_candidate(kind: Kind, rest: &str) -> Candidate<'_> {
    let repair = match kind.name() {
        SKILL_KIND => {
            "write `skill@<name>` for a skill, or `skill@<name>@<slug>` for one of its \
                       sections"
        }
        AGENT_KIND => {
            "write `agent@<name>` for an agent, or `agent@<name>@<slug>` for one of its \
                       sections"
        }
        PRIMER_KIND => "write `primer@<slug>` for a section of the primer",
        _ => "write `instructions@<slug>` for a section of the root CLAUDE.md",
    };
    let segments: Vec<&str> = rest.split('@').collect();
    if segments.iter().any(|s| s.is_empty()) {
        return Candidate::Malformed {
            why: "a segment is empty",
            repair,
        };
    }
    match (kind.is_named(), segments.as_slice()) {
        (_, [id]) => Candidate::Harness {
            kind,
            owner: "",
            id,
        },
        (true, [owner, id]) => Candidate::Harness { kind, owner, id },
        (true, _) => Candidate::Malformed {
            why: "four or more segments; a skill or an agent is cited by its name and a section's \
                  slug",
            repair,
        },
        (false, _) => Candidate::Malformed {
            why: "three or more segments; the primer and the root CLAUDE.md are cited by a \
                  section's slug alone",
            repair,
        },
    }
}

/// Why a reference to a table kind resolves to nothing, or that it resolves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// The reference names a defined entry.
    Resolved,
    /// Nothing declares that anchor name.
    UnknownAnchor,
    /// The anchor exists and carries no register of that kind; the anchors that do.
    AnchorLacksRegister {
        /// The names of the anchors that carry the register.
        carriers: Vec<String>,
    },
    /// The anchor carries the register and defines no such id.
    Undefined,
    /// An item of a plan cited from a file outside that plan; the whole-document form that
    /// may be cited instead.
    OutsidePlan {
        /// The reference to the whole plan document.
        form: String,
    },
    /// A harvested slice cited from a file outside its milestone's directory; the milestone's
    /// whole-document form, which may be cited instead.
    Harvested {
        /// The reference to the whole milestone.
        form: String,
    },
}

/// The table: every entity defined in the walk, keyed by kind, anchor and id.
#[derive(Debug, Default)]
pub struct Entities {
    defined: BTreeMap<(Kind, String, String), Vec<Site>>,
    /// Misplaced, malformed and duplicate definitions, found while building.
    findings: Vec<ModelFinding>,
    /// The misplaced slugs among `findings`, whose repair names the reference forms of what the
    /// slug resolves to once the table is whole.
    misplaced: Vec<Misplaced>,
}

/// A slug written where it defines nothing, by the index of its finding.
///
/// Its writer meant a definition or a pointer, and the finding cannot tell which, so its repair
/// names both: the move, and the reference form of each entity the slug resolves to. The table is
/// whole only once every definition is read, a later document's and the harness's included, so
/// the forms are added at the end of `Entities::build`.
#[derive(Debug)]
struct Misplaced {
    index: usize,
    id: String,
    /// The plan whose document holds the slug: its items are cited only from inside it, so they
    /// are offered there and nowhere else.
    plan: Option<String>,
}

impl Entities {
    /// Read every definition out of the model and file it under its anchor and register.
    ///
    /// A heading register's entity is a slug ending a heading at the register's declared
    /// level, in one of that register's home shapes, owned by the deepest anchor whose path
    /// holds the document. A file register's entity is a file under the instance directory,
    /// its id the basename. A slug outside every heading home, at a heading of another level,
    /// in a table cell, at the head of a plain line or mid-line defines nothing and is
    /// reported as misplaced; a heading at the declared level that carries no slug is
    /// reported too, because it reads as an entry and nothing lists it.
    pub fn build(model: &Model, anchors: &Anchors) -> Self {
        let mut out = Self::default();
        out.heading_definitions(model, anchors);
        out.frozen_definitions(model, anchors);
        out.file_definitions(model, anchors);
        if anchors.serves_harness() {
            out.harness_definitions(model);
        }
        out.name_pointer_forms(anchors);
        out.report_duplicates(model);
        out
    }

    fn heading_definitions(&mut self, model: &Model, anchors: &Anchors) {
        for doc in model.documents() {
            // A section home of the harness is read by `harness_definitions`: its sections are
            // the harness kinds', whatever anchor holds the file.
            if anchors.serves_harness() && SectionHome::of(&doc.rel, &doc.text).is_some() {
                continue;
            }
            // Two passes produce this document's findings, and a reader walks it top to
            // bottom, so they are put in line order once both are done.
            let first = self.findings.len();
            let owner = anchors.owning(&doc.rel);
            if owner.constructed == Some(Constructed::Plans)
                && crate::plan::is_plan_position(&doc.rel)
            {
                self.unanchored_plan(doc, owner);
                continue;
            }
            if owner.is_plan() && doc.is_markdown() {
                self.item_definitions(doc, owner, anchors);
                self.sort_from(first);
                continue;
            }
            let home = register_of(anchors, owner, &doc.rel);
            if let Some(Ok(register)) = home {
                self.unslugged_headings(doc, register);
            }
            for l in &doc.observations {
                let Observation::SlugDef { id, site } = &l.what else {
                    continue;
                };
                let misplaced = |at: Misplacement| {
                    ModelFinding::from(Found::at(
                        EntityFinding::MisplacedSlug {
                            id: id.clone(),
                            at,
                            homes: heading_homes(anchors, owner),
                            forms: Vec::new(),
                        },
                        &doc.rel,
                        l.line,
                    ))
                };
                let level = match site {
                    SlugSite::Heading(level) => *level,
                    SlugSite::Cell => {
                        self.push_misplaced(misplaced(Misplacement::Cell), id, None);
                        continue;
                    }
                    SlugSite::LineHead => {
                        self.push_misplaced(misplaced(Misplacement::LineHead), id, None);
                        continue;
                    }
                    SlugSite::Inline => {
                        self.push_misplaced(misplaced(Misplacement::Inline), id, None);
                        continue;
                    }
                };
                match &home {
                    Some(Ok(register)) if register.level == Some(level) => {
                        self.findings.extend(one_segment(&doc.rel, l.line, id));
                        self.defined
                            .entry((Kind::new(&register.name), owner.name.clone(), id.clone()))
                            .or_default()
                            .push(Site {
                                file: doc.rel.clone(),
                                line: l.line,
                            })
                    }
                    Some(Ok(_)) => {
                        self.push_misplaced(misplaced(Misplacement::Level(level)), id, None)
                    }
                    Some(Err(dir)) => {
                        let f = misplaced(Misplacement::DirectoryReadme(dir.clone()));
                        self.push_misplaced(f, id, None)
                    }
                    None => {
                        let f = misplaced(Misplacement::NoHome {
                            file: doc.rel.clone(),
                            owner: owner.name.clone(),
                        });
                        self.push_misplaced(f, id, None)
                    }
                }
            }
            self.sort_from(first);
        }
    }

    /// The items the frozen files define, under the milestone that owns each, with no finding:
    /// a frozen file is judged while it is live, and reports nothing once it is frozen, as an
    /// installed copy reports nothing. A live item that reuses one of its ids is still the
    /// duplicate finding, at the live site.
    fn frozen_definitions(&mut self, model: &Model, anchors: &Anchors) {
        for doc in model.frozen() {
            let owner = anchors.owning(&doc.rel);
            if !owner.is_plan() {
                continue;
            }
            let (findings, misplaced) = (self.findings.len(), self.misplaced.len());
            self.item_definitions(doc, owner, anchors);
            self.findings.truncate(findings);
            self.misplaced.truncate(misplaced);
        }
    }

    /// The items of one plan document: a slug ending a level-three heading under one of the
    /// four item sections defines an entry of that section's register, in the plan anchor
    /// that owns the document.
    ///
    /// The section is the level-two heading in force above the slug's line, read from the
    /// heading observations the scanner records, so a fenced heading neither opens a section
    /// nor defines anything. Only the item sections owe slugs: a level-three heading anywhere
    /// else in a plan document is section text, and a slug anywhere else defines nothing.
    fn item_definitions(
        &mut self,
        doc: &crate::model::Document,
        owner: &Anchor,
        anchors: &Anchors,
    ) {
        let items: Vec<&Register> = owner
            .registers
            .iter()
            .filter_map(|n| anchors.registers().by_name(n))
            .filter(|r| r.shape == Shape::Section)
            .collect();
        let headings: Vec<(u32, u8, &str)> = doc
            .observations
            .iter()
            .filter_map(|l| match &l.what {
                Observation::Heading { level, text } => Some((l.line, *level, text.as_str())),
                _ => None,
            })
            .collect();
        // The register whose section is in force at a line: the last heading of level one or
        // two above it, when that heading is an item section.
        let section_at = |line: u32| -> Option<&Register> {
            let (_, level, text) = headings
                .iter()
                .rev()
                .find(|(l, level, _)| *l < line && *level <= 2)?;
            if *level != 2 {
                return None;
            }
            items
                .iter()
                .copied()
                .find(|r| r.section.as_deref() == Some(*text))
        };
        let slugged: std::collections::HashSet<u32> = doc
            .observations
            .iter()
            .filter(|l| matches!(l.what, Observation::SlugDef { .. }))
            .map(|l| l.line)
            .collect();
        for (line, level, text) in &headings {
            if *level != 3 || slugged.contains(line) {
                continue;
            }
            if let Some(register) = section_at(*line) {
                self.findings.push(
                    Found::at(
                        EntityFinding::UnsluggedItem {
                            text: text.to_string(),
                            section: register.section.clone().unwrap_or_default(),
                            register: register.name.clone(),
                        },
                        &doc.rel,
                        *line,
                    )
                    .into(),
                );
            }
        }
        let sections: Vec<String> = items.iter().filter_map(|r| r.section.clone()).collect();
        for l in &doc.observations {
            let Observation::SlugDef { id, site } = &l.what else {
                continue;
            };
            let register = match site {
                SlugSite::Heading(3) => section_at(l.line),
                _ => None,
            };
            // A slug at another level inside an item section is misplaced for its level, not
            // for its section.
            if let (None, SlugSite::Heading(level), Some(section)) =
                (register, site, section_at(l.line))
            {
                let f = Found::at(
                    EntityFinding::MisplacedItemLevel {
                        id: id.clone(),
                        level: *level,
                        section: section.section.clone().unwrap_or_default(),
                        forms: Vec::new(),
                    },
                    &doc.rel,
                    l.line,
                );
                self.push_misplaced(f.into(), id, Some(&owner.name));
                continue;
            }
            match register {
                Some(register) => {
                    self.findings.extend(one_segment(&doc.rel, l.line, id));
                    self.defined
                        .entry((Kind::new(&register.name), owner.name.clone(), id.clone()))
                        .or_default()
                        .push(Site {
                            file: doc.rel.clone(),
                            line: l.line,
                        })
                }
                None => {
                    // A slug off a heading is misplaced for its site, wherever it stands: inside
                    // an item section as well as outside one.
                    let f = Found::at(
                        EntityFinding::MisplacedItem {
                            id: id.clone(),
                            at: *site,
                            plan: owner.name.clone(),
                            sections: sections.clone(),
                            forms: Vec::new(),
                        },
                        &doc.rel,
                        l.line,
                    );
                    self.push_misplaced(f.into(), id, Some(&owner.name));
                }
            }
        }
    }

    /// The slugs of a plan document whose plan is no anchor: a spec or a milestone whose name
    /// the plans layout refuses, or that another plan holds. One finding per slug, naming the
    /// cause, which phase 2 or phase 3 reports on the name itself, rather than a repair that
    /// sends the reader to move each slug.
    fn unanchored_plan(&mut self, doc: &crate::model::Document, owner: &Anchor) {
        for l in &doc.observations {
            let Observation::SlugDef { id, .. } = &l.what else {
                continue;
            };
            self.findings.push(
                Found::at(
                    EntityFinding::UnanchoredPlanSlug {
                        id: id.clone(),
                        owner: owner.name.clone(),
                    },
                    &doc.rel,
                    l.line,
                )
                .into(),
            );
        }
    }

    /// Push the finding on a slug written where it defines nothing, recorded for
    /// `Entities::name_pointer_forms` to complete.
    fn push_misplaced(&mut self, finding: ModelFinding, id: &str, plan: Option<&str>) {
        self.misplaced.push(Misplaced {
            index: self.findings.len(),
            id: id.to_string(),
            plan: plan.map(str::to_string),
        });
        self.findings.push(finding);
    }

    /// Put the findings from `first` on in line order, the recorded index of each misplaced slug
    /// among them following its finding. A stable sort, so two findings on one line keep the
    /// order they were found in.
    fn sort_from(&mut self, first: usize) {
        let mut tail: Vec<(usize, ModelFinding)> = self
            .findings
            .drain(first..)
            .enumerate()
            .map(|(i, f)| (first + i, f))
            .collect();
        tail.sort_by_key(|(_, f)| f.line());
        let moved: std::collections::HashMap<usize, usize> = tail
            .iter()
            .enumerate()
            .map(|(to, (from, _))| (*from, first + to))
            .collect();
        for m in &mut self.misplaced {
            if let Some(to) = moved.get(&m.index) {
                m.index = *to;
            }
        }
        self.findings.extend(tail.into_iter().map(|(_, f)| f));
    }

    /// Set on the finding of each misplaced slug the reference form of every entity its id names,
    /// since its writer may have meant a pointer, per `principle@finding-names-the-repair`.
    ///
    /// Every kind the table holds counts, a harness kind's included, but an item of a plan, which
    /// is cited only from inside its own plan, counts only for a slug written in that plan. A
    /// slug that names nothing is given no form.
    fn name_pointer_forms(&mut self, anchors: &Anchors) {
        for m in &self.misplaced {
            let forms: Vec<String> = self
                .defined
                .keys()
                .filter(|(_, _, id)| *id == m.id)
                .filter(|(kind, anchor, _)| {
                    let item = anchors
                        .registers()
                        .by_name(kind.name())
                        .is_some_and(|r| r.shape == Shape::Section);
                    !item || m.plan.as_deref() == Some(anchor.as_str())
                })
                .map(|(kind, anchor, id)| spelled(kind.name(), anchor, id))
                .collect();
            if let ModelFinding::Entities(found) = &mut self.findings[m.index] {
                if let Some(brick) = found.kind.forms_mut() {
                    *brick = forms;
                }
            }
        }
    }

    /// Report every heading at the register's level that carries no slug.
    ///
    /// Every heading at that level in the register's home is an entry, so one without a slug
    /// is an entry nothing lists and no reference can name. A heading at another level is
    /// section text and owes nothing.
    fn unslugged_headings(&mut self, doc: &crate::model::Document, register: &Register) {
        let Some(level) = register.level else {
            return;
        };
        // The scanner records the first slug of a heading line at that heading's own level,
        // so any slug on the line is the heading's.
        let slugged: std::collections::HashSet<u32> = doc
            .observations
            .iter()
            .filter(|l| matches!(l.what, Observation::SlugDef { .. }))
            .map(|l| l.line)
            .collect();
        for l in &doc.observations {
            match &l.what {
                Observation::Heading { level: n, text }
                    if *n == level && !slugged.contains(&l.line) =>
                {
                    self.findings.push(
                        Found::at(
                            EntityFinding::UnsluggedEntry {
                                level,
                                text: text.clone(),
                                register: register.name.clone(),
                            },
                            &doc.rel,
                            l.line,
                        )
                        .into(),
                    );
                }
                _ => {}
            }
        }
    }

    /// One entity per file under a file register's instance directory.
    ///
    /// The two navigation files at the instance's top level are not entries. One inside a
    /// group is: a group holds entries and nothing else, so a `README.md` there is an entry
    /// whose id no reference can spell, which is reported rather than passed over.
    fn file_definitions(&mut self, model: &Model, anchors: &Anchors) {
        for (anchor, register, home) in anchors.instances() {
            if register.shape == Shape::Directory {
                self.directory_definitions(model, anchors, anchor, register, &home);
                continue;
            }
            if let Shape::Plan(kind) = register.shape {
                self.plan_definitions(model, anchors, anchor, register, kind);
                continue;
            }
            if register.shape != Shape::File {
                continue;
            }
            for doc in model.documents() {
                let Some(id) = entry_id(&doc.rel, &home.dir) else {
                    continue;
                };
                // A document an anchor nested inside this home owns is that anchor's, not
                // an entry here: the nesting is `manifest::collides`' finding, and reading the
                // nested anchor's files as entries would report it against the wrong register.
                if !anchors.owns_entry(anchor, &doc.rel) {
                    continue;
                }
                let at = Site {
                    file: doc.rel.clone(),
                    line: 1,
                };
                // The two navigation names are not entry ids at any depth. At the instance's
                // top level they are the README and the index; inside a group they are an
                // entry wearing a name that means something else, which the grammar refuses,
                // since each is one word.
                if !is_entry_id(&id) {
                    self.findings.push(
                        Found::in_file(
                            EntityFinding::UnspellableEntryFile {
                                id,
                                register: register.name.clone(),
                            },
                            &doc.rel,
                        )
                        .into(),
                    );
                    continue;
                }
                self.defined
                    .entry((Kind::new(&register.name), anchor.name.clone(), id))
                    .or_default()
                    .push(at);
            }
        }
    }

    /// One entity per plan document of a plan register's home, defined at its `README.md`: a
    /// spec of specs/ and a milestone of milestones/ at the anchor `plans`, and a slice at its
    /// milestone, a harvested slice's frozen `README.md` included.
    ///
    /// A plan document whose `README.md` neither the walk nor the frozen files hold defines
    /// nothing, as a File entry the walk leaves out defines nothing. Every spec of one id is
    /// defined, so two are the duplicate entry finding.
    fn plan_definitions(
        &mut self,
        model: &Model,
        anchors: &Anchors,
        anchor: &Anchor,
        register: &Register,
        kind: crate::manifest::PlanKind,
    ) {
        let read: Vec<&PathBuf> = model
            .documents()
            .iter()
            .chain(model.frozen())
            .map(|d| &d.rel)
            .collect();
        let held = |rel: &Path| read.iter().any(|r| *r == rel);
        let dirs: Vec<crate::plan::PlanDir> = match kind {
            crate::manifest::PlanKind::Spec if anchor.is_milestone() => {
                crate::plan::slices(&anchor.path, read.iter().copied())
            }
            crate::manifest::PlanKind::Spec => crate::plan::spec_dirs_all(read.iter().copied()),
            crate::manifest::PlanKind::Milestone | crate::manifest::PlanKind::Slice => anchors
                .all()
                .iter()
                .filter(|a| a.is_milestone())
                .map(|a| crate::plan::PlanDir {
                    name: a.name.clone(),
                    path: a.path.clone(),
                    kind: crate::manifest::PlanKind::Milestone,
                    harvested: false,
                })
                .collect(),
        };
        for dir in dirs {
            let readme = dir.readme();
            if !held(&readme) {
                continue;
            }
            if !is_entry_id(&dir.name) {
                // A harvested slice whose name is no id is reported in phase 2 by the layout,
                // which stops the run before this finding is read.
                self.findings.push(
                    Found::in_file(
                        EntityFinding::UnspellablePlanDir {
                            name: dir.name,
                            register: register.name.clone(),
                        },
                        &readme,
                    )
                    .into(),
                );
                continue;
            }
            self.defined
                .entry((Kind::new(&register.name), anchor.name.clone(), dir.name))
                .or_default()
                .push(Site {
                    file: readme,
                    line: 1,
                });
        }
    }

    /// One entity per entry anchor directly under a Directory home, defined at its README.
    ///
    /// The entries are anchors, so they are read off the anchor list rather than off the
    /// documents: a directory the tree holds that is no anchor is `tree`'s finding. An
    /// entry whose README the walk does not read defines nothing, as a File entry the walk
    /// leaves out defines nothing, so every reference to it dangles rather than passing over a
    /// document no check judged.
    fn directory_definitions(
        &mut self,
        model: &Model,
        anchors: &Anchors,
        anchor: &Anchor,
        register: &Register,
        home: &Home,
    ) {
        for entry in anchors.all() {
            if !entry.is_entry_in(&register.name, &home.dir) {
                continue;
            }
            let readme = entry.path.join("README.md");
            if !model.documents().iter().any(|d| d.rel == readme) {
                continue;
            }
            self.defined
                .entry((
                    Kind::new(&register.name),
                    anchor.name.clone(),
                    entry.name.clone(),
                ))
                .or_default()
                .push(Site {
                    file: readme,
                    line: 1,
                });
        }
    }

    fn report_duplicates(&mut self, model: &Model) {
        let mut found = Vec::new();
        // An installed copy reports nothing, as `harness_definitions` says, so a stale copy that
        // defines one slug twice leaves its repair to the family `agents` of the last phase.
        // A frozen file reports nothing either, so a live item reusing a frozen id is reported at
        // the live site alone.
        let installed_or_frozen = |file: &Path| {
            model.installed().iter().any(|d| d.rel == file)
                || model.frozen().iter().any(|d| d.rel == file)
        };
        for ((kind, anchor, id), sites) in &self.defined {
            if sites.len() < 2 {
                continue;
            }
            // One finding at each site, each naming the others, so the reader who opens
            // either copy is told the other exists.
            for site in sites.iter().filter(|s| !installed_or_frozen(&s.file)) {
                let others: Vec<Site> = sites.iter().filter(|s| *s != site).cloned().collect();
                let named = spelled(kind.name(), anchor, id);
                found.push(
                    Found::at(
                        EntityFinding::Duplicate { named, others },
                        &site.file,
                        site.line,
                    )
                    .into(),
                );
            }
        }
        self.findings.extend(found);
    }

    /// Resolve a reference to a table kind, with no citing file. `path` is not this table's to
    /// resolve.
    #[cfg(test)]
    pub(crate) fn resolve(
        &self,
        anchors: &Anchors,
        kind: &Kind,
        anchor: &str,
        id: &str,
    ) -> Resolution {
        self.resolve_from(anchors, kind, anchor, id, None)
    }

    /// The same, from a citing file: an item of a plan resolves only from inside that plan,
    /// and that is judged before the id, so an item cited from outside gets the repair that
    /// applies whether or not it exists. A citing file of `None` is inside every plan.
    pub fn resolve_from(
        &self,
        anchors: &Anchors,
        kind: &Kind,
        anchor: &str,
        id: &str,
        citing: Option<&Path>,
    ) -> Resolution {
        let Some(a) = anchors.by_name(anchor) else {
            return Resolution::UnknownAnchor;
        };
        if !a.carries(kind) {
            return Resolution::AnchorLacksRegister {
                carriers: anchors
                    .all()
                    .iter()
                    .filter(|a| a.carries(kind))
                    .map(|a| a.name.clone())
                    .collect(),
            };
        }
        let item = anchors
            .registers()
            .by_name(kind.name())
            .is_some_and(|r| r.shape == Shape::Section);
        let sites = self
            .defined
            .get(&(kind.clone(), anchor.to_string(), id.to_string()));
        let harvested = |site: &Site| crate::plan::is_frozen(&site.file);
        let outside = citing.is_some_and(|c| anchors.owning(c).path != a.path);
        let whole_milestone = format!("{MILESTONE_REGISTER}@{PLANS_ANCHOR}@{}", a.name);
        if let (true, true, true) = (item, a.is_plan(), outside) {
            // The whole document that defines the item: a live slice, when a file of its
            // directory does, and the milestone otherwise, a harvested slice's item included, since a harvested slice is
            // cited from inside its milestone only; an undefined item names the milestone.
            let slice = sites
                .and_then(|sites| sites.first())
                .filter(|site| !harvested(site))
                .filter(|site| site.file.parent() != Some(a.path.as_path()))
                .and_then(|site| site.file.parent())
                .and_then(|dir| dir.file_name())
                .map(|stem| stem.to_string_lossy().into_owned());
            let form = if let (true, Some(slice)) = (a.is_milestone(), slice) {
                format!("{SPEC_REGISTER}@{}@{slice}", a.name)
            } else if a.is_milestone() {
                whole_milestone
            } else {
                format!("{SPEC_REGISTER}@{PLANS_ANCHOR}@{}", a.name)
            };
            return Resolution::OutsidePlan { form };
        }
        // A harvested slice is cited from inside its milestone only: from outside, its
        // milestone is cited whole.
        if a.is_milestone()
            && outside
            && kind.name() == SPEC_REGISTER
            && sites.is_some_and(|sites| sites.iter().all(harvested))
        {
            return Resolution::Harvested {
                form: whole_milestone,
            };
        }
        if self
            .defined
            .contains_key(&(kind.clone(), anchor.to_string(), id.to_string()))
        {
            Resolution::Resolved
        } else {
            Resolution::Undefined
        }
    }

    /// Every entity of one kind, as anchor, id and the sites that define it.
    ///
    /// In `(anchor, id)` order, which is the table's own, so a listing that sorts by something
    /// else still starts from one order rather than from a hash.
    pub fn of_kind(&self, kind: &Kind) -> Vec<(&str, &str, &[Site])> {
        self.defined
            .iter()
            .filter(|((k, _, _), _)| k == kind)
            .map(|((_, anchor, id), sites)| (anchor.as_str(), id.as_str(), sites.as_slice()))
            .collect()
    }

    /// Whether the table defines this entity: a kind, the anchor or, for a harness kind, the
    /// owner, empty where there is none, and the id.
    pub(crate) fn defines(&self, kind: &Kind, anchor: &str, id: &str) -> bool {
        self.defined
            .contains_key(&(kind.clone(), anchor.to_string(), id.to_string()))
    }

    /// Where the table defines this entity, if it does.
    pub fn sites(&self, kind: &Kind, anchor: &str, id: &str) -> &[Site] {
        self.defined
            .get(&(kind.clone(), anchor.to_string(), id.to_string()))
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    /// Every id the table defines, with each kind and anchor that defines it: the owner of a
    /// harness kind's section, and an empty anchor for a skill, an agent, the primer and the root
    /// instructions.
    pub fn by_id(&self) -> std::collections::HashMap<&str, Vec<(&Kind, &str)>> {
        let mut out: std::collections::HashMap<&str, Vec<(&Kind, &str)>> = Default::default();
        for (kind, anchor, id) in self.defined.keys() {
            out.entry(id.as_str())
                .or_default()
                .push((kind, anchor.as_str()));
        }
        out
    }

    /// Whether the table holds no entity.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// How many distinct entities the table holds.
    pub fn len(&self) -> usize {
        self.defined.len()
    }

    /// The misplaced, malformed and duplicate definitions found while building the table, phase 3's
    /// findings, per `goal@documentation-has-a-structure-and-a-model`: a tool that builds the table reads here
    /// whether it can rely on it, whatever phase 2 found of the same tree.
    pub fn definition_findings(&self) -> &[ModelFinding] {
        &self.findings
    }
}

/// The finding on a slug of one segment at a site that defines it, or `None` for an id of two
/// segments or more.
///
/// The scanner records a slug of one segment, so that it is reported here rather than read as a
/// heading carrying no slug. It is still defined, so a reference to it resolves and the one repair
/// the finding names, the rename, is the whole of what the run reports about it.
fn one_segment(rel: &Path, line: u32, id: &str) -> Option<ModelFinding> {
    (!is_entry_id(id))
        .then(|| Found::at(EntityFinding::OneSegment { id: id.to_string() }, rel, line).into())
}

/// The id of a file-register entry at `rel`, for an instance rooted at `dir`, or `None`.
///
/// `None` for anything that is not an entry: a file outside the instance, a file of another
/// suffix, and the two navigation files at the instance's own top level.
pub(crate) fn entry_id(rel: &Path, dir: &Path) -> Option<String> {
    let inside = rel.strip_prefix(dir).ok()?;
    if rel.extension().is_none_or(|e| e != "md") {
        return None;
    }
    let depth = inside.components().count();
    let name = inside.file_name()?.to_string_lossy();
    if depth == 1 && (name == "README.md" || name == "index.md") {
        return None;
    }
    Some(rel.file_stem()?.to_string_lossy().into_owned())
}

/// Which heading register home of `owner` holds `rel`: `Ok(register)` for the file home or a
/// subdocument of the directory home, `Err(dir)` for the directory home's README, `None`
/// for a file that is no heading home.
///
/// Markdown only: a home holds documents, so a source file under a directory home is not one,
/// and its comments' headings owe no slug and define nothing.
fn register_of<'a>(
    anchors: &'a Anchors,
    owner: &Anchor,
    rel: &Path,
) -> Option<Result<&'a Register, PathBuf>> {
    if rel.extension().is_none_or(|e| e != "md") {
        return None;
    }
    for name in &owner.registers {
        let register = anchors.registers().by_name(name)?;
        if register.shape != Shape::Heading {
            continue;
        }
        let home = owner.home_of(register);
        if rel == home.file {
            return Some(Ok(register));
        }
        if rel == home.readme {
            return Some(Err(home.dir));
        }
        if rel.starts_with(&home.dir) {
            return Some(Ok(register));
        }
    }
    None
}

/// The heading register homes one anchor carries, each with its entry level, as a finding
/// names them.
fn heading_homes(anchors: &Anchors, owner: &Anchor) -> Vec<HeadingHome> {
    owner
        .registers
        .iter()
        .filter_map(|n| anchors.registers().by_name(n))
        .filter(|r| r.shape == Shape::Heading)
        .map(|r| HeadingHome {
            register: r.name.clone(),
            level: r.level,
            dir: r.dir.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests;
