//! `list` without a register: the components and locations, and what each keeps.

use std::path::Path;

use crate::model::declared::{Register, Shape};
use crate::model::slashed;
use crate::model::table::Anchor;
use crate::{Answer, Manifest};

/// The components and locations of a project, with what each keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectMap {
    /// The components in the order of the map in AGENTS.md, then the locations. Working documents are
    /// left out, since they are entries of the register `work`.
    pub anchors: Vec<Mapped>,
    /// The place inside a component of each register that every component carries.
    pub places: Vec<(String, String)>,
    /// The project's command, for the last line.
    pub command: String,
}

/// One component or location in a [`ProjectMap`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mapped {
    /// The name that a citation uses.
    pub name: String,
    /// The lines that draw the tree in front of the name. Empty for a location.
    pub prefix: String,
    /// The directory, or `.` for the root.
    pub path: String,
    /// What it keeps.
    pub registers: Vec<Held>,
    /// What the manifest says of it.
    pub description: String,
}

/// A register that a component or location keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    /// The name of the register.
    pub register: String,
    /// How many entries it has here.
    pub entries: usize,
    /// Where it is, unless [`ProjectMap::places`] says so.
    pub home: Option<String>,
}

/// The components and locations, whose names a citation can use, and the registers of each. The
/// printed text may change in any release. See `design@query@where-each-component-keeps-its-records`.
///
/// # Errors
///
/// The project cannot be read, or one of the first three phases of the check found something, such
/// as a home that must exist and is missing. `klarch` prints the message and exits 2.
pub fn components(manifest: &Manifest, checker: &[&Path]) -> Result<Answer<ProjectMap>, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let (gathered, checked) = crate::model::foundation::complete_working_tree(manifest, &model)?;
    let anchors = checked.anchors();
    let components = manifest.components();
    let tree = components.outline();
    let declared = tree.iter().filter_map(|line| {
        let c = line.component;
        Some((
            anchors.by_name(&c.name)?,
            line.prefix.as_str(),
            c.description.as_str(),
        ))
    });
    let located = manifest
        .locations()
        .iter()
        .filter_map(|(name, l)| Some((anchors.by_name(name)?, "", l.description.as_str())));

    // Where the components keep each register, in the order of the registers.
    let mut places: Vec<(String, String)> = Vec::new();
    let mut mapped = Vec::new();
    for (anchor, prefix, description) in declared.chain(located) {
        let path = if anchor.path.as_os_str().is_empty() {
            ".".to_string()
        } else {
            slashed(&anchor.path)
        };
        let mut registers = Vec::new();
        for name in &anchor.registers {
            let Some(register) = anchors.registers().by_name(name) else {
                continue;
            };
            let entries =
                crate::list::rows(&model, anchors, checked.entities(), anchor, register).len();
            let home = home(&model, anchor, register);
            let inside = home_inside(anchor, register);
            let usual = home == format!("{}/", slashed(&anchor.path.join(&inside)));
            // Somebody could take the last lines for leave to keep, say, working documents in any component.
            let everywhere = anchors
                .all()
                .iter()
                .filter(|a| a.is_component)
                .all(|a| a.registers.contains(name));
            let in_place = anchor.is_component && usual && everywhere;
            if in_place && places.iter().all(|(known, _)| known != name) {
                places.push((name.clone(), format!("{}/", slashed(&inside))));
            }
            registers.push(Held {
                register: name.clone(),
                entries,
                home: (!in_place).then_some(home),
            });
        }
        mapped.push(Mapped {
            name: anchor.name.clone(),
            prefix: prefix.to_string(),
            path,
            registers,
            description: description.to_string(),
        });
    }
    let found = ProjectMap {
        anchors: mapped,
        places,
        command: manifest.command().to_string(),
    };
    Ok(Answer::new(found, manifest, &checked, &gathered.inputs()))
}

/// The directory of a register, from the directory of the anchor that keeps it.
fn home_inside(anchor: &Anchor, register: &Register) -> std::path::PathBuf {
    let dir = anchor.home_of(register).dir;
    dir.strip_prefix(&anchor.path).unwrap_or(&dir).to_path_buf()
}

/// Where an anchor keeps a register, as `list` and `show` print it. It can be a directory that
/// does not exist yet.
///
/// Call it for a record that passed the first three phases. They refuse a home that is missing or
/// stands in both forms, and a file in place of the directory.
pub(crate) fn home(model: &crate::Model, anchor: &Anchor, register: &Register) -> String {
    let home = anchor.home_of(register);
    if register.shape == Shape::Heading && model.listing().contains(&home.file) {
        slashed(&home.file)
    } else {
        format!("{}/", slashed(&home.dir))
    }
}
