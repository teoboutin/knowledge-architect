//! The register list: what a register is, the compiled-in registers, and the declarations of
//! `[registers.<name>]` folded into them and resolved, each refusal a finding on the manifest.
//!
//! A module of the manifest's own, since the register list changes apart from the rest of the
//! manifest, its walk, its anchors and its pin, and the file that held both was past one read in
//! its code alone. [`super`] re-exports its public items, so their paths are unchanged.

use super::*;
use crate::finding::ModelFinding;
use crate::foundations::FoundationKind;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Where a register keeps its entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shape {
    /// Entries are headings at the register's level carrying a slug.
    Heading,
    /// Explanations in a tree of mapped areas.
    Subject,
    /// One file per entry with an optional introduction.
    File,
    /// One directory per entry, itself an anchor carrying further registers.
    Directory,
    /// A named heading within any authored document belonging to one plan.
    Section,
    /// A directory holding a titled README and optional additional documents.
    Plan,
}

/// Which anchors carry a register.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Every component carries it.
    Component,
    /// The project's root alone carries it, by a rule compiled into the tool that no declaration
    /// changes, so a reference to it names no anchor. Only the built-in `goal`, `principle` and `assumption`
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
    /// The heading level for a fixed-level heading register.
    pub level: Option<u8>,
    /// File shape: the level-two headings every entry carries, in order.
    pub sections: Vec<String>,
    /// File shape: each frontmatter key an entry carries, with its closed value set.
    pub metadata: Vec<(String, Vec<String>)>,
    /// Issue kinds available to listing filters, including both formats during migration.
    pub kinds: Vec<String>,
    /// Directory shape: the registers each entry carries, at the entry's own directory.
    pub carries: Vec<String>,
    /// An `opt-in` register: the Components, by name, that carry it under their `docs/`, per
    /// `design@model@a-component-carries-what-a-project-attaches`.
    pub components: Vec<String>,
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

    /// Subsections required under Details in a legacy issue only.
    pub fn legacy_subsections(&self, kind: Option<&str>) -> &'static [&'static str] {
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
pub struct Registers {
    pub(super) entries: Vec<Register>,
    legacy_issue_kinds: Option<Vec<String>>,
}

impl Registers {
    /// Whether this tree admits legacy records, including during upgrade parent lookup.
    pub fn legacy_records(&self) -> bool {
        self.legacy_issue_kinds.is_some()
    }

    /// The kind vocabulary for a Summary and Details issue, if migration is enabled.
    pub fn legacy_issue_kinds(&self) -> Option<&[String]> {
        self.legacy_issue_kinds.as_deref()
    }

    /// Every register, the built-in ones first, then the declared ones by name.
    pub fn all(&self) -> &[Register] {
        &self.entries
    }

    /// The register whose kind word is `name`, or `None` where no register has it.
    pub fn by_name(&self, name: &str) -> Option<&Register> {
        self.entries.iter().find(|r| r.name == name)
    }

    /// The subject register whose areas use this citation kind.
    pub fn area_register(&self, kind: &str) -> Option<&Register> {
        self.by_name(kind.strip_suffix("-area")?)
            .filter(|r| r.shape == Shape::Subject)
    }

    /// Every register a declaration may name, as a finding lists them: all but the plan
    /// registers, which the plan anchors alone carry.
    pub(crate) fn listed(&self) -> Vec<String> {
        self.entries
            .iter()
            .filter(|r| !Self::is_plan_register(&r.name))
            .map(|r| r.name.clone())
            .collect()
    }

    /// The registers every component carries.
    pub(crate) fn component_scoped(&self) -> impl Iterator<Item = &Register> {
        self.entries.iter().filter(|r| r.scope == Scope::Component)
    }

    /// The registers the Component named `name` carries: every component-scoped one, each
    /// `opt-in` register the project attaches to it, and, at the root alone, each root-scoped one.
    pub(crate) fn carried_by_component<'a>(
        &'a self,
        name: &'a str,
        is_root: bool,
    ) -> impl Iterator<Item = &'a Register> + 'a {
        self.entries.iter().filter(move |r| match r.scope {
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
        FoundationKind::registered(name).is_some()
    }

    /// These names remain reserved so an old citation cannot silently change meaning.
    pub fn is_legacy(name: &str) -> bool {
        matches!(name, TRIPWIRE_REGISTER | REJECTED_REGISTER)
    }

    /// The compiled-in registers, before any declaration is read.
    pub(super) fn built_in(legacy_records: bool) -> Vec<Register> {
        let mut kinds: Vec<_> = ISSUE_KINDS.into_iter().map(String::from).collect();
        if legacy_records {
            for kind in LEGACY_ISSUE_KINDS {
                if !ISSUE_KINDS.contains(&kind) {
                    kinds.push(kind.into());
                }
            }
        }
        let heading = |name: &str, dir: &str, level: u8| Register {
            name: name.to_string(),
            scope: Scope::Component,
            shape: Shape::Heading,
            dir: dir.to_string(),
            level: Some(level),
            sections: Vec::new(),
            metadata: Vec::new(),
            kinds: Vec::new(),
            carries: Vec::new(),
            components: Vec::new(),
            built_in: true,
        };
        let mut out = vec![
            heading("design", "design", 3),
            Register {
                shape: Shape::Subject,
                level: None,
                ..heading("grounding", "grounding", 2)
            },
        ];
        out.extend(FoundationKind::ACTIVE.map(|kind| Register {
            scope: Scope::Root,
            ..heading(kind.name(), kind.directory(), kind.level())
        }));
        out.extend([
            heading(TRIPWIRE_REGISTER, "tripwires", 2),
            heading(REJECTED_REGISTER, "rejected", 3),
            Register {
                name: ISSUE_REGISTER.to_string(),
                scope: Scope::Component,
                shape: Shape::File,
                dir: "open-issues".to_string(),
                level: None,
                sections: Vec::new(),
                metadata: vec![("kind".to_string(), ISSUE_KINDS.map(String::from).to_vec())],
                kinds,
                carries: Vec::new(),
                components: Vec::new(),
                built_in: true,
            },
        ]);
        out.push(Register {
            carries: vec![ITEM_REGISTER.into()],
            ..plan(PLAN_REGISTER, Shape::Plan)
        });
        out.push(plan(ITEM_REGISTER, Shape::Section));
        out
    }

    /// The two registers reserved for the constructed plan anchors.
    pub fn is_plan_register(name: &str) -> bool {
        matches!(name, PLAN_REGISTER | ITEM_REGISTER)
    }
}

fn plan(name: &str, shape: Shape) -> Register {
    Register {
        name: name.into(),
        scope: Scope::OptIn,
        shape,
        dir: CARRIER_DIR.into(),
        level: None,
        sections: Vec::new(),
        metadata: Vec::new(),
        kinds: Vec::new(),
        carries: Vec::new(),
        components: Vec::new(),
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
    pub discovery: Option<Discovery>,
}

/// Reader-facing information for one custom register kind.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Discovery {
    pub question: String,
    pub name: String,
    pub revisit: Option<String>,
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
    registers.entries.retain(|register| {
        if register.built_in {
            return true;
        }
        let name = register.name.clone();
        let refusal = if crate::entity::HARNESS_KINDS.contains(&register.name.as_str()) {
            Some(ManifestFinding::HarnessKindRegister { name })
        } else if register.name == crate::entity::PATH_KIND
            || register.name == crate::entity::PLANNED_KIND
            || matches!(
                register.name.as_str(),
                crate::entity::AREA | crate::entity::GROUP
            )
            || register.name == crate::entity::REGISTER_KIND
        {
            Some(ManifestFinding::ReservedKindRegister { name })
        } else if !crate::entity::is_entity_id(&register.name) {
            Some(ManifestFinding::UnspellableRegisterName { name })
        } else if register.dir == CARRIER_DIR && register.scope == Scope::Component {
            // Every component would keep the home at its own `docs/`, the directory that holds
            // its other homes, so one directory would answer for several registers.
            Some(ManifestFinding::ComponentRegisterAtCarrier { name })
        } else if register.dir != CARRIER_DIR && !crate::entity::is_entity_id(&register.dir) {
            Some(ManifestFinding::UnspellableRegisterDir {
                name,
                dir: register.dir.clone(),
            })
        } else if register.scope == Scope::Component
            && Path::new("docs").join(&register.dir) == Path::new(PLANS_DIR)
        {
            // Every component carries the register, the root included, whose home would then be
            // the plans directory the tool places the anchor `plans` at.
            Some(ManifestFinding::RegisterHomeAtPlans {
                name,
                dir: register.dir.clone(),
            })
        } else {
            None
        };
        match refusal {
            Some(kind) => {
                complaints.push(kind.on_manifest());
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
    registers.entries.retain(|register| {
        if register.scope == Scope::OptIn {
            return true;
        }
        if let Some((other, _)) = taken.iter().find(|(_, dir)| *dir == register.dir) {
            complaints.push(
                ManifestFinding::RegistersShareDir {
                    register: register.name.clone(),
                    other: other.clone(),
                    dir: register.dir.clone(),
                }
                .on_manifest(),
            );
            return false;
        }
        taken.push((register.name.clone(), register.dir.clone()));
        true
    });
    // Custom declarations follow built-ins in BTreeMap order, so a name
    // always precedes its own extension regardless of source order.
    // A real register can end in -area until another declaration
    // needs that same name for its area citations.
    let mut areas = std::collections::BTreeSet::new();
    registers.entries.retain(|register| {
        if areas.contains(&register.name) {
            complaints.push(
                ManifestFinding::AreaKindCollision {
                    name: register.name.clone(),
                }
                .on_manifest(),
            );
            return false;
        }
        if register.shape == Shape::Subject {
            areas.insert(format!("{}-area", register.name));
        }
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
        .entries
        .iter()
        .map(|r| (r.name.clone(), r.scope, r.shape, r.built_in))
        .collect();
    for register in registers.entries.iter_mut().filter(|r| !r.built_in) {
        let name = register.name.clone();
        register.carries.retain(|carried| {
            let why = match known.iter().find(|(n, ..)| n == carried) {
                None => CarriedRefusal::NoRegister,
                Some((_, _, _, true)) => CarriedRefusal::BuiltIn,
                Some((_, Scope::Component, ..)) => CarriedRefusal::ComponentScoped,
                Some((_, _, Shape::Directory, _)) => CarriedRefusal::Directory,
                Some(_) => return true,
            };
            complaints.push(
                ManifestFinding::CarriedRefused {
                    register: name.clone(),
                    carried: carried.clone(),
                    why,
                }
                .on_manifest(),
            );
            false
        });
        // Each register an entry carries keeps its home at the entry's own directory, so a
        // second one would make that directory answer for two registers, the case
        // `design@model@anchor-collisions-refused` refuses for every other anchor. The first one
        // named stays.
        if register.carries.len() > 1 {
            for extra in register.carries.split_off(1) {
                complaints.push(
                    ManifestFinding::CarriesTwo {
                        register: name.clone(),
                        first: register.carries[0].clone(),
                        extra,
                    }
                    .on_manifest(),
                );
            }
        }
    }
}

/// Fold the declarations into the compiled-in registers, and say what each one got wrong.
pub(super) fn build_registers(
    declared: &BTreeMap<String, RegisterDecl>,
    legacy_records: bool,
    complaints: &mut Vec<ModelFinding>,
) -> Registers {
    let mut out = Registers::built_in(legacy_records);
    if !legacy_records {
        out.retain(|r| !Registers::is_legacy(&r.name));
    }
    let mut complaints = Complaints(complaints);
    for (name, decl) in declared {
        let register = || name.clone();
        if !legacy_records && Registers::is_legacy(name) {
            complaints.push(ManifestFinding::ReservedKindRegister { name: register() });
            continue;
        }
        // The plan registers' storage is the plans layout, which the tool fixes, so a table
        // for one changes nothing whatever it sets, and is refused as a whole.
        if Registers::is_plan_register(name) {
            complaints.push(ManifestFinding::PlanRegisterDeclared {
                register: register(),
            });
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
            if decl.discovery.is_some() {
                wrong.push("discovery");
            }
            if decl.components.is_some() {
                wrong.push("components");
            }
            if !wrong.is_empty() {
                complaints.push(ManifestFinding::BuiltInSets {
                    register: register(),
                    keys: wrong,
                });
            }
            match &decl.kinds {
                Some(kinds) if *name == ISSUE_REGISTER => {
                    out[at].kinds = kinds.clone();
                    out[at].metadata = vec![("kind".to_string(), kinds.clone())];
                }
                Some(_) => complaints.push(ManifestFinding::KindsOutsideIssue {
                    register: register(),
                }),
                None => {}
            }
            continue;
        }
        if decl.kinds.is_some() {
            complaints.push(ManifestFinding::KindsOutsideIssue {
                register: register(),
            });
        }
        let scope = match decl.scope.as_deref() {
            Some("component") => Scope::Component,
            Some("opt-in") => Scope::OptIn,
            other => {
                complaints.push(ManifestFinding::BadScope {
                    register: register(),
                    scope: other.map(str::to_string),
                });
                Scope::OptIn
            }
        };
        let shape = match decl.shape.as_deref() {
            Some("heading") => Shape::Heading,
            Some("subject") => Shape::Subject,
            Some("file") => Shape::File,
            Some("directory") => Shape::Directory,
            other => {
                complaints.push(ManifestFinding::BadShape {
                    register: register(),
                    shape: other.map(str::to_string),
                });
                Shape::File
            }
        };
        if shape == Shape::Subject
            && (decl.level.is_some() || !decl.sections.is_empty() || !decl.metadata.is_empty())
        {
            complaints.push(ManifestFinding::SubjectFields {
                register: register(),
            });
            continue;
        }
        if shape == Shape::Heading && (!decl.sections.is_empty() || !decl.metadata.is_empty()) {
            complaints.push(ManifestFinding::SectionsOnHeading {
                register: register(),
            });
        }
        if shape == Shape::Directory && (!decl.sections.is_empty() || !decl.metadata.is_empty()) {
            complaints.push(ManifestFinding::SectionsOnDirectory {
                register: register(),
            });
        }
        // What each entry of a Directory register carries is what makes the entry an anchor
        // worth naming; which names are acceptable is `resolve_carries`' question, once every
        // declared register is known.
        let carries = match (shape, &decl.carries) {
            (Shape::Directory, Some(carried)) if !carried.is_empty() => carried.clone(),
            (Shape::Directory, _) => {
                complaints.push(ManifestFinding::NoCarries {
                    register: register(),
                });
                Vec::new()
            }
            (_, Some(_)) => {
                complaints.push(ManifestFinding::CarriesOnLeaf {
                    register: register(),
                    shape,
                });
                Vec::new()
            }
            (_, None) => Vec::new(),
        };
        // A component-scoped register is carried by every Component already, so naming some of
        // them would change nothing; which names are Components is `resolve_components`' question.
        let components = match (scope, &decl.components) {
            (Scope::Component, Some(_)) => {
                complaints.push(ManifestFinding::ComponentsOnComponentScope {
                    register: register(),
                });
                Vec::new()
            }
            (_, Some(named)) => named.clone(),
            (_, None) => Vec::new(),
        };
        let level = match (shape, decl.level) {
            // Level one is the document's title, so no register's entries sit there.
            (Shape::Heading, Some(level @ 2..=6)) => Some(level as u8),
            (Shape::Heading, Some(level)) => {
                complaints.push(ManifestFinding::LevelOutOfRange {
                    register: register(),
                    level,
                });
                None
            }
            (Shape::Heading, None) => {
                complaints.push(ManifestFinding::NoLevel {
                    register: register(),
                });
                None
            }
            (Shape::Directory, Some(_)) => {
                complaints.push(ManifestFinding::LevelOnDirectory {
                    register: register(),
                });
                None
            }
            // Subject fields were checked together above.
            (Shape::File | Shape::Section | Shape::Plan, Some(_)) => {
                complaints.push(ManifestFinding::LevelOnFile {
                    register: register(),
                });
                None
            }
            (Shape::Subject, _)
            | (Shape::File | Shape::Directory | Shape::Section | Shape::Plan, None) => None,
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
            carries,
            components,
            built_in: false,
        });
    }
    let legacy_kinds = legacy_records.then(|| {
        declared
            .get(ISSUE_REGISTER)
            .and_then(|decl| decl.kinds.clone())
            .unwrap_or_else(|| LEGACY_ISSUE_KINDS.map(String::from).to_vec())
    });
    Registers {
        entries: out,
        legacy_issue_kinds: legacy_kinds,
    }
}

/// The register complaints, each a finding on the manifest.
pub(super) struct Complaints<'a>(pub(super) &'a mut Vec<ModelFinding>);

impl Complaints<'_> {
    pub(super) fn push(&mut self, kind: ManifestFinding) {
        self.0.push(kind.on_manifest());
    }
}
