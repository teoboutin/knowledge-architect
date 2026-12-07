//! The entity table: everything a document can cite, and the one resolver every check reads.
//!
//! An entity has a **kind**, an **anchor**, an **id** and a **definition site**. The table is
//! built once from the model, and a reference `` `<kind>@<anchor>@<id>` `` is resolved against
//! it. Before this table five checks held five notions of a name; the argument is
//! `design@model@one-entity-table`.
//!
//! **A kind is a register's name, `path`, `planned`, `register`, or, under the `claude` harness,
//! one of the four harness kinds.** Twelve registers are compiled in and a project declares the rest, so the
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

use crate::finding::{slashed, ModelFinding};
use crate::manifest::{
    Manifest, PlanKind, Register, Registers, Shape, CARRIER_DIR, COMPONENT_DOCUMENTS,
    ITEM_REGISTERS, MILESTONES_HOME, MILESTONE_REGISTER, PLANS_DIR, SLICE_SECTIONS, SPEC_REGISTER,
};
use crate::model::Model;
use crate::scan::{Observation, SlugSite};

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
    /// Whether the project serves the `claude` harness, which makes the harness kinds kinds.
    harness: bool,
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
            harness: manifest.serves_claude(),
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
            harness: false,
        }
    }

    /// Whether the harness kinds are kinds here: the project serves the `claude` harness.
    pub(crate) fn serves_harness(&self) -> bool {
        self.harness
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
        if self.harness && HARNESS_KINDS.contains(&word) {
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
        if self.harness {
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
    pub refusal: Option<String>,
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
                        "is also the name of a milestone".to_string()
                    } else {
                        format!("is also the name of an entry of `{}`", other.register)
                    })
                } else if specs.contains(&name) {
                    Some("is also the name of a spec".to_string())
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
pub(crate) fn milestone_refusal(name: &str, manifest: &Manifest) -> Option<String> {
    entry_refusal(name, manifest)
}

/// Why an entry directory's name makes it no anchor, whatever else the tree holds, or `None`
/// when it may be one.
///
/// An entry is cited `<register>@<parent>@<id>`, and its name stands in the anchor position of
/// every reference to what it carries, so it is an entry id, of two segments or more, and no other
/// anchor's name and no reserved word, per `design@model@a-placed-name-reads-as-nothing-else`. A
/// name another entry already holds is [`placed_entries`]' question.
pub(crate) fn entry_refusal(name: &str, manifest: &Manifest) -> Option<String> {
    // The grammar comes first, and it refuses every one-word name, `index` among them, which
    // would read as the home's own generated listing beside the entry's `<id>.md`.
    if !is_entry_id(name) {
        return Some("is not two or more lower-case words joined by hyphens".to_string());
    }
    // Every reserved word has one segment today, so the grammar refuses it first; the list is the
    // tool's own and may gain a word the grammar admits.
    if is_reserved_anchor(name) {
        return Some("is a word the tool reserves".to_string());
    }
    if is_kind_name(name, manifest.registers()) {
        return Some("is the name of a kind".to_string());
    }
    if manifest.components().all().iter().any(|c| c.name == name) {
        return Some("is the name of a component".to_string());
    }
    if manifest.locations().contains_key(name) {
        return Some("is the name of a location".to_string());
    }
    None
}

/// Where something was written.
#[derive(Clone, Debug, PartialEq, Eq)]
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

/// Which section home of the harness a document is, under the `claude` harness.
///
/// A skill is `.claude/skills/<dir>/SKILL.md`, named by its directory. An agent is a Markdown
/// file at any depth under the agents directory, as `.claude/agents/<file>.md`, whose frontmatter
/// sets `name`, named by the file's basename: the harness reads a file there with no `name` as
/// documentation, and scans the directory recursively. The primer is the installed
/// `PRIMER.md`, and the root instructions the root `CLAUDE.md`. Anything else is no section home.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SectionHome {
    Skill(String),
    Agent(String),
    Primer,
    Instructions,
}

impl SectionHome {
    /// The section home `rel` is, given its text, or `None`.
    pub(crate) fn of(rel: &Path, text: &str) -> Option<Self> {
        let parts: Vec<&str> = rel.iter().map(|c| c.to_str()).collect::<Option<_>>()?;
        match parts.as_slice() {
            [".claude", "skills", dir, "SKILL.md"] => Some(Self::Skill((*dir).to_string())),
            [".claude", "agents", .., file] if file.ends_with(".md") => {
                if frontmatter_name(text) == NameLine::Absent {
                    return None;
                }
                Some(Self::Agent(
                    file.strip_suffix(".md").unwrap_or(file).to_string(),
                ))
            }
            ["CLAUDE.md"] => Some(Self::Instructions),
            _ if rel == Path::new(PRIMER_PATH) => Some(Self::Primer),
            _ => None,
        }
    }

    fn kind(&self) -> Kind {
        Kind::new(match self {
            Self::Skill(_) => SKILL_KIND,
            Self::Agent(_) => AGENT_KIND,
            Self::Primer => PRIMER_KIND,
            Self::Instructions => INSTRUCTIONS_KIND,
        })
    }
}

/// What the `name:` lines of a frontmatter block say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NameLine {
    /// No block, or a block with no `name:` line.
    Absent,
    One(String),
    /// `name:` written twice: two values for one thing.
    Twice,
}

/// The `name:` line of the frontmatter block opening `text`, read alone.
///
/// The block is opened by a first line holding only `---` and closed by the next such line, as the
/// harness reads YAML frontmatter: a blank line inside it is part of it. Only a line starting
/// `name:`, unindented, is read: an indented one belongs to a nested mapping. Its value is the
/// rest of the line, a pair of quotes around it removed, and an unquoted value ends at a ` #`,
/// which opens a YAML comment. An empty value is no name. Every other line of the block is left to
/// the harness, which reads YAML the checker's frontmatter subset refuses, such as a list or a
/// multi-line description. A block never closed is no block.
pub(crate) fn frontmatter_name(text: &str) -> NameLine {
    let Some(end) = frontmatter_end(text) else {
        return NameLine::Absent;
    };
    let mut found: Vec<String> = Vec::new();
    for line in text.lines().take(end as usize).skip(1) {
        let Some(value) = line.trim_end().strip_prefix("name:") else {
            continue;
        };
        let value = value.trim();
        let quoted = ['"', '\''].iter().find_map(|q| {
            value
                .strip_prefix(*q)?
                .split_once(*q)
                .map(|(inner, _)| inner)
        });
        let value = match quoted {
            Some(inner) => inner,
            None => value.split(" #").next().unwrap_or_default().trim_end(),
        };
        if !value.is_empty() {
            found.push(value.to_string());
        }
    }
    match found.len() {
        0 => NameLine::Absent,
        1 => NameLine::One(found.remove(0)),
        _ => NameLine::Twice,
    }
}

/// The line number of the `---` that closes the frontmatter block opening `text`, or `None`
/// where no block opens it or none closes.
fn frontmatter_end(text: &str) -> Option<u32> {
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return None;
    }
    lines
        .position(|line| line.trim_end() == "---")
        .map(|i| i as u32 + 2)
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
                let misplaced = |why: String| {
                    ModelFinding::at(
                        "entities",
                        "heading_definitions",
                        &doc.rel,
                        l.line,
                        format!("`##{id}` is written {why} and defines nothing"),
                        format!(
                            "a slug is defined at the end of a heading at its register's \
                             level, inside that register's home; this anchor's heading \
                             registers are {}; move it there, or delete it",
                            heading_homes(anchors, owner)
                        ),
                    )
                };
                let level = match site {
                    SlugSite::Heading(level) => *level,
                    SlugSite::Cell => {
                        self.push_misplaced(misplaced("in a table cell".to_string()), id, None);
                        continue;
                    }
                    SlugSite::LineHead => {
                        let f = misplaced("at the head of a plain line".to_string());
                        self.push_misplaced(f, id, None);
                        continue;
                    }
                    SlugSite::Inline => {
                        let f = misplaced("in the middle of a line".to_string());
                        self.push_misplaced(f, id, None);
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
                        let f = misplaced(format!("at a level-{level} heading"));
                        self.push_misplaced(f, id, None)
                    }
                    Some(Err(dir)) => {
                        let f = misplaced(format!(
                            "in the README of the `{}` directory home",
                            slashed(dir)
                        ));
                        self.push_misplaced(f, id, None)
                    }
                    None => {
                        let f = misplaced(format!(
                            "in `{}`, which is no heading register home of `{}`",
                            slashed(&doc.rel),
                            owner.name
                        ));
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
                self.findings.push(ModelFinding::at(
                    "entities",
                    "item_definitions",
                    &doc.rel,
                    *line,
                    format!(
                        "the level-3 heading \"{text}\" under {} carries no slug",
                        register.section.as_deref().unwrap_or_default()
                    ),
                    format!(
                        "every level-3 heading under an item section is a {} entry: end it with \
                         its slug, written as two hashes and the id in backticks, or move it out \
                         of the section if it is no item",
                        register.name
                    ),
                ));
            }
        }
        let sections: Vec<&str> = items.iter().filter_map(|r| r.section.as_deref()).collect();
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
                let f = ModelFinding::at(
                    "entities",
                    "item_definitions",
                    &doc.rel,
                    l.line,
                    format!(
                        "`##{id}` is written at a level-{level} heading of the {} section, and \
                         defines nothing",
                        section.section.as_deref().unwrap_or_default()
                    ),
                    "an item is defined at the end of a level-3 heading under its section; move \
                     it to one, or delete it",
                );
                self.push_misplaced(f, id, Some(&owner.name));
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
                    let at = match site {
                        SlugSite::Heading(_) => "outside the item sections",
                        SlugSite::Cell => "in a table cell",
                        SlugSite::LineHead => "at the head of a plain line",
                        SlugSite::Inline => "in the middle of a line",
                    };
                    let f = ModelFinding::at(
                        "entities",
                        "item_definitions",
                        &doc.rel,
                        l.line,
                        format!(
                            "`##{id}` is written {at} of the plan `{}` and defines nothing",
                            owner.name
                        ),
                        format!(
                            "an item of a plan is defined at the end of a level-3 heading under \
                             one of its sections {}; move it there, or delete it",
                            sections.join(", ")
                        ),
                    );
                    self.push_misplaced(f, id, Some(&owner.name));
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
            self.findings.push(ModelFinding::at(
                "entities",
                "unanchored_plan",
                &doc.rel,
                l.line,
                format!(
                    "`##{id}` is written in a plan that is no anchor of its own, and defines \
                     nothing"
                ),
                format!(
                    "repair the plan's name, which a finding of its own names; its items are \
                     read once it is an anchor under `{}`",
                    owner.name
                ),
            ));
        }
    }

    /// The entities of the harness kinds: every skill and agent, and the sections of each, of the
    /// primer and of the root instructions.
    ///
    /// Read from the walked documents, for the project's own skills and agents and its root
    /// CLAUDE.md, and from the installed copies the model holds, for the installed ones and the
    /// primer, so each tree is judged against its own installed set. A skill or an agent is
    /// defined at its file's first line, and a section at its slug: every level-two heading of a
    /// section home owes one, and a slug anywhere else in it defines nothing.
    ///
    /// **An installed copy defines and reports nothing.** It is the installer's file, never the
    /// project's to repair, and a commit holding an earlier version's set is judged by a later
    /// checker under `commits`: a finding in it would ask for an edit of an installed file. The
    /// shipped set is held to the section rule where it is written, by a test of the checker over
    /// the shipped text, per `design@model@section-homes-carry-slugs`.
    fn harness_definitions(&mut self, model: &Model) {
        for doc in model.documents() {
            let Some(home) = SectionHome::of(&doc.rel, &doc.text) else {
                continue;
            };
            let first = self.findings.len();
            self.section_home(doc, &home, true);
            self.sort_from(first);
        }
        for doc in model.installed() {
            if let Some(home) = SectionHome::of(&doc.rel, &doc.text) {
                self.section_home(doc, &home, false);
            }
        }
    }

    fn section_home(&mut self, doc: &crate::model::Document, home: &SectionHome, report: bool) {
        let kind = home.kind();
        let mut findings = Vec::new();
        // The misplaced slugs among `findings`, by their index there.
        let mut misplaced: Vec<(usize, String)> = Vec::new();
        let owner = match home {
            SectionHome::Skill(name) | SectionHome::Agent(name) => {
                let what = if kind.name() == SKILL_KIND {
                    "the skill's directory"
                } else {
                    "the agent's file"
                };
                if !is_entry_id(name) {
                    let a = if kind.name() == AGENT_KIND { "an" } else { "a" };
                    findings.push(ModelFinding::in_file(
                        "entities",
                        "section_home",
                        &doc.rel,
                        format!("`{name}` cannot be the name of {a} {kind}"),
                        format!(
                            "rename {what} in two or more lower-case words and digits joined by \
                             hyphens; {a} {kind} no reference can spell is one every pointer misses"
                        ),
                    ));
                    if report {
                        self.findings.extend(findings);
                    }
                    return;
                }
                // The harness loads no skill of a name it reserves, per
                // `design@model@unusable-harness-name-is-a-finding`: the check would otherwise pass
                // a skill no session can use. The name is in the id grammar of two segments
                // here, which refuses `synced` in every capitalization, so only the prefix
                // remains to refuse.
                if kind.name() == SKILL_KIND && name.starts_with("anthropic-skills") {
                    findings.push(ModelFinding::in_file(
                        "entities",
                        "section_home",
                        &doc.rel,
                        format!("the harness loads no skill named `{name}`"),
                        "rename the skill's directory; the harness loads no skill whose name \
                         begins `anthropic-skills`",
                    ));
                }
                // The harness invokes a skill by its directory's name as well as by its `name`,
                // and identifies an agent by its `name` alone, so the cause a mismatch leaves
                // differs by kind.
                let harness_reads = if kind.name() == SKILL_KIND {
                    "the harness answers to both, and a reference cites one"
                } else {
                    "the harness names the agent by its `name`, and a reference cites the file's"
                };
                match frontmatter_name(&doc.text) {
                    NameLine::Twice => findings.push(ModelFinding::in_file(
                        "entities",
                        "section_home",
                        &doc.rel,
                        format!("the frontmatter of the {kind} `{name}` sets `name` twice"),
                        "keep one `name` line; two values for one name leave the harness to pick",
                    )),
                    NameLine::One(set) if set != *name => findings.push(ModelFinding::in_file(
                        "entities",
                        "section_home",
                        &doc.rel,
                        format!(
                            "the frontmatter names this {kind} `{set}`, and {what} names it \
                             `{name}`"
                        ),
                        format!(
                            "make the two the same, renaming {what} or the frontmatter's \
                             `name`; {harness_reads}"
                        ),
                    )),
                    _ => {}
                }
                self.defined
                    .entry((kind.clone(), String::new(), name.clone()))
                    .or_default()
                    .push(Site {
                        file: doc.rel.clone(),
                        line: 1,
                    });
                name.as_str()
            }
            SectionHome::Primer | SectionHome::Instructions => "",
        };
        let file = match home {
            SectionHome::Skill(_) => "this skill's file",
            SectionHome::Agent(_) => "this agent's file",
            SectionHome::Primer => "the primer",
            SectionHome::Instructions => "the root CLAUDE.md",
        };
        // The frontmatter block as the harness reads it, which may hold a blank line the
        // checker's own frontmatter reader refuses: no line of it is a heading or a slug.
        let block = frontmatter_end(&doc.text).unwrap_or(0);
        let slugged: std::collections::HashSet<u32> = doc
            .observations
            .iter()
            .filter(|l| matches!(l.what, Observation::SlugDef { .. }))
            .map(|l| l.line)
            .collect();
        for l in doc.observations.iter().filter(|l| l.line > block) {
            match &l.what {
                Observation::Heading { level: 2, text } if !slugged.contains(&l.line) => {
                    findings.push(ModelFinding::at(
                        "entities",
                        "section_home",
                        &doc.rel,
                        l.line,
                        format!("the level-2 heading \"{text}\" of {file} carries no slug"),
                        "every level-2 heading of a skill, an agent, the primer and the root \
                         CLAUDE.md is a section a reference can cite: end it with its slug, two \
                         hashes and the id in backticks, the id naming the section's subject",
                    ));
                }
                Observation::SlugDef { id, site } => {
                    if *site == SlugSite::Heading(2) {
                        findings.extend(one_segment(&doc.rel, l.line, id));
                        self.defined
                            .entry((kind.clone(), owner.to_string(), id.clone()))
                            .or_default()
                            .push(Site {
                                file: doc.rel.clone(),
                                line: l.line,
                            });
                    } else {
                        misplaced.push((findings.len(), id.clone()));
                        findings.push(ModelFinding::at(
                            "entities",
                            "section_home",
                            &doc.rel,
                            l.line,
                            format!(
                                "`##{id}` is written in {file} away from a level-2 heading, and \
                                 defines nothing"
                            ),
                            "a section is defined at the end of a level-2 heading; move the slug \
                             to one, or delete it",
                        ));
                    }
                }
                _ => {}
            }
        }
        if report {
            let base = self.findings.len();
            self.misplaced
                .extend(misplaced.into_iter().map(|(index, id)| Misplaced {
                    index: base + index,
                    id,
                    plan: None,
                }));
            self.findings.extend(findings);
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

    /// Add to the repair of each misplaced slug the reference form of every entity its id names,
    /// since its writer may have meant a pointer, per `principle@finding-names-the-repair`.
    ///
    /// Every kind the table holds counts, a harness kind's included, but an item of a plan, which
    /// is cited only from inside its own plan, counts only for a slug written in that plan. A
    /// slug that names nothing keeps its repair as it is.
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
                .map(|(kind, anchor, id)| format!("`{}`", spelled(kind.name(), anchor, id)))
                .collect();
            let Some(custom) = self.findings[m.index].custom_mut() else {
                continue;
            };
            let action = &mut custom.action;
            match forms.as_slice() {
                [] => {}
                [one] => action.push_str(&format!(", or, to point at it, write {one}")),
                several => action.push_str(&format!(
                    ", or, to point at the entity it names, write one of {}",
                    several.join(", ")
                )),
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
                    self.findings.push(ModelFinding::at(
                        "entities",
                        "unslugged_headings",
                        &doc.rel,
                        l.line,
                        format!(
                            "the level-{level} heading \"{text}\" in a {} home carries no slug",
                            register.name
                        ),
                        format!(
                            "every level-{level} heading in a {} home is an entry: end it with \
                             its slug, written as two hashes and the id in backticks, or move \
                             it to another level if it is no entry",
                            register.name
                        ),
                    ));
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
                    self.findings.push(ModelFinding::in_file(
                        "entities",
                        "file_definitions",
                        &doc.rel,
                        format!(
                            "`{id}` cannot be an entry id of the {} register",
                            register.name
                        ),
                        "name the file in two or more lower-case words joined by hyphens, and not \
                         `README` or `index`, which name a directory's head and its listing; \
                         an id no reference can spell is an entry nothing points at",
                    ));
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
                self.findings.push(ModelFinding::in_file(
                    "entities",
                    "plan_definitions",
                    &readme,
                    format!(
                        "`{}` cannot be an entry id of the {} register",
                        dir.name, register.name
                    ),
                    "name the directory in two or more lower-case words joined by hyphens; an id \
                     no reference can spell is a plan document nothing points at",
                ));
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
                let others: Vec<String> = sites
                    .iter()
                    .filter(|s| *s != site)
                    .map(Site::to_string)
                    .collect();
                let named = spelled(kind.name(), anchor, id);
                found.push(ModelFinding::at(
                    "entities",
                    "report_duplicates",
                    &site.file,
                    site.line,
                    format!("`{named}` is also defined at {}", others.join(", ")),
                    // Two copies of one entry and two entries that share an id leave the same
                    // finding, and only the second needs its references sorted out.
                    "where both define one entry, keep one definition; where they are two \
                     entries, give one a new id, and the references meant for it too; a \
                     reference resolves to exactly one entity",
                ));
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
    (!is_entry_id(id)).then(|| {
        ModelFinding::at(
            "entities",
            "one_segment",
            rel,
            line,
            format!("`##{id}` is an id of one segment, and an id has two or more"),
            format!("rename it with a second segment, as `{id}-<word>`, and every reference to it"),
        )
    })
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
fn heading_homes(anchors: &Anchors, owner: &Anchor) -> String {
    let dirs: Vec<String> = owner
        .registers
        .iter()
        .filter_map(|n| anchors.registers().by_name(n))
        .filter(|r| r.shape == Shape::Heading)
        .map(|r| match r.level {
            Some(level) if r.dir == CARRIER_DIR => {
                format!("{} at level {level}, in its own directory", r.name)
            }
            Some(level) => format!("{} at level {level}, in `{}`", r.name, r.dir),
            None => format!("{}, in `{}`", r.name, r.dir),
        })
        .collect();
    if dirs.is_empty() {
        return "none".to_string();
    }
    dirs.join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    // Every fixture is inline: the checker reads no string literal of its own source, per
    // `design@check@checker-source-literals-are-data`.

    /// A project whose root component is `a-project` with one component under `parts/`.
    fn anchors() -> Anchors {
        let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-part\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n\
             ";
        Anchors::declared(&Manifest::parse(Path::new("/nowhere"), text).expect("a declaration"))
    }

    fn table(docs: Vec<(&str, &str)>) -> Entities {
        table_under(docs, &anchors())
    }

    fn table_under(docs: Vec<(&str, &str)>, anchors: &Anchors) -> Entities {
        let model = Model::from_documents(
            docs.into_iter()
                .map(|(p, t)| (PathBuf::from(p), t.to_string()))
                .collect(),
        );
        Entities::build(&model, anchors)
    }

    /// The table of a tree of plan documents, its anchors read off the documents' own paths, as
    /// every caller reads the plan anchors off its tree.
    fn plan_table(docs: Vec<(&str, &str)>) -> (Entities, Vec<String>) {
        let text =
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n";
        let manifest = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
        let paths: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
        let anchors = Anchors::of(&manifest, &paths);
        let e = table_under(docs, &anchors);
        let found = e
            .definition_findings()
            .iter()
            .map(|f| format!("{}  {}", f.location(), f.custom().expect("a custom").what))
            .collect();
        (e, found)
    }

    /// The claim: an item is defined by the level-two section in force above it, in the plan
    /// anchor that owns the document, and a milestone's README and its slice specs share one
    /// namespace. Mutation checked: the kind read from the first level-two section of the
    /// document rather than the one in force.
    #[test]
    fn an_item_is_defined_by_the_section_in_force_in_its_plan() {
        let spec = "# A spec\n\n## Threads\n\n### A thread `##thread-one`\n\n\
                    ## Arguments\n\n### An argument `##arg-1`\n";
        let readme = "# A milestone\n\n## Criteria\n\n### A criterion `##a-crit`\n";
        let step = "# A slice\n\n## Acceptance criteria\n\n### It holds `##it-holds`\n";
        let (e, found) = plan_table(vec![
            ("docs/plans/specs/a-spec/README.md", spec),
            ("docs/plans/milestones/m-one/README.md", readme),
            ("docs/plans/milestones/m-one/a-slice/README.md", step),
        ]);
        assert!(found.is_empty(), "{found:#?}");
        let a = |kind: &str, anchor: &str, id: &str| {
            e.defined
                .contains_key(&(Kind::new(kind), anchor.to_string(), id.to_string()))
        };
        assert!(a("thread", "a-spec", "thread-one"));
        assert!(a("argument", "a-spec", "arg-1"));
        assert!(!a("thread", "a-spec", "arg-1"));
        assert!(a("criterion", "m-one", "a-crit"));
        assert!(a("acceptance", "m-one", "it-holds"));
        // The spec's directory is still an entry of the `spec` register of `plans`.
        assert!(a("spec", "plans", "a-spec"));
    }

    /// The claims at the edges of an item section: a level-one heading closes it, a heading
    /// deeper than three owes nothing there, and a source file inside a plan is not read for
    /// items. Mutations checked: the section closed by a level-two heading alone; every level
    /// from three down owing a slug; every document of a plan read for items.
    #[test]
    fn an_item_section_ends_at_a_shallower_heading_and_owes_level_three_alone() {
        let spec =
            "# A spec\n\n## Threads\n\n### A thread `##thread-one`\n\n#### A detail, no slug\n\n\
                    # Appendix\n\n### After the appendix `##a-stray`\n";
        let (e, found) = plan_table(vec![
            ("docs/plans/specs/a-spec/README.md", spec),
            ("docs/plans/milestones/m-one/README.md", "# A milestone\n"),
            (
                "docs/plans/milestones/m-one/tool.rs",
                "//! ## Threads\n//!\n//! ### A comment heading `##in-source`\n",
            ),
        ]);
        assert!(e.defined.contains_key(&(
            Kind::new("thread"),
            "a-spec".to_string(),
            "thread-one".to_string()
        )));
        assert!(!e.defined.contains_key(&(
            Kind::new("thread"),
            "a-spec".to_string(),
            "a-stray".to_string()
        )));
        assert!(!e.defined.contains_key(&(
            Kind::new("thread"),
            "m-one".to_string(),
            "in-source".to_string()
        )));
        assert!(
            found
                .iter()
                .any(|f| f.contains("`##a-stray` is written outside")),
            "{found:#?}"
        );
        assert!(!found.iter().any(|f| f.contains("A detail")), "{found:#?}");
    }

    /// The claims found at the review: a README.md that is a directory heads no spec, so a
    /// listing of files and directories gives the anchors a listing of files gives; the slugs of
    /// a plan that is no anchor name that cause; and a slug at another level inside an item
    /// section is reported for its level. Mutations checked: the `not_files` retain dropped from
    /// `plan::headed`; the cause-naming branch dropped; the level branch dropped.
    #[test]
    fn a_spec_anchor_is_a_directory_and_an_unanchored_plan_says_so() {
        let files: Vec<PathBuf> = [
            "docs/plans/specs/x/README.md/z.md",
            "docs/plans/specs/y/x/README.md",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        let mut with_dirs = files.clone();
        for d in [
            "docs/plans/specs/x",
            "docs/plans/specs/x/README.md",
            "docs/plans/specs/y",
            "docs/plans/specs/y/x",
        ] {
            with_dirs.push(PathBuf::from(d));
        }
        let spec_dirs = crate::plan::spec_dirs;
        assert_eq!(spec_dirs(&files), spec_dirs(&with_dirs));
        assert_eq!(
            spec_dirs(&with_dirs).get("x"),
            Some(&PathBuf::from("docs/plans/specs/y/x"))
        );
        let (_, found) = plan_table(vec![
            (
                "docs/plans/specs/Bad_Name/deliberation.md",
                "# A spec\n\n## Threads\n\n### A thread `##thread-one`\n",
            ),
            ("docs/plans/specs/Bad_Name/README.md", "# A spec\n"),
            (
                "docs/plans/specs/a-spec/deliberation.md",
                "# A spec\n\n## Threads\n\n#### Too deep `##too-deep`\n",
            ),
            ("docs/plans/specs/a-spec/README.md", "# A spec\n"),
        ]);
        assert!(
            found
                .iter()
                .any(|f| f.contains("`##thread-one` is written in a plan that is no anchor")),
            "{found:#?}"
        );
        assert!(
            found.iter().any(|f| f
                .contains("`##too-deep` is written at a level-4 heading of the Threads section")),
            "{found:#?}"
        );
        // The piece `and defines nothing` that the failure table of
        // `agent@knowledge-architect-routing-reviewer` quotes, which
        // `design@knowledge-architect@printed-output-internal-unless-named` names, in both forms.
        for slug in ["`##thread-one`", "`##too-deep`"] {
            assert!(
                found
                    .iter()
                    .any(|f| f.contains(slug) && f.contains("and defines nothing")),
                "{slug}: {found:#?}"
            );
        }
    }

    /// The claim: a plan's directory whose name is no id is one finding at its README.md, its
    /// repair one sentence with no run of spaces in it. Mutation checked: the `\` that continues
    /// the repair's literal in `plan_definitions` removed, which keeps the next line's indent in
    /// the text; caught.
    #[test]
    fn a_plan_directory_named_no_id_is_told_to_rename_it_in_one_sentence() {
        let text =
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n";
        let manifest = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
        let docs = vec![("docs/plans/specs/Bad_Name/README.md", "# A spec\n")];
        let paths: Vec<PathBuf> = docs.iter().map(|(p, _)| PathBuf::from(p)).collect();
        let e = table_under(docs, &Anchors::of(&manifest, &paths));
        let found: Vec<&ModelFinding> = e
            .definition_findings()
            .iter()
            .filter(|f| {
                f.custom()
                    .expect("a custom")
                    .what
                    .contains("`Bad_Name` cannot be an entry id")
            })
            .collect();
        assert_eq!(found.len(), 1, "{:#?}", e.definition_findings());
        assert_eq!(
            found[0].custom().expect("a custom").action,
            "name the directory in two or more lower-case words joined by hyphens; an id no \
             reference can spell is a plan document nothing points at"
        );
    }

    /// The claims on which specs are anchors: a spec named like a milestone leaves the
    /// name to the milestone, and one named like a component is no anchor; a plan's name is no
    /// anchor word. Mutations checked: each name test dropped from `Anchors::of`; plan names
    /// counted as anchor words.
    #[test]
    fn a_spec_anchor_takes_no_name_another_anchor_holds() {
        let text = "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [\"parts/a-widget\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n";
        let manifest = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
        let tree: Vec<PathBuf> = [
            "docs/plans/specs/m-one/README.md",
            "docs/plans/specs/a-widget/README.md",
            "docs/plans/specs/a-spec/README.md",
            "docs/plans/milestones/m-one/README.md",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        let a = Anchors::of(&manifest, &tree);
        assert!(a.by_name("m-one").is_some_and(|m| m.is_milestone()));
        assert_eq!(a.all().iter().filter(|x| x.name == "m-one").count(), 1);
        assert!(a.by_name("a-widget").is_some_and(|w| w.is_component));
        assert_eq!(a.all().iter().filter(|x| x.name == "a-widget").count(), 1);
        assert!(a.by_name("a-spec").is_some_and(|s| s.is_plan()));
        assert!(!a.is_anchor_word("a-spec"));
        assert!(!a.is_anchor_word("m-one"));
    }

    /// The claim: only the four item sections owe a slug, and a slug anywhere else in a plan
    /// document defines nothing and is reported with a reason naming those sections. Mutations
    /// checked: a slug required at every level-three heading of a plan document; the generic
    /// misplaced reason for a slug of a plan document.
    #[test]
    fn a_plan_document_owes_slugs_in_its_item_sections_alone() {
        let spec = "# A spec\n\n## Decided design\n\n### A subsection, no slug\n\n\
                    ### A subsection with one `##a-stray`\n\n\
                    ## Threads\n\n### A thread with none\n";
        let (_, found) = plan_table(vec![("docs/plans/specs/a-spec/README.md", spec)]);
        assert_eq!(found.len(), 2, "{found:#?}");
        assert!(found
            .iter()
            .any(|f| f.contains("`##a-stray` is written outside the item sections")));
        assert!(found
            .iter()
            .any(|f| f.contains("the level-3 heading \"A thread with none\" under Threads")));
    }

    fn findings(docs: Vec<(&str, &str)>) -> Vec<String> {
        table(docs)
            .definition_findings()
            .iter()
            .map(|f| format!("{}  {}", f.location(), f.custom().expect("a custom").what))
            .collect()
    }

    #[test]
    fn a_slug_in_each_register_home_defines_an_entity_of_that_kind() {
        // The four heading registers, file shape, each defining the same word: four
        // entities, because the register is part of the key.
        let e = table(vec![
            ("docs/design.md", "### A decision `##same-slug`\n"),
            ("docs/goals.md", "## A goal `##same-slug`\n"),
            ("docs/tripwires.md", "## Guarding it `##same-slug`\n"),
            ("docs/rejected.md", "### A design not kept `##same-slug`\n"),
        ]);
        assert_eq!(e.len(), 4);
        assert!(e.definition_findings().is_empty(), "{:#?}", e.findings);
        // A level-three heading of the rejected home is an entry, so one with no slug is
        // reported, per `design@check@rejected-register`.
        let unslugged = table(vec![("docs/rejected.md", "### A design not kept\n")]);
        assert_eq!(
            unslugged.definition_findings().len(),
            1,
            "{:#?}",
            unslugged.findings
        );
        let a = anchors();
        for kind in ["design", "goal", "tripwire", "rejected"] {
            assert_eq!(
                e.resolve(&a, &Kind::new(kind), "a-project", "same-slug"),
                Resolution::Resolved,
                "{kind}"
            );
        }
        assert_eq!(
            e.resolve(&a, &Kind::new("design"), "a-project", "other"),
            Resolution::Undefined
        );
    }

    #[test]
    fn a_file_register_defines_one_entity_per_entry_file_named_by_its_basename() {
        // The two navigation files at the top level are not entries; a file in a group is.
        let e = table(vec![
            ("docs/open-issues/README.md", "# Open issues\n"),
            ("docs/open-issues/index.md", "# Index\n"),
            ("docs/open-issues/a-defect.md", "# A defect\n"),
            ("docs/open-issues/a-group/another-one.md", "# Another\n"),
        ]);
        assert_eq!(e.len(), 2, "{:#?}", e.defined);
        let a = anchors();
        for id in ["a-defect", "another-one"] {
            assert_eq!(
                e.resolve(&a, &Kind::new("issue"), "a-project", id),
                Resolution::Resolved,
                "{id}"
            );
        }
        assert!(e.definition_findings().is_empty(), "{:#?}", e.findings);
    }

    #[test]
    fn an_entry_whose_basename_no_reference_can_spell_defines_nothing_and_is_reported() {
        // Both navigation names inside a group, and a stem outside the id grammar. `index`
        // passes that grammar, so it is the one the pattern alone would let through.
        for at in [
            "docs/open-issues/a-group/README.md",
            "docs/open-issues/a-group/index.md",
            "docs/open-issues/Not_An_Id.md",
        ] {
            let found = findings(vec![(at, "# Not an entry name\n")]);
            assert_eq!(found.len(), 1, "{at}: {found:#?}");
            assert!(
                found[0].contains("cannot be an entry id"),
                "{at}: {found:#?}"
            );
            assert_eq!(
                table(vec![(at, "# Not an entry name\n")]).len(),
                0,
                "{at} must define nothing"
            );
        }
    }

    #[test]
    fn a_directory_home_defines_in_its_subdocuments_and_not_in_its_readme() {
        // Both shapes, for a register other than design, so the two-shape rule is shown to
        // generalise. The README is the head and defines nothing.
        let e = table(vec![
            ("docs/goals/one.md", "## A goal `##in-a-subdocument`\n"),
            ("docs/goals/README.md", "## A goal `##in-the-readme`\n"),
        ]);
        assert_eq!(e.len(), 1);
        let found = findings(vec![(
            "docs/goals/README.md",
            "## A goal `##in-the-readme`\n",
        )]);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].contains("the README of the `docs/goals` directory home"),
            "{found:#?}"
        );
    }

    #[test]
    fn a_slug_outside_every_home_is_misplaced_and_defines_nothing() {
        // Mutation checked: with the `None` arm pushing no finding, the count is zero.
        let e = table(vec![("notes/a.md", "### A decision `##stray`\n")]);
        assert_eq!(e.len(), 0, "a misplaced slug defines nothing");
        let found = findings(vec![("notes/a.md", "### A decision `##stray`\n")]);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].starts_with("notes/a.md:1") && found[0].contains("no heading register home"),
            "{found:#?}"
        );
        // A file merely NAMED like a home, in a directory that is no anchor's docs/.
        let found = findings(vec![("notes/docs/design.md", "### A decision `##stray`\n")]);
        assert_eq!(found.len(), 1, "{found:#?}");
        // A slug inside a FILE register's instance is misplaced too: its entries are files.
        let found = findings(vec![(
            "docs/open-issues/an-entry.md",
            "### A decision `##stray`\n",
        )]);
        assert_eq!(found.len(), 1, "{found:#?}");
    }

    #[test]
    fn a_slug_at_the_wrong_heading_level_or_at_a_line_head_is_misplaced_even_in_a_home() {
        for (line, why) in [
            ("# A title `##deep`\n", "level-1"),
            // One level off the design register's level three, above and below.
            ("## A grouping `##deep`\n", "level-2"),
            ("#### A deep heading `##deep`\n", "level-4"),
            ("##### A deeper heading `##deep`\n", "level-5"),
            ("`##deep` — **The statement.**\n", "head of a plain line"),
            ("as `##deep` records\n", "middle of a line"),
            // A table cell defines nothing, in any column.
            ("| A decision in a row | `##deep` |\n", "table cell"),
            ("| `##deep` | A decision in a row |\n", "table cell"),
        ] {
            let e = table(vec![("docs/design.md", line)]);
            assert_eq!(e.len(), 0, "{line:?} must define nothing");
            let found = findings(vec![("docs/design.md", line)]);
            assert_eq!(found.len(), 1, "{line:?}: {found:#?}");
            assert!(found[0].contains(why), "{line:?}: {found:#?}");
            // The pieces `is written` and `and defines nothing` that the failure table of
            // `agent@knowledge-architect-routing-reviewer` quotes, which
            // `design@knowledge-architect@printed-output-internal-unless-named` names.
            assert!(
                found[0].contains("`##deep` is written")
                    && found[0].contains("and defines nothing"),
                "{line:?}: {found:#?}"
            );
        }
    }

    #[test]
    fn a_slug_is_judged_against_the_level_of_the_register_whose_home_holds_it() {
        // The same level-three heading defines in the design home and is misplaced in the
        // goals home, whose level is two; the reverse holds for a level-two heading.
        let e = table(vec![
            ("docs/design.md", "### A decision `##at-three`\n"),
            ("docs/goals.md", "## A goal `##at-two`\n"),
        ]);
        assert_eq!(e.len(), 2);
        assert!(e.definition_findings().is_empty(), "{:#?}", e.findings);
        let e = table(vec![("docs/goals.md", "### A goal `##at-three`\n")]);
        assert_eq!(e.len(), 0);
        let found = e.definition_findings();
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0]
                .custom()
                .expect("a custom")
                .what
                .contains("level-3"),
            "{found:#?}"
        );
        // The action names each home with the level its entries sit at.
        assert!(
            found[0]
                .custom()
                .expect("a custom")
                .action
                .contains("goal at level 2"),
            "{found:#?}"
        );
    }

    #[test]
    fn a_heading_at_the_register_level_with_no_slug_is_a_finding_and_no_other_is() {
        // The reproduction of the issue this closes: a tripwire written without a slug.
        let found = findings(vec![("docs/tripwires.md", "## Guarding it\n")]);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].starts_with("docs/tripwires.md:1") && found[0].contains("level-2"),
            "{found:#?}"
        );
        // The pieces `heading` and `home carries no slug` that the failure table of
        // `agent@knowledge-architect-routing-reviewer` quotes, which
        // `design@knowledge-architect@printed-output-internal-unless-named` names.
        assert!(
            found[0].contains("heading \"Guarding it\"")
                && found[0].contains("in a tripwire home carries no slug"),
            "{found:#?}"
        );
        assert_eq!(
            table(vec![("docs/tripwires.md", "## Guarding it\n")]).len(),
            0
        );
        // In the design home, level three owes a slug, and the title, a level-two grouping
        // and a level-four heading owe none.
        let found = findings(vec![(
            "docs/design.md",
            "# Decisions\n\n## A grouping\n\n### Lost its slug\n\n#### Detail\n",
        )]);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(found[0].starts_with("docs/design.md:5"), "{found:#?}");
    }

    #[test]
    fn an_indented_heading_is_judged_like_any_other() {
        // Markdown reads a heading indented by up to three spaces as a heading, so the
        // invariant holds of it: unslugged, it is reported.
        let found = findings(vec![("docs/design.md", "   ### Indented and unslugged\n")]);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(found[0].contains("carries no slug"), "{found:#?}");
    }

    #[test]
    fn a_reference_on_an_unslugged_heading_is_not_its_slug() {
        // The shape a tripwire takes: its heading names what it guards. A reference span on
        // the line is no slug, so the heading is still unslugged.
        let found = findings(vec![(
            "docs/tripwires.md",
            "## Guarding `design@a-project@a-decision`\n",
        )]);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(found[0].contains("carries no slug"), "{found:#?}");
    }

    #[test]
    fn a_rust_file_under_a_directory_home_is_no_register_document() {
        // A home holds markdown. A doc comment's heading owes no slug, and a slug in one is
        // misplaced, whatever directory the file sits in.
        let e = table(vec![(
            "docs/design/example.rs",
            "//! ### A heading in a doc comment\n//! ### Another `##from-rust`\nfn f() {}\n",
        )]);
        assert_eq!(e.len(), 0, "{:#?}", e.defined);
        let found: Vec<String> = e
            .definition_findings()
            .iter()
            .map(|f| f.custom().expect("a custom").what.clone())
            .collect();
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(found[0].contains("no heading register home"), "{found:#?}");
    }

    #[test]
    fn the_findings_of_one_document_come_in_line_order() {
        // The unslugged-heading findings and the misplaced ones are produced by two passes,
        // and a reader walks the file top to bottom.
        let found = findings(vec![(
            "docs/design.md",
            "#### Deep `##a-deep-one`\n\n### No slug\n\n#### Deep `##another`\n",
        )]);
        let lines: Vec<&str> = found
            .iter()
            .map(|f| f.split("  ").next().unwrap())
            .collect();
        assert_eq!(
            lines,
            vec!["docs/design.md:1", "docs/design.md:3", "docs/design.md:5"],
            "{found:#?}"
        );
    }

    #[test]
    fn the_readme_of_a_directory_home_owes_no_slug() {
        // It is the head of the home: an introduction, not an entry.
        let found = findings(vec![
            ("docs/design/README.md", "# Design\n\n### How to read it\n"),
            (
                "docs/tripwires/README.md",
                "# Tripwires\n\n## How to read them\n",
            ),
        ]);
        assert!(found.is_empty(), "{found:#?}");
        // A file that is no home owes nothing either.
        assert!(findings(vec![("notes/a.md", "### A heading\n")]).is_empty());
    }

    #[test]
    fn a_declared_register_is_judged_at_the_level_it_declares() {
        // Level five, which no built-in register uses, so the level is read from the
        // declaration and not compiled in, and a heading that deep is seen at all.
        let text =
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
             [registers.note]\nscope = \"component\"\nshape = \"heading\"\ndir = \"notes\"\n\
             level = 5\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n\
             ";
        let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
        assert!(m.complaints().is_empty(), "{:#?}", m.complaints());
        let a = Anchors::declared(&m);
        let e = table_under(
            vec![(
                "docs/notes.md",
                "# Notes\n\n##### A note `##a-note`\n\n### Too shallow `##shallow`\n\n\
                 ##### No slug\n",
            )],
            &a,
        );
        assert_eq!(
            e.resolve(&a, &Kind::new("note"), "a-project", "a-note"),
            Resolution::Resolved
        );
        let found: Vec<String> = e
            .definition_findings()
            .iter()
            .map(|f| format!("{}  {}", f.location(), f.custom().expect("a custom").what))
            .collect();
        assert_eq!(found.len(), 2, "{found:#?}");
        assert!(
            found
                .iter()
                .any(|f| f.starts_with("docs/notes.md:5") && f.contains("level-3")),
            "{found:#?}"
        );
        assert!(
            found
                .iter()
                .any(|f| f.starts_with("docs/notes.md:7") && f.contains("carries no slug")),
            "{found:#?}"
        );
    }

    #[test]
    fn a_register_declared_at_level_six_sees_its_headings() {
        // The deepest level markdown has: a heading there is observed, so an unslugged one
        // is reported and a slugged one defines.
        let text =
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
             [registers.note]\nscope = \"component\"\nshape = \"heading\"\ndir = \"notes\"\n\
             level = 6\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n\
             ";
        let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
        let a = Anchors::declared(&m);
        let e = table_under(
            vec![(
                "docs/notes.md",
                "###### A note `##a-note`\n\n###### No slug\n",
            )],
            &a,
        );
        assert_eq!(e.len(), 1);
        assert_eq!(e.definition_findings().len(), 1, "{:#?}", e.findings);
        assert!(e.definition_findings()[0]
            .custom()
            .expect("a custom")
            .what
            .contains("carries no slug"));
    }

    #[test]
    fn a_definition_belongs_to_the_deepest_anchor_holding_its_document() {
        let e = table(vec![
            ("docs/design.md", "### A decision `##a-word`\n"),
            ("parts/a-part/docs/design.md", "### A decision `##a-word`\n"),
        ]);
        assert_eq!(e.len(), 2, "two anchors, two entities");
        assert!(e.definition_findings().is_empty());
        let a = anchors();
        assert_eq!(
            e.resolve(&a, &Kind::new("design"), "a-part", "a-word"),
            Resolution::Resolved
        );
        assert_eq!(
            e.resolve(&a, &Kind::new("design"), "a-project", "a-word"),
            Resolution::Resolved
        );
    }

    #[test]
    fn two_definitions_in_one_instance_are_a_finding_at_each_site() {
        // Mutation checked: iterating `sites.iter().take(1)` leaves one finding, and the
        // assertion on two fails.
        let found = findings(vec![
            (
                "docs/design.md",
                "### One `##twice-defined`\n\n### Two `##twice-defined`\n",
            ),
            ("docs/goals.md", "## A goal `##twice-defined`\n"),
        ]);
        assert_eq!(found.len(), 2, "{found:#?}");
        assert!(
            found[0].starts_with("docs/design.md:1") && found[0].contains("docs/design.md:3"),
            "{found:#?}"
        );
        assert!(
            found[1].starts_with("docs/design.md:3") && found[1].contains("docs/design.md:1"),
            "{found:#?}"
        );
        assert!(
            found
                .iter()
                .all(|f| f.contains("`design@a-project@twice-defined`")),
            "the finding names the entity in the grammar: {found:#?}"
        );
        // The repair names both causes, since two copies of one entry and two entries sharing
        // an id are repaired apart. Mutation checked: the repair that keeps one definition alone.
        let e = table(vec![(
            "docs/design.md",
            "### One `##twice-defined`\n\n### Two `##twice-defined`\n",
        )]);
        assert!(
            e.definition_findings().iter().all(|f| {
                f.custom().expect("a custom").action.contains(
                "where they are two entries, give one a new id, and the references meant for it"
            )
            }),
            "{:#?}",
            e.definition_findings()
        );
    }

    #[test]
    fn a_misplaced_definition_does_not_count_toward_a_duplicate() {
        // It defines nothing, so it cannot collide with the one that does.
        let found = findings(vec![
            ("docs/design.md", "### One `##just-once`\n"),
            ("notes/a.md", "### One `##just-once`\n"),
        ]);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(found[0].contains("defines nothing"), "{found:#?}");
    }

    /// The claim: a register the root alone carries is read with no anchor, at the root's anchor,
    /// and its home under `register` too; each anchored spelling of either, and an empty id, is
    /// malformed, its repair the form with no anchor. Mutations checked, each caught: in
    /// `candidate`, the root-scoped arm made `if false {`; the `register` arm's no-anchor guard made
    /// `None if false`, and its anchored guard `Some((_, id)) if false`; in
    /// `root_register_candidate`, the empty-id arm made `if false {`, and the anchored arm
    /// `if false {`.
    #[test]
    fn a_root_register_is_read_with_no_anchor_and_its_anchored_forms_are_malformed() {
        let a = anchors();
        assert_eq!(
            candidate("goal@be-fast", &a),
            Candidate::Reference {
                kind: Kind::new("goal"),
                anchor: "a-project",
                id: "be-fast"
            }
        );
        assert_eq!(
            candidate("register@goal", &a),
            Candidate::Reference {
                kind: Kind::register(),
                anchor: "a-project",
                id: "goal"
            }
        );
        for span in [
            "goal@a-project@be-fast",
            "goal@a-part@be-fast",
            "goal@*@be-fast",
            "register@a-project@goal",
            "register@*@goal",
        ] {
            let Candidate::Malformed { repair, .. } = candidate(span, &a) else {
                panic!("{span} is not malformed: {:?}", candidate(span, &a));
            };
            assert!(repair.contains("with no anchor"), "{span}: {repair}");
        }
        let Candidate::Malformed { why, .. } = candidate("goal@", &a) else {
            panic!("an empty id is not malformed");
        };
        assert_eq!(why, "the id segment is empty");
        // Every other register keeps its anchor.
        assert!(matches!(
            candidate("design@a-project", &a),
            Candidate::Malformed { .. }
        ));
        assert!(matches!(
            candidate("register@design", &a),
            Candidate::Malformed { .. }
        ));
    }

    /// The claim: `spelled` writes a register the root alone carries, and its home, with no
    /// anchor, and every other reference as the table keys it. Mutations checked, each caught:
    /// `root_register(kind) ||` removed, and `|| (kind == REGISTER_KIND && root_register(id))`
    /// removed.
    #[test]
    fn spelled_writes_the_root_s_register_with_no_anchor() {
        assert_eq!(spelled("goal", "a-project", "be-fast"), "goal@be-fast");
        assert_eq!(spelled("register", "a-project", "goal"), "register@goal");
        assert_eq!(spelled("register", "*", "goal"), "register@goal");
        assert_eq!(
            spelled("register", "a-project", "design"),
            "register@a-project@design"
        );
        assert_eq!(spelled("design", "a-part", "x-y"), "design@a-part@x-y");
        assert_eq!(spelled("skill", "", "a-skill"), "skill@a-skill");
        assert_eq!(
            spelled("skill", "a-skill", "a-slug"),
            "skill@a-skill@a-slug"
        );
    }

    #[test]
    fn the_candidate_rule_admits_a_kind_or_an_anchor_at_the_head_and_nothing_else() {
        let a = anchors();
        assert_eq!(
            candidate("design@a-project@x-y", &a),
            Candidate::Reference {
                kind: Kind::new("design"),
                anchor: "a-project",
                id: "x-y"
            }
        );
        // The old forms: a component, the generic and the escape anchor in kind position.
        for span in ["a-project@docs/x.md", "*@docs/x.md", "elsewhere@x"] {
            assert!(
                matches!(candidate(span, &a), Candidate::AnchorInKindPosition { .. }),
                "{span}"
            );
        }
        // An email, a remote, a placeholder-free typo in the kind, an annotation: silent.
        for span in [
            "user@example.test",
            "git@host:x/y.git",
            "desing@a-project@x",
            "@Test",
        ] {
            assert_eq!(candidate(span, &a), Candidate::NotOne, "{span}");
        }
        // An empty head in front of a path shape is a pointer that would otherwise leave
        // every check: the retired `@` escape, or a kind never typed.
        assert!(
            matches!(candidate("@docs/x.md", &a), Candidate::Malformed { .. }),
            "{:?}",
            candidate("@docs/x.md", &a)
        );
    }

    #[test]
    fn a_declared_register_becomes_a_kind_the_candidate_rule_admits() {
        // Nothing about a kind is compiled in beyond `path`, `planned` and the built-in registers:
        // a project that declares a register makes its name spellable in kind position.
        let text =
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
             [locations.notes]\npath = \"notes\"\nregisters = [\"reading\", \"tripwire\"]\n\n\
             [registers.reading]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"readings\"\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n\
             ";
        let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
        let a = Anchors::declared(&m);
        assert!(a.kinds_listed().contains("reading"));
        assert_eq!(
            candidate("reading@notes@a-reading", &a),
            Candidate::Reference {
                kind: Kind::new("reading"),
                anchor: "notes",
                id: "a-reading"
            }
        );
        // Its home is under the location's own path, not under a `docs/` it does not have.
        let e = table_under(vec![("notes/readings/a-reading.md", "# A reading\n")], &a);
        assert_eq!(
            e.resolve(&a, &Kind::new("reading"), "notes", "a-reading"),
            Resolution::Resolved
        );
        // The location carries those registers and no others, so a built-in one it does not
        // carry is refused there with the carriers named.
        assert_eq!(
            e.resolve(&a, &Kind::new("design"), "notes", "anything"),
            Resolution::AnchorLacksRegister {
                carriers: vec!["a-project".to_string()]
            }
        );
    }

    #[test]
    fn a_location_inside_a_component_owns_the_documents_under_it() {
        // The location sits under the root component, so the deepest anchor is the location
        // and its heading home is its own. Read as the component's, the tripwire document
        // under the location is no register home of the root, and every entry in it is
        // reported as misplaced.
        // Mutation checked: filtering `owning` to components alone leaves this file with no
        // home and the entity count at zero.
        let text =
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
             [locations.notes]\npath = \"notes\"\nregisters = [\"tripwire\"]\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n\
             ";
        let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
        let a = Anchors::declared(&m);
        let e = table_under(
            vec![("notes/tripwires.md", "## Guarding it `##a-tripwire`\n")],
            &a,
        );
        assert!(
            e.definition_findings().is_empty(),
            "{:#?}",
            e.definition_findings()
        );
        assert_eq!(
            e.resolve(&a, &Kind::new("tripwire"), "notes", "a-tripwire"),
            Resolution::Resolved
        );
        // And not the root's: the two anchors are separate instances of one register.
        assert_eq!(
            e.resolve(&a, &Kind::new("tripwire"), "a-project", "a-tripwire"),
            Resolution::Undefined
        );
    }

    #[test]
    fn segmentation_takes_three_segments_except_that_a_path_may_hold_an_at_sign() {
        // Mutation checked: dropping the `!kind.is_path()` guard makes the path case
        // malformed and the first assertion fails.
        let a = anchors();
        assert_eq!(
            candidate("path@a-project@notes/a@b.md", &a),
            Candidate::Reference {
                kind: Kind::path(),
                anchor: "a-project",
                id: "notes/a@b.md"
            }
        );
        for span in [
            "design@a-project",
            "design@a-project@x@y",
            "design@@x",
            "design@a-project@",
            "path@a-project",
            "path@@x",
            "path@a-project@",
        ] {
            assert!(
                matches!(candidate(span, &a), Candidate::Malformed { .. }),
                "{span}"
            );
        }
    }

    #[test]
    fn each_way_a_reference_resolves_to_nothing_is_told_apart() {
        // The fourth arm needs an anchor that exists and lacks the register, which no
        // component has: the anchor is stated directly, the shape a location takes.
        let base = anchors();
        let root = base.by_name("a-project").expect("the root").clone();
        let bare = Anchor::location("bare", Path::new("bare"), vec!["tripwire".to_string()]);
        let a = Anchors::from_list(vec![root, bare], base.registers().clone());
        let model = Model::from_documents(vec![(
            PathBuf::from("docs/design.md"),
            "### A decision `##a-word`\n".to_string(),
        )]);
        let e = Entities::build(&model, &a);
        assert_eq!(
            e.resolve(&a, &Kind::new("design"), "nowhere", "a-word"),
            Resolution::UnknownAnchor
        );
        assert_eq!(
            e.resolve(&a, &Kind::new("design"), "bare", "a-word"),
            Resolution::AnchorLacksRegister {
                carriers: vec!["a-project".to_string()]
            }
        );
        assert_eq!(
            e.resolve(&a, &Kind::new("design"), "a-project", "other"),
            Resolution::Undefined
        );
        assert_eq!(
            e.resolve(&a, &Kind::new("design"), "a-project", "a-word"),
            Resolution::Resolved
        );
        // Every anchor but a milestone carries `path`, whatever its register list.
        assert!(a.by_name("bare").unwrap().carries(&Kind::path()));
    }

    #[test]
    fn the_required_document_set_carries_each_shape_with_its_kind() {
        // The compiled-in files, and the issue register's README and index, which are files inside
        // its home. A register's home itself is no required `path` target: the `register` kind
        // names it. Mutation checked: the `shape != Shape::Heading` test removed, which accepts
        // a heading register's README again.
        let a = anchors();
        assert_eq!(a.required_kind("README.md"), Some(false));
        assert_eq!(a.required_kind("docs/rejected-alternatives.md"), None);
        assert_eq!(a.required_kind("docs/open-issues/README.md"), Some(false));
        assert_eq!(a.required_kind("docs/open-issues/index.md"), Some(false));
        for home in [
            "docs/rejected.md",
            "docs/rejected",
            "docs/tripwires.md",
            "docs/design",
            "docs/open-issues",
            "docs/tripwires/README.md",
        ] {
            assert_eq!(a.required_kind(home), None, "{home}");
            assert!(a.generic_home_target(home).is_some(), "{home}");
        }
        // The root alone carries the goals home, and its `*` copy is the root's, so a path to it is
        // a home target under `*` as every component's home is. Mutation checked: the filter of
        // `generic_home_target`, `r.scope != Scope::OptIn ||` made `r.scope == Scope::Component ||`,
        // which leaves the goals home out.
        for home in ["docs/goals.md", "docs/goals", "docs/goals/README.md"] {
            assert_eq!(a.required_kind(home), None, "{home}");
            assert!(a.generic_home_target(home).is_some(), "{home}");
        }
        // A file register has no single-file shape, and a subdocument is no home.
        assert_eq!(a.required_kind("docs/open-issues.md"), None);
        assert!(a.generic_home_target("docs/open-issues.md").is_none());
        assert!(a
            .generic_home_target("docs/open-issues/README.md")
            .is_none());
        assert_eq!(a.required_kind("docs/design/one.md"), None);
        assert!(a.generic_home_target("docs/design/one.md").is_none());
        assert_eq!(a.required_kind("src/lib.rs"), None);
    }

    #[test]
    fn the_deepest_anchor_wins_and_a_component_wins_a_tie() {
        // Deepest, not shallowest: the nested component owns its own documents. The tie is
        // a declaration `manifest::collides` refuses, and until it is repaired the component
        // keeps its documents rather than every slug in them reading as misplaced.
        let a = anchors();
        assert_eq!(
            a.owning(Path::new("parts/a-part/docs/design.md")).name,
            "a-part"
        );
        assert_eq!(a.owning(Path::new("docs/design.md")).name, "a-project");
        let base = anchors();
        let root = base.by_name("a-project").expect("the root").clone();
        let shadow = Anchor::location("shadow", Path::new(""), vec!["issue".to_string()]);
        let tied = Anchors::from_list(vec![root, shadow], base.registers().clone());
        assert_eq!(tied.owning(Path::new("docs/design.md")).name, "a-project");
    }

    #[test]
    fn a_register_whose_name_merely_ends_in_the_path_word_is_not_the_path_kind() {
        let text =
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
             [registers.subpath]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"subpaths\"\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n\
             ";
        let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
        let a = Anchors::declared(&m);
        assert_eq!(a.kind("subpath"), Some(Kind::new("subpath")));
        assert!(!a.kind("subpath").expect("the kind").is_path());
        assert!(a.kind("path").expect("the path kind").is_path());
    }

    #[test]
    fn an_anchor_name_is_spellable_exactly_when_the_pattern_accepts_it() {
        for (name, ok) in [
            ("a-tool", true),
            ("an.engine", true),
            (".claude", true),
            ("an_engine", true),
            ("9lives", true),
            ("-leading-dash", false),
            ("has/slash", false),
            ("has space", false),
            ("", false),
        ] {
            assert_eq!(is_anchor_name(name), ok, "{name:?}");
        }
    }

    // The harness kinds, per `design@model@harness-kinds`.

    /// A model of walked documents and installed copies, and its table under the anchors of a
    /// project serving the `claude` harness, which the fixture manifest does by default.
    fn harness_table(walked: Vec<(&str, &str)>, installed: Vec<(&str, &str)>) -> Entities {
        let mut model = Model::from_documents(
            walked
                .into_iter()
                .map(|(p, t)| (PathBuf::from(p), t.to_string()))
                .collect(),
        );
        model.set_installed(
            installed
                .into_iter()
                .map(|(p, t)| (PathBuf::from(p), t.to_string()))
                .collect(),
        );
        Entities::build(&model, &anchors())
    }

    fn whats(e: &Entities) -> Vec<String> {
        e.definition_findings()
            .iter()
            .map(|f| f.custom().expect("a custom").what.clone())
            .collect()
    }

    /// The claim: a skill or an agent is defined from a walked file and from an installed copy
    /// alike, and each of its level-two headings' slugs defines a section under it. Mutation
    /// checked: dropping `model.installed()` from the documents `harness_definitions` reads
    /// leaves the installed skill and its section undefined.
    #[test]
    fn a_skill_is_defined_from_the_walk_and_from_an_installed_copy() {
        let own = "---\nname: my-skill\n---\n# Mine\n\n## Its part `##its-part`\n";
        let installed = "---\nname: knowledge-architect-review\n---\n# Review\n\n\
                         ## The axes `##review-axes`\n";
        let e = harness_table(
            vec![(".claude/skills/my-skill/SKILL.md", own)],
            vec![(
                ".claude/skills/knowledge-architect-review/SKILL.md",
                installed,
            )],
        );
        assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
        let skill = Kind::new(SKILL_KIND);
        assert!(e.defines(&skill, "", "my-skill"));
        assert!(e.defines(&skill, "my-skill", "its-part"));
        assert!(e.defines(&skill, "", "knowledge-architect-review"));
        assert!(e.defines(&skill, "knowledge-architect-review", "review-axes"));
        assert!(!e.defines(&skill, "my-skill", "review-axes"));
    }

    /// The claim: an agent is a Markdown file at any depth under the agents directory whose
    /// frontmatter sets `name`, and a file there with no `name` is no agent. Mutation checked:
    /// matching only a file directly under the directory leaves the nested agent undefined.
    #[test]
    fn an_agent_is_a_named_file_at_any_depth_and_a_file_with_no_name_is_none() {
        let agent =
            "---\nname: a-reviewer\ndescription: d\n---\n# A\n\n## Its steps `##its-steps`\n";
        let nested = "---\nname: deep-one\n---\n# D\n";
        let readme = "# Agents\n\nWhat sits here.\n";
        let e = harness_table(
            vec![
                (".claude/agents/a-reviewer.md", agent),
                (".claude/agents/review/deep-one.md", nested),
                (".claude/agents/README.md", readme),
            ],
            vec![],
        );
        assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
        let kind = Kind::new(AGENT_KIND);
        assert!(e.defines(&kind, "", "a-reviewer"));
        assert!(e.defines(&kind, "a-reviewer", "its-steps"));
        assert!(e.defines(&kind, "", "deep-one"));
        assert!(!e.defines(&kind, "", "README"));
    }

    /// The claim: the primer and the root instructions define their sections with no owner.
    #[test]
    fn the_primer_and_the_root_instructions_define_their_sections() {
        let e = harness_table(
            vec![("CLAUDE.md", "# P\n\n## Git `##git-workflow`\n")],
            vec![(
                PRIMER_PATH,
                "# Primer\n\n## Room to judge `##room-to-judge`\n",
            )],
        );
        assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
        assert!(e.defines(&Kind::new(INSTRUCTIONS_KIND), "", "git-workflow"));
        assert!(e.defines(&Kind::new(PRIMER_KIND), "", "room-to-judge"));
    }

    /// The claim: every level-two heading of a section home owes a slug, its finding names the
    /// repair, a slug at another level there defines nothing, and a fenced heading owes nothing.
    /// Mutation checked: the rule applied at level three reports neither case.
    #[test]
    fn a_section_home_owes_a_slug_on_every_level_two_heading() {
        let skill = "# S\n\n## Bare\n\n### Deep `##too-deep`\n\n```\n## Fenced\n```\n";
        let e = harness_table(vec![(".claude/skills/a-skill/SKILL.md", skill)], vec![]);
        let found = e.definition_findings();
        assert_eq!(found.len(), 2, "{:#?}", whats(&e));
        assert!(
            found[0]
                .custom()
                .expect("a custom")
                .action
                .contains("end it with its slug"),
            "{}",
            found[0].custom().expect("a custom").action
        );
        // The pieces `heading`, `is written` and `and defines nothing` that the failure table
        // of `agent@knowledge-architect-routing-reviewer` quotes, which
        // `design@knowledge-architect@printed-output-internal-unless-named` names.
        assert!(
            found[0]
                .custom()
                .expect("a custom")
                .what
                .contains("heading \"Bare\""),
            "{:#?}",
            whats(&e)
        );
        assert!(
            found[1]
                .custom()
                .expect("a custom")
                .what
                .contains("`##too-deep` is written")
                && found[1]
                    .custom()
                    .expect("a custom")
                    .what
                    .contains("and defines nothing"),
            "{:#?}",
            whats(&e)
        );
        assert!(!e.defines(&Kind::new(SKILL_KIND), "a-skill", "too-deep"));
    }

    /// The claim: a frontmatter `name` that differs from the skill's directory, or from the
    /// agent's file, is a finding, and so is `name` written twice; a skill with no `name` is
    /// accepted. Mutation checked: comparing the name only for agents misses the skill's.
    #[test]
    fn a_name_its_frontmatter_contradicts_is_a_finding() {
        let e = harness_table(
            vec![
                (
                    ".claude/skills/a-skill/SKILL.md",
                    "---\nname: other-one\n---\n# S\n",
                ),
                (
                    ".claude/agents/an-agent.md",
                    "---\nname: b-agent\n---\n# A\n",
                ),
                (
                    ".claude/agents/t-agent.md",
                    "---\nname: t-agent\nname: t-agent\n---\n# T\n",
                ),
                (
                    ".claude/skills/plain-skill/SKILL.md",
                    "---\ndescription: d\n---\n# P\n",
                ),
            ],
            vec![],
        );
        let found = whats(&e);
        assert_eq!(found.len(), 3, "{found:#?}");
        assert!(
            found
                .iter()
                .any(|w| w.contains("names this skill `other-one`")),
            "{found:#?}"
        );
        assert!(
            found
                .iter()
                .any(|w| w.contains("names this agent `b-agent`")),
            "{found:#?}"
        );
        assert!(
            found.iter().any(|w| w.contains("sets `name` twice")),
            "{found:#?}"
        );
        assert!(e.defines(&Kind::new(SKILL_KIND), "", "plain-skill"));
    }

    /// The claim: a skill or an agent whose name a reference cannot spell is a finding, and
    /// defines nothing. Mutation checked: deleting the grammar test defines `My_Skill`.
    #[test]
    fn a_name_outside_the_id_grammar_is_a_finding() {
        let e = harness_table(vec![(".claude/skills/My_Skill/SKILL.md", "# S\n")], vec![]);
        let found = whats(&e);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].contains("`My_Skill` cannot be the name of a skill"),
            "{found:#?}"
        );
        assert!(!e.defines(&Kind::new(SKILL_KIND), "", "My_Skill"));
    }

    /// The claim: only the `name:` line is read, so a frontmatter the subset refuses, with a list
    /// or an indented continuation, still names its file; quotes are removed.
    #[test]
    fn the_name_line_is_read_alone() {
        let yaml = "---\nname: \"a-skill\"\ntools: [Read, Grep]\ndescription: >\n  folded\n---\n";
        assert_eq!(frontmatter_name(yaml), NameLine::One("a-skill".to_string()));
        assert_eq!(frontmatter_name("# no block\n"), NameLine::Absent);
        assert_eq!(frontmatter_name("---\nname: x\n"), NameLine::Absent);
        assert_eq!(
            frontmatter_name("---\nname: x\nname: y\n---\n"),
            NameLine::Twice
        );
        // A YAML comment ends an unquoted value, and a quoted value ends at its closing quote.
        assert_eq!(
            frontmatter_name("---\nname: deploy  # the command\n---\n"),
            NameLine::One("deploy".to_string())
        );
        assert_eq!(
            frontmatter_name("---\nname: \"my-skill\"   # it\n---\n"),
            NameLine::One("my-skill".to_string())
        );
        // A blank line is part of a YAML block; an indented `name:` is a nested mapping's; an
        // empty value is no name.
        assert_eq!(
            frontmatter_name("---\ndescription: d\n\nname: x\n---\n"),
            NameLine::One("x".to_string())
        );
        assert_eq!(
            frontmatter_name("---\nmetadata:\n  name: x\n---\n"),
            NameLine::Absent
        );
        assert_eq!(frontmatter_name("---\nname:\n---\n"), NameLine::Absent);
    }

    /// The claim: each harness kind takes the arities of the milestone's mapping table, and any
    /// other is malformed with the kind's forms as its repair; under no harness the four words
    /// are no kind, and a span headed by one is silent. Mutation checked: segmenting a harness
    /// kind as a register kind makes a two-segment span malformed.
    #[test]
    fn a_harness_kind_takes_its_arities_and_no_other() {
        let a = anchors();
        let harness = |span: &'static str| match candidate(span, &a) {
            Candidate::Harness { kind, owner, id } => Some((kind.name().to_string(), owner, id)),
            _ => None,
        };
        assert_eq!(harness("skill@x"), Some(("skill".into(), "", "x")));
        assert_eq!(harness("skill@x@part"), Some(("skill".into(), "x", "part")));
        assert_eq!(harness("agent@y"), Some(("agent".into(), "", "y")));
        assert_eq!(harness("agent@y@part"), Some(("agent".into(), "y", "part")));
        assert_eq!(harness("primer@part"), Some(("primer".into(), "", "part")));
        assert_eq!(
            harness("instructions@part"),
            Some(("instructions".into(), "", "part"))
        );
        for span in [
            "skill@x@part@more",
            "agent@y@a@b",
            "primer@x@part",
            "instructions@x@part",
            "skill@",
            "skill@x@",
            "primer@",
        ] {
            assert!(
                matches!(candidate(span, &a), Candidate::Malformed { .. }),
                "{span}"
            );
        }
        let none =
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
                    [walk]\nskip-dirs = []\nskip-files = []\n\n[agents]\nharness = []\n";
        let quiet = Anchors::declared(
            &Manifest::parse(Path::new("/nowhere"), none).expect("a declaration"),
        );
        for span in [
            "skill@x",
            "agent@y@part",
            "primer@part",
            "instructions@part",
        ] {
            assert_eq!(candidate(span, &quiet), Candidate::NotOne, "{span}");
        }
    }

    /// The claim: every kind name is refused as a plan's name, per
    /// `design@model@a-placed-name-reads-as-nothing-else`. A built-in kind's name is one segment,
    /// so the id grammar refuses it first; a declared register's name of two segments reaches the
    /// kind test. Mutation checked: deleting the kind test passes `work-item`.
    #[test]
    fn a_kind_name_is_no_plan_name() {
        let text =
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
                    [locations.notes]\npath = \"notes\"\nregisters = [\"work-item\"]\n\n\
                    [registers.work-item]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"work-items\"\n\n\
                    [walk]\nskip-dirs = []\nskip-files = []\n\n";
        let m = Manifest::parse(Path::new("/nowhere"), text).expect("a declaration");
        for name in [
            "skill",
            "agent",
            "primer",
            "instructions",
            "design",
            "issue",
            "path",
            "planned",
        ] {
            assert!(milestone_refusal(name, &m).is_some(), "{name}");
        }
        assert_eq!(
            milestone_refusal("work-item", &m).as_deref(),
            Some("is the name of a kind")
        );
        assert_eq!(milestone_refusal("a-plan", &m), None);
    }

    /// The claim: an installed copy defines its entities and reports nothing, since it is never the
    /// project's to repair. Mutation checked: reporting the installed copies' findings fails it.
    #[test]
    fn an_installed_copy_defines_and_reports_nothing() {
        let e = harness_table(
            vec![],
            vec![(
                ".claude/skills/knowledge-architect-old/SKILL.md",
                "---\nname: other\n---\n# Old\n\n## Unslugged\n\n## Slugged `##slugged-part`\n",
            )],
        );
        assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
        assert!(e.defines(
            &Kind::new(SKILL_KIND),
            "knowledge-architect-old",
            "slugged-part"
        ));
    }

    /// The claim: an installed copy that defines one slug twice reports nothing either, so a stale
    /// copy cannot stop a run before the finding that names the install. A walked file colliding
    /// with a copy is still told. Mutation checked: leaving out the filter of `report_duplicates`
    /// reports the copy's two sites.
    #[test]
    fn a_slug_an_installed_copy_defines_twice_reports_nothing() {
        let twice = "---\nname: knowledge-architect-old\n---\n# Old\n\n\
                     ## One `##twice-over`\n\n## Two `##twice-over`\n";
        let path = ".claude/skills/knowledge-architect-old/SKILL.md";
        let e = harness_table(vec![], vec![(path, twice)]);
        assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
    }

    /// The claim: a frontmatter line that reads as a heading, inside a block holding a blank line,
    /// is no heading of the section home. Mutation checked: reading observations from the first
    /// line reports the comment line as an unslugged heading.
    #[test]
    fn a_frontmatter_line_is_no_section_heading() {
        let agent = "---\nname: my-agent\n\n## The tools it may use\ntools: Read\n---\n# A\n";
        let e = harness_table(vec![(".claude/agents/my-agent.md", agent)], vec![]);
        assert!(e.definition_findings().is_empty(), "{:#?}", whats(&e));
        assert!(e.defines(&Kind::new(AGENT_KIND), "", "my-agent"));
    }

    /// The claim: an agent's id is its file's name without one `.md`, so `dup.md.md` is an agent
    /// named `dup.md`, which no reference can spell. Mutation checked: stripping every trailing
    /// `.md` defines `dup`.
    #[test]
    fn an_agent_s_id_strips_one_suffix() {
        let e = harness_table(
            vec![(".claude/agents/dup.md.md", "---\nname: dup\n---\n# D\n")],
            vec![],
        );
        let found = whats(&e);
        assert!(
            found
                .iter()
                .any(|w| w.contains("`dup.md` cannot be the name of an agent")),
            "{found:#?}"
        );
        assert!(!e.defines(&Kind::new(AGENT_KIND), "", "dup"));
    }

    /// The claim: under `harness = []` a section home is an ordinary document, so a slug in the
    /// root CLAUDE.md or a skill is a misplaced definition, per `design@model@harness-kinds`; the
    /// harness kinds are listed as kinds only
    /// under the harness. Mutation checked: skipping section homes whatever the harness passes
    /// both; the harness kinds left out of the listing.
    #[test]
    fn under_no_harness_a_section_home_is_an_ordinary_document() {
        let none =
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
                    [walk]\nskip-dirs = []\nskip-files = []\n\n[agents]\nharness = []\n";
        let quiet = Anchors::declared(
            &Manifest::parse(Path::new("/nowhere"), none).expect("a declaration"),
        );
        let e = table_under(
            vec![
                ("CLAUDE.md", "# P\n\n## Git `##git-workflow`\n"),
                (".claude/skills/s/SKILL.md", "# S\n\n## Part `##part`\n"),
            ],
            &quiet,
        );
        assert_eq!(e.definition_findings().len(), 2, "{:#?}", whats(&e));
        assert!(!quiet.kinds_listed().contains(SKILL_KIND));
        assert!(anchors()
            .kinds_listed()
            .ends_with("skill, agent, primer, instructions"));
    }

    /// The claim: only the root CLAUDE.md and a `SKILL.md` directly in a skills directory are
    /// section homes. Mutation checked: a nested CLAUDE.md, or a nested `SKILL.md`, read as one.
    #[test]
    fn only_the_root_claude_md_and_a_direct_skill_are_section_homes() {
        assert_eq!(
            SectionHome::of(Path::new("CLAUDE.md"), ""),
            Some(SectionHome::Instructions)
        );
        assert_eq!(SectionHome::of(Path::new("crates/x/CLAUDE.md"), ""), None);
        assert_eq!(
            SectionHome::of(Path::new(".claude/skills/a/SKILL.md"), ""),
            Some(SectionHome::Skill("a".to_string()))
        );
        assert_eq!(
            SectionHome::of(Path::new(".claude/skills/a/b/SKILL.md"), ""),
            None
        );
        assert_eq!(
            SectionHome::of(Path::new(".claude/skills/a/other.md"), ""),
            None
        );
    }

    /// The claim: two agents of one name, in two directories, are the duplicate finding.
    #[test]
    fn two_agents_of_one_name_are_a_duplicate() {
        let e = harness_table(
            vec![
                (
                    ".claude/agents/a/twin-agent.md",
                    "---\nname: twin-agent\n---\n# T\n",
                ),
                (
                    ".claude/agents/b/twin-agent.md",
                    "---\nname: twin-agent\n---\n# T\n",
                ),
            ],
            vec![],
        );
        let found = whats(&e);
        assert_eq!(found.len(), 2, "{found:#?}");
        assert!(
            found
                .iter()
                .all(|w| w.contains("`agent@twin-agent` is also defined")),
            "{found:#?}"
        );
    }

    /// The claim: the message names the file the way a reader knows it.
    #[test]
    fn an_unslugged_heading_names_its_file() {
        let e = harness_table(vec![("CLAUDE.md", "# P\n\n## Bare\n")], vec![]);
        let found = whats(&e);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].contains("of the root CLAUDE.md carries no slug"),
            "{found:#?}"
        );
        // The piece `heading` that the failure table of
        // `agent@knowledge-architect-routing-reviewer` quotes, which
        // `design@knowledge-architect@printed-output-internal-unless-named` names.
        assert!(found[0].contains("heading \"Bare\""), "{found:#?}");
    }

    /// The claim: a skill the harness does not load, `synced` or a name beginning
    /// `anthropic-skills`, is a finding, per `design@model@unusable-harness-name-is-a-finding`.
    /// Mutation checked: testing only `synced` passes the second.
    #[test]
    fn a_skill_name_the_harness_reserves_is_a_finding() {
        let e = harness_table(
            vec![
                (".claude/skills/synced/SKILL.md", "# S\n"),
                (".claude/skills/anthropic-skills-x/SKILL.md", "# A\n"),
                (".claude/skills/synced-notes/SKILL.md", "# N\n"),
            ],
            vec![],
        );
        let found = whats(&e);
        assert_eq!(found.len(), 2, "{found:#?}");
        assert!(found.iter().any(|w| w.contains("`synced`")), "{found:#?}");
        assert!(
            found
                .iter()
                .any(|w| w.contains("no skill named `anthropic-skills-x`")),
            "{found:#?}"
        );
    }

    /// The definition findings of a project serving the `claude` harness, so the root CLAUDE.md
    /// is a section home, over the documents given. The table reads the documents alone: no walk
    /// and no file system, since a misplaced slug and the entity it names are both in the model.
    fn misplaced(docs: Vec<(&str, &str)>) -> Vec<ModelFinding> {
        let (e, _) = plan_table(docs);
        e.definition_findings().to_vec()
    }

    /// The one finding whose statement holds `what`.
    fn one_finding(found: &[ModelFinding], what: &str) -> ModelFinding {
        let hits: Vec<&ModelFinding> = found
            .iter()
            .filter(|f| f.custom().expect("a custom").what.contains(what))
            .collect();
        assert_eq!(hits.len(), 1, "expected exactly one {what:?} in {found:#?}");
        hits[0].clone()
    }

    /// The claim: a `##<slug>` in a plan document's prose naming a section of the root CLAUDE.md
    /// is told the section's reference form beside the move, per
    /// `principle@finding-names-the-repair`. Mutation checked, and caught: in
    /// `Entities::build`, `out.name_pointer_forms(anchors);` removed.
    #[test]
    fn a_slug_in_a_plan_naming_a_section_of_the_root_instructions_names_its_reference() {
        let found = misplaced(vec![
            (
                "CLAUDE.md",
                "# The project\n\n## Git `##git-workflow`\n\nAll work happens on a branch.\n",
            ),
            (
                "docs/plans/specs/a-spec/README.md",
                "# A spec\n\nThe branch follows `##git-workflow` of the root CLAUDE.md.\n",
            ),
        ]);
        let f = one_finding(&found, "`##git-workflow` is written");
        assert_eq!(
            f.path().expect("a path"),
            Path::new("docs/plans/specs/a-spec/README.md")
        );
        assert!(
            f.custom().expect("a custom").action.ends_with(
                "move it there, or delete it, or, to point at it, write `instructions@git-workflow`"
            ),
            "{f:#?}"
        );
    }

    /// The claim: an item cited in prose in its definition form, inside an item section of its
    /// own plan, is told where it stands, in the middle of a line rather than outside the item
    /// sections, and is told the item's reference form. Mutations checked, each caught: in
    /// `Entities::item_definitions`, `SlugSite::Inline => "in the middle of a line",` made
    /// `SlugSite::Inline => "outside the item sections",`; in `Entities::sort_from`,
    /// `m.index = *to;` made `let _ = to;`.
    #[test]
    fn an_item_cited_in_its_definition_form_names_the_item_s_reference() {
        let spec = "# A spec\n\n## Arguments\n\n### The argument `##the-argument`\n\nBody.\n\n\
                    ## Threads\n\n### A thread `##a-thread`\n\nIt rests on `##the-argument`.\n\n\
                    ### A thread with no slug\n";
        let found = misplaced(vec![("docs/plans/specs/a-spec/README.md", spec)]);
        // The heading's finding is found first and put after the slug's in line order, so the
        // form follows the slug's finding through that sort.
        let heading = one_finding(&found, "\"A thread with no slug\"");
        assert!(
            !heading
                .custom()
                .expect("a custom")
                .action
                .contains("to point at"),
            "{heading:#?}"
        );
        // The pieces `heading` and `carries no slug` that the failure table of
        // `agent@knowledge-architect-routing-reviewer` quotes, which
        // `design@knowledge-architect@printed-output-internal-unless-named` names; this form
        // holds no `home`.
        assert!(
            heading
                .custom()
                .expect("a custom")
                .what
                .contains("heading \"A thread with no slug\"")
                && heading
                    .custom()
                    .expect("a custom")
                    .what
                    .contains("carries no slug"),
            "{heading:#?}"
        );
        let f = one_finding(&found, "`##the-argument` is written");
        assert_eq!(
            f.custom().expect("a custom").what,
            "`##the-argument` is written in the middle of a line of the plan `a-spec` and defines \
             nothing"
        );
        assert!(
            f.custom()
                .expect("a custom")
                .action
                .ends_with("or, to point at it, write `argument@a-spec@the-argument`"),
            "{f:#?}"
        );
    }

    /// The claim: an item of another plan is not offered, since an item is cited only from inside
    /// its own plan, and a slug that names nothing keeps its repair as it was. Mutation checked,
    /// and caught: in `Entities::name_pointer_forms`,
    /// `!item || m.plan.as_deref() == Some(anchor.as_str())` made `!item || !m.id.is_empty()`.
    #[test]
    fn an_item_of_another_plan_and_a_slug_naming_nothing_keep_the_move_alone() {
        let found = misplaced(vec![
            (
                "docs/plans/specs/a-spec/README.md",
                "# A spec\n\n## Arguments\n\n### The argument `##the-argument`\n",
            ),
            (
                "docs/plans/specs/another-spec/README.md",
                "# Another spec\n\nIt reads `##the-argument` and `##names-nothing`.\n",
            ),
        ]);
        for slug in ["`##the-argument`", "`##names-nothing`"] {
            let f = one_finding(&found, &format!("{slug} is written"));
            assert_eq!(
                f.path().expect("a path"),
                Path::new("docs/plans/specs/another-spec/README.md")
            );
            assert!(
                f.custom()
                    .expect("a custom")
                    .action
                    .ends_with("move it there, or delete it"),
                "{f:#?}"
            );
        }
    }

    /// The claim: outside a plan, a slug naming entries of several registers names every form,
    /// and a slug in a section home of the harness names a section's. Mutations checked, each
    /// caught: in `Entities::name_pointer_forms`, `.take(1)` added before the `.map` that spells
    /// each form; in `Entities::section_home`, `misplaced.push((findings.len(), id.clone()));`
    /// removed.
    #[test]
    fn a_slug_naming_several_entities_names_each_form() {
        let found = misplaced(vec![
            (
                "CLAUDE.md",
                "# The project\n\n## Git `##git-workflow`\n\nAs `##git-workflow` says.\n",
            ),
            (
                "docs/design.md",
                "# Design\n\n### A decision `##one-subject`\n\nSee `##one-subject` below.\n",
            ),
            (
                "docs/open-issues/one-subject.md",
                "---\nkind: defect\n---\n# The subject\n",
            ),
        ]);
        let f = one_finding(&found, "`##one-subject` is written");
        assert!(
            f.custom().expect("a custom").action.ends_with(
                "or, to point at the entity it names, write one of \
                 `design@a-project@one-subject`, `issue@a-project@one-subject`"
            ),
            "{f:#?}"
        );
        let f = one_finding(&found, "`##git-workflow` is written in the root CLAUDE.md");
        assert!(
            f.custom().expect("a custom").action.ends_with(
                "move the slug to one, or delete it, or, to point at it, write \
                 `instructions@git-workflow`"
            ),
            "{f:#?}"
        );
    }
}
