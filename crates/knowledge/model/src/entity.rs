//! The table of every entity a citation can name, and the grammar that reads a citation.
//! `design@model@one-entity-table` explains why every check has to resolve names here.
//!
//! An entity has a **kind**, an **anchor**, an **id** and the places that define it. The registers
//! of the manifest supply most kinds, so a kind is a name and not an enum. [`Anchors::kind`] says
//! which words are kinds in a project.
//!
//! An anchor is a component, a location or a working document. [`Anchors`] knows which registers
//! each one carries and where it keeps them.
//!
//! A `path`, `planned` or `register` citation names no entity. This module splits it into segments,
//! and `crate::resolver` looks for its target.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use regex::Regex;

use crate::finding::{slashed, Found, ModelFinding};
use crate::manifest::{
    Manifest, Register, Registers, Shape, CARRIER_DIR, COMPONENT_DOCUMENTS, WORK_DIR, WORK_HEADING,
    WORK_REGISTER,
};
use crate::model::Model;
use crate::scan::{Observation, SlugSite};

use crate::design::DeclarationKind;
mod finding;
mod sections;
pub use finding::{EntityFinding, HarnessKind, HeadingHome, Misplacement, SectionFile};
use sections::SectionHome;

/// A kind that is not a register: a file or directory, defined by the tree itself.
pub(crate) const PATH_KIND: &str = "path";

/// The kind of a path the work will create, which must not exist yet. See
/// `design@model@planned-path-form`.
pub(crate) const PLANNED_KIND: &str = "planned";

/// The kind naming a register's home, `register@<anchor>@<register>`. It is resolved against the
/// anchors and is never in the table. See `design@model@register-home-reference`.
pub const REGISTER_KIND: &str = "register";

/// The kind of a skill of the harness, and of its sections.
pub(crate) const SKILL_KIND: &str = "skill";

/// The kind of a subagent of the harness, and of its sections.
pub(crate) const AGENT_KIND: &str = "agent";

/// The kind of a section of the installed primer.
pub(crate) const PRIMER_KIND: &str = "primer";

/// The kind of a section of the project's root instructions, its root CLAUDE.md.
pub const INSTRUCTIONS_KIND: &str = "instructions";

/// The kinds of the files that version 0.12.0 installed for Claude, cited with no anchor. They stay
/// reserved in every project. See `design@model@harness-kinds`.
pub(crate) const HARNESS_KINDS: [&str; 4] =
    [SKILL_KIND, AGENT_KIND, PRIMER_KIND, INSTRUCTIONS_KIND];

/// The path of the primer, as version 0.12.0 installed it.
const PRIMER_PATH: &str = ".claude/knowledge-architect/PRIMER.md";

/// What a reference names, as its first segment spells it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Kind(Arc<str>);

pub(crate) const AREA: &str = "design-area";
pub(crate) const GROUP: &str = "design-group";

impl Kind {
    /// Whether this names an area inside the design register.
    pub fn is_design_collection(&self) -> bool {
        self.name() == AREA
    }

    /// The kind spelled `name`, whether or not any register has that name.
    pub fn new(name: &str) -> Kind {
        Kind(Arc::from(name))
    }

    pub(crate) fn path() -> Kind {
        Kind::new(PATH_KIND)
    }

    /// Whether this is the kind `path`.
    pub fn is_path(&self) -> bool {
        &*self.0 == PATH_KIND
    }

    pub(crate) fn planned() -> Kind {
        Kind::new(PLANNED_KIND)
    }

    /// Whether this is the kind `planned`.
    pub fn is_planned(&self) -> bool {
        &*self.0 == PLANNED_KIND
    }

    pub(crate) fn register() -> Kind {
        Kind::new(REGISTER_KIND)
    }

    /// Whether this is the kind `register`.
    pub fn is_register(&self) -> bool {
        &*self.0 == REGISTER_KIND
    }

    /// Whether the id is a path under the anchor, as for `path` and `planned`.
    pub fn takes_a_path(&self) -> bool {
        self.is_path() || self.is_planned()
    }

    /// The word a reference spells.
    pub fn name(&self) -> &str {
        &self.0
    }

    /// Whether this is `skill`, `agent`, `primer` or `instructions`, which version 0.12.0 resolved.
    pub fn is_harness(&self) -> bool {
        HARNESS_KINDS.contains(&&*self.0)
    }

    /// Whether this is a skill or an agent, which has a name of its own. The other harness kinds
    /// have sections alone.
    pub fn is_named(&self) -> bool {
        &*self.0 == SKILL_KIND || &*self.0 == AGENT_KIND
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The anchor of a path that deliberately does not resolve in this tree.
pub(crate) const ESCAPE_ANCHOR: &str = "elsewhere";

/// The reserved anchor for every component's own copy of a path.
pub const EVERY_ANCHOR: &str = "*";

/// The anchor at which version 0.12.0 cited its plan documents. A project may take the name now.
/// Where none has, a citation at it is a leftover, and its repair names the present form.
const FORMER_WORK_ANCHOR: &str = "plans";

/// Whether the tool reserves a word for the `path` kind, so that no declared anchor may take it.
pub fn is_reserved_anchor(word: &str) -> bool {
    word == ESCAPE_ANCHOR || word == EVERY_ANCHOR
}

/// Whether a word names a kind in a project with these registers, now or in an earlier version. No
/// Component or location may take one, because the first word of a reference is read as a kind. See
/// `design@model@anchor-names-unique`.
///
/// A new kind that is no register has to be added here, to [`Anchors::kind`], to
/// [`Anchors::kinds_listed`] and to the names that `manifest::registers::resolve_registers` refuses.
pub(crate) fn is_kind_name(word: &str, registers: &Registers) -> bool {
    word == PATH_KIND
        || word == GROUP
        || DeclarationKind::named(word).is_some()
        || word == PLANNED_KIND
        || word == REGISTER_KIND
        || HARNESS_KINDS.contains(&word)
        || Registers::is_retired(word)
        || registers.area_register(word).is_some()
        || registers.by_name(word).is_some()
}

/// The names an anchor can have. A reference cannot spell any other, so a declaration with another
/// name is refused.
static ANCHOR_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\.?[A-Za-z0-9][A-Za-z0-9._-]*$").unwrap());

/// The ids a register's name and its directory can have. One segment is enough, since no lint looks
/// for them in prose.
static ENTITY_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]+(?:-[a-z0-9]+)*$").unwrap());

/// The ids an entry can have, in two segments or more. The lints would report an id that is one
/// ordinary word wherever somebody writes the word.
static ENTRY_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]+(?:-[a-z0-9]+)+$").unwrap());

/// Whether a reference can name an anchor called this.
pub fn is_anchor_name(name: &str) -> bool {
    ANCHOR_NAME.is_match(name)
}

/// Whether a register can have this name, or its home this directory.
pub fn is_entity_id(id: &str) -> bool {
    ENTITY_ID.is_match(id)
}

/// Whether an entry can have this id: a register entry, a working document or one of its headings,
/// a skill, an agent or a section.
pub fn is_entry_id(id: &str) -> bool {
    ENTRY_ID.is_match(id)
}

/// Where one register's entries live, for one anchor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    /// The file of a heading register kept in one document. A register of another shape has no such
    /// file, and its path only helps to find one left behind.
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
    /// The registers it carries, by name. Every anchor but a working document takes a `path` too,
    /// which is not listed.
    pub registers: Vec<String>,
    /// Whether it is a component, which needs documents of its own beside its registers.
    pub is_component: bool,
    /// Whether it is a working document. The tree places these, and no manifest row does. It owns
    /// the named headings of all its files.
    pub is_working_document: bool,
}

impl Anchor {
    /// A component with every register it carries, homes under `docs/`.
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
            is_working_document: false,
        }
    }

    /// A location with the registers it declares, homes directly under its own path, or at it for a
    /// register declared with `dir = "."`.
    pub(crate) fn location(name: &str, path: &Path, registers: Vec<String>) -> Self {
        Self {
            name: name.to_string(),
            path: path.to_path_buf(),
            home_base: path.to_path_buf(),
            registers,
            is_component: false,
            is_working_document: false,
        }
    }

    /// A working document, carrying its named headings.
    pub(crate) fn working_document(name: &str, path: &Path) -> Self {
        Self {
            is_working_document: true,
            ..Self::location(name, path, vec![WORK_HEADING.into()])
        }
    }

    /// The sections declared for an entry.
    pub fn sections_of(&self, register: &Register) -> Vec<String> {
        register.sections.clone()
    }

    /// Whether this is the component at the project root.
    pub(crate) fn is_root(&self) -> bool {
        self.path.as_os_str().is_empty()
    }

    /// Whether a reference of this kind may name this anchor. A working document is cited whole and
    /// takes no path. A principle or an assumption is cited at the root, whichever component's
    /// design holds it.
    pub(crate) fn carries(&self, kind: &Kind) -> bool {
        if kind.takes_a_path() {
            return !self.is_working_document;
        }
        if DeclarationKind::named(kind.name()).is_some() {
            return self.is_root();
        }
        let name = if kind.is_design_collection() {
            "design"
        } else {
            kind.name()
        };
        self.registers.iter().any(|r| r == name)
    }

    /// Where this anchor keeps a register. The headings of a working document live inside the
    /// document itself.
    pub fn home_of(&self, register: &Register) -> Home {
        let (dir, file) = if register.dir == CARRIER_DIR {
            // A register at its carrier's own path has no single file, since `<path>.md` would lie
            // outside the carrier. The directory stands in for it. Compare the two before you look
            // for the file in a listing that holds directories.
            (self.home_base.clone(), self.home_base.clone())
        } else if register.shape == Shape::Document {
            // Working documents have no single-file shape either.
            let dir = register.home_in(&self.home_base);
            (dir.clone(), dir)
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
    // Homes of subject registers that hold any listed file. A home can hold only files the walk
    // does not read, so the documents cannot tell.
    present_subjects: std::collections::HashSet<PathBuf>,
    registers: Registers,
    /// How a citation of an old harness kind is read.
    sections: SectionPolicy,
    handbook: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SectionPolicy {
    /// The files version 0.12.0 installed define it.
    Installed,
    /// It is ordinary text.
    Absent,
    /// It is reported.
    Retired,
}

/// Whether a document at the place of a retired register's home reads as one: an entry with an
/// identifier, or, where it opens the home, the title such a home had.
fn reads_as_retired(doc: &crate::model::Document, register: &str, opens: bool) -> bool {
    let entry = |l: &crate::scan::Located| {
        matches!(
            l.what,
            Observation::SlugDef {
                site: SlugSite::Heading(_),
                ..
            }
        )
    };
    let words = if register == crate::manifest::REJECTED_REGISTER {
        "rejected design"
    } else {
        "tripwire"
    };
    doc.observations.iter().any(entry)
        || opens
            && crate::records::heading_text(doc, 1)
                .is_some_and(|title| title.to_lowercase().contains(words))
}

impl Anchors {
    /// Whether this is an editable handbook source. Its links are resolved where the page is
    /// published, so do not resolve them from here.
    pub fn handbook_source(&self, path: &Path) -> bool {
        self.handbook && path.starts_with(crate::handbook::SOURCE)
    }

    /// The anchors of one tree: the components and locations of its manifest, then one for each
    /// working document.
    ///
    /// `paths` has to be the listing of that same tree, a commit's included, because the working
    /// documents are read off it. It may leave out the directories. A document whose name no
    /// citation can spell is no anchor, and phase 2 reports it.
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
        // Declared anchors come first, so that `by_name` prefers one to a working document of the
        // same name. Phase 2 reports a name that is not spellable.
        for entry in placed_entries(&paths).iter().filter(|e| e.spellable) {
            list.push(Anchor::working_document(&entry.name, &entry.path));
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
            sections: if manifest.handbook() {
                SectionPolicy::Retired
            } else if manifest.installed_suite() {
                SectionPolicy::Installed
            } else {
                SectionPolicy::Absent
            },
        }
    }

    /// The anchors of a manifest over a tree without working documents.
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

    /// Whether the harness kinds are resolved here, as in a tree with the Claude files of version
    /// 0.12.0 and no handbook.
    pub(crate) fn serves_harness(&self) -> bool {
        self.sections == SectionPolicy::Installed
    }

    /// Every anchor, in the order [`Anchors::of`] builds them.
    pub fn all(&self) -> &[Anchor] {
        &self.list
    }

    /// The homes of retired registers that are still there, each with the register's name. A
    /// project may use such a path for something else, so what stands there has to read as an old
    /// home. See `design@model@record-migration-window`.
    pub fn retired_homes(&self, model: &Model) -> BTreeSet<(&'static str, PathBuf)> {
        let mut found = BTreeSet::new();
        for doc in model.documents().iter().filter(|d| d.is_markdown()) {
            let anchor = self.owning(&doc.rel);
            if anchor.is_working_document {
                continue;
            }
            for (register, base) in Registers::RETIRED {
                let dir = anchor.home_base.join(base);
                let file = dir.with_extension("md");
                let (home, opens) = if doc.rel == file {
                    (file, true)
                } else if doc.rel.starts_with(&dir) {
                    let opens = doc.rel == dir.join("README.md");
                    (dir, opens)
                } else {
                    continue;
                };
                if reads_as_retired(doc, register, opens) && !self.is_declared(anchor, &home) {
                    found.insert((register, home));
                }
            }
        }
        found
    }

    /// Whether the project declares a register or an anchor of its own at, around or inside
    /// `path`, which `anchor` owns.
    fn is_declared(&self, anchor: &Anchor, path: &Path) -> bool {
        let meets = |home: &Path| home.starts_with(path) || path.starts_with(home);
        self.list.iter().any(|a| a.path.starts_with(path))
            || anchor
                .registers
                .iter()
                .filter_map(|name| self.registers.by_name(name))
                .map(|register| anchor.home_of(register))
                .any(|home| meets(&home.dir) || meets(&home.file))
    }

    /// Every register of the manifest the anchors were built from.
    pub fn registers(&self) -> &Registers {
        &self.registers
    }

    /// The kind a word names in this project, or `None`. The four harness words are kinds only in a
    /// tree with the Claude files of version 0.12.0. Elsewhere [`candidate`] decides whether a
    /// citation headed by one is reported.
    pub fn kind(&self, word: &str) -> Option<Kind> {
        if DeclarationKind::named(word).is_some() || self.registers.area_register(word).is_some() {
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
        self.registers
            .by_name(word)
            .filter(|r| r.shape != Shape::Section)
            .map(|r| Kind::new(&r.name))
    }

    /// The kinds to suggest in a finding, joined by `, `.
    pub fn kinds_listed(&self) -> String {
        let mut names: Vec<&str> = self
            .registers
            .all()
            .iter()
            .filter(|r| r.shape != Shape::Section)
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
        names.extend(DeclarationKind::ALL.map(DeclarationKind::name));
        names.push(PATH_KIND);
        names.push(PLANNED_KIND);
        names.push(REGISTER_KIND);
        if self.serves_harness() {
            names.extend(HARNESS_KINDS);
        }
        names.join(", ")
    }

    /// The anchor a document belongs to: the deepest one whose path holds it. The root's path is
    /// empty, so the root owns what no other anchor does. A location inside a component owns its
    /// own documents.
    ///
    /// # Panics
    ///
    /// Panics when no anchor sits at the root. [`Anchors::of`] always builds one.
    pub fn owning(&self, rel: &Path) -> &Anchor {
        // The manifest refuses two anchors at one path. Until that is repaired the component wins,
        // or every slug in its documents would be reported as misplaced.
        self.list
            .iter()
            .filter(|a| rel.starts_with(&a.path))
            .max_by_key(|a| (a.path.components().count(), a.is_component))
            .expect("the anchor at the root is a prefix of every path")
    }

    /// The name of the anchor at the root, where a reference that names no anchor is read.
    ///
    /// # Panics
    ///
    /// Panics when no anchor sits at the root. [`Anchors::of`] always builds one.
    pub fn root_name(&self) -> &str {
        &self
            .list
            .iter()
            .find(|a| a.is_root())
            .expect("the root is always an anchor")
            .name
    }

    /// The anchor with this name, or `None`. A component or a location comes before a working
    /// document of the same name. To find the document, ask [`Anchors::working_document`].
    pub fn by_name(&self, name: &str) -> Option<&Anchor> {
        self.list.iter().find(|a| a.name == name)
    }

    /// The working document a citation of one of its headings names.
    pub fn working_document(&self, name: &str) -> Option<&Anchor> {
        self.list
            .iter()
            .find(|a| a.is_working_document && a.name == name)
    }

    /// The names of the components and locations, joined by `, `, as a finding lists them.
    pub fn listed(&self) -> String {
        self.list
            .iter()
            .filter(|a| !a.is_working_document)
            .map(|a| a.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Whether a reference could have `word` as its anchor: a component, a location or a reserved
    /// word.
    ///
    /// Working documents are left out on purpose. The question is asked to recognise a path written
    /// in the old form without a kind, and none of those ever named one. If they counted, creating
    /// a working document could turn an email address or a Git remote in an unrelated file into a
    /// finding.
    pub fn is_anchor_word(&self, word: &str) -> bool {
        is_reserved_anchor(word) || self.by_name(word).is_some_and(|a| !a.is_working_document)
    }

    /// Whether `anchor` owns `rel`. Ask this of each file found in the home of a file or a subject
    /// register. A file of an anchor nested in that home is no entry of it.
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

    /// Whether `path@*@<path>` is accepted before any component has the file, as it is for the
    /// documents every component needs. The value says whether the target is a directory.
    pub(crate) fn required_kind(&self, path: &str) -> Option<bool> {
        COMPONENT_DOCUMENTS.contains(&path).then_some(false)
    }

    /// The listed files below a `material` directory of a subject register. A path can name them,
    /// but they are not read as records.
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

    /// The anchor and the register whose home `target` is, or `None`. The README at the head of a
    /// heading or a subject register counts as its home. The files of a working document do not,
    /// since they are cited through the document. Strip a trailing slash or a suffix first.
    pub(crate) fn home_target(&self, target: &Path) -> Option<(&Anchor, &Register)> {
        self.instances()
            .into_iter()
            .filter(|(a, r, _)| !a.is_working_document && r.shape != Shape::Section)
            .find(|(_, r, home)| match r.shape {
                Shape::Heading => {
                    target == home.file || target == home.dir || target == home.readme
                }
                Shape::Subject => target == home.dir || target == home.readme,
                _ => target == home.dir,
            })
            .map(|(a, r, _)| (a, r))
    }

    /// The register whose home a component-relative path is under the anchor `*`. Keep the paths in
    /// step with [`Anchors::home_target`].
    pub(crate) fn generic_home_target(&self, path: &str) -> Option<&Register> {
        // A register of the root alone, or of some components, counts too, so that a path to its
        // home is reported. See `design@model@path-to-a-home-is-reported`.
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

/// A directory of docs/work/ that holds a README.md, and whether a citation can spell its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlacedEntry {
    /// Its basename, the working document's id.
    pub name: String,
    pub path: PathBuf,
    /// Whether a citation can spell the name. It may equal the name of a component or a location,
    /// since a citation of the document always opens with `work`.
    pub spellable: bool,
}

/// The working documents of a tree, those with a name nobody can cite included.
pub(crate) fn placed_entries(paths: &[&PathBuf]) -> Vec<PlacedEntry> {
    directory_entries(Path::new(WORK_DIR), paths.iter().copied())
        .into_iter()
        .map(|(name, path)| PlacedEntry {
            // This refuses every name of one word, `index` among them.
            spellable: is_entry_id(&name),
            name,
            path,
        })
        .collect()
}

/// The directories directly under `home` that hold a README.md file, by name.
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
            // Here README.md is itself a directory.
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

/// What a backticked span holding an `@` is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Candidate<'a> {
    /// A well-formed reference: kind, anchor word as written, id as written.
    Reference {
        /// The kind its first segment names.
        kind: Kind,
        /// The anchor as written. A reference that names none, such as a goal's or a principle's,
        /// gets the name of the root. For a heading of a working document this is the document.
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
    /// An anchor stands where the kind goes, as in the old form of a path.
    AnchorInKindPosition {
        /// The first segment, as written.
        head: &'a str,
    },
    /// The first segment is no kind, and what follows it reads as the rest of a citation. The kind
    /// is probably misspelt.
    UnknownKind {
        /// The first segment, as written.
        head: &'a str,
    },
    /// Not a reference, and nothing to report.
    NotOne,
    /// A reference of a harness kind, which names no anchor. `kind`, `owner` and `id` are its key
    /// in the entity table.
    Harness {
        /// The harness kind its first segment names.
        kind: Kind,
        /// The skill or the agent a section belongs to; empty where there is none.
        owner: &'a str,
        /// The name, or the section's slug.
        id: &'a str,
    },
}

/// Spell the reference to an entry as a document writes it. The anchor is left out where it is
/// empty, for a principle or an assumption, and for a register that the root alone carries, whether
/// its entry or its home is meant. The names are enough to tell, so this needs no manifest.
pub fn spelled(kind: &str, anchor: &str, id: &str) -> String {
    let root_register = crate::manifest::Registers::is_root_register_name;
    // A heading of a working document continues the document's own citation.
    let kind = if kind == WORK_HEADING {
        return format!("{WORK_REGISTER}@{anchor}@{id}");
    } else {
        kind
    };
    if anchor.is_empty()
        || DeclarationKind::named(kind).is_some()
        || root_register(kind)
        || (kind == REGISTER_KIND && root_register(id))
    {
        format!("{kind}@{id}")
    } else {
        format!("{kind}@{anchor}@{id}")
    }
}

/// Read one backticked span as a reference, if it is one.
///
/// The word before the first `@` decides. A kind starts a reference. An anchor there is a path in
/// the old form, without a kind. Some words that were kinds in earlier versions are reported with
/// what replaces them. Any other word is reported as a misspelt kind if an anchor and an entry's id
/// or an area's path follow it, and is silent otherwise. See `design@model@at-span-candidate-rule`.
///
/// The kind also decides how many segments follow. Never tell the kind from their number, or a
/// reference that lacks its anchor could pass as another form. Everything after the anchor of a
/// `path` or a `planned` belongs to the path, which may hold an `@`.
pub fn candidate<'a>(span: &'a str, anchors: &'a Anchors) -> Candidate<'a> {
    let Some((head, rest)) = span.split_once('@') else {
        return Candidate::NotOne;
    };
    // Somebody may forget the kind of a citation. Without an anchor in the second place, the span
    // is the notation of another tool, such as an annotation or a scoped package, `@types/node`.
    let names_anchor = rest
        .split_once('@')
        .is_some_and(|(anchor, _)| is_reserved_anchor(anchor) || anchors.by_name(anchor).is_some());
    if head.is_empty() && names_anchor {
        return Candidate::Malformed {
            why: "the kind segment is empty",
            repair: GENERIC_REPAIR,
        };
    }
    if anchors.sections == SectionPolicy::Retired && HARNESS_KINDS.contains(&head) {
        return Candidate::Malformed {
            why: "a skill, an agent or an instruction file is no longer an entry of the record",
            repair:
                "for one that knowledge-architect installed, name the handbook's method or say \
                     it in words; cite a file of your own by its path, as `path@<anchor>@<path>`",
        };
    }
    let Some(kind) = anchors.kind(head) else {
        // These were kinds of plan entries in earlier versions. Ask for the rest of their shape, so
        // that an email address stays ordinary text. A register the project declares under one of
        // these names was found above.
        if matches!(
            head,
            "spec"
                | "milestone"
                | "thread"
                | "argument"
                | "criterion"
                | "acceptance"
                | "plan"
                | "item"
        ) && rest.split_once('@').is_some_and(|(anchor, id)| {
            is_anchor_name(anchor) && is_entry_id(crate::resolver::without_suffix(id).0)
        }) {
            return Candidate::Malformed {
                why: "its kind has retired with the earlier plan documents",
                repair: "cite the working document of docs/work/ that carries on the work, as \
                         `work@<id>`, or from another working document one of its headings, as \
                         `work@<id>@<slug>`. Remove a reference that no longer serves the reader",
            };
        }
        if head == GROUP {
            return Candidate::Malformed {
                why: "design groups are now nested areas",
                repair: "cite the full area path as `design-area@<anchor>@<path>` or the specific design subject",
            };
        }
        if Registers::is_retired(head) {
            return Candidate::Malformed {
                why: "this register has retired",
                repair: "reconsider what this citation explained. Cite the surviving argument or remove a pointer that no longer helps",
            };
        }
        if anchors.is_anchor_word(head) {
            return Candidate::AnchorInKindPosition { head };
        }
        // This comes after the words above, whose findings say what replaced them. An area's path
        // has the shape of an id between its slashes.
        let names_entry = rest
            .split_once('@')
            .is_some_and(|(_, id)| id.split('/').all(is_entity_id));
        if names_anchor && names_entry {
            return Candidate::UnknownKind { head };
        }
        return Candidate::NotOne;
    };
    if kind.is_harness() {
        return harness_candidate(kind, rest);
    }
    if kind.name() == WORK_REGISTER {
        return work_candidate(kind, rest, anchors);
    }
    if DeclarationKind::named(kind.name()).is_some()
        || anchors.registers.is_root_register(kind.name())
    {
        return root_register_candidate(kind, rest, anchors);
    }
    if kind.is_register() {
        // The resolver tells the writer to drop a suffix. Left on here, it would hide the
        // register's name.
        let named = crate::resolver::without_suffix(rest).0;
        if let Some(declaration) = DeclarationKind::named(named) {
            return Candidate::Malformed {
                why: "principles and assumptions now belong to design subjects",
                repair: match declaration {
                    DeclarationKind::Principle => {
                        "cite `principle@<id>` or read all with show principles"
                    }
                    DeclarationKind::Assumption => {
                        "cite `assumption@<id>` or read all with show assumptions"
                    }
                },
            };
        }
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
        // Usually a form named in prose or an anchor's own directory, which cannot be cited under
        // its own name. The project's root has no anchor above it, so the text leaves it out.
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
    if anchor == FORMER_WORK_ANCHOR && anchors.by_name(anchor).is_none() {
        // The ordinary finding would list every anchor and not say where the documents went.
        return Candidate::Malformed {
            why: "the anchor `plans` has retired, and docs/plans/ has become docs/work/",
            repair: "cite a working document as `work@<id>`, their list as `register@work`, and \
                     its introduction as `path@<project>@docs/work/README.md`",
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

/// Read `work@<id>` or `work@<id>@<slug>`, where `rest` is the span after the kind.
fn work_candidate<'a>(kind: Kind, rest: &'a str, anchors: &'a Anchors) -> Candidate<'a> {
    let segments: Vec<&str> = rest.split('@').collect();
    match segments.as_slice() {
        [""] | ["", _] | [_, ""] => Candidate::Malformed {
            why: "a segment is empty",
            repair: WORK_REPAIR,
        },
        [id] => Candidate::Reference {
            kind,
            anchor: anchors.root_name(),
            id,
        },
        [document, slug] => Candidate::Reference {
            kind: Kind::new(WORK_HEADING),
            anchor: document,
            id: slug,
        },
        _ => Candidate::Malformed {
            why: "four or more segments",
            repair: WORK_REPAIR,
        },
    }
}

/// The two forms a citation of a working document takes.
const WORK_REPAIR: &str =
    "write `work@<id>` for a working document, or `work@<id>@<slug>` for one \
                           of its headings, each placeholder replaced or left in angle brackets";

/// Read a reference that names no anchor, such as a goal's or a principle's, where `rest` is the
/// span after the kind.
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

/// Read a reference of a harness kind, where `rest` is the span after the kind. A skill or an agent
/// takes its name, and the slug of a section after it if one is meant. The primer and the root
/// instructions take a slug alone.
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
    /// The anchor exists and carries no register of that kind.
    AnchorLacksRegister {
        /// The names of the anchors that carry the register.
        carriers: Vec<String>,
    },
    /// The anchor carries the register and defines no such id.
    Undefined,
    /// A heading of a working document is cited from a file that belongs to none.
    OutsideWork {
        /// The reference to the whole working document.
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
    /// The findings that `name_pointer_forms` still has to complete.
    misplaced: Vec<Misplaced>,
}

/// A slug written where it defines nothing. Its writer may have meant a definition or a pointer, so
/// the repair names both the move and the reference forms of what the id names. Those are known
/// only once every definition is read.
///
/// `index` is the place of its finding in `findings`. Whoever reorders these has to correct it, as
/// `sort_from` does.
#[derive(Debug)]
struct Misplaced {
    index: usize,
    id: String,
    in_work: bool,
}

impl Entities {
    /// Read every definition of the project. A misplaced, malformed or duplicate one becomes a
    /// finding, and so does a heading that should have a slug and has none.
    ///
    /// Each shape of register has a reader of its own. A new shape defines nothing until it gets
    /// one.
    pub fn build(model: &Model, anchors: &Anchors) -> Self {
        let mut out = Self::default();
        out.heading_definitions(model, anchors);
        out.subject_definitions(model, anchors);
        out.file_definitions(model, anchors);
        if anchors.serves_harness() {
            out.harness_definitions(model);
        }
        out.name_pointer_forms();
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

    /// The heading introducing a principle or assumption and the subject
    /// around it. Nothing when definitions compete or the register holding
    /// the declaration needs repair, since either could mislead a reader.
    pub fn declaration(
        &self,
        (kind, anchor, id): &crate::records::EntryKey,
    ) -> Option<(&crate::design::DesignSubject, &crate::design::DesignHeading)> {
        let [site] = self.sites(kind, anchor, id) else {
            return None;
        };
        self.subjects
            .values()
            .filter_map(|inspection| match inspection.register.as_ref() {
                Ok(crate::subjects::Explanations::Design(register)) => Some(register.subjects()),
                _ => None,
            })
            .flatten()
            .find_map(|(_, subject)| {
                let heading = subject
                    .headings
                    .iter()
                    .find(|h| h.site == *site && h.declaration().is_some())?;
                Some((subject, heading))
            })
    }

    fn subject_definitions(&mut self, model: &Model, anchors: &Anchors) {
        for (anchor, register, home) in anchors.instances() {
            if register.shape != Shape::Subject {
                continue;
            }
            let inspection = crate::subjects::Explanations::inspect(
                anchors,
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
        let retired = anchors.retired_homes(model);
        for doc in model.documents() {
            // The sections of these files belong to the harness kinds, whatever anchor holds the
            // file. `harness_definitions` reads them.
            if anchors.serves_harness() && SectionHome::of(&doc.rel, &doc.text).is_some() {
                continue;
            }
            // `check` reports a retired home as a whole. Its entries define nothing, and saying
            // so of each would hide the rest of the record from every command.
            if retired.iter().any(|(_, home)| doc.rel.starts_with(home)) {
                continue;
            }
            // Two passes add findings for this document. Put them in line order once both are done.
            let first = self.findings.len();
            let owner = anchors.owning(&doc.rel);
            if !owner.is_working_document && crate::work::place(&doc.rel).is_some() {
                self.unanchored_document(doc);
                continue;
            }
            if owner.is_working_document && doc.is_markdown() {
                self.work_heading_definitions(doc, owner);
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
                    None if doc.is_markdown()
                        && anchors
                            .home(owner, &Kind::new("design"))
                            .is_some_and(|home| doc.rel.starts_with(home.dir)) =>
                    {
                        self.push_misplaced(misplaced(Misplacement::Design), id, false)
                    }
                    None => {
                        let former = DeclarationKind::ALL.into_iter().find(|kind| {
                            let file = owner.path.join(kind.path());
                            owner.is_component
                                && (doc.rel == file || doc.rel.starts_with(file.with_extension("")))
                        });
                        let f = misplaced(match former {
                            Some(kind) => Misplacement::FormerDeclaration(kind.name()),
                            None => Misplacement::NoHome {
                                file: doc.rel.clone(),
                                owner: owner.name.clone(),
                            },
                        });
                        self.push_misplaced(f, id, false)
                    }
                }
            }
            self.sort_from(first);
        }
    }

    /// Any heading may carry a slug. The files of one working document share a namespace.
    fn work_heading_definitions(&mut self, doc: &crate::model::Document, owner: &Anchor) {
        for l in &doc.observations {
            let Observation::SlugDef { id, site } = &l.what else {
                continue;
            };
            if matches!(site, SlugSite::Heading(_)) {
                self.findings.extend(one_segment(&doc.rel, l.line, id));
                self.defined
                    .entry((Kind::new(WORK_HEADING), owner.name.clone(), id.clone()))
                    .or_default()
                    .push(Site {
                        file: doc.rel.clone(),
                        line: l.line,
                    });
            } else {
                let f = Found::at(
                    EntityFinding::MisplacedWorkHeading {
                        id: id.clone(),
                        at: *site,
                        document: owner.name.clone(),
                        forms: Vec::new(),
                    },
                    &doc.rel,
                    l.line,
                );
                self.push_misplaced(f.into(), id, true);
            }
        }
    }

    /// Report each slug below docs/work/ that no working document owns, because the name of its
    /// directory is refused. The finding names that cause, or the reader would be sent to move each
    /// slug.
    fn unanchored_document(&mut self, doc: &crate::model::Document) {
        for l in &doc.observations {
            let Observation::SlugDef { id, .. } = &l.what else {
                continue;
            };
            self.findings.push(
                Found::at(
                    EntityFinding::UnanchoredDocumentSlug { id: id.clone() },
                    &doc.rel,
                    l.line,
                )
                .into(),
            );
        }
    }

    /// Push the finding on a slug written where it defines nothing, and remember it for
    /// `name_pointer_forms`.
    fn push_misplaced(&mut self, finding: ModelFinding, id: &str, in_work: bool) {
        self.misplaced.push(Misplaced {
            index: self.findings.len(),
            id: id.to_string(),
            in_work,
        });
        self.findings.push(finding);
    }

    /// Put the findings from `first` on in line order, and move the indices in `misplaced` along
    /// with them. Two findings on one line keep their order.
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

    /// Give the finding of each misplaced slug the reference forms of what its id names, in case
    /// its writer meant a pointer. Call this once the table is whole. Only a working document may
    /// cite a heading of one.
    fn name_pointer_forms(&mut self) {
        for m in &self.misplaced {
            let forms: Vec<String> = self
                .defined
                .keys()
                .filter(|(_, _, id)| *id == m.id)
                .filter(|(kind, _, _)| kind.name() != WORK_HEADING || m.in_work)
                .map(|(kind, anchor, id)| spelled(kind.name(), anchor, id))
                .collect();
            if let ModelFinding::Entities(found) = &mut self.findings[m.index] {
                if let Some(brick) = found.kind.forms_mut() {
                    *brick = forms;
                }
            }
        }
    }

    /// Report each heading at the register's level that carries no slug. It reads as an entry, but
    /// nothing lists it and no reference can name it. A heading at another level is the text of a
    /// section.
    fn unslugged_headings(&mut self, doc: &crate::model::Document, register: &Register) {
        let Some(level) = register.level else {
            return;
        };
        // Any slug on the line counts. One that does not end the heading is already reported as
        // misplaced.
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

    /// One entity per file under a file register's home. The README and the old listing at its top
    /// are no entries. A README.md inside a subdirectory is reported, because no id can spell its
    /// name.
    fn file_definitions(&mut self, model: &Model, anchors: &Anchors) {
        for (anchor, register, home) in anchors.instances() {
            if matches!(register.shape, Shape::Document) {
                self.work_definitions(model, anchors, anchor, register);
                continue;
            }
            if register.shape != Shape::File {
                continue;
            }
            for doc in model.documents() {
                let Some(id) = entry_id(&doc.rel, &home.dir) else {
                    continue;
                };
                // A file of an anchor nested inside this home belongs to that anchor.
                // `manifest::collides` reports the nesting.
                if !anchors.owns_entry(anchor, &doc.rel) {
                    continue;
                }
                let at = Site {
                    file: doc.rel.clone(),
                    line: 1,
                };
                // This also refuses a README.md or an index.md inside a subdirectory, whose name is
                // one word.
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

    /// One entity per working document, defined at its README. They are read off the anchors, and
    /// phase 2 reports a directory that is none. If the walk does not read the README, the document
    /// defines nothing. A reference to it is then reported, where it would otherwise lead to a
    /// document no check has judged.
    fn work_definitions(
        &mut self,
        model: &Model,
        anchors: &Anchors,
        anchor: &Anchor,
        register: &Register,
    ) {
        for entry in anchors.all().iter().filter(|a| a.is_working_document) {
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
        // An installed copy reports nothing, as `harness_definitions` says.
        let installed = |file: &Path| model.installed().iter().any(|d| d.rel == file);
        for ((kind, anchor, id), sites) in &self.defined {
            if sites.len() < 2 {
                continue;
            }
            // Report each site and name the others, so that a reader of either copy learns of the
            // other.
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

    /// Resolve a reference with no citing file.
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

    /// Resolve a reference to an entity, written in the file `citing`. Do not ask about a `path`, a
    /// `planned` or a `register`, which are not in the table.
    ///
    /// A heading of a working document resolves only from a working document. That is judged before
    /// its slug, so a writer elsewhere gets the repair that applies whether or not the heading
    /// exists. With `None` for `citing` this is not judged.
    pub fn resolve_from(
        &self,
        anchors: &Anchors,
        kind: &Kind,
        anchor: &str,
        id: &str,
        citing: Option<&Path>,
    ) -> Resolution {
        let heading = kind.name() == WORK_HEADING;
        let found = if heading {
            anchors.working_document(anchor)
        } else {
            anchors.by_name(anchor)
        };
        let Some(a) = found else {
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
        if heading && citing.is_some_and(|path| !anchors.owning(path).is_working_document) {
            return Resolution::OutsideWork {
                form: spelled(WORK_REGISTER, "", &a.name),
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

    /// Every entity of one kind, as its anchor, its id and the sites that define it, ordered by
    /// anchor and then id.
    pub fn of_kind(&self, kind: &Kind) -> Vec<(&str, &str, &[Site])> {
        self.defined
            .iter()
            .filter(|((k, _, _), _)| k == kind)
            .map(|((_, anchor, id), sites)| (anchor.as_str(), id.as_str(), sites.as_slice()))
            .collect()
    }

    /// Whether the table defines this entity. For a harness kind `anchor` is the owner, or empty
    /// where there is none.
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

    /// Every id the table defines, with each kind and anchor that defines it. For a section of a
    /// skill or an agent the anchor is its owner. For the other entities of the harness kinds it is
    /// empty.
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

    /// The misplaced, malformed and duplicate definitions, which are the findings of phase 3. The
    /// table can be relied on only if there are none. See `design@model@what-the-model-represents`.
    pub fn definition_findings(&self) -> &[ModelFinding] {
        &self.findings
    }
}

/// The finding on a slug of one segment, or `None` for an id of two or more. Define the entry all
/// the same. References to it then resolve, and the rename is all the run asks for.
fn one_segment(rel: &Path, line: u32, id: &str) -> Option<ModelFinding> {
    (!is_entry_id(id))
        .then(|| Found::at(EntityFinding::OneSegment { id: id.to_string() }, rel, line).into())
}

/// The id of the file-register entry at `rel`, for a home at `dir`. `None` for a file outside it,
/// for one that is not `.md`, and for the README and the old listing at its top.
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

/// The heading register of `owner` whose home holds `rel`. `Err(dir)` is the README of a directory
/// home, which defines nothing. `None` for any other file, and for a source file below a home,
/// since the headings in its comments are no entries.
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

/// The heading register homes an anchor carries, as a finding names them.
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
