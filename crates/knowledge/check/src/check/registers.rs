//! Judges the home of each register: the files it holds, its groups, and the title, metadata and
//! sections of its entries.
//!
//! An earlier phase has already stopped the run if an anchor or a required home is missing, or if a
//! definition sits where none may. We judge the shape of what is there. A file register without a
//! directory is empty and has nothing to judge.
//!
//! See `design@check@a-file-register-is-a-directory-of-entries`,
//! `design@check@heading-register-two-shapes` and, for docs/work/,
//! `design@model@plan-document-directory`.

pub(crate) mod finding;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::model::declared::{Register, Shape, ISSUE_REGISTER};
use crate::model::document::Observation;
use crate::model::table::{
    linked_documents, supplement_heading, Anchor, Anchors, Entities, Home, IssueBody,
};
use crate::model::Found;
use crate::model::Manifest;
use crate::model::{Document, Model};
use crate::Finding;
use finding::{Members, RegistersFinding};

use super::Inputs;

/// What the check looked at.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Counts {
    pub components: usize,
    pub locations: usize,
    /// Anchor-and-register pairs whose home was asserted.
    pub instances: usize,
    /// File-register entries whose shape was asserted.
    pub entries: usize,
}

/// The options of one register home, read from its `register.toml`. The repair of
/// [`RegistersFinding::ConfigUnparsed`] gives `groups` as the only key, so change it when you add
/// one.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RegisterConfig {
    groups: Vec<String>,
}

pub(crate) fn check(model: &Model, manifest: &Manifest, inputs: &Inputs) -> (Vec<Finding>, Counts) {
    let anchors = Anchors::of(manifest, inputs.present);
    check_under(model, manifest, inputs, &anchors)
}

/// The same, over anchors the caller states.
pub(crate) fn check_under(
    model: &Model,
    manifest: &Manifest,
    inputs: &Inputs,
    anchors: &Anchors,
) -> (Vec<Finding>, Counts) {
    let mut out: Vec<Finding> = Vec::new();
    let mut counts = Counts {
        components: anchors.all().iter().filter(|a| a.is_component).count(),
        locations: manifest.locations().len(),
        ..Counts::default()
    };

    for anchor in anchors.all() {
        for name in &anchor.registers {
            let Some(register) = anchors.registers().by_name(name) else {
                continue;
            };
            counts.instances += 1;
            let home = anchor.home_of(register);
            match register.shape {
                Shape::Heading => {
                    unread_config(&mut out, register, &home, inputs);
                    heading_home(&mut out, anchor, register, &home, model, anchors, inputs)
                }
                Shape::File => {
                    counts.entries +=
                        file_home(&mut out, anchor, register, &home, model, anchors, inputs);
                }
                // The entity table judges a named heading of a working document. The model judges
                // the structure of subjects, and [`internal_headings`] reports one without
                // headings.
                Shape::Subject => unread_config(&mut out, register, &home, inputs),
                // Its home is the directory of a working document, whose authors shape its files.
                Shape::Section => {}
                // Phase 2 already reports any file lying directly in docs/work/ but its README.md.
                Shape::Document => {
                    counts.entries += work_home(&mut out, register, &home, model, anchors, inputs);
                }
            }
        }
    }

    // Reported even once its entries are gone, since a reader has to decide what becomes of its
    // reasoning.
    for (register, home) in anchors.retired_homes(model) {
        let found = RegistersFinding::RetiredHome {
            register,
            home: home.clone(),
        };
        out.push(Found::in_file(found, &home).into());
    }

    (out, counts)
}

/// Each subject with no internal heading.
///
/// Such a subject can still be read whole, so we report it with the other content and stop no phase
/// for it. See `design@model@establish-subject-structure`.
pub(crate) fn internal_headings(entities: &Entities, anchors: &Anchors) -> Vec<Finding> {
    let mut out = Vec::new();
    for (anchor, register, _) in anchors.instances() {
        let Some(subjects) = entities.subjects(&anchor.name, &register.name) else {
            continue;
        };
        out.extend(subjects.missing_headings.iter().map(|site| {
            Found::at(
                RegistersFinding::NoInternalHeading {
                    register: register.name.clone(),
                },
                &site.file,
                site.line,
            )
            .into()
        }));
    }
    out
}

/// Reports a `register.toml` in the home of a heading or subject register. Nothing reads it there,
/// and without a finding it would look like configuration that took effect. See
/// `design@check@groups-are-subdirectories`.
fn unread_config(out: &mut Vec<Finding>, register: &Register, home: &Home, inputs: &Inputs) {
    if inputs.present.contains(&home.config) {
        out.push(
            Found::in_file(
                RegistersFinding::UnreadConfig {
                    config: home.config.clone(),
                    register: register.name.clone(),
                },
                &home.config,
            )
            .into(),
        );
    }
}

/// Judges a heading register's directory, whose README.md has to link every document in it.
#[allow(clippy::too_many_arguments)]
fn heading_home(
    out: &mut Vec<Finding>,
    anchor: &Anchor,
    register: &Register,
    home: &Home,
    model: &Model,
    anchors: &Anchors,
    inputs: &Inputs,
) {
    // A register kept in one file has nothing more to judge, and phase 2 reports a missing
    // README.md.
    let dir_home = inputs.directories.contains(&home.dir);
    let headed =
        inputs.present.contains(&home.readme) && !inputs.directories.contains(&home.readme);
    if !dir_home || !headed {
        return;
    }
    let linked = linked_documents(model, &home.readme, &home.dir);
    // Only a document the walk reads owes a link, so an ignored scratch file does not. The manifest
    // refuses an anchor declared inside a register's home, so comparing the owner should exclude
    // nothing.
    let mut subdocuments: Vec<&PathBuf> = model
        .documents()
        .iter()
        .map(|d| &d.rel)
        .filter(|p| {
            p.starts_with(&home.dir)
                && **p != home.readme
                && p.extension().is_some_and(|e| e == "md")
                && anchors.owning(p).path == anchor.path
        })
        .collect();
    subdocuments.sort();
    for subdocument in subdocuments {
        if !linked.contains(subdocument) {
            out.push(
                Found::in_file(
                    RegistersFinding::UnlinkedSubdocument {
                        subdocument: subdocument.clone(),
                        register: register.name.clone(),
                    },
                    &home.readme,
                )
                .into(),
            );
        }
    }
}

/// Judges a file register's directory and each entry in it. Returns the number of entries judged.
#[allow(clippy::too_many_arguments)]
fn file_home(
    out: &mut Vec<Finding>,
    anchor: &Anchor,
    register: &Register,
    home: &Home,
    model: &Model,
    anchors: &Anchors,
    inputs: &Inputs,
) -> usize {
    // A fresh checkout has no directory for an empty register.
    if !inputs.directories.contains(&home.dir) {
        return 0;
    }
    reserved(out, register, home, inputs);

    // `None` when the options could not be read. Reporting an undeclared group would then ask for a
    // repair that the file may already hold.
    let groups = config(out, register, home, inputs);
    // A file of an anchor nested in this home would be judged as an entry of the wrong register.
    // The manifest refuses such an anchor, so this should exclude nothing.
    let owned = |rel: &Path| anchors.owns_entry(anchor, rel);
    directory_contents(out, register, home, groups.as_ref(), inputs, &owned);

    let mut judged = 0;
    for doc in model.documents() {
        if !is_entry(&doc.rel, home) || !owned(&doc.rel) {
            continue;
        }
        judged += 1;
        entry(out, register, &anchor.sections_of(register), doc);
    }
    judged
}

/// Judges docs/work/: its reserved paths, and the title of each working document's README.md, which
/// a listing prints. Returns the number of documents judged.
///
/// Phase 2 reports a document without a README.md. The other files of a document are its authors'
/// to shape, and an `index.md` among them is no reserved path.
fn work_home(
    out: &mut Vec<Finding>,
    register: &Register,
    home: &Home,
    model: &Model,
    anchors: &Anchors,
    inputs: &Inputs,
) -> usize {
    if !inputs.directories.contains(&home.dir) {
        return 0;
    }
    reserved(out, register, home, inputs);
    let mut readmes: Vec<PathBuf> = anchors
        .all()
        .iter()
        .filter(|a| a.is_working_document)
        .map(|a| a.path.join("README.md"))
        .collect();
    readmes.sort();
    let mut judged = 0;
    for readme in readmes {
        let Some(doc) = model.documents().iter().find(|d| d.rel == readme) else {
            continue;
        };
        judged += 1;
        if !matches!(headings(doc).first(), Some((1, _))) {
            out.push(
                Found::in_file(
                    RegistersFinding::NoTitle {
                        register: register.name.clone(),
                    },
                    &doc.rel,
                )
                .into(),
            );
        }
    }
    judged
}

fn headings(doc: &Document) -> Vec<(u8, &str)> {
    doc.observations
        .iter()
        .filter_map(|l| match &l.what {
            Observation::Heading { level, text } => Some((*level, text.as_str())),
            _ => None,
        })
        .collect()
}

/// Reports a directory at the path of the optional introduction, and anything at the path of the
/// retired index. A listing that nobody regenerates would drift from its entries.
fn reserved(out: &mut Vec<Finding>, register: &Register, home: &Home, inputs: &Inputs) {
    if inputs.directories.contains(&home.readme) {
        out.push(
            Found::in_file(
                RegistersFinding::ReadmeIsDirectory {
                    register: register.name.clone(),
                    readme: home.readme.clone(),
                },
                &home.readme,
            )
            .into(),
        );
    }
    let directory = inputs.directories.contains(&home.index);
    if directory || inputs.present.contains(&home.index) {
        out.push(
            Found::in_file(
                RegistersFinding::RetiredIndex {
                    register: register.name.clone(),
                    index: home.index.clone(),
                    directory,
                },
                &home.index,
            )
            .into(),
        );
    }
}

/// Reads the groups that the options file declares, per `design@check@groups-are-subdirectories`,
/// and reports a file it cannot read. Returns `None` for such a file, and an empty set when there
/// is none.
fn config(
    out: &mut Vec<Finding>,
    register: &Register,
    home: &Home,
    inputs: &Inputs,
) -> Option<BTreeSet<String>> {
    if inputs.configs_not_text.contains(&home.config) {
        out.push(
            Found::in_file(
                RegistersFinding::ConfigNotText {
                    register: register.name.clone(),
                },
                &home.config,
            )
            .into(),
        );
        return None;
    }
    let Some(text) = inputs.configs.get(&home.config) else {
        return Some(BTreeSet::new());
    };
    match toml::from_str::<RegisterConfig>(text) {
        Ok(parsed) => Some(parsed.groups.into_iter().collect()),
        Err(e) => {
            out.push(
                Found::in_file(
                    RegistersFinding::ConfigUnparsed {
                        register: register.name.clone(),
                        error: e.to_string(),
                    },
                    &home.config,
                )
                .into(),
            );
            None
        }
    }
}

/// Compares the directories of the home with the declared groups, both ways, and reports a nested
/// directory and any file that is neither Markdown nor the options file.
///
/// `owned` says whether a path belongs to the anchor of this home.
fn directory_contents(
    out: &mut Vec<Finding>,
    register: &Register,
    home: &Home,
    groups: Option<&BTreeSet<String>>,
    inputs: &Inputs,
    owned: &dyn Fn(&Path) -> bool,
) {
    let mut present: BTreeSet<String> = BTreeSet::new();
    let mut paths: Vec<&PathBuf> = inputs
        .present
        .iter()
        .filter(|p| p.starts_with(&home.dir) && **p != home.dir && owned(p))
        .collect();
    paths.sort();
    for path in paths {
        let inside = path.strip_prefix(&home.dir).unwrap_or(path);
        let depth = inside.components().count();
        let name = inside
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if inputs.directories.contains(path) {
            // `reserved` already asks to remove a directory at these paths. Read as a group, it
            // would get a second repair that contradicts the first.
            if *path == home.readme || *path == home.index {
                continue;
            }
            if depth == 1 {
                present.insert(name.clone());
                if groups.is_some_and(|groups| !groups.contains(&name)) {
                    out.push(
                        Found::in_file(
                            RegistersFinding::UndeclaredGroup {
                                name: name.clone(),
                                register: register.name.clone(),
                                members: Members::Entries,
                            },
                            path,
                        )
                        .into(),
                    );
                }
            } else {
                out.push(
                    Found::in_file(RegistersFinding::NestedGroup { path: path.clone() }, path)
                        .into(),
                );
            }
            continue;
        }
        if *path == home.config {
            continue;
        }
        if path.extension().is_none_or(|e| e != "md") {
            out.push(
                Found::in_file(
                    RegistersFinding::NotAnEntry {
                        path: path.clone(),
                        register: register.name.clone(),
                    },
                    path,
                )
                .into(),
            );
        }
    }
    for group in groups.into_iter().flatten() {
        if !present.contains(group) {
            let dir = home.dir.join(group);
            out.push(
                Found::in_file(
                    RegistersFinding::AbsentGroup {
                        group: group.clone(),
                        dir: dir.clone(),
                        register: register.name.clone(),
                        members: Members::Entries,
                    },
                    dir,
                )
                .into(),
            );
        }
    }
}

/// Whether a document is an entry of this home. The retired index is none, or it would also be
/// reported for its missing title.
fn is_entry(rel: &Path, home: &Home) -> bool {
    if !rel.starts_with(&home.dir) || rel.extension().is_none_or(|e| e != "md") {
        return false;
    }
    *rel != home.readme && *rel != home.index
}

/// Judges one entry: its metadata, its title and `sections`, the level-two sections it owes. An
/// issue also owes an introduction.
fn entry(out: &mut Vec<Finding>, register: &Register, sections: &[String], doc: &Document) {
    let declared: Vec<String> = register.metadata.iter().map(|(k, _)| k.clone()).collect();
    let issue = (register.name == ISSUE_REGISTER).then(|| IssueBody::read(doc));
    let name = || register.name.clone();
    let mut push = |kind: RegistersFinding| out.push(Found::in_file(kind, &doc.rel).into());
    // `built_in` tells the repair whether it can offer to declare a key. The metadata of a built-in
    // register is compiled in, per `design@model@registers-are-declared`.
    match &doc.parsed.frontmatter {
        Some(Err(why)) => push(RegistersFinding::FrontmatterUnparsed {
            register: name(),
            why: why.clone(),
            keys_declared: !declared.is_empty(),
            built_in: register.built_in,
        }),
        Some(Ok(_)) if declared.is_empty() => push(RegistersFinding::FrontmatterNotDeclared {
            register: name(),
            built_in: register.built_in,
        }),
        // A block with a blank line in it or without a closing line reads as no frontmatter, per
        // `design@model@frontmatter-subset`, so it ends up here.
        None if !declared.is_empty() => push(RegistersFinding::NoFrontmatter {
            register: name(),
            keys: declared.clone(),
        }),
        None => {}
        Some(Ok(keys)) => {
            for (key, value) in keys {
                match register
                    .metadata
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, values)| values)
                {
                    None => push(RegistersFinding::UnknownKey {
                        key: key.clone(),
                        register: name(),
                        declared: declared.clone(),
                        built_in: register.built_in,
                    }),
                    Some(accepted) if !accepted.iter().any(|v| v == value) => {
                        push(RegistersFinding::UnacceptedValue {
                            key: key.clone(),
                            value: value.clone(),
                            register: name(),
                            accepted: accepted.to_vec(),
                        })
                    }
                    Some(_) => {}
                }
            }
            for (key, _) in &register.metadata {
                if !keys.iter().any(|(k, _)| k == key) {
                    push(RegistersFinding::MissingKey {
                        key: key.clone(),
                        register: name(),
                    });
                }
            }
        }
    }

    let headings = headings(doc);
    match headings.first() {
        Some((1, _)) => {}
        _ => push(RegistersFinding::NoTitle { register: name() }),
    }

    in_order(
        out,
        doc,
        register,
        &sections.iter().map(String::as_str).collect::<Vec<_>>(),
        &headings,
    );
    // `show --without-supplement` and the record search stop at this heading, so a section after it
    // would be cut with it.
    let Some(issue) = issue else { return };
    let after = supplement_heading(doc).and_then(|at| {
        doc.observations.iter().find_map(|l| match &l.what {
            Observation::Heading { level, text } if l.line > at && *level <= 2 => {
                Some((*level, text.as_str()))
            }
            _ => None,
        })
    });
    if let Some((level, next)) = after {
        out.push(
            Found::in_file(
                RegistersFinding::SupplementNotLast {
                    register: register.name.clone(),
                    next: format!("{} {next}", "#".repeat(level as usize)),
                },
                &doc.rel,
            )
            .into(),
        );
    }
    match issue {
        IssueBody::MissingTitle | IssueBody::Introduction { .. } => {}
        IssueBody::MissingIntroduction => {
            out.push(Found::in_file(RegistersFinding::MissingIntroduction, &doc.rel).into());
        }
    }
}

/// Reports each owed level-two section that is absent or out of the declared order. Other sections
/// may stand between them.
fn in_order(
    out: &mut Vec<Finding>,
    doc: &Document,
    register: &Register,
    owed: &[&str],
    headings: &[(u8, &str)],
) {
    let present: Vec<&str> = headings
        .iter()
        .filter(|(l, _)| *l == 2)
        .map(|(_, t)| *t)
        .collect();
    let mut at = 0usize;
    for name in owed {
        match present[at..].iter().position(|t| t == name) {
            Some(i) => at += i + 1,
            None => out.push(
                Found::in_file(
                    RegistersFinding::HeadingMissing {
                        register: register.name.clone(),
                        name: name.to_string(),
                        owed: owed.iter().map(|o| o.to_string()).collect(),
                    },
                    &doc.rel,
                )
                .into(),
            ),
        }
    }
}

#[cfg(test)]
mod tests;
