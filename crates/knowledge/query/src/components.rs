//! `list` without a register: the components and locations, and what each keeps.

use std::path::Path;
use std::process::ExitCode;

use crate::model::declared::{Register, Shape};
use crate::model::slashed;
use crate::model::table::Anchor;
use crate::output::outln;
use crate::Manifest;

/// Print a line for each component and location, with its path, the number of entries in each of its
/// registers and its description. These are the names that a citation can use.
///
/// The last lines give the place inside a component of each register that every component carries. A
/// line gives the path of any other register, and of one kept elsewhere. Working documents are left out, since
/// they are entries of the register `work`. The printed text may change in any release. See
/// `design@query@where-each-component-keeps-its-records`.
///
/// # Errors
///
/// The project cannot be read, or one of the first three phases of the check found something, such
/// as a home that must exist and is missing. `klarch` prints the message and exits 2.
pub fn components(manifest: &Manifest, checker: &[&Path]) -> Result<ExitCode, String> {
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
    let located = manifest
        .locations()
        .iter()
        .filter_map(|(name, l)| Some((anchors.by_name(name)?, "", l.description.as_str())));

    // Where the components keep each register, in the order of the registers.
    let mut places: Vec<(&str, String)> = Vec::new();
    for (anchor, prefix, description) in declared.chain(located) {
        let path = if anchor.path.as_os_str().is_empty() {
            ".".to_string()
        } else {
            slashed(&anchor.path)
        };
        let mut held = Vec::new();
        for name in &anchor.registers {
            let Some(register) = anchors.registers().by_name(name) else {
                continue;
            };
            let count =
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
            if anchor.is_component && usual && everywhere {
                held.push(format!("{name} {count}"));
                if places.iter().all(|(known, _)| known != name) {
                    places.push((name, format!("{}/", slashed(&inside))));
                }
            } else {
                held.push(format!("{name} {count} in {home}"));
            }
        }
        let description = match description.trim() {
            "" => String::new(),
            text => format!("  — {text}"),
        };
        outln!(
            "{prefix}{}  {path}  {}{description}",
            anchor.name,
            held.join(", ")
        );
    }
    outln!();
    let places: Vec<String> = places
        .into_iter()
        .map(|(name, inside)| format!("{name} {inside}"))
        .collect();
    outln!("Places inside a component: {}", places.join(", "));
    outln!(
        "`{} list <register> --in <component>` lists one register.",
        manifest.command()
    );
    Ok(ExitCode::SUCCESS)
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
