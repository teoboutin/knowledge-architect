//! The register list: what a register is, the compiled-in registers, and how the declarations of
//! `[registers.<name>]` are added to them. A wrong declaration becomes a finding on the manifest,
//! per `design@model@a-wrong-declaration-is-a-finding`.

use super::*;
use crate::design::DeclarationKind;
use crate::finding::ModelFinding;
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
    /// A named heading in any authored file of one working document.
    Section,
    /// One directory per entry, holding a titled README and any further documents.
    Document,
}

/// Which anchors carry a register.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Every component carries it.
    Component,
    /// The project's root alone carries it, so a reference to it names no anchor. No declaration
    /// can give this scope. Only the built-in `goal` and `work` have it.
    Root,
    /// The components it names carry it, and the locations that name it.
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
    /// The kinds an issue may have, the tool's own or those the project declares. Empty for every
    /// other register.
    pub kinds: Vec<String>,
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
}

/// Every register of a project: the built-in ones, then the declared ones by name.
#[derive(Debug, Clone)]
pub struct Registers {
    pub(super) entries: Vec<Register>,
}

impl Registers {
    /// Every register, the built-in ones first, then the declared ones by name.
    pub fn all(&self) -> &[Register] {
        &self.entries
    }

    /// The register whose kind word is `name`, or `None` where no register has it.
    pub fn by_name(&self, name: &str) -> Option<&Register> {
        self.entries.iter().find(|r| r.name == name)
    }

    /// The subject register whose areas a citation of `kind` names, such as `design` for
    /// `design-area`.
    pub fn area_register(&self, kind: &str) -> Option<&Register> {
        self.by_name(kind.strip_suffix("-area")?)
            .filter(|r| r.shape == Shape::Subject)
    }

    /// The registers a location may name, for the list a finding prints. Those the root alone
    /// carries are left out, and so are the headings of working documents.
    pub(crate) fn listed(&self) -> Vec<String> {
        self.entries
            .iter()
            .filter(|r| r.scope != Scope::Root && r.shape != Shape::Section)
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

    /// Whether `name` is a register the project's root alone carries, answered without a manifest,
    /// since no declaration can give that scope.
    pub fn is_root_register_name(name: &str) -> bool {
        // A new root-scoped register in `built_in` has to be added here by hand.
        matches!(name, GOAL_REGISTER | WORK_REGISTER)
    }

    /// Whether `name` was a register of an earlier version. It stays reserved, so that an old
    /// citation cannot silently change meaning.
    pub fn is_retired(name: &str) -> bool {
        Self::RETIRED.iter().any(|(retired, _)| *retired == name)
    }

    /// Each retired register, with the basename its home had.
    pub const RETIRED: [(&'static str, &'static str); 2] = [
        (REJECTED_REGISTER, "rejected"),
        (TRIPWIRE_REGISTER, "tripwires"),
    ];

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
            components: Vec::new(),
            built_in: true,
        };
        let mut out = vec![Register {
            scope: Scope::Root,
            ..heading(GOAL_REGISTER, "goals", 3)
        }];
        out.extend(["design", "grounding"].map(|name| Register {
            shape: Shape::Subject,
            level: None,
            ..heading(name, name, 2)
        }));
        out.extend([Register {
            name: ISSUE_REGISTER.to_string(),
            scope: Scope::Component,
            shape: Shape::File,
            // `kept_paths` of `path@cli@src/cli/history.rs` spells it too.
            dir: "open-issues".to_string(),
            level: None,
            sections: Vec::new(),
            metadata: vec![("kind".to_string(), ISSUE_KINDS.map(String::from).to_vec())],
            kinds: ISSUE_KINDS.map(String::from).to_vec(),
            components: Vec::new(),
            built_in: true,
        }]);
        out.push(Register {
            scope: Scope::Root,
            shape: Shape::Document,
            level: None,
            ..heading(WORK_REGISTER, "work", 1)
        });
        out.push(Register {
            scope: Scope::OptIn,
            shape: Shape::Section,
            level: None,
            ..heading(WORK_HEADING, CARRIER_DIR, 1)
        });
        out
    }
}

/// A register as the manifest declares it. A new key also needs a row among those `build_registers`
/// refuses for a built-in register, and a decision for each shape. The compiler asks for neither.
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
    /// Retired in 0.13, and a complaint for the reason that [`super::HistoryDecl`] gives.
    search_whole_for: Option<toml::Value>,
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

/// Leave out and report each declared register that no reference could name, whose home would lie
/// outside its anchor, or that would share its home with another in every component.
///
/// The resolver answers the reserved names before it looks at the register list, so a register of
/// such a name would never be reached. A `dir` takes the grammar of a name, which allows no `/` and
/// no `..` and so keeps the home inside the anchor. [`CARRIER_DIR`] is the one exception.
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
            || DeclarationKind::named(&register.name).is_some()
            || register.name == crate::entity::REGISTER_KIND
        {
            Some(ManifestFinding::ReservedKindRegister { name })
        } else if !crate::entity::is_entity_id(&register.name) {
            Some(ManifestFinding::UnspellableRegisterName { name })
        } else if register.dir == CARRIER_DIR && register.scope == Scope::Component {
            // The home would be each component's `docs/`, which holds its other homes too, so one
            // directory would answer for several registers.
            Some(ManifestFinding::ComponentRegisterAtCarrier { name })
        } else if register.dir != CARRIER_DIR && !crate::entity::is_entity_id(&register.dir) {
            Some(ManifestFinding::UnspellableRegisterDir {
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
    // If two component registers shared a directory, the first one asked would answer for every
    // entry, and every reference to the other would dangle with nothing said. The later one by name
    // is refused, and the built-in ones come first. A root-scoped register keeps its home at the
    // root's `docs/` beside them, so it counts too.
    let mut taken: Vec<(String, String)> = Vec::new();
    registers.entries.retain(|register| {
        // An opt-in register takes a directory only where something carries it. `resolve_components`
        // and `resolve_anchors` judge that.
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
    // This relies on the declared registers being in name order, which puts `x` before `x-area`
    // whatever the manifest's order. A register may end in `-area` until another one needs that
    // name for the citations of its areas.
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
}

/// Fold the declarations into the compiled-in registers, and say what each one got wrong.
pub(super) fn build_registers(
    declared: &BTreeMap<String, RegisterDecl>,
    complaints: &mut Vec<ModelFinding>,
) -> Registers {
    let mut out = Registers::built_in();
    let mut complaints = Complaints(complaints);
    for (name, decl) in declared {
        let register = || name.clone();
        if decl.search_whole_for.is_some() {
            complaints.push(ManifestFinding::RetiredSearchWholeFor {
                register: register(),
            });
        }
        if Registers::is_retired(name) {
            complaints.push(ManifestFinding::ReservedKindRegister { name: register() });
            continue;
        }
        let built_in = out.iter().position(|r| r.name == *name);
        if let Some(at) = built_in {
            // How a built-in register is stored cannot be declared. Only `issue` accepts a key, its
            // own list of kinds. Name every other key here, since one left out would be discarded
            // without a word.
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
            other => {
                complaints.push(ManifestFinding::BadShape {
                    register: register(),
                    shape: other.map(str::to_string),
                });
                if other == Some("directory") {
                    continue;
                }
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
        if decl.carries.is_some() {
            complaints.push(ManifestFinding::CarriesOnLeaf {
                register: register(),
                shape,
            });
        }
        // Every component carries a component-scoped register already. `resolve_components` judges
        // which names are components.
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
            // Subject fields were checked together above.
            (Shape::File | Shape::Section | Shape::Document, Some(_)) => {
                complaints.push(ManifestFinding::LevelOnFile {
                    register: register(),
                });
                None
            }
            (Shape::Subject, _) | (Shape::File | Shape::Section | Shape::Document, None) => None,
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
            components,
            built_in: false,
        });
    }
    Registers { entries: out }
}

/// The register complaints, each a finding on the manifest.
pub(super) struct Complaints<'a>(pub(super) &'a mut Vec<ModelFinding>);

impl Complaints<'_> {
    pub(super) fn push(&mut self, kind: ManifestFinding) {
        self.0.push(kind.on_manifest());
    }
}
