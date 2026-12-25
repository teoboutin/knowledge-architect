//! `anchors`: the names that citations can use, and where each keeps its registers.

use std::path::Path;
use std::process::ExitCode;

use crate::model::slashed;
use crate::model::table::Anchors;
use crate::output::outln;
use crate::Manifest;

/// Print every anchor with its kind and path. For a component or a location, also print the home of
/// each register it carries.
///
/// A home that needs no file before its first entry is printed as the place where that entry would
/// go. The printed text may change in any release. See `design@query@anchors-listing-command`.
///
/// Exits 1 if a home that must exist is missing, or if a file stands where the directory of a home
/// belongs. `check` says how to repair it.
///
/// # Errors
///
/// The project cannot be read, for instance because Git cannot list its files. `klarch` prints the
/// message and exits 2.
pub fn anchors(manifest: &Manifest, checker: &[&Path]) -> Result<ExitCode, String> {
    use crate::model::declared::Shape;
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let anchors = Anchors::of(manifest, model.listing());
    // The listing holds files only, so a directory exists if a file is listed under it.
    let listed = |p: &Path| model.listing().iter().any(|l| l == p);
    let holds_dir = |p: &Path| model.listing().iter().any(|l| l.starts_with(p) && l != p);
    let mut missing = false;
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
            let home = anchor.home_of(register);
            let mut held = Vec::new();
            if register.shape == Shape::Heading && listed(&home.file) {
                held.push(slashed(&home.file));
            }
            // Git keeps no empty directory, so a register of files, subjects or documents can lack
            // one before its first entry. Of the subject registers only design has to exist. A file
            // in place of the directory is an error. `show` decides this apart and answers
            // differently, see
            // `issue@query@show-answers-otherwise-than-the-check-on-some-references`.
            let dir_held = match register.shape {
                Shape::Heading => holds_dir(&home.dir),
                Shape::Subject if register.name == "design" => holds_dir(&home.dir),
                Shape::Subject | Shape::File | Shape::Document => !listed(&home.dir),
                Shape::Section => continue,
            };
            if dir_held {
                held.push(format!("{}/", slashed(&home.dir)));
            }
            if held.is_empty() {
                missing = true;
                held.push("missing".to_string());
            }
            outln!("  {}  {}", register.name, held.join("  "));
        }
    }
    Ok(if missing {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}
