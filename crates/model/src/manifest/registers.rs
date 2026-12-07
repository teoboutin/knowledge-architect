//! The register list: what a register is, the compiled-in registers, and the declarations of
//! `[registers.<name>]` folded into them and resolved, each refusal a finding on the manifest.
//!
//! A module of the manifest's own, since the register list changes apart from the rest of the
//! manifest, its walk, its anchors and its pin, and the file that held both was past one read in
//! its code alone. [`super`] re-exports its public items, so their paths are unchanged.

use super::*;
use crate::finding::ModelFinding;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Where a register keeps its entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// Entries are headings at the register's level carrying a slug, in `<dir>.md` or in
    /// `<dir>/` behind a README.
    Heading,
    /// Entries are files `<id>.md` under `<dir>/`, beside a README and a generated index.
    File,
    /// Entries are directories `<id>/` under `<dir>/`, each holding a `README.md`, beside a
    /// README and a generated index. Each entry is an anchor of its own, carrying the registers
    /// the Directory register's `carries` names, at the entry's own directory.
    Directory,
    /// Entries are level-three headings carrying a slug, under the level-two section the register
    /// names, in the documents of a plan anchor. Only the four item registers have it.
    Section,
    /// Entries are plan documents, each a directory holding a `README.md` and the files the plans
    /// layout admits beside it. Only `spec` and `milestone` have it: the plans layout is the
    /// tool's, and no declaration can give a register this shape.
    Plan(PlanKind),
}

/// The kind of a plan document's directory.
///
/// A spec and a milestone are the entries of the two plan registers; a slice is an entry of
/// `spec` that a milestone carries, which owes its own sections and is cited through its milestone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanKind {
    /// A directory of specs/, or of a group of specs/, holding its `README.md`.
    Spec,
    /// A directory of milestones/ holding its `README.md`, its slices and its `harvested/`.
    Milestone,
    /// A directory of a milestone holding its `README.md`, live or under `harvested/`.
    Slice,
}

/// Which anchors carry a register.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Every component carries it.
    Component,
    /// The project's root alone carries it, by a rule compiled into the tool that no declaration
    /// changes, so a reference to it names no anchor. Only the built-in `goal` and `principle`
    /// have it.
    Root,
    /// Only the locations that name it carry it.
    OptIn,
}

/// One register: a kind together with its storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Register {
    /// The word a reference spells in kind position.
    pub name: String,
    /// Which anchors carry it.
    pub scope: Scope,
    /// How its home stores its entries.
    pub shape: Shape,
    /// The basename of the home under the anchor's home base.
    pub dir: String,
    /// Heading and Section shapes: the one heading level every entry sits at. `None` for the
    /// file and directory shapes.
    pub level: Option<u8>,
    /// File shape: the level-two headings every entry carries, in order.
    pub sections: Vec<String>,
    /// File shape: each frontmatter key an entry carries, with its closed value set.
    pub metadata: Vec<(String, Vec<String>)>,
    /// The issue register alone: the kinds an entry may declare.
    pub kinds: Vec<String>,
    /// Section shape: the level-two section whose level-three headings are its entries.
    pub section: Option<String>,
    /// Directory shape: the registers each entry carries, at the entry's own directory.
    pub carries: Vec<String>,
    /// An `opt-in` register: the Components, by name, that carry it under their `docs/`, per
    /// `design@model@a-component-carries-what-a-project-attaches`.
    pub components: Vec<String>,
    /// A declared register's search rule, `search-whole-for`: the Components, by name, whose
    /// touch by a piece of work selects every entry of the register for the record search of that
    /// work, each read whole with no hop from it. Empty where the declaration sets no rule, and
    /// for every built-in register, which takes none.
    pub search_whole_for: Vec<String>,
    /// Whether this register is one of those the tool compiles in.
    pub built_in: bool,
}

impl Register {
    /// The directory of this register's home under `base`: `<base>/<dir>`, or `base` itself for
    /// a register declared at its carrier's own path.
    pub(crate) fn home_in(&self, base: &Path) -> PathBuf {
        if self.dir == CARRIER_DIR {
            base.to_path_buf()
        } else {
            base.join(&self.dir)
        }
    }

    /// The subsections an entry of this register owes under its last section, given the
    /// value of its first metadata key. Empty for every register but `issue`.
    pub fn owed_subsections(&self, kind: Option<&str>) -> &'static [&'static str] {
        if self.name != ISSUE_REGISTER {
            return &[];
        }
        match kind {
            Some("deferred") => &DEFERRED_SUBSECTIONS,
            _ => &ISSUE_SUBSECTIONS,
        }
    }
}

/// Every register of a project: the built-in ones, then the declared ones by name.
#[derive(Debug, Clone)]
pub struct Registers(pub(super) Vec<Register>);

impl Registers {
    /// Every register, the built-in ones first, then the declared ones by name.
    pub fn all(&self) -> &[Register] {
        &self.0
    }

    /// The register whose kind word is `name`, or `None` where no register has it.
    pub fn by_name(&self, name: &str) -> Option<&Register> {
        self.0.iter().find(|r| r.name == name)
    }

    /// Every register a declaration may name, comma-separated, as a finding lists them: all
    /// but the plan registers, which the plan anchors alone carry.
    pub(crate) fn listed(&self) -> String {
        self.0
            .iter()
            .filter(|r| !Self::is_plan_register(&r.name))
            .map(|r| r.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The registers every component carries.
    pub(crate) fn component_scoped(&self) -> impl Iterator<Item = &Register> {
        self.0.iter().filter(|r| r.scope == Scope::Component)
    }

    /// The registers the Component named `name` carries: every component-scoped one, each
    /// `opt-in` register the project attaches to it, and, at the root alone, each root-scoped one.
    pub(crate) fn carried_by_component<'a>(
        &'a self,
        name: &'a str,
        is_root: bool,
    ) -> impl Iterator<Item = &'a Register> + 'a {
        self.0.iter().filter(move |r| match r.scope {
            Scope::Component => true,
            Scope::Root => is_root,
            Scope::OptIn => r.components.iter().any(|c| c == name),
        })
    }

    /// Whether `name` is a register the project's root alone carries, whose references name no
    /// anchor.
    pub fn is_root_register(&self, name: &str) -> bool {
        self.by_name(name).is_some_and(|r| r.scope == Scope::Root)
    }

    /// Whether `name` is the name of a register the project's root alone carries. The scope is
    /// the tool's alone to give, to a built-in register, so the name answers with no manifest.
    pub fn is_root_register_name(name: &str) -> bool {
        name == GOAL_REGISTER || name == PRINCIPLE_REGISTER
    }

    /// The compiled-in registers, before any declaration is read.
    pub(super) fn built_in() -> Vec<Register> {
        let heading = |name: &str, dir: &str, level: u8| Register {
            name: name.to_string(),
            scope: Scope::Component,
            shape: Shape::Heading,
            dir: dir.to_string(),
            level: Some(level),
            sections: Vec::new(),
            metadata: Vec::new(),
            kinds: Vec::new(),
            section: None,
            carries: Vec::new(),
            components: Vec::new(),
            search_whole_for: Vec::new(),
            built_in: true,
        };
        let mut out = vec![
            heading("design", "design", 3),
            Register {
                scope: Scope::Root,
                ..heading(GOAL_REGISTER, "goals", 2)
            },
            Register {
                scope: Scope::Root,
                ..heading(PRINCIPLE_REGISTER, "principles", 3)
            },
            heading(TRIPWIRE_REGISTER, "tripwires", 2),
            heading(REJECTED_REGISTER, "rejected", 3),
            Register {
                name: ISSUE_REGISTER.to_string(),
                scope: Scope::Component,
                shape: Shape::File,
                dir: "open-issues".to_string(),
                level: None,
                sections: vec!["Summary".to_string(), "Details".to_string()],
                metadata: vec![(
                    "kind".to_string(),
                    ISSUE_KINDS.iter().map(|k| k.to_string()).collect(),
                )],
                kinds: ISSUE_KINDS.iter().map(|k| k.to_string()).collect(),
                section: None,
                carries: Vec::new(),
                components: Vec::new(),
                search_whole_for: Vec::new(),
                built_in: true,
            },
        ];
        // The plan registers are opt-in: the anchors the tool constructs name them, and no
        // declared anchor may. A plan document's README owes the plan sections; a slice's owes
        // its own list, which `Anchor::sections_of` gives at a milestone anchor.
        out.push(plan(
            SPEC_REGISTER,
            Shape::Plan(PlanKind::Spec),
            SPECS_HOME,
            None,
        ));
        // A milestone carries its slices and the four item registers, as a type of its own
        // rather than as an entry of the Directory shape, which a declared register uses with one
        // carried register.
        out.push(Register {
            carries: std::iter::once(SPEC_REGISTER)
                .chain(ITEM_REGISTERS.iter().map(|(name, _, _)| *name))
                .map(str::to_string)
                .collect(),
            ..plan(
                MILESTONE_REGISTER,
                Shape::Plan(PlanKind::Milestone),
                MILESTONES_HOME,
                None,
            )
        });
        for (name, dir, section) in ITEM_REGISTERS {
            out.push(plan(name, Shape::Section, dir, Some(section)));
        }
        out
    }

    /// Whether `name` is a register only the anchors the tool constructs carry: `spec`,
    /// `milestone` and the four item registers.
    pub fn is_plan_register(name: &str) -> bool {
        name == SPEC_REGISTER
            || name == MILESTONE_REGISTER
            || ITEM_REGISTERS.iter().any(|(n, _, _)| *n == name)
    }
}

/// One of the plan registers, which no declaration can change. `section` is an item register's
/// section, and makes its entries level-three headings.
pub(super) fn plan(name: &str, shape: Shape, dir: &str, section: Option<&str>) -> Register {
    Register {
        name: name.to_string(),
        scope: Scope::OptIn,
        shape,
        dir: dir.to_string(),
        level: section.map(|_| 3),
        sections: if section.is_some() {
            Vec::new()
        } else {
            PLAN_SECTIONS.iter().map(|s| s.to_string()).collect()
        },
        metadata: Vec::new(),
        kinds: Vec::new(),
        section: section.map(str::to_string),
        carries: Vec::new(),
        components: Vec::new(),
        search_whole_for: Vec::new(),
        built_in: true,
    }
}

/// A register as the manifest declares it.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct RegisterDecl {
    pub scope: Option<String>,
    pub shape: Option<String>,
    pub dir: Option<String>,
    pub level: Option<i64>,
    #[serde(default)]
    pub sections: Vec<String>,
    #[serde(default)]
    pub metadata: BTreeMap<String, MetadataDecl>,
    pub kinds: Option<Vec<String>>,
    pub carries: Option<Vec<String>>,
    pub components: Option<Vec<String>>,
    pub search_whole_for: Option<Vec<String>>,
}

/// One frontmatter key an entry must carry, and the values it accepts.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct MetadataDecl {
    pub values: Vec<String>,
}

/// A declared register is one a reference can name, at a home inside its anchor.
///
/// A register's name is what a reference spells in kind position, so a name outside the id
/// grammar is a register nothing can point at, and `path` and `planned` are names the resolver
/// answers before it ever reaches the register list. Its home is `<home base>/<dir>`, and a `dir`
/// other than [`CARRIER_DIR`] takes the grammar a register's name takes, which holds no `/` and no
/// `..` that would put the home somewhere the anchor does not reach; [`CARRIER_DIR`] on a component
/// register puts the home at every component's `docs/`, and a `dir`
/// that makes the root's home the plans directory gives one directory two meanings. Each is a
/// complaint, and the register is not declared. The built-in ones are named and placed by
/// this tool and are never refused here.
pub(super) fn resolve_registers(registers: &mut Registers, complaints: &mut Vec<ModelFinding>) {
    registers.0.retain(|register| {
        if register.built_in {
            return true;
        }
        let refusal = if crate::entity::HARNESS_KINDS.contains(&register.name.as_str()) {
            Some((
                format!(
                    "`{}` is a kind of the agent harness, a skill, an agent or a section of the \
                     primer or of the root CLAUDE.md",
                    register.name
                ),
                "rename the register; a reference whose kind segment is this word names the \
                 harness's entity and never reaches the register",
            ))
        } else if register.name == crate::entity::PATH_KIND
            || register.name == crate::entity::PLANNED_KIND
            || register.name == crate::entity::REGISTER_KIND
        {
            let what = if register.name == crate::entity::REGISTER_KIND {
                "a register's home"
            } else {
                "a file or directory"
            };
            Some((
                format!("`{}` is the reserved kind of {what}", register.name),
                "rename the register; a reference whose kind segment is this word resolves \
                 against the tree and never reaches the register",
            ))
        } else if !crate::entity::is_entity_id(&register.name) {
            Some((
                format!(
                    "`{}` cannot be spelled in a reference's kind segment",
                    register.name
                ),
                "name it in lower-case words joined by hyphens; a register nothing can point \
                 at is one every pointer misses in silence",
            ))
        } else if register.dir == CARRIER_DIR && register.scope == Scope::Component {
            // Every component would keep the home at its own `docs/`, the directory that holds
            // its other homes, so one directory would answer for several registers.
            Some((
                format!(
                    "the {} register's directory `{CARRIER_DIR}` puts its home at each \
                     component's docs/, beside the component's other homes",
                    register.name
                ),
                "give the register a directory of its own, or scope it `opt-in` and declare a \
                 location that carries it at its own path",
            ))
        } else if register.dir != CARRIER_DIR && !crate::entity::is_entity_id(&register.dir) {
            Some((
                format!(
                    "the {} register's directory `{}` is not one plain segment of lower-case \
                     letters and digits, in words joined by hyphens",
                    register.name, register.dir
                ),
                "rename it in lower-case letters and digits, as words joined by hyphens",
            ))
        } else if register.scope == Scope::Component
            && Path::new("docs").join(&register.dir) == Path::new(PLANS_DIR)
        {
            // Every component carries the register, the root included, whose home would then be
            // the plans directory the tool places the anchor `plans` at.
            Some((
                format!(
                    "the {} register's directory `{}` makes its home at the root {PLANS_DIR}/",
                    register.name, register.dir
                ),
                "give the register another directory; the plans directory is the anchor `plans`, \
                 which the tool constructs, and one directory answers for one anchor",
            ))
        } else {
            None
        };
        match refusal {
            Some((what, action)) => {
                complaints.push(ModelFinding::in_file(
                    "manifest",
                    "resolve_registers",
                    MANIFEST_NAME,
                    what,
                    action,
                ));
                false
            }
            None => true,
        }
    });
    // Two component registers at one directory: the first one asked would answer for every
    // entry in the shared home, and every reference of the other kind would dangle for ever
    // with nothing said. The later-declared one is refused; the built-in ones come first. A
    // root-scoped register keeps its home at the root's `docs/` beside them, so it counts too.
    let mut taken: Vec<(String, String)> = Vec::new();
    registers.0.retain(|register| {
        if register.scope == Scope::OptIn {
            return true;
        }
        if let Some((other, _)) = taken.iter().find(|(_, dir)| *dir == register.dir) {
            complaints.push(ModelFinding::in_file(
                "manifest",
                "resolve_registers",
                MANIFEST_NAME,
                format!(
                    "the {} and {other} registers share the home directory `{}`",
                    register.name, register.dir
                ),
                "give each register a directory of its own; one home answers for one \
                 register, and the other's references resolve to nothing",
            ));
            return false;
        }
        taken.push((register.name.clone(), register.dir.clone()));
        true
    });
    resolve_carries(registers, complaints);
}

/// What a Directory register's entries carry is one register a location could carry: an `opt-in`
/// register of the heading or file shape, per `design@model@declarable-directory-register`.
///
/// A component-scoped register is carried by every component already, a plan register by the
/// plan anchors alone, and a Directory register carried by an entry would nest anchors inside
/// anchors, which nothing has asked for. A refused name leaves the list and is reported, so the
/// entries carry what remains. Run after the refusals above, so a name that was refused as a
/// register is reported as no register here.
pub(super) fn resolve_carries(registers: &mut Registers, complaints: &mut Vec<ModelFinding>) {
    let known: Vec<(String, Scope, Shape, bool)> = registers
        .0
        .iter()
        .map(|r| (r.name.clone(), r.scope, r.shape, r.built_in))
        .collect();
    for register in registers.0.iter_mut().filter(|r| !r.built_in) {
        let table = keyed_table("registers", &register.name);
        register.carries.retain(|carried| {
            let why = match known.iter().find(|(n, ..)| n == carried) {
                None => "is no register",
                Some((_, _, _, true)) => "is a built-in register",
                Some((_, Scope::Component, ..)) => "is carried by every component already",
                Some((_, _, Shape::Directory, _)) => "is a directory register",
                Some(_) => return true,
            };
            complaints.push(ModelFinding::in_file(
                "manifest",
                "resolve_carries",
                MANIFEST_NAME,
                format!("{table} carries `{carried}`, which {why}"),
                "name an `opt-in` register of the heading or file shape; each entry carries \
                 it at the entry's own directory",
            ));
            false
        });
        // Each register an entry carries keeps its home at the entry's own directory, so a
        // second one would make that directory answer for two registers, the case
        // `design@model@anchor-collisions-refused` refuses for every other anchor. The first one
        // named stays.
        if register.carries.len() > 1 {
            for extra in register.carries.split_off(1) {
                complaints.push(ModelFinding::in_file(
                    "manifest",
                    "resolve_carries",
                    MANIFEST_NAME,
                    format!(
                        "{table} carries `{extra}` besides `{}`",
                        register.carries[0]
                    ),
                    "name one register; an entry keeps what it carries at its own directory, \
                     and one directory answers for one register",
                ));
            }
        }
    }
}

/// Fold the declarations into the compiled-in registers, and say what each one got wrong.
pub(super) fn build_registers(
    declared: &BTreeMap<String, RegisterDecl>,
    complaints: &mut Vec<ModelFinding>,
) -> Registers {
    let mut out = Registers::built_in();
    let mut complaints = Complaints(complaints);
    for (name, decl) in declared {
        let table = keyed_table("registers", name);
        // The plan registers' storage is the plans layout, which the tool fixes, so a table
        // for one changes nothing whatever it sets, and is refused as a whole.
        if Registers::is_plan_register(name) {
            complaints.0.push(ModelFinding::in_file(
                "manifest",
                "build_registers",
                MANIFEST_NAME,
                format!("{table} declares a plan register"),
                format!(
                    "delete the table; `{name}` is carried by the plan anchors alone, which the \
                     tool constructs under {PLANS_DIR}/ with a fixed layout"
                ),
            ));
            continue;
        }
        let built_in = out.iter().position(|r| r.name == *name);
        if let Some(at) = built_in {
            // A built-in register's storage is what the word component means, so a
            // declaration may extend only what is extensible about it. `issue` extends its
            // kind list; the heading registers extend nothing.
            let mut wrong: Vec<&str> = Vec::new();
            if decl.scope.is_some() {
                wrong.push("scope");
            }
            if decl.shape.is_some() {
                wrong.push("shape");
            }
            if decl.dir.is_some() {
                wrong.push("dir");
            }
            if decl.level.is_some() {
                wrong.push("level");
            }
            if !decl.sections.is_empty() {
                wrong.push("sections");
            }
            if !decl.metadata.is_empty() {
                wrong.push("metadata");
            }
            if decl.carries.is_some() {
                wrong.push("carries");
            }
            if decl.components.is_some() {
                wrong.push("components");
            }
            if decl.search_whole_for.is_some() {
                wrong.push("search-whole-for");
            }
            if !wrong.is_empty() {
                complaints.push(
                    format!("{table} sets {} on a built-in register", wrong.join(", ")),
                    format!(
                        "remove {} from the table; a built-in register's storage is fixed, and a \
                         register stored otherwise is declared under a name of its own",
                        wrong.join(", ")
                    ),
                );
            }
            match &decl.kinds {
                Some(kinds) if *name == ISSUE_REGISTER => {
                    out[at].kinds = kinds.clone();
                    out[at].metadata = vec![("kind".to_string(), kinds.clone())];
                }
                Some(_) => complaints.push(
                    format!(
                        "{table} sets kinds, which only [registers.{ISSUE_REGISTER}] \
                         takes"
                    ),
                    "remove kinds from the table".to_string(),
                ),
                None => {}
            }
            continue;
        }
        if decl.kinds.is_some() {
            complaints.push(
                format!("{table} sets kinds, which only [registers.{ISSUE_REGISTER}] takes"),
                "remove kinds from the table".to_string(),
            );
        }
        let scope = match decl.scope.as_deref() {
            Some("component") => Scope::Component,
            Some("opt-in") => Scope::OptIn,
            other => {
                complaints.push(
                    format!(
                        "{table} declares scope {}; a declared register takes \
                         `component` or `opt-in`",
                        other.unwrap_or("nothing")
                    ),
                    "set scope to `component`, carried by every component, or to `opt-in`, \
                     carried by the components it names and the locations that name it"
                        .to_string(),
                );
                Scope::OptIn
            }
        };
        let shape = match decl.shape.as_deref() {
            Some("heading") => Shape::Heading,
            Some("file") => Shape::File,
            Some("directory") => Shape::Directory,
            other => {
                complaints.push(
                    format!(
                        "{table} declares shape {}; a declared register takes \
                         `heading`, `file` or `directory`",
                        other.unwrap_or("nothing")
                    ),
                    "set shape to `heading`, `file` or `directory`".to_string(),
                );
                Shape::File
            }
        };
        if shape == Shape::Heading && (!decl.sections.is_empty() || !decl.metadata.is_empty()) {
            complaints.push(
                format!(
                    "{table} declares sections or metadata on a heading register, \
                     which has neither"
                ),
                "remove sections and metadata, or set shape to `file`, whose entries take them"
                    .to_string(),
            );
        }
        if shape == Shape::Directory && (!decl.sections.is_empty() || !decl.metadata.is_empty()) {
            complaints.push(
                format!(
                    "{table} declares sections or metadata on a directory register, \
                     whose entries are directories"
                ),
                "remove sections and metadata, or set shape to `file`, whose entries take them"
                    .to_string(),
            );
        }
        // What each entry of a Directory register carries is what makes the entry an anchor
        // worth naming; which names are acceptable is `resolve_carries`' question, once every
        // declared register is known.
        let carries = match (shape, &decl.carries) {
            (Shape::Directory, Some(carried)) if !carried.is_empty() => carried.clone(),
            (Shape::Directory, _) => {
                complaints.push(
                    format!(
                        "{table} declares no carries; a directory register names the \
                         registers each of its entries carries"
                    ),
                    "set carries to the registers each entry carries".to_string(),
                );
                Vec::new()
            }
            (_, Some(_)) => {
                complaints.push(
                    format!(
                        "{table} declares carries on a {} register; only a directory \
                         register's entries carry registers",
                        if shape == Shape::Heading {
                            "heading"
                        } else {
                            "file"
                        }
                    ),
                    "remove carries, or set shape to `directory`".to_string(),
                );
                Vec::new()
            }
            (_, None) => Vec::new(),
        };
        // A component-scoped register is carried by every Component already, so naming some of
        // them would change nothing; which names are Components is `resolve_components`' question.
        let components = match (scope, &decl.components) {
            (Scope::Component, Some(_)) => {
                complaints.push(
                    format!(
                        "{table} names components, and its scope `component` makes \
                         every component carry it"
                    ),
                    "remove components, or set scope to `opt-in` to have only the components it \
                     names carry it"
                        .to_string(),
                );
                Vec::new()
            }
            (_, Some(named)) => named.clone(),
            (_, None) => Vec::new(),
        };
        // A rule naming no Component would select the register for no work, which a declaration
        // without the key already does; which names are Components is
        // `resolve_search_whole_for`' question.
        let search_whole_for = match &decl.search_whole_for {
            Some(named) if named.is_empty() => {
                complaints.push(
                    format!(
                        "{table} declares search-whole-for with no Component; the rule \
                         names the Components whose touch selects the whole register"
                    ),
                    "name one Component or more, or remove search-whole-for to have the \
                     register's entries selected as design heads are"
                        .to_string(),
                );
                Vec::new()
            }
            Some(named) => named.clone(),
            None => Vec::new(),
        };
        let level = match (shape, decl.level) {
            // Level one is the document's title, so no register's entries sit there.
            (Shape::Heading, Some(level @ 2..=6)) => Some(level as u8),
            (Shape::Heading, Some(level)) => {
                complaints.push(
                    format!(
                        "{table} declares level {level}; a heading register's entries \
                         sit at a heading level from 2 to 6"
                    ),
                    "set level to the heading level of the entries, from 2 to 6".to_string(),
                );
                None
            }
            (Shape::Heading, None) => {
                complaints.push(
                    format!(
                        "{table} declares no level; a heading register declares the \
                         heading level its entries sit at, from 2 to 6"
                    ),
                    "set level to the heading level of the entries, from 2 to 6".to_string(),
                );
                None
            }
            (Shape::Directory, Some(_)) => {
                complaints.push(
                    format!(
                        "{table} declares a level on a directory register, whose \
                         entries are directories"
                    ),
                    "remove level, or set shape to `heading`".to_string(),
                );
                None
            }
            // A declared shape is `heading`, `file` or `directory`; `Section` is the item
            // registers', and `Plan` the plan registers'.
            (Shape::File | Shape::Section | Shape::Plan(_), Some(_)) => {
                complaints.push(
                    format!(
                        "{table} declares a level on a file register, whose entries \
                         are files"
                    ),
                    "remove level, or set shape to `heading`".to_string(),
                );
                None
            }
            (Shape::File | Shape::Directory | Shape::Section | Shape::Plan(_), None) => None,
        };
        out.push(Register {
            name: name.clone(),
            scope,
            shape,
            dir: decl.dir.clone().unwrap_or_else(|| name.clone()),
            level,
            sections: decl.sections.clone(),
            metadata: decl
                .metadata
                .iter()
                .map(|(k, v)| (k.clone(), v.values.clone()))
                .collect(),
            kinds: Vec::new(),
            section: None,
            carries,
            components,
            search_whole_for,
            built_in: false,
        });
    }
    Registers(out)
}

/// The register complaints, each a finding on the manifest.
pub(super) struct Complaints<'a>(pub(super) &'a mut Vec<ModelFinding>);

impl Complaints<'_> {
    pub(super) fn push(&mut self, what: String, action: String) {
        self.0.push(ModelFinding::in_file(
            "manifest",
            "push",
            MANIFEST_NAME,
            what,
            action,
        ));
    }
}
