//! The entity table: everything a document can cite, and the one resolver every check reads.
//!
//! An entity has a **kind**, an **anchor**, an **id** and a **definition site**. The table is
//! built once from the model, and a reference `` `<kind>@<anchor>@<id>` `` is resolved against
//! it. Before this table five checks held five notions of a name; the argument is
//! `design@model@one-entity-table`.
//!
//! **A kind is a register's name, `path`, `planned`, `register`, or, in a historical Claude snapshot,
//! one of the four harness kinds.** The manifest selects built-in and custom registers, so the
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
    Manifest, Register, Registers, Shape, CARRIER_DIR, COMPONENT_DOCUMENTS, ITEM_REGISTER,
    PLANS_DIR, PLAN_REGISTER,
};
use crate::model::Model;
use crate::scan::{Observation, SlugSite};

mod design;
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

pub(crate) const AREA: &str = "design-area";
pub(crate) const GROUP: &str = "design-group";

impl Kind {
    /// Whether this names an area or group inside the design register.
    pub fn is_design_collection(&self) -> bool {
        matches!(self.name(), AREA | GROUP)
    }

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
        || matches!(word, AREA | GROUP)
        || word == PLANNED_KIND
        || word == REGISTER_KIND
        || HARNESS_KINDS.contains(&word)
        || Registers::is_legacy(word)
        || registers.area_register(word).is_some()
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
    /// The reserved path of a former register listing.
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
    /// One plan owns the items defined across all its authored documents.
    Plan,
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

    /// The anchor `plans`, carrying the plan register.
    pub(crate) fn plans() -> Self {
        Self {
            constructed: Some(Constructed::Plans),
            ..Self::location(
                PLANS_ANCHOR,
                Path::new(PLANS_DIR),
                vec![PLAN_REGISTER.into()],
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

    /// The anchor of one plan directory, carrying its items.
    pub(crate) fn plan(name: &str, path: &Path, register: &Register) -> Self {
        Self {
            constructed: Some(Constructed::Plan),
            entry_of: Some(EntryOf {
                register: PLAN_REGISTER.to_string(),
                parent: PLANS_ANCHOR.to_string(),
            }),
            ..Self::location(name, path, register.carries.clone())
        }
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

    /// Whether this is a plan anchor, which carries named items and
    /// no `path` kind.
    pub fn is_plan(&self) -> bool {
        matches!(self.constructed, Some(Constructed::Plan))
    }

    /// How a reference names this anchor as a whole, where it is an entry: a milestone as
    /// `plan@plans@<id>`, any other entry as `<register>@<parent>@<id>`.
    pub(crate) fn entry_form(&self) -> Option<String> {
        self.entry_of
            .as_ref()
            .map(|e| format!("{}@{}@{}", e.register, e.parent, self.name))
    }

    /// The sections declared for an entry.
    pub fn sections_of(&self, register: &Register) -> Vec<String> {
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
        let name = if kind.is_design_collection() {
            "design"
        } else {
            kind.name()
        };
        self.registers.iter().any(|r| r == name)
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
    // History and live walks both supply their listing here. A home can
    // contain only unscanned material, so documents alone cannot decide.
    present_subjects: std::collections::HashSet<PathBuf>,
    registers: Registers,
    /// Historical definitions, historical silence, or actionable migration findings.
    sections: SectionPolicy,
    handbook: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SectionPolicy {
    Installed,
    Absent,
    Migration,
    Retired,
}

impl Anchors {
    /// Links in editable handbook sources resolve at each publication site.
    pub fn handbook_source(&self, path: &Path) -> bool {
        self.handbook && path.starts_with(crate::handbook::SOURCE)
    }

    /// The anchors of one tree: the components and locations its manifest declares, then the
    /// anchor `plans`, one per plan, and one per entry of a declared Directory register.
    ///
    /// **`paths` is the tree's listing**, files and directories or files alone: the entry and
    /// plan anchors are read off it, so every caller that builds the anchors of a tree hands in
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
        // Every entry of every Directory register, a plan first, in the order that decides
        // which of two entries of one name is the anchor; a refused one is `tree`'s
        // finding, per `design@model@a-placed-name-reads-as-nothing-else`.
        let placed = placed_entries(manifest, &paths);
        for entry in placed.iter().filter(|e| e.refusal.is_none()) {
            if let Some(register) = registers.by_name(&entry.register) {
                list.push(if entry.register == PLAN_REGISTER {
                    Anchor::plan(&entry.name, &entry.path, register)
                } else {
                    Anchor::entry(&entry.name, &entry.path, register, &entry.parent)
                });
            }
        }
        // A retiring home belongs to the observed tree only while it exists. Keep
        // partial and malformed homes visible so the tree checks can diagnose them.
        // Explicit opt-ins remain in Manifest::locations even after a home is gone.
        if registers.legacy_records() {
            let present: std::collections::HashSet<_> =
                paths.iter().flat_map(|path| path.ancestors()).collect();
            for register in registers
                .all()
                .iter()
                .filter(|r| Registers::is_legacy(&r.name))
            {
                for anchor in &mut list {
                    let home = anchor.home_of(register);
                    if !present.contains(home.file.as_path())
                        && !present.contains(home.dir.as_path())
                    {
                        anchor.registers.retain(|name| name != &register.name);
                    }
                }
            }
        }
        let mut present_subjects = std::collections::HashSet::new();
        for r in registers.all().iter().filter(|r| r.shape == Shape::Subject) {
            for a in list.iter().filter(|a| a.registers.contains(&r.name)) {
                let dir = a.home_of(r).dir;
                if paths.iter().any(|p| p.starts_with(&dir)) {
                    present_subjects.insert(dir);
                }
            }
        }
        Self {
            list,
            registers,
            present_subjects,
            handbook: manifest.handbook(),
            sections: if manifest.shared_entry() && manifest.legacy_records() {
                SectionPolicy::Migration
            } else if manifest.shared_entry() {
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
            present_subjects: Default::default(),
            handbook: false,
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
        if matches!(word, AREA | GROUP) || self.registers.area_register(word).is_some() {
            return Some(Kind::new(word));
        }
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

    /// Kinds to suggest for new citations in a finding.
    pub fn kinds_listed(&self) -> String {
        let mut names: Vec<&str> = self
            .registers
            .all()
            .iter()
            .filter(|r| !Registers::is_legacy(&r.name))
            .map(|r| r.name.as_str())
            .collect();
        let areas: Vec<_> = self
            .registers
            .all()
            .iter()
            .filter(|r| r.shape == Shape::Subject)
            .map(|r| format!("{}-area", r.name))
            .collect();
        names.extend(areas.iter().map(String::as_str));
        names.extend([AREA, GROUP]);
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
    /// Optional introductions and legacy listings need an actual file
    /// in a component, just like other optional paths.
    pub(crate) fn required_kind(&self, path: &str) -> Option<bool> {
        COMPONENT_DOCUMENTS.contains(&path).then_some(false)
    }

    /// Listed files supplied as evidence alongside explanations. Keep these
    /// available for path resolution without reading their contents as records.
    pub fn subject_material(&self, files: &[PathBuf]) -> Vec<PathBuf> {
        let homes: Vec<_> = self
            .instances()
            .into_iter()
            .filter(|(_, r, _)| r.shape == Shape::Subject)
            .map(|(a, _, home)| (a, home.dir))
            .collect();
        files
            .iter()
            .filter(|file| {
                homes.iter().any(|(a, dir)| {
                    file.strip_prefix(dir)
                        .ok()
                        .and_then(Path::parent)
                        .is_some_and(|p| p.iter().any(|name| name == "material"))
                        && self.owns_entry(a, file)
                })
            })
            .cloned()
            .collect()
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
                Shape::Subject => target == home.dir || target == home.readme,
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
                    || (r.shape == Shape::Subject && path == format!("docs/{dir}/README.md"))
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
/// two of one name is the anchor: the plans first, then the declared Directory registers by
/// name, each register's entries by path, per `design@model@a-placed-name-reads-as-nothing-else`.
///
/// A name is refused by [`entry_refusal`], or because an earlier entry or a spec already holds
/// it: one name gives one anchor, and an entry and a spec are both anchors the tree places.
/// `paths` is the tree's listing, as for [`Anchors::of`].
pub(crate) fn placed_entries(manifest: &Manifest, paths: &[&PathBuf]) -> Vec<PlacedEntry> {
    let registers = manifest.registers();
    let mut out: Vec<PlacedEntry> = Vec::new();
    if manifest.plans() {
        let home = Path::new(PLANS_DIR);
        for (name, path) in directory_entries(home, paths.iter().copied()) {
            let refusal = entry_refusal(&name, manifest);
            out.push(PlacedEntry {
                register: PLAN_REGISTER.to_string(),
                parent: PLANS_ANCHOR.to_string(),
                name,
                path,
                refusal,
            });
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
                out.iter()
                    .find(|e| e.name == name && e.refusal.is_none())
                    .map(|other| {
                        if other.register == PLAN_REGISTER {
                            EntryRefusal::PlanName
                        } else {
                            EntryRefusal::EntryName(other.register.clone())
                        }
                    })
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

/// Entries directly under a home, recognized by a README file.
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

/// Why an entry directory's name makes it no anchor, whatever else the tree holds, or `None`
/// when it may be one.
///
/// An entry is cited `<register>@<parent>@<id>`, and its name stands in the anchor position of
/// every reference to what it carries, so it is an entry id, of two segments or more, and no other
/// anchor's name and no reserved word, per `design@model@a-placed-name-reads-as-nothing-else`. A
/// name another entry already holds is [`placed_entries`]' question.
pub(crate) fn entry_refusal(name: &str, manifest: &Manifest) -> Option<EntryRefusal> {
    // The grammar comes first, and it refuses every one-word name, `index` among them, which
    // would read as the home's retired listing beside the entry's `<id>.md`.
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
    /// A well-formed old instruction pointer awaiting migration. The original
    /// span names its target for the inventory, never a live entity.
    LegacyInstruction(Kind),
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
/// silent for the same reason. See `design@model@at-span-candidate-rule`.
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
    if anchors.sections == SectionPolicy::Migration && HARNESS_KINDS.contains(&head) {
        return match harness_candidate(Kind::new(head), rest) {
            Candidate::Harness { kind, .. } => Candidate::LegacyInstruction(kind),
            malformed => malformed,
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
        // Old plan references have no definitions, even during migration.
        // Match their actual shape so an email address remains ordinary prose,
        // and give an explicitly declared project register priority above.
        if matches!(
            head,
            "spec" | "milestone" | "thread" | "argument" | "criterion" | "acceptance"
        ) && rest.split_once('@').is_some_and(|(anchor, id)| {
            is_anchor_name(anchor) && is_entry_id(crate::resolver::without_suffix(id).0)
        }) {
            return Candidate::Malformed {
                why: "this plan reference uses a retired kind",
                repair: "cite the continuing plan as `plan@plans@<id>` or, from a plan, its named heading as `item@<plan>@<slug>`. Remove references that no longer serve the reader",
            };
        }
        if Registers::is_legacy(head) {
            return Candidate::Malformed {
                why: "this register has retired",
                repair: "reconsider what this citation explained. Cite the surviving argument or remove a pointer that no longer helps",
            };
        }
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
}

/// The table: every entity defined in the walk, keyed by kind, anchor and id.
#[derive(Debug, Default)]
pub struct Entities {
    defined: BTreeMap<(Kind, String, String), Vec<Site>>,
    subjects: BTreeMap<(String, String), crate::subjects::SubjectInspection>,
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
    in_plan: bool,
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
        out.design_collections(model, anchors);
        out.subject_definitions(model, anchors);
        out.file_definitions(model, anchors);
        if anchors.serves_harness() {
            out.harness_definitions(model);
        }
        out.name_pointer_forms(anchors);
        out.report_duplicates(model);
        out
    }

    /// The inspected hierarchy and repair sites for a subject register instance.
    pub fn subjects(
        &self,
        anchor: &str,
        register: &str,
    ) -> Option<&crate::subjects::SubjectInspection> {
        self.subjects.get(&(anchor.into(), register.into()))
    }

    fn subject_definitions(&mut self, model: &Model, anchors: &Anchors) {
        for (anchor, register, home) in anchors.instances() {
            if register.shape != Shape::Subject {
                continue;
            }
            let inspection = crate::subjects::Explanations::inspect(
                (anchors.root_name(), anchors.registers().legacy_records()),
                &home.dir,
                &anchor.name,
                &register.name,
                anchors.present_subjects.contains(&home.dir),
                model.documents().iter().filter(|doc| {
                    doc.rel.starts_with(&home.dir) && anchors.owns_entry(anchor, &doc.rel)
                }),
            );
            if let Err(problems) = &inspection.register {
                for problem in problems {
                    self.findings.push(
                        Found::at(
                            EntityFinding::SubjectStructure {
                                reason: problem.reason.clone(),
                            },
                            &problem.site.file,
                            problem.site.line,
                        )
                        .into(),
                    );
                }
            }
            for (key, sites) in &inspection.definitions {
                self.defined
                    .entry(key.clone())
                    .or_default()
                    .extend_from_slice(sites);
            }
            self.subjects
                .insert((anchor.name.clone(), register.name.clone()), inspection);
        }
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
                && crate::plan::place(&doc.rel).is_some()
            {
                self.unanchored_plan(doc, owner);
                continue;
            }
            if owner.is_plan() && doc.is_markdown() {
                self.item_definitions(doc, owner);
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
                        self.push_misplaced(misplaced(Misplacement::Cell), id, false);
                        continue;
                    }
                    SlugSite::LineHead => {
                        self.push_misplaced(misplaced(Misplacement::LineHead), id, false);
                        continue;
                    }
                    SlugSite::Inline => {
                        self.push_misplaced(misplaced(Misplacement::Inline), id, false);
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
                        self.push_misplaced(misplaced(Misplacement::Level(level)), id, false)
                    }
                    Some(Err(dir)) => {
                        let f = misplaced(Misplacement::DirectoryReadme(dir.clone()));
                        self.push_misplaced(f, id, false)
                    }
                    None => {
                        let f = misplaced(Misplacement::NoHome {
                            file: doc.rel.clone(),
                            owner: owner.name.clone(),
                        });
                        self.push_misplaced(f, id, false)
                    }
                }
            }
            self.sort_from(first);
        }
    }

    /// Any heading may name an item. Documents share their plan's namespace.
    fn item_definitions(&mut self, doc: &crate::model::Document, owner: &Anchor) {
        for l in &doc.observations {
            let Observation::SlugDef { id, site } = &l.what else {
                continue;
            };
            if matches!(site, SlugSite::Heading(_)) {
                self.findings.extend(one_segment(&doc.rel, l.line, id));
                self.defined
                    .entry((Kind::new(ITEM_REGISTER), owner.name.clone(), id.clone()))
                    .or_default()
                    .push(Site {
                        file: doc.rel.clone(),
                        line: l.line,
                    });
            } else {
                let f = Found::at(
                    EntityFinding::MisplacedItem {
                        id: id.clone(),
                        at: *site,
                        plan: owner.name.clone(),
                        forms: Vec::new(),
                    },
                    &doc.rel,
                    l.line,
                );
                self.push_misplaced(f.into(), id, true);
            }
        }
    }

    /// The slugs of a plan document whose plan is no anchor: a plan whose name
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
    fn push_misplaced(&mut self, finding: ModelFinding, id: &str, in_plan: bool) {
        self.misplaced.push(Misplaced {
            index: self.findings.len(),
            id: id.to_string(),
            in_plan,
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
    /// since its writer may have meant a pointer, per `design@check@finding-names-the-repair`.
    ///
    /// Only a plan document may refer to a plan item.
    fn name_pointer_forms(&mut self, anchors: &Anchors) {
        for m in &self.misplaced {
            let forms: Vec<String> = self
                .defined
                .keys()
                .filter(|(_, _, id)| *id == m.id)
                .filter(|(kind, _, _)| {
                    let item = anchors
                        .registers()
                        .by_name(kind.name())
                        .is_some_and(|r| r.shape == Shape::Section);
                    !item || m.in_plan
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
            if matches!(register.shape, Shape::Directory | Shape::Plan) {
                self.directory_definitions(model, anchors, anchor, register, &home);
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
        let installed = |file: &Path| model.installed().iter().any(|d| d.rel == file);
        for ((kind, anchor, id), sites) in &self.defined {
            if sites.len() < 2 {
                continue;
            }
            // One finding at each site, each naming the others, so the reader who opens
            // either copy is told the other exists.
            for site in sites.iter().filter(|s| !installed(&s.file)) {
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

    /// The same, from a citing file: an item of a plan resolves only from a plan document,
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
        let carried = anchors
            .registers()
            .area_register(kind.name())
            .map(|r| Kind::new(&r.name));
        let required = carried.as_ref().unwrap_or(kind);
        if !a.carries(required) {
            return Resolution::AnchorLacksRegister {
                carriers: anchors
                    .all()
                    .iter()
                    .filter(|a| a.carries(required))
                    .map(|a| a.name.clone())
                    .collect(),
            };
        }
        let item = anchors
            .registers()
            .by_name(kind.name())
            .is_some_and(|r| r.shape == Shape::Section);
        if item && a.is_plan() && citing.is_some_and(|path| !anchors.owning(path).is_plan()) {
            return Resolution::OutsidePlan {
                form: format!("{PLAN_REGISTER}@{PLANS_ANCHOR}@{}", a.name),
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
    /// findings, per `design@model@what-the-model-represents`: a tool that builds the table reads here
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
