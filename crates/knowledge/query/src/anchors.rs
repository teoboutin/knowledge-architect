//! `anchors`: the names that citations can use, and where each keeps its registers.

use std::path::Path;
use std::process::ExitCode;

use crate::model::declared::{Register, Shape};
use crate::model::slashed;
use crate::model::table::Anchor;
use crate::output::outln;
use crate::Manifest;

/// Print every anchor with its kind and path. For a component or a location, also print the home of
/// each register it carries.
///
/// A home that needs no file before its first entry is printed as the place where that entry would
/// go. The printed text may change in any release. See `design@query@anchors-listing-command`.
///
/// # Errors
///
/// The project cannot be read, or one of the first three phases of the check found something, such
/// as a home that must exist and is missing. `klarch` prints the message and exits 2.
pub fn anchors(manifest: &Manifest, checker: &[&Path]) -> Result<ExitCode, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let (_, checked) = crate::model::foundation::complete_working_tree(manifest, &model)?;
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
    let other = anchors.all().iter().filter(|a| !a.is_component).map(|a| {
        // A working document can share the name of a location, whose description is not its own.
        let description = manifest
            .locations()
            .get(&a.name)
            .filter(|_| !a.is_working_document)
            .map_or("", |l| l.description.as_str());
        (a, "", description)
    });
    for (anchor, prefix, description) in declared.chain(other) {
        let kind = if anchor.is_working_document {
            "working document"
        } else if anchor.is_component {
            "component"
        } else {
            "location"
        };
        let path = if anchor.path.as_os_str().is_empty() {
            ".".to_string()
        } else {
            slashed(&anchor.path)
        };
        let detail = if description.is_empty() {
            String::new()
        } else {
            format!("  — {}", description.trim())
        };
        outln!("{prefix}{}  {kind}  {path}{detail}", anchor.name);
        // The named items of a working document are spread over its files and have no home.
        if anchor.is_working_document {
            continue;
        }
        for name in &anchor.registers {
            let Some(register) = anchors.registers().by_name(name) else {
                continue;
            };
            if register.shape != Shape::Section {
                outln!("  {}  {}", register.name, home(&model, anchor, register));
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// Where an anchor keeps a register, as `anchors` and `show` print it. It can be a directory that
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
