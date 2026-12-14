//! Every anchor carries the registers it owes, in the shape that register has.
//!
//! An anchor is a component or a location. A **component** carries its README, its scoped
//! `CLAUDE.md` while the project serves the `claude` harness, and every component-scoped
//! register, `rejected` among them; a
//! **location** carries the registers it declares and nothing else. What that buys is one home
//! per anchor for each kind of statement, and one place to look for it.
//!
//! **A missing home is a finding rather than an absence.** A component with no design home has
//! its design recorded wherever the last session happened to put it, and a component with no
//! issue directory has what is open about it in no report.
//!
//! **Three register shapes, and this module asserts each.** A heading register has the two homes
//! of `design@check@heading-register-two-shapes`: the single file, or the directory whose `README.md`
//! links every subdocument. A file register has one home, a directory holding one file per
//! entry beside a hand-written `README.md`, a generated `index.md` and an optional
//! `register.toml`; the entries' frontmatter, title, sections and owed subsections are asserted
//! here, per `design@check@a-file-register-is-a-directory-of-entries` and
//! `design@model@frontmatter-subset`. A Directory register owes the same two navigation files, and
//! each of its entries is a directory whose README is asserted as a File entry is. So do the plan
//! types' homes, specs/ and milestones/: each plan document is a directory whose `README.md`
//! owes the sections of its kind and whose `deliberation.md` owes the Threads and the Arguments,
//! per `design@check@plan-document-sections-by-kind`.
//!
//! **Whether what is there exists is not this check's question.** An anchor or a home that is
//! not there is a finding of phase 2, and a definition sitting where none may is
//! the entity table's, phase 3; both stop the run before this check reads anything. What is
//! asserted here is the shape of what the earlier phases found present.

pub(crate) mod finding;

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::model::declared::{Register, Shape, ISSUE_REGISTER};
use crate::model::document::Observation;
use crate::model::table::{supplement_heading, Anchor, Anchors, Home};
use crate::model::Found;
use crate::model::Manifest;
use crate::model::{Document, Model};
use crate::Finding;
use finding::{Members, NavigationFile, OwedLevel, RegistersFinding};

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

/// The per-instance options, the only file a register instance carries beside its entries.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RegisterConfig {
    groups: Vec<String>,
}

pub(crate) fn check(model: &Model, manifest: &Manifest, inputs: &Inputs) -> (Vec<Finding>, Counts) {
    let anchors = Anchors::of(manifest, inputs.present);
    check_under(model, manifest, inputs, &anchors)
}

/// The same, over a stated anchor list, for a test that needs anchors no manifest declares.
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

    // Whether an anchor and its homes EXIST is phase 2's question, judged before this
    // phase runs; what is asserted here is the shape of what is there.
    for anchor in anchors.all() {
        for name in &anchor.registers {
            let Some(register) = anchors.registers().by_name(name) else {
                continue;
            };
            counts.instances += 1;
            let home = anchor.home_of(register);
            match register.shape {
                Shape::Heading => {
                    heading_home(&mut out, anchor, register, &home, model, anchors, inputs)
                }
                Shape::File => {
                    counts.entries +=
                        file_home(&mut out, anchor, register, &home, model, anchors, inputs);
                }
                Shape::Directory => {
                    counts.entries +=
                        directory_home(&mut out, register, &home, model, anchors, inputs);
                }
                // An item is a heading of a plan document, judged where it is defined, in the
                // entity table; its home is the plan's documents, which the plan homes that hold
                // them judge.
                Shape::Section => {}
                Shape::Plan(_) => {
                    counts.entries +=
                        plan_home(&mut out, anchor, register, &home, model, anchors, inputs);
                }
            }
        }
    }

    (out, counts)
}

/// A heading register: exactly one home shape, and a directory home naming every subdocument.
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
    // A heading register has no per-instance option, so a file declaring one is a grouping
    // nothing reads. Left silent it looks like configuration that took effect.
    if inputs.present.contains(&home.config) {
        out.push(
            Found::in_file(
                RegistersFinding::ConfigBesideHeadingRegister {
                    config: home.config.clone(),
                    register: register.name.clone(),
                },
                &home.config,
            )
            .into(),
        );
    }
    // The directory shape with its head present is the one shape with something to assert
    // beyond existence; phase 2 has already reported a missing head.
    let dir_home = inputs.directories.contains(&home.dir);
    let headed =
        inputs.present.contains(&home.readme) && !inputs.directories.contains(&home.readme);
    if dir_home && headed {
        {
            let linked = links(model, &home.readme, &home.dir);
            // Enumerated from the model rather than from the listing: a subdocument is what
            // the walk covers, so a gitignored scratch file owes no naming, a directory is
            // never one, and a document owned by an anchor nested under this directory is
            // that anchor's rather than a subdocument of this home.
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
    }
}

/// A file register: the directory, its two navigation files, its groups, and every entry.
///
/// Returns how many entries were judged.
fn file_home(
    out: &mut Vec<Finding>,
    anchor: &Anchor,
    register: &Register,
    home: &Home,
    model: &Model,
    anchors: &Anchors,
    inputs: &Inputs,
) -> usize {
    // A missing directory is phase 2's finding; there is no shape to assert in one.
    if !inputs.directories.contains(&home.dir) {
        return 0;
    }
    navigation(out, register, home, inputs);

    // `None` where the options could not be read: the declared groups are unknown, and a
    // finding that follows only from them would name a repair the file may already hold.
    let groups = config(out, register, home, inputs);
    // What sits under an anchor nested inside this home is that anchor's, as the heading
    // shape reads it: the nesting is refused by the manifest, and reading the nested
    // anchor's files as entries of this register would report the refusal's consequences
    // against the wrong register and the wrong anchor, nine times over.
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

/// A Directory register: its two navigation files, and each entry's README as an entry.
///
/// Its entries are the entry anchors directly under its home. What else the home holds, and
/// which directories are entries, is phase 2's, in phase 2; what is asserted here
/// is the same shape a File home owes, over the README of each entry. Returns how many entries
/// were judged.
fn directory_home(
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
    navigation(out, register, home, inputs);
    let mut judged = 0;
    for entry in anchors.all() {
        if !entry.is_entry_in(&register.name, &home.dir) {
            continue;
        }
        let readme = entry.path.join("README.md");
        if let Some(doc) = model.documents().iter().find(|d| d.rel == readme) {
            judged += 1;
            self::entry(out, register, &register.sections, doc);
        }
    }
    judged
}

/// A plan register's home: specs/ and milestones/ at the anchor `plans`, and a milestone's slices
/// at the milestone. Each home's two navigation files, specs/'s declared groups, and of each plan
/// document the sections of its `README.md` and of its `deliberation.md`.
///
/// What the plans layout admits, and which directories are plan documents, is phase 2's; what is
/// asserted here is the shape of what it left standing. A harvested slice is frozen and judged by
/// nothing. Returns how many plan documents were judged.
fn plan_home(
    out: &mut Vec<Finding>,
    anchor: &Anchor,
    register: &Register,
    home: &Home,
    model: &Model,
    anchors: &Anchors,
    inputs: &Inputs,
) -> usize {
    if !inputs.directories.contains(&home.dir) {
        return 0;
    }
    navigation(out, register, home, inputs);
    let headed = |dir: &Path| {
        let readme = dir.join("README.md");
        inputs.present.contains(&readme) && !inputs.directories.contains(&readme)
    };
    // The plan documents this home holds, by their directories.
    let mut dirs: Vec<PathBuf> = Vec::new();
    if anchor.is_milestone() {
        for path in inputs
            .present
            .iter()
            .filter(|p| p.parent() == Some(home.dir.as_path()))
        {
            let name = path.file_name().unwrap_or_default();
            if inputs.directories.contains(path)
                && name != "harvested"
                && name != "search"
                // A defence no test reaches: phase 2 refuses a `transcripts/` holding a README.md,
                // since `plan_directory` in `path@model@src/tree.rs` admits there only the names
                // its file test admits, so no such tree reaches this check. The rule that a
                // milestone's numbered directories are no slices is the model's, `slices` and
                // `is_numbered_dir` in `path@model@src/plan.rs`, which this crate cannot call.
                && name != "transcripts"
                && headed(path)
            {
                dirs.push(path.clone());
            }
        }
    } else if register.name == crate::model::declared::MILESTONE_REGISTER {
        dirs.extend(
            anchors
                .all()
                .iter()
                .filter(|a| a.is_milestone() && a.path.parent() == Some(home.dir.as_path()))
                .map(|a| a.path.clone()),
        );
    } else {
        // A directory of specs/ holding no README.md is a group, per
        // `design@check@groups-are-subdirectories`, and its headed directories are specs.
        let groups = config(out, register, home, inputs);
        let mut present: BTreeSet<String> = BTreeSet::new();
        let mut top: Vec<&PathBuf> = inputs
            .present
            .iter()
            .filter(|p| p.parent() == Some(home.dir.as_path()) && inputs.directories.contains(*p))
            .collect();
        top.sort();
        for path in top {
            if headed(path) {
                dirs.push(path.clone());
                continue;
            }
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            present.insert(name.clone());
            if groups
                .as_ref()
                .is_some_and(|groups| !groups.contains(&name))
            {
                out.push(
                    Found::in_file(
                        RegistersFinding::UndeclaredGroup {
                            name: name.clone(),
                            register: register.name.clone(),
                            members: Members::Specs,
                        },
                        path,
                    )
                    .into(),
                );
            }
            dirs.extend(
                inputs
                    .present
                    .iter()
                    .filter(|p| p.parent() == Some(path.as_path()) && headed(p))
                    .cloned(),
            );
        }
        for group in groups.into_iter().flatten() {
            if !present.contains(&group) {
                let dir = home.dir.join(&group);
                out.push(
                    Found::in_file(
                        RegistersFinding::AbsentGroup {
                            group,
                            dir: dir.clone(),
                            register: register.name.clone(),
                            members: Members::Specs,
                        },
                        dir,
                    )
                    .into(),
                );
            }
        }
    }
    dirs.sort();
    let sections = anchor.sections_of(register);
    let deliberation: Vec<&str> = crate::model::declared::DELIBERATION_SECTIONS.to_vec();
    let mut judged = 0;
    for dir in dirs {
        let readme = dir.join("README.md");
        if let Some(doc) = model.documents().iter().find(|d| d.rel == readme) {
            judged += 1;
            entry(out, register, &sections, doc);
            deliberation_in_readme(out, register, doc, &deliberation);
        }
        let file = dir.join(crate::model::declared::DELIBERATION_FILE);
        if let Some(doc) = model.documents().iter().find(|d| d.rel == file) {
            in_order(
                out,
                doc,
                register,
                OwedLevel::Section,
                &deliberation,
                &headings(doc),
                None,
            );
        }
    }
    judged
}

/// Each section of a plan's `README.md` that its `deliberation.md` holds, Threads or Arguments,
/// one finding per heading: a plan's `README.md` holds what was decided, and its argument lives
/// beside it, so a project that only moved a plan file to its directory's `README.md` is told to
/// split it.
fn deliberation_in_readme(
    out: &mut Vec<Finding>,
    register: &Register,
    doc: &Document,
    deliberation: &[&str],
) {
    for l in &doc.observations {
        let Observation::Heading { level: 2, text } = &l.what else {
            continue;
        };
        if !deliberation.contains(&text.as_str()) {
            continue;
        }
        let beside = doc
            .rel
            .with_file_name(crate::model::declared::DELIBERATION_FILE);
        out.push(
            Found::at(
                RegistersFinding::DeliberationInReadme {
                    register: register.name.clone(),
                    section: text.clone(),
                    deliberation: beside,
                },
                &doc.rel,
                l.line,
            )
            .into(),
        );
    }
}

/// The headings of a document, by level and text, in order.
fn headings(doc: &Document) -> Vec<(u8, &str)> {
    doc.observations
        .iter()
        .filter_map(|l| match &l.what {
            Observation::Heading { level, text } => Some((*level, text.as_str())),
            _ => None,
        })
        .collect()
}

/// A home's hand-written README and generated index are both there, as files.
fn navigation(out: &mut Vec<Finding>, register: &Register, home: &Home, inputs: &Inputs) {
    // That the index is THERE is a fact about the register's shape, and it is mandatory. What it
    // holds is `check::generated`'s question, which compares the committed bytes against a
    // regeneration and reports the same missing index or directory: this finding names the
    // repair that one names, so the two findings on one file never disagree.
    for (path, file) in [
        (&home.readme, NavigationFile::Readme),
        (&home.index, NavigationFile::Index),
    ] {
        let directory_in_place = if inputs.directories.contains(path) {
            true
        } else if !inputs.present.contains(path) {
            false
        } else {
            continue;
        };
        out.push(
            Found::in_file(
                RegistersFinding::NoNavigationFile {
                    register: register.name.clone(),
                    dir: home.dir.clone(),
                    file,
                    directory_in_place,
                },
                path,
            )
            .into(),
        );
    }
}

/// The declared groups of one instance, and the verdicts on the file that declares them, per
/// `design@check@groups-are-subdirectories`. `None` where the file's bytes are not UTF-8 or
/// its text does not parse, so what it declares is unknown.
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

/// Every subdirectory is a declared group, every declared group is a subdirectory, groups
/// nest one level, and nothing but an entry and the options file sits in the instance.
///
/// `owned` says whether a path under the home belongs to this instance's anchor; what a
/// nested anchor owns is left to it.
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
            // A directory at the README's or the index's path is `navigation`'s finding, with
            // its removal as the repair; read as a group, it would get a second repair that
            // contradicts the first.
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

/// Whether a walked document is an entry of this instance.
fn is_entry(rel: &Path, home: &Home) -> bool {
    if !rel.starts_with(&home.dir) || rel.extension().is_none_or(|e| e != "md") {
        return false;
    }
    *rel != home.readme && *rel != home.index
}

/// One entry: its frontmatter, its title, its sections and the subsections its kind owes.
///
/// `sections` are the level-two sections the entry owes at its anchor, per
/// `Anchor::sections_of`: a register's own, or a slice's `README.md`'s.
fn entry(out: &mut Vec<Finding>, register: &Register, sections: &[String], doc: &Document) {
    let declared: Vec<String> = register.metadata.iter().map(|(k, _)| k.clone()).collect();
    let mut values: BTreeMap<&str, &str> = BTreeMap::new();
    let name = || register.name.clone();
    let mut push = |kind: RegistersFinding| out.push(Found::in_file(kind, &doc.rel).into());
    // A built-in register's metadata is compiled in, and a declaration of it is refused, per
    // `design@model@registers-are-declared`: only a declared register can be given a key, so the
    // repair offers the declaration where `built_in` is false.
    match &doc.parsed.frontmatter {
        Some(Err(why)) => push(RegistersFinding::FrontmatterUnparsed {
            register: name(),
            why: why.clone(),
            keys_declared: !declared.is_empty(),
            built_in: register.built_in,
        }),
        // Where the register declares no key, a block that parses is refused.
        Some(Ok(_)) if declared.is_empty() => push(RegistersFinding::FrontmatterNotDeclared {
            register: name(),
            built_in: register.built_in,
        }),
        // The parser reads a block with a blank line in it, or with no closing line, as none: its
        // opening `---` is a thematic break. So the repair names the shape that is read.
        None if !declared.is_empty() => push(RegistersFinding::NoFrontmatter {
            register: name(),
            keys: declared.clone(),
        }),
        None => {}
        Some(Ok(keys)) => {
            for (key, value) in keys {
                match register.metadata.iter().find(|(k, _)| k == key) {
                    None => push(RegistersFinding::UnknownKey {
                        key: key.clone(),
                        register: name(),
                        declared: declared.clone(),
                        built_in: register.built_in,
                    }),
                    Some((_, accepted)) if !accepted.iter().any(|v| v == value) => {
                        push(RegistersFinding::UnacceptedValue {
                            key: key.clone(),
                            value: value.clone(),
                            register: name(),
                            accepted: accepted.clone(),
                        })
                    }
                    Some(_) => {
                        values.insert(key.as_str(), value.as_str());
                    }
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
        OwedLevel::Section,
        &sections.iter().map(String::as_str).collect::<Vec<_>>(),
        &headings,
        None,
    );
    // An issue's `## Supplement` is its last level-two section: the record search and `show
    // --without-supplement` give the entry up to that heading alone, so a section after it would
    // leave with it, per `design@check@a-file-register-is-a-directory-of-entries`.
    if register.name == ISSUE_REGISTER {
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
    }
    // The subsections an issue owes sit under its last declared section, which is `Details`.
    // Only the issue register owes any, and the list its kind takes is the compiled one.
    let kind = register
        .metadata
        .first()
        .and_then(|(k, _)| values.get(k.as_str()).copied());
    let owed = register.owed_subsections(kind);
    if !owed.is_empty() {
        // Under that section and nowhere else. Read over the whole document, the three
        // subsections satisfy the assertion while sitting under the summary and leaving the
        // section that owes them empty, which is the shape a reader would call a defect.
        in_order(
            out,
            doc,
            register,
            OwedLevel::Subsection,
            owed,
            under_last_section(register, &headings),
            register.sections.last().map(String::as_str),
        );
    }
}

/// The headings under a register's last declared section, which is where its owed subsections
/// sit.
///
/// Empty where the section is absent, so every owed subsection is reported and the absent
/// section is reported beside them: two facts, and the reader needs both.
fn under_last_section<'a>(
    register: &Register,
    headings: &'a [(u8, &'a str)],
) -> &'a [(u8, &'a str)] {
    let Some(last) = register.sections.last() else {
        return headings;
    };
    let Some(from) = headings.iter().position(|(l, t)| *l == 2 && t == last) else {
        return &[];
    };
    let rest = &headings[from + 1..];
    let to = rest.iter().position(|(l, _)| *l <= 2).unwrap_or(rest.len());
    &rest[..to]
}

/// Every owed heading of one level, a section's or a subsection's, is present in the declared
/// order, among `headings`; `under` names the section that holds them, where the caller passed
/// only its headings.
fn in_order(
    out: &mut Vec<Finding>,
    doc: &Document,
    register: &Register,
    level: OwedLevel,
    owed: &[&str],
    headings: &[(u8, &str)],
    under: Option<&str>,
) {
    let depth = match level {
        OwedLevel::Section => 2,
        OwedLevel::Subsection => 3,
    };
    // A heading found under another section is reported as absent, since `headings` holds only
    // those under `under`, so the repair names where they go.
    let present: Vec<&str> = headings
        .iter()
        .filter(|(l, _)| *l == depth)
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
                        level,
                        name: name.to_string(),
                        owed: owed.iter().map(|o| o.to_string()).collect(),
                        under: under.map(str::to_string),
                    },
                    &doc.rel,
                )
                .into(),
            ),
        }
    }
}

/// Every path the README's markdown links resolve to.
///
/// A link's target resolves against the README's own directory, the way a renderer follows
/// it. A URL, a bare fragment and an absolute path are not index rows and are passed over; a
/// fragment on a file target is dropped before resolution. Whether each link RESOLVES is
/// `check::references`' assertion — what is asserted here is the other direction, that every
/// subdocument has a row. Backticked paths are the pointer forms of prose and do not name a
/// subdocument: the index is made of links a reader can follow.
fn links(model: &Model, readme: &PathBuf, dir: &Path) -> HashSet<PathBuf> {
    let Some(doc) = model.documents().iter().find(|d| d.rel == *readme) else {
        return HashSet::new();
    };
    let mut resolved = HashSet::new();
    for l in &doc.observations {
        let Observation::Link(target) = &l.what else {
            continue;
        };
        if target.starts_with('#') {
            continue;
        }
        let file_part = target.split('#').next().unwrap_or(target);
        if crate::model::resolve::has_scheme(file_part) || file_part.starts_with('/') {
            continue;
        }
        resolved.insert(dir.join(file_part));
    }
    resolved
}

// The tests are a file of their own, a child module, which keeps every item's reach, so that
// this module and its tests each read whole in one pass, per
// `design@agent-skills@module-split-guidelines`.
#[cfg(test)]
mod tests;
