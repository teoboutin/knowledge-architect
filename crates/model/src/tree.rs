//! Phase 2: what the tree holds against what the manifest declares, and what the walk
//! could not read.
//!
//! Every finding here says that the model is incomplete: a file the walk could not read or
//! refused, an anchor or a register home that is not there, a home a walk row keeps out,
//! a declared path nothing answers to. A finding computed from the model afterwards — a
//! reference to a slug the unread file defined, an entry the missing home would have held —
//! is then unreliable in both directions, so `foundation` reports this phase and
//! judges nothing later. What this phase leaves standing, `check::registers` reads for shape.

use std::path::{Path, PathBuf};

use crate::entity::{self, Anchor, Anchors, Constructed, Home};
use crate::finding::{Found, ModelFinding, Region};
use crate::git::EntryKind;
use crate::manifest::{
    Manifest, Register, Shape, MANIFEST_NAME, MILESTONE_REGISTER, SPEC_REGISTER,
};
use crate::model::Model;
use crate::source::Trouble;

use crate::phases::TreeInputs;

mod finding;
pub use finding::{NameClash, NumberedDir, TreeFinding, WalkList};

pub(crate) fn check(model: &Model, manifest: &Manifest, inputs: &TreeInputs) -> Vec<ModelFinding> {
    let mut out = Vec::new();

    // A root CLAUDE.md a walk row or an extension's generated list keeps out cannot be read, so the
    // model lacks what it defines and no check can read its import of the primer; neither may waive
    // that, only declaring no harness does. A missing one is the required-documents finding below.
    // This stands until
    // `issue@model@the-walk-may-exclude-a-file-the-model-requires` replaces it.
    // Each of the two causes names its own repair: a walk row is the project's to remove, and an
    // extension's generated list is the extension's, computed from the table the project gives
    // it, so the project acts on that table. Declaring no harness is the repair of a project
    // that runs no agent under `claude` and keeps the default, whichever cause holds.
    let root_document = std::path::Path::new(crate::manifest::AGENT_DOCUMENT);
    let by_row = crate::walk::kept_out(root_document, manifest.walk());
    let by_extension = manifest
        .extension_generated()
        .iter()
        .any(|g| g == root_document);
    if manifest.serves_claude()
        && inputs.present.contains(root_document)
        && (by_row || by_extension)
    {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::RootInstructionsOutsideWalk {
                by_row,
                by_extension,
            },
            root_document,
        )));
    }

    // A parse that could not be trusted must be LOUD. Silently it removes every citation in
    // the file from the walk while the run reports success — indistinguishable from a clean
    // file, and the guard the premortem named for a grammar that changes under an upgrade.
    for doc in model.documents() {
        if let Some(trouble) = &doc.parsed.trouble {
            // A comment that never closes parks every line from its opening to the file's end,
            // so its finding covers them, per `design@model@finding-source-is-data`; any other
            // trouble is about the file as the parser met it, at its first line.
            let region = match trouble {
                Trouble::UnclosedComment { line } => {
                    let last = u32::try_from(doc.text.lines().count()).unwrap_or(u32::MAX);
                    Region::lines(*line, last.max(*line))
                }
                _ => Region::line(1),
            };
            out.push(ModelFinding::from(Found::over(
                TreeFinding::Unparsed {
                    trouble: trouble.clone(),
                },
                &doc.rel,
                region,
            )));
        }
        // A heading markdown shows and the scanner does not read opens a section no check
        // sees: a slug on it defines nothing, and in a plan document the items under it are
        // read under the section before it. So the model is incomplete, which is this phase's,
        // per `design@model@headings-open-with-hash-marks`.
        for line in crate::scan::unread_headings(&doc.parsed) {
            out.push(ModelFinding::from(Found::at(
                TreeFinding::UnreadHeading,
                &doc.rel,
                line,
            )));
        }
    }

    declarations(&mut out, model, manifest, inputs);

    let anchors = Anchors::of(manifest, inputs.present);
    for anchor in anchors.all() {
        // An anchor directory that is not there is ONE finding. One per document it does not
        // carry would bury the single fact that explains all of them.
        if anchor.constructed == Some(Constructed::Plans)
            && !inputs.directories.contains(&anchor.path)
        {
            out.push(ModelFinding::from(Found::in_file(
                TreeFinding::NoPlansDirectory {
                    path: anchor.path.clone(),
                },
                &anchor.path,
            )));
            continue;
        }
        if !anchor.is_root() && !inputs.present.contains(&anchor.path) {
            out.push(ModelFinding::from(Found::in_file(
                TreeFinding::AnchorMissing {
                    path: anchor.path.clone(),
                },
                &anchor.path,
            )));
            continue;
        }
        // A location whose path is a file is `declarations`' finding, above; asserting its
        // homes as well would ask for a directory inside a file.
        if !anchor.is_root() && !inputs.directories.contains(&anchor.path) {
            continue;
        }
        if anchor.is_component {
            for name in manifest.required_documents() {
                let path = anchor.path.join(name);
                if !inputs.present.contains(&path) {
                    out.push(ModelFinding::from(Found::in_file(
                        TreeFinding::ComponentDocumentMissing {
                            component: anchor.name.clone(),
                            document: name.to_string(),
                            root: anchor.is_root(),
                        },
                        &path,
                    )));
                } else if inputs.directories.contains(&path) {
                    // A directory wearing the document's name satisfies a presence test and is
                    // read by nothing: the walk never reads a directory as a document, so every
                    // claim that should live in it is outside every check.
                    out.push(ModelFinding::from(Found::in_file(
                        TreeFinding::DocumentIsDirectory { path: path.clone() },
                        &path,
                    )));
                }
            }
        }
        if anchor.is_component && !anchor.is_root() {
            foreign_root_homes(&mut out, model, manifest, inputs, anchor);
        }
        if anchor.constructed == Some(Constructed::Plans) {
            let readme = anchor.path.join("README.md");
            if !inputs.present.contains(&readme) {
                out.push(ModelFinding::from(Found::in_file(
                    TreeFinding::NoPlansReadme,
                    &readme,
                )));
            } else if inputs.directories.contains(&readme) {
                // The file cannot be created while the directory holds its name.
                out.push(ModelFinding::from(Found::in_file(
                    TreeFinding::PlansReadmeIsDirectory {
                        readme: readme.clone(),
                    },
                    &readme,
                )));
            }
        }
        for name in &anchor.registers {
            let Some(register) = anchors.registers().by_name(name) else {
                continue;
            };
            let home = anchor.home_of(register);
            // The plan documents are judged by the plans layout that holds them, so an item
            // register's home is not judged twice.
            if register.shape != Shape::Section {
                outside_the_walk(&mut out, manifest, anchor, register, &home);
            }
            match register.shape {
                Shape::Heading => heading_home(&mut out, anchor, register, &home, inputs),
                Shape::File => file_home(&mut out, anchor, register, &home, inputs),
                Shape::Directory => directory_home(&mut out, anchor, register, &home, inputs),
                // An item register's home is the plan's own documents, which exist when the
                // plan anchor does; a plan register's home is the plans layout's, below.
                Shape::Section => {}
                Shape::Plan(_) => plan_home(&mut out, anchor, register, &home, inputs),
            }
        }
    }
    plans_layout(&mut out, manifest, &anchors, inputs);
    // What every other Directory home holds, after the plans layout's, by the same rule.
    let entries = entity::placed_entries(manifest, &inputs.present.iter().collect::<Vec<_>>());
    for (_, register, home) in anchors.instances() {
        if register.shape == Shape::Directory && register.name != MILESTONE_REGISTER {
            directory_layout(&mut out, register, &home, &entries, inputs);
        }
    }
    out
}

/// A Directory register has its directory. What it holds is `directory_layout`'s question.
fn directory_home(
    out: &mut Vec<ModelFinding>,
    anchor: &Anchor,
    register: &Register,
    home: &Home,
    inputs: &TreeInputs,
) {
    if !inputs.directories.contains(&home.dir) {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::NoEntryDirectoryHome {
                anchor: anchor.name.clone(),
                register: register.name.clone(),
            },
            &home.dir,
        )));
    }
}

/// A plan register's home at the anchor `plans`, specs/ or milestones/, is a directory. What it
/// holds is `plans_layout`'s question, and a milestone's own directory exists where the anchor does.
fn plan_home(
    out: &mut Vec<ModelFinding>,
    anchor: &Anchor,
    register: &Register,
    home: &Home,
    inputs: &TreeInputs,
) {
    if anchor.constructed == Some(Constructed::Plans) && !inputs.directories.contains(&home.dir) {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::NoPlanHome {
                anchor: anchor.name.clone(),
                register: register.name.clone(),
            },
            &home.dir,
        )));
    }
}

/// What the plans directory and its two homes hold, and the names of the plans.
///
/// - **The plans directory holds its README.md, specs/ and milestones/, and nothing else**, so
///   every plan document sits in a home.
/// - **specs/ holds its README.md, its index.md, its register.toml, one directory per spec and
///   its groups**, each group a directory holding no README.md and one directory per spec; a spec
///   file is refused, its repair naming the spec's directory.
/// - **milestones/ holds its README.md, its index.md and one directory per milestone**, by
///   `directory_layout`, which judges a declared Directory home's entries and the milestones
///   alike, and each milestone's directory by `plan_directory`.
/// - **A plan document's directory holds what `plan_directory` admits.**
/// - **A plan's name is no other anchor's and no reserved word**, per
///   `design@model@a-placed-name-reads-as-nothing-else`: a milestone
///   directory's name and a spec's id, compared with the components, the locations and each
///   other. A milestone the comparison refuses is no anchor, per `entity::milestone_refusal`.
///
/// Each is phase 2: the anchors and the entries of the plans layout are read off the tree, so a
/// later phase over a tree that breaks one would judge plan documents no anchor owns.
fn plans_layout(
    out: &mut Vec<ModelFinding>,
    manifest: &Manifest,
    anchors: &Anchors,
    inputs: &TreeInputs,
) {
    let Some(plans) = anchors
        .all()
        .iter()
        .find(|a| a.constructed == Some(Constructed::Plans))
    else {
        return;
    };
    // A missing plans directory is one finding, above, and the rest would bury it.
    if !inputs.directories.contains(&plans.path) {
        return;
    }
    let (Some(spec), Some(milestone)) = (
        anchors.registers().by_name(SPEC_REGISTER),
        anchors.registers().by_name(MILESTONE_REGISTER),
    ) else {
        return;
    };
    let specs = plans.home_of(spec);
    let milestones = plans.home_of(milestone);

    for path in children(inputs, &plans.path) {
        if *path == plans.path.join("README.md") || *path == specs.dir || *path == milestones.dir {
            continue;
        }
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::StrayInPlans { path: path.clone() },
            path,
        )));
    }

    let placed = entity::milestone_dirs(inputs.present.iter());
    let entries = entity::placed_entries(manifest, &inputs.present.iter().collect::<Vec<_>>());
    directory_layout(out, milestone, &milestones, &entries, inputs);
    if inputs.directories.contains(&specs.dir) {
        specs_layout(out, &specs, inputs);
    }

    // The same rule over the specs, per `design@model@a-placed-name-reads-as-nothing-else`: a
    // spec's id is a name the next step of the plans layout makes an anchor, so it may be no
    // kind's, component's, location's or reserved word, and no milestone's.
    for dir in crate::plan::spec_dirs_all(inputs.present.iter()) {
        let id = &dir.name;
        let clash = if entity::is_reserved_anchor(id) {
            Some(NameClash::Reserved)
        } else if entity::is_kind_name(id, manifest.registers()) {
            Some(NameClash::Kind)
        } else if manifest.components().all().iter().any(|c| c.name == *id) {
            Some(NameClash::Component)
        } else if manifest.locations().contains_key(id) {
            Some(NameClash::Location)
        } else if placed.contains_key(id) {
            Some(NameClash::Milestone)
        } else {
            None
        };
        if let Some(clash) = clash {
            out.push(ModelFinding::from(Found::in_file(
                TreeFinding::SpecNameTaken {
                    id: id.clone(),
                    clash,
                },
                dir.readme(),
            )));
        }
    }
}

/// The paths directly under `dir`, files and directories, in path order.
fn children<'a>(inputs: &'a TreeInputs, dir: &Path) -> Vec<&'a PathBuf> {
    let mut out: Vec<&PathBuf> = inputs
        .present
        .iter()
        .filter(|p| p.parent() == Some(dir))
        .collect();
    out.sort();
    out
}

/// Whether `dir` holds a `README.md` that is a file: a plan document's directory, by the rule of
/// `crate::plan`.
fn headed(inputs: &TreeInputs, dir: &Path) -> bool {
    let readme = dir.join(crate::plan::README);
    inputs.present.contains(&readme) && !inputs.directories.contains(&readme)
}

/// Whether `dir`, a directory of specs/ or of a group holding no `README.md` as a file, holds a
/// plan's own files instead: a `README.md` that is a directory, a `deliberation.md`, a `search/`
/// or a `transcripts/`, and no spec's directory. Such a directory is a spec missing
/// its head, never a group, and is reported once, its repair the `README.md` to create; its files
/// are not judged one by one. A directory that holds a spec's directory is a group, whatever else
/// it holds, so its stray files are judged one by one as a group's are: the repair of a missing
/// head there would make it a spec holding a spec.
fn unheaded_plan(out: &mut Vec<ModelFinding>, dir: &Path, inputs: &TreeInputs) -> bool {
    let children = children(inputs, dir);
    let holds_a_spec = children
        .iter()
        .any(|path| inputs.directories.contains(*path) && headed(inputs, path));
    let plans_own = !holds_a_spec
        && children.into_iter().any(|path| {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            name == crate::plan::README
                || crate::plan::is_beside_readme(&name)
                || (crate::plan::is_numbered_dir(&name) && inputs.directories.contains(path))
        });
    if plans_own {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::UnheadedSpec {
                dir: dir.to_path_buf(),
            },
            dir,
        )));
    }
    plans_own
}

/// What specs/ holds: its README.md, its index.md, its register.toml, a spec's directory, or a
/// group holding specs' directories. A spec file is refused, its repair naming the directory; that
/// a group is declared is phase 4's, which reads the register.toml.
fn specs_layout(out: &mut Vec<ModelFinding>, specs: &Home, inputs: &TreeInputs) {
    let spec_file = |out: &mut Vec<ModelFinding>, path: &Path| {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::SpecFile {
                path: path.to_path_buf(),
            },
            path,
        )));
    };
    let other = |out: &mut Vec<ModelFinding>, path: &Path, in_group: bool| {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::StrayInSpecs {
                path: path.to_path_buf(),
                in_group,
            },
            path,
        )));
    };
    for path in children(inputs, &specs.dir) {
        if *path == specs.readme || *path == specs.index || *path == specs.config {
            continue;
        }
        if !inputs.directories.contains(path) {
            if path.extension().is_some_and(|e| e == "md") {
                spec_file(out, path);
            } else {
                other(out, path, false);
            }
            continue;
        }
        if headed(inputs, path) {
            plan_directory(out, path, crate::manifest::PlanKind::Spec, inputs);
            continue;
        }
        if unheaded_plan(out, path, inputs) {
            continue;
        }
        // A group: a directory holding no README.md, whose own directories are specs.
        for inner in children(inputs, path) {
            if !inputs.directories.contains(inner) {
                // A plan's own file in a group is a stray file, never a spec file: its name is a
                // file of a spec's directory, so the spec file's repair would name a spec
                // `deliberation`.
                let name = inner.file_name().unwrap_or_default().to_string_lossy();
                if inner.extension().is_some_and(|e| e == "md")
                    && !crate::plan::is_beside_readme(&name)
                {
                    spec_file(out, inner);
                } else {
                    other(out, inner, true);
                }
            } else if headed(inputs, inner) {
                plan_directory(out, inner, crate::manifest::PlanKind::Spec, inputs);
            } else if !unheaded_plan(out, inner, inputs) {
                out.push(ModelFinding::from(Found::in_file(
                    TreeFinding::NoSpecInGroup {
                        path: inner.to_path_buf(),
                    },
                    inner,
                )));
            }
        }
    }
}

/// What one plan document's directory holds, per its kind: its README.md, its deliberation.md,
/// its search/, holding the files `crate::plan::is_search_file` admits, and its transcripts/,
/// holding those `crate::plan::is_transcript_file` admits; a milestone besides its generated
/// index.md, one directory per live slice, each held to the same rule, and its harvested/, which
/// holds one directory per harvested slice, each holding a README.md and named by an id. That is
/// all the layout asks of harvested/: what a harvested slice's directory holds is frozen, and no
/// rule of the checker judges it, per `design@check@a-frozen-file-is-guarded-by-the-review`.
fn plan_directory(
    out: &mut Vec<ModelFinding>,
    dir: &Path,
    kind: crate::manifest::PlanKind,
    inputs: &TreeInputs,
) {
    use crate::manifest::{PlanKind, HARVESTED_DIR, SEARCH_DIR, TRANSCRIPTS_DIR};
    let milestone = kind == PlanKind::Milestone;
    for path in children(inputs, dir) {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let is_dir = inputs.directories.contains(path);
        if !is_dir
            && (name == crate::plan::README
                || crate::plan::is_beside_readme(&name)
                || (milestone && name == crate::plan::INDEX))
        {
            continue;
        }
        // search/ and transcripts/ each hold numbered `.txt` files, one per search or per design
        // discussion, so that a second one is added beside the first rather than over it. Each
        // gives the test of a name, and the directory, whose finding names what it holds and the
        // repair of a name it refuses.
        type Numbered = (fn(&str) -> bool, NumberedDir);
        let numbered: Option<Numbered> = match name.as_str() {
            SEARCH_DIR if is_dir => Some((crate::plan::is_search_file, NumberedDir::Search)),
            TRANSCRIPTS_DIR if is_dir => {
                Some((crate::plan::is_transcript_file, NumberedDir::Transcripts))
            }
            _ => None,
        };
        if let Some((admits, numbered)) = numbered {
            for inner in children(inputs, path) {
                let file = inner.file_name().unwrap_or_default().to_string_lossy();
                if inputs.directories.contains(inner) || !admits(&file) {
                    out.push(ModelFinding::from(Found::in_file(
                        TreeFinding::StrayInNumbered {
                            path: inner.to_path_buf(),
                            dir: numbered,
                        },
                        inner,
                    )));
                }
            }
            continue;
        }
        if milestone && is_dir && name == HARVESTED_DIR {
            for inner in children(inputs, path) {
                let slice = inner.file_name().unwrap_or_default().to_string_lossy();
                if !inputs.directories.contains(inner) || !headed(inputs, inner) {
                    out.push(ModelFinding::from(Found::in_file(
                        TreeFinding::NotHarvestedSlice {
                            path: inner.to_path_buf(),
                        },
                        inner,
                    )));
                } else if !entity::is_entry_id(&slice) {
                    // Reported here, in phase 2, since a frozen file raises no finding of its
                    // own once the run reaches the entity table.
                    out.push(ModelFinding::from(Found::in_file(
                        TreeFinding::UnspellableHarvestedSlice {
                            slice: slice.into_owned(),
                        },
                        inner,
                    )));
                }
            }
            continue;
        }
        if milestone && is_dir {
            if headed(inputs, path) {
                plan_directory(out, path, PlanKind::Slice, inputs);
            } else {
                out.push(ModelFinding::from(Found::in_file(
                    TreeFinding::NoSliceReadme { path: path.clone() },
                    path,
                )));
            }
            continue;
        }
        let slice_file = milestone && !is_dir && path.extension().is_some_and(|e| e == "md");
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::StrayInPlan {
                path: path.clone(),
                dir: dir.to_path_buf(),
                kind,
                slice_file,
            },
            path,
        )));
    }
}

/// What one home of entry directories holds: a declared Directory home, per
/// `design@model@declarable-directory-register`, or milestones/. Its README.md, its index.md and
/// one directory per entry, each holding a README.md; an entry's name is no other anchor's, per
/// `design@model@a-placed-name-reads-as-nothing-else`, and an entry it refuses is no anchor. A
/// declared register's entry holds no register.toml and no subdirectory; a milestone's directory
/// holds what `plan_directory` admits, its slices among them.
///
/// Phase 2, because the entries are anchors read off the tree: a later phase over a tree that
/// breaks one would judge documents no anchor owns. The `milestone` register keeps the wording
/// of the plans layout, whose words its findings and the planning skill share.
fn directory_layout(
    out: &mut Vec<ModelFinding>,
    register: &Register,
    home: &Home,
    entries: &[entity::PlacedEntry],
    inputs: &TreeInputs,
) {
    if !inputs.directories.contains(&home.dir) {
        return;
    }
    let milestone = register.name == MILESTONE_REGISTER;
    let listing = home
        .dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut children: Vec<&PathBuf> = inputs
        .present
        .iter()
        .filter(|p| p.parent() == Some(home.dir.as_path()))
        .collect();
    children.sort();
    let placed = |name: &str| {
        entries
            .iter()
            .find(|e| e.register == register.name && e.path == home.dir.join(name))
    };
    for path in children {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if inputs.directories.contains(path) {
            match placed(&name) {
                None => out.push(ModelFinding::from(Found::in_file(
                    TreeFinding::NoEntryReadme {
                        path: path.clone(),
                        register: register.name.clone(),
                        listing: listing.clone(),
                    },
                    path,
                ))),
                Some(entry) => {
                    if let Some(why) = &entry.refusal {
                        out.push(ModelFinding::from(Found::in_file(
                            TreeFinding::EntryNotAnchor {
                                register: register.name.clone(),
                                name: name.clone(),
                                why: why.clone(),
                                parent: entry.parent.clone(),
                            },
                            path,
                        )));
                    } else if milestone {
                        plan_directory(out, path, crate::manifest::PlanKind::Milestone, inputs);
                    } else {
                        // What an entry carries sits beside its README, so a subdirectory is no
                        // group there: the File shape would ask for a register.toml, which is
                        // refused below, and the entry is an anchor read off the tree.
                        let mut inner: Vec<&PathBuf> = inputs
                            .present
                            .iter()
                            .filter(|p| p.parent() == Some(path.as_path()))
                            .filter(|p| inputs.directories.contains(*p))
                            .collect();
                        inner.sort();
                        for inner in inner {
                            out.push(ModelFinding::from(Found::in_file(
                                TreeFinding::EntrySubdirectory {
                                    path: inner.to_path_buf(),
                                    register: register.name.clone(),
                                },
                                inner,
                            )));
                        }
                    }
                }
            }
            let config = path.join("register.toml");
            // A milestone's directory is `plan_directory`'s, which names every file it refuses.
            if !milestone && inputs.present.contains(&config) {
                out.push(ModelFinding::from(Found::in_file(
                    TreeFinding::EntryConfig {
                        register: register.name.clone(),
                    },
                    &config,
                )));
            }
            continue;
        }
        // The `<id>.md` beside an entry anchor is the single-file shape of what it carries, which
        // its home's own check names; beside a directory that is no anchor, nothing else names it.
        // A milestone carries what it holds inside its own directory, so nothing beside it is its.
        let beside = !milestone
            && path.extension().is_some_and(|e| e == "md")
            && path.file_stem().is_some_and(|stem| {
                placed(&stem.to_string_lossy()).is_some_and(|e| e.refusal.is_none())
            });
        if name == "README.md" || name == "index.md" || beside {
            continue;
        }
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::StrayInEntries {
                path: path.clone(),
                register: register.name.clone(),
                listing: listing.clone(),
            },
            path,
        )));
    }
}

/// A heading register has exactly one home shape, and the directory shape has a head.
fn heading_home(
    out: &mut Vec<ModelFinding>,
    anchor: &Anchor,
    register: &Register,
    home: &Home,
    inputs: &TreeInputs,
) {
    // The survey records each path's kind, so both impostor shapes land in the no-home arm by
    // fact rather than by inference: a directory wearing the file home's name is not the file
    // home, and a plain file named like the directory is not the directory home.
    let file_home = inputs.present.contains(&home.file) && !inputs.directories.contains(&home.file);
    let dir_home = inputs.directories.contains(&home.dir);
    match (file_home, dir_home) {
        (true, false) => {}
        (false, false) => out.push(ModelFinding::from(Found::in_file(
            TreeFinding::NoHeadingHome {
                anchor: anchor.name.clone(),
                register: register.name.clone(),
                file: home.file.clone(),
                dir: home.dir.clone(),
            },
            &home.file,
        ))),
        (true, true) => out.push(ModelFinding::from(Found::in_file(
            TreeFinding::TwoHeadingHomes {
                anchor: anchor.name.clone(),
                file: home.file.clone(),
                dir: home.dir.clone(),
            },
            &home.dir,
        ))),
        (false, true) => {
            // Without a head nothing can list the subdocuments, so the per-subdocument
            // findings would bury the one repair that fixes them all. A directory wearing
            // the README's name is no head either: the walk never reads a directory.
            if !inputs.present.contains(&home.readme) {
                out.push(ModelFinding::from(Found::in_file(
                    TreeFinding::NoHeadingReadme {
                        register: register.name.clone(),
                        dir: home.dir.clone(),
                    },
                    &home.readme,
                )));
            } else if inputs.directories.contains(&home.readme) {
                // The file cannot be created while the directory holds its name.
                out.push(ModelFinding::from(Found::in_file(
                    TreeFinding::HeadingReadmeIsDirectory {
                        register: register.name.clone(),
                        dir: home.dir.clone(),
                        readme: home.readme.clone(),
                    },
                    &home.readme,
                )));
            }
        }
    }
}

/// A file register has its directory, and not the retired single file.
fn file_home(
    out: &mut Vec<ModelFinding>,
    anchor: &Anchor,
    register: &Register,
    home: &Home,
    inputs: &TreeInputs,
) {
    // The single-file shape a heading register accepts is not a shape here, and a project
    // migrating from one is exactly where the mistake is made, so it is named. A register at its
    // carrier's own path has none, and its home's directory stands in for it.
    if home.file != home.dir && inputs.present.contains(&home.file) {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::RetiredFileHome {
                file: home.file.clone(),
                register: register.name.clone(),
                dir: home.dir.clone(),
            },
            &home.file,
        )));
    }
    if !inputs.directories.contains(&home.dir) {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::NoFileHome {
                anchor: anchor.name.clone(),
                register: register.name.clone(),
            },
            &home.dir,
        )));
    }
}

/// A register home the walk does not read is a register the regime does not reach.
///
/// The home exists, so the declared-path check passes; its entries exist, so the directory
/// listing passes; but no document under it is in the model, so every entry-shape assertion
/// judges nothing and the run is green. One `[walk] skip-dirs` row would take a whole
/// register out of the regime, which `design@check@the-regime-has-no-opt-out` refuses.
fn outside_the_walk(
    out: &mut Vec<ModelFinding>,
    manifest: &Manifest,
    anchor: &Anchor,
    register: &Register,
    home: &Home,
) {
    let walk = manifest.walk();
    let covers = |list: &[PathBuf]| {
        list.iter()
            .find(|p| home.dir.starts_with(p) || home.file.starts_with(p))
            .cloned()
    };
    let hit = covers(&walk.skip_dirs)
        .map(|p| (WalkList::SkipDirs, p))
        .or_else(|| covers(&walk.exclude).map(|p| (WalkList::Exclude, p)))
        .or_else(|| covers(&walk.skip_files).map(|p| (WalkList::SkipFiles, p)));
    if let Some((list, path)) = hit {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::HomeOutsideWalk {
                list,
                path,
                register: register.name.clone(),
                anchor: anchor.name.clone(),
            },
            MANIFEST_NAME,
        )));
    }
}

/// The globs of `[walk.citation-free]` against the files each is matched against.
///
/// **A glob that matches no file is a finding, as a `skip-files` row that names no file is**: it
/// declares nothing, and silently covers whatever is created at a matching path next, per
/// `design@model@citation-free-glob-matches-nothing`. A glob of `all` is matched against the files the walk reads, and one of `entries` against those and the
/// installed markdown copies git lists, which the walk leaves out, per
/// `design@model@citation-free-globs`. A generated file is in neither,
/// so no glob matches it: its findings are its sources'.
///
/// **An installed copy is matched as git lists it, not as the model could read it**: a copy that
/// is not text, or that the working tree no longer holds, is still the file the glob names; under
/// `check` and `check --staged` the comparison of the installed bytes reports what is wrong with
/// it, and `commits` compares no installed file. A finding here would send the writer to delete a
/// correct glob, and stop the run before that comparison. An installed file
/// that is not markdown, a saved workflow, is read by no level, so a glob that matches only such
/// files is a finding of its own, which says so.
///
/// **A walked file a glob of each level matches is a finding**: the two levels admit different
/// spans, so the declaration says two things of one file. `CitationFree::level` answers `all` for
/// it, the stricter level, so a caller that reads the file past this finding reports every span
/// either level reports, per `design@model@citation-free-levels-overlap`.
fn citation_free(
    out: &mut Vec<ModelFinding>,
    model: &Model,
    manifest: &Manifest,
    inputs: &TreeInputs,
) {
    use crate::citation_free::Level;
    let free = manifest.citation_free();
    let walked: Vec<&Path> = model.documents().iter().map(|d| d.rel.as_path()).collect();
    let mut listed: Vec<&Path> = inputs
        .present
        .iter()
        .filter(|rel| manifest.owned(rel) && !inputs.directories.contains(*rel))
        .map(PathBuf::as_path)
        .collect();
    listed.sort();
    let (installed, unread): (Vec<&Path>, Vec<&Path>) = listed
        .into_iter()
        .partition(|rel| rel.extension().is_some_and(|e| e == "md"));
    for (level, glob) in free.globs() {
        let against = match level {
            Level::All => walked.clone(),
            Level::Entries => walked.iter().chain(&installed).copied().collect(),
        };
        if against.iter().any(|rel| glob.matches(rel)) {
            continue;
        }
        if level == Level::Entries && unread.iter().any(|rel| glob.matches(rel)) {
            out.push(ModelFinding::from(Found::in_file(
                TreeFinding::GlobMatchesUnreadInstalled {
                    glob: glob.as_str().to_string(),
                },
                MANIFEST_NAME,
            )));
            continue;
        }
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::GlobMatchesNothing {
                glob: glob.as_str().to_string(),
                level,
            },
            MANIFEST_NAME,
        )));
    }
    for rel in walked {
        let at = |level: Level| {
            free.globs()
                .find(|(l, g)| *l == level && g.matches(rel))
                .map(|(_, g)| g.as_str())
        };
        if let (Some(all), Some(entries)) = (at(Level::All), at(Level::Entries)) {
            out.push(ModelFinding::from(Found::in_file(
                TreeFinding::MatchedAtBothLevels {
                    all: all.to_string(),
                    entries: entries.to_string(),
                },
                rel,
            )));
        }
    }
}

/// What the manifest declares about anchors, judged before anything is looked for on disk.
fn declarations(
    out: &mut Vec<ModelFinding>,
    model: &Model,
    manifest: &Manifest,
    inputs: &TreeInputs,
) {
    for (name, decl) in manifest.locations() {
        if inputs.present.contains(&decl.path) && !inputs.directories.contains(&decl.path) {
            // Presence alone is satisfied by a file, and every home under it then reads as
            // absent, with a repair that says to create a directory inside a file.
            out.push(ModelFinding::from(Found::in_file(
                TreeFinding::LocationIsFile {
                    name: name.clone(),
                    path: decl.path.clone(),
                },
                MANIFEST_NAME,
            )));
        }
    }

    // **Every path the manifest declares is checked to exist.** A row naming a deleted file is
    // silent in both directions: nobody is told it is dead, and a file later created at that
    // path inherits what the row grants: an extension's exemption list, for one, exempts a
    // document from whatever that extension checks without anyone deciding to.
    //
    // Existence, never file-ness: `skip-dirs` names directories, `exclude` names either, and
    // an archive directory is a declared skip that is legitimately empty in a fresh checkout.
    //
    // A location's own path is not in this list: it is an anchor, and the anchor loop below
    // reports a directory that is not there. Both would be one fact reported twice.
    let walk = manifest.walk();
    let mut declared: Vec<(&str, &Vec<PathBuf>)> = vec![
        ("[walk] skip-dirs", &walk.skip_dirs),
        ("[walk] skip-files", &walk.skip_files),
        ("[walk] exclude", &walk.exclude),
    ];
    // Each extension's declared paths, per
    // `design@check@an-extension-plugs-in-through-phased-hooks`.
    declared.extend(
        manifest
            .extension_paths()
            .iter()
            .map(|(label, paths)| (label.as_str(), paths)),
    );
    for (list, paths) in declared {
        for path in paths {
            if inputs.present.contains(path) {
                continue;
            }
            out.push(ModelFinding::from(Found::in_file(
                TreeFinding::DeclaredPathMissing {
                    list: list.to_string(),
                    path: path.clone(),
                },
                MANIFEST_NAME,
            )));
        }
    }

    citation_free(out, model, manifest, inputs);

    // **A file git both tracks and ignores is a finding naming the file.** The two states
    // contradict each other and the contradiction is silent: the walk reads the file, because
    // the tracked listing is unaffected by the ignore rules; and every path reference to it is
    // asserted, because `git check-ignore` skips what the index holds. So the ignore rule says
    // the file is out of the project and every check reads it in, and untracking it would flip
    // both answers at once. `design@model@tracked-and-ignored-is-a-finding` is the head.
    for path in inputs.tracked_and_ignored {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::TrackedAndIgnored,
            path,
        )));
    }

    // **A symlink and a gitlink are findings naming the entry.** The walk reads through
    // neither: a symlink read off the filesystem yields its target's bytes and read off a
    // commit's tree yields the target's path as text, and a checkout without symlinks holds
    // that text as a plain file, so two readers of one tree would judge two documents; a
    // gitlink names a commit of another repository the listing never descends into. A walk
    // row is the declared way to keep either.
    //
    // **A symlink at a generated path has its own repair**: the file is written by the
    // generator, so the link is removed and the file generated in its place, never replaced by
    // the target or kept by a walk row. Which command writes it depends on the tree the run
    // judges, which this phase is not told, so the repair names both trees' commands.
    let generated =
        crate::index::generated_paths(manifest, model.changelog_crates(), inputs.present);

    // **The assembled changelog takes no other generated file's path**: two texts generated at one
    // path are both written, each over the other, and the comparison of one fails whichever wins,
    // so no run of `index` clears it, per `design@model@assembled-path-taken-by-no-other-file`. A
    // register index's path is known from the listing, which places the entry anchors, so this is
    // judged here rather than where the table is parsed.
    if let Some(assembled) = model.changelog_crates().assembled(manifest) {
        let index = crate::index::generated_index_paths(manifest, inputs.present);
        let taken = index.contains(assembled)
            || manifest
                .extension_generated()
                .iter()
                .any(|g| g == assembled);
        if taken {
            out.push(ModelFinding::from(Found::in_file(
                TreeFinding::AssembledPathTaken {
                    path: assembled.to_path_buf(),
                },
                MANIFEST_NAME,
            )));
        }
    }
    for entry in inputs.links {
        let path = entry.rel.clone();
        let kind = match entry.kind {
            EntryKind::Symlink if generated.contains(&entry.rel) => {
                TreeFinding::GeneratedSymlink { path }
            }
            EntryKind::Symlink => TreeFinding::Symlink { path },
            EntryKind::Gitlink => TreeFinding::Gitlink { path },
            EntryKind::File => continue,
        };
        // Named as git lists it: a link's name can be one the walk refuses.
        out.push(ModelFinding::from(Found::of_a_listed_name(
            kind, &entry.rel,
        )));
    }

    // **A file outside the walk that could not be read is a finding naming it.** An extension
    // may assert that no unwalked file says something, and a file it cannot read is one it
    // cannot judge; the run stops here rather than pass it over.
    for (path, read) in inputs.outside {
        use crate::survey::Outside;
        let kind = match read {
            Outside::Text(_) | Outside::Binary => continue,
            Outside::Missing => TreeFinding::OutsideMissing,
            Outside::Directory => TreeFinding::OutsideDirectory,
            Outside::Unreadable(why) => TreeFinding::OutsideUnreadable {
                reason: why.clone(),
            },
        };
        out.push(ModelFinding::from(Found::in_file(kind, path)));
    }

    // **A name the walk refuses is a finding naming the file**, per `walk::refused`. The file
    // was read by no check, so a rule quote in it is verified by nothing, and a reference is
    // one backticked span, so nothing can point at it either.
    for path in inputs.refused {
        out.push(ModelFinding::from(Found::of_a_listed_name(
            TreeFinding::RefusedName {
                why: crate::walk::refusal(path),
            },
            path,
        )));
    }
}

/// A home, in a Component other than the root, of a register the root alone carries: one finding
/// per home the tree holds, in either shape, per
/// `design@model@goal-register-carried-by-the-root-alone`.
///
/// It is this phase's, since such a file is no register home, so a slugged heading in it would
/// otherwise be reported only as a misplaced definition, a finding that hides the repair. The
/// repair has two cases, per `principle@finding-names-the-repair`: a home that holds no
/// slugged heading, at any level, is deleted; one that holds one has each entry moved, since a
/// repair the checker names loses nothing the project wrote, per
/// `principle@a-tool-s-writes-lose-nothing-the-project-wrote`, which for `goal` is the
/// goal-setting skill's and for `principle` the decision-recording skill's, or turned into a
/// design head. Read over the walked set, so a commit's own listing decides under `commits`.
fn foreign_root_homes(
    out: &mut Vec<ModelFinding>,
    model: &Model,
    manifest: &Manifest,
    inputs: &TreeInputs,
    anchor: &Anchor,
) {
    let roots = manifest
        .registers()
        .all()
        .iter()
        .filter(|r| r.scope == crate::manifest::Scope::Root);
    for register in roots {
        let base = anchor.path.join("docs").join(&register.dir);
        let file = base.with_extension("md");
        for home in [file, base] {
            if !inputs.present.contains(&home) {
                continue;
            }
            // A slugged heading at any level counts as an entry the project wrote: one at another
            // level than the register's is an entry written at the wrong level, which deleting the
            // home would lose, so it takes the repair that moves each entry. A heading with no
            // slug defines nothing, so a home holding only such headings is deleted like an empty
            // one.
            let holds_entries = model
                .documents()
                .iter()
                .filter(|d| d.rel == home || d.rel.starts_with(&home))
                .any(|d| {
                    d.observations.iter().any(|o| {
                        matches!(
                            &o.what,
                            crate::scan::Observation::SlugDef {
                                site: crate::scan::SlugSite::Heading(_),
                                ..
                            }
                        )
                    })
                });
            out.push(ModelFinding::from(Found::in_file(
                TreeFinding::ForeignRootHome {
                    home: home.clone(),
                    register: register.name.clone(),
                    component: anchor.name.clone(),
                    holds_entries,
                },
                &home,
            )));
        }
    }
}

#[cfg(test)]
mod plans_tests {
    use super::*;
    use crate::citation_free::Level;
    use crate::entity::EntryRefusal;
    use crate::finding::RenderContext;
    use crate::manifest::PlanKind;
    use crate::source::Trouble;
    use crate::walk::NameRefusal;
    use crate::ManifestFinding;
    use std::collections::HashSet;
    use std::path::PathBuf;

    /// Every path a component owes, under `dir`, with the file-shaped heading homes.
    fn all_of(dir: &str) -> Vec<String> {
        let at = |name: &str| {
            if dir.is_empty() {
                name.to_string()
            } else {
                format!("{dir}/{name}")
            }
        };
        let mut out: Vec<String> = declaring("")
            .required_documents()
            .iter()
            .map(|n| at(n))
            .collect();
        out.push(at("docs"));
        for name in [
            "design.md",
            "goals.md",
            "principles.md",
            "tripwires.md",
            "rejected.md",
        ] {
            out.push(at(&format!("docs/{name}")));
        }
        out.push(at("docs/open-issues"));
        out.push(at("docs/open-issues/README.md"));
        out.push(at("docs/open-issues/index.md"));
        if dir.is_empty() {
            out.extend(
                crate::phases::testing::PLANS_TREE
                    .iter()
                    .map(|p| p.to_string()),
            );
        }
        // The corpus the declaration below names, which is a declared path like any other.
        for name in ["r", "r/t", "r/v", "r/p", "r/m"] {
            out.push(name.to_string());
        }
        out
    }

    /// The claim: a row the manifest refused is reported absent by nothing, since the row is gone.
    /// Mutation checked: `normalise_list` keeping the row it complains about.
    #[test]
    fn a_declared_path_the_manifest_refused_is_not_reported_absent() {
        let manifest = declaring_full("", "", "[\"/build\"]", "[]", "[\"vendor/../vendor\"]", "[]");
        assert_eq!(
            manifest.complaints().len(),
            2,
            "{:#?}",
            manifest.complaints()
        );
        let found = tree_findings(&manifest, &all_of(""));
        assert_eq!(found, Vec::new());
    }

    // A copy of `check`'s helpers of the same name: a helper of a test is shared by no public item,
    // per `design@model@public-for-a-dependent-across-a-crate-boundary`.

    /// A manifest declaring `components`, against a root nothing reads.
    fn declaring(components: &str) -> Manifest {
        declaring_full(components, "", "[]", "[]", "[]", "[]")
    }

    /// The same, with every path list the manifest can declare spelled out.
    fn declaring_full(
        components: &str,
        extra: &str,
        skip_dirs: &str,
        skip_files: &str,
        exclude: &str,
        ext_files: &str,
    ) -> Manifest {
        let text = format!(
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [{components}]\n\n\
             {extra}\n\
             [walk]\nskip-dirs = {skip_dirs}\nskip-files = {skip_files}\n\
             exclude = {exclude}\n\n\
             [ext]\nfiles = {ext_files}\n"
        );
        Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
    }

    /// The claim: the plans anchor's name is reserved, and the two plan registers are the
    /// tool's to place, so a declaration of either, or a location naming one, is a phase-1
    /// complaint. Mutation checked: `plans` left out of `entity::is_reserved_anchor`.
    #[test]
    fn the_plans_name_and_the_plan_registers_are_refused_in_a_declaration() {
        let manifest = declaring_full(
            "",
            "[locations.plans]\npath = \"x\"\nregisters = []\n\n\
             [locations.notes]\npath = \"notes\"\nregisters = [\"spec\", \"issue\"]\n\n\
             [registers.spec]\nscope = \"opt-in\"\n\n\
             [registers.milestone]\n\n",
            "[]",
            "[]",
            "[]",
            "[]",
        );
        let complaints: Vec<ManifestFinding> = manifest
            .complaints()
            .iter()
            .map(crate::manifest::tests::kind)
            .collect();
        let one = |expected: ManifestFinding| {
            let hits = complaints.iter().filter(|c| **c == expected).count();
            assert_eq!(hits, 1, "{expected:?} in {complaints:#?}");
        };
        one(ManifestFinding::ReservedAnchorName {
            anchor: crate::Anchor {
                name: "plans".to_string(),
                path: PathBuf::from("x"),
                declared: crate::Declaration::Location,
            },
        });
        one(ManifestFinding::LocationPlanRegister {
            location: "notes".to_string(),
            register: "spec".to_string(),
        });
        for register in ["spec", "milestone"] {
            one(ManifestFinding::PlanRegisterDeclared {
                register: register.to_string(),
            });
        }
        assert_eq!(complaints.len(), 4, "{complaints:#?}");
        // The refused row is no anchor, and the tool's own `plans` stands.
        assert!(!manifest.locations().contains_key("plans"));
        assert!(manifest.plans());
        assert_eq!(manifest.locations()["notes"].registers, vec!["issue"]);
        // The repair for a register nothing declares offers the ones a location may name.
        let manifest = declaring_full(
            "",
            "[locations.notes]\npath = \"notes\"\nregisters = [\"nonesuch\"]\n\n",
            "[]",
            "[]",
            "[]",
            "[]",
        );
        let ManifestFinding::LocationUnknownRegister { known, .. } =
            crate::manifest::tests::kind(&manifest.complaints()[0])
        else {
            panic!("{:#?}", manifest.complaints());
        };
        assert!(
            known.iter().any(|r| r == "issue") && !known.iter().any(|r| r == "spec"),
            "{known:?}"
        );
    }

    /// The claim: a declared anchor at the plans directory is the one refused, and the tool's
    /// `plans` stands, so the repair names the declaration a project can change. Mutation
    /// checked: `plans` pushed after the declared locations.
    #[test]
    fn a_declared_anchor_at_the_plans_directory_is_refused_and_plans_stands() {
        for row in [
            "[locations.papers]\npath = \"docs/plans\"\nregisters = []\n\n",
            "[locations.papers]\npath = \"docs/plans/specs/inner\"\nregisters = []\n\n",
        ] {
            let manifest = declaring_full("", row, "[]", "[]", "[]", "[]");
            assert!(manifest.plans(), "{row}");
            assert!(!manifest.locations().contains_key("papers"), "{row}");
            assert_eq!(
                manifest.complaints().len(),
                1,
                "{row}: {:#?}",
                manifest.complaints()
            );
        }
        let manifest = declaring("\"docs/plans\"");
        assert!(manifest.plans());
        assert_eq!(
            manifest.components().all().len(),
            1,
            "{:#?}",
            manifest.complaints()
        );
    }

    /// The claims of the layout's odd shapes, each one finding in phase 2: a plans README that
    /// is a directory, a milestone whose README is a directory (no anchor, so no milestone), a
    /// file beside specs/ and beside a milestone, a milestone named like a location, a spec file
    /// whose repair names the spec's directory, a slice file whose repair names the slice's, a
    /// file of a plan document's directory the layout does not admit, the single-file
    /// `transcript.txt` among them, a search/ holding other than `discussion-<n>.txt` and
    /// `design-audit-<n>.txt`, a transcripts/ holding other than `<n>.txt`, each malformed number
    /// and each name of the single-file layout among them, a harvested/ holding other than headed slices or a slice whose
    /// name is no id, a group nested in a group, a spec's directory holding a plan's files and no
    /// README.md, in specs/ or in a group, and an index.md or a harvested/ in a spec's or a
    /// slice's directory. Mutations checked, each failing this test: the directory test dropped
    /// from the plans README check; `!milestone &&` dropped from `beside`; the location arm of
    /// `milestone_refusal` deleted; the `headed` arm of `specs_layout` that admits a spec's
    /// directory read as a group; in `plan_directory`, `milestone &&` dropped before the INDEX
    /// test, `milestone &&` dropped before HARVESTED_DIR, `|| !headed(inputs, inner)` dropped from
    /// the harvested arm, and the `is_entry_id` arm of the harvested arm deleted; in
    /// `specs_layout`, the group arm's `spec_file(out, inner)` made `other(out, inner, "a group of
    /// specs/")`; in `headed`, `&& !inputs.directories.contains(&readme)` dropped; in
    /// `unheaded_plan`, `plans_own` made `false`, `|| (crate::plan::is_numbered_dir(&name) && ..)`
    /// made `|| false`, caught by the spec holding its search/ alone and by the one holding its
    /// transcripts/ alone, and `!holds_a_spec &&` dropped, caught by the
    /// group holding a stray deliberation.md; in the group arm of `specs_layout`,
    /// `&& !crate::plan::is_beside_readme(&name)` dropped, caught by the same; in
    /// `plan_directory`, `crate::plan::is_search_file` made a test of the `.txt` suffix alone,
    /// `|| !admits(&file)` made `|| false`, `inputs.directories.contains(inner) || ` dropped,
    /// caught by a directory named `1.txt`, and `TRANSCRIPTS_DIR if is_dir` made
    /// `TRANSCRIPTS_DIR if false`, which leaves transcripts/ a finding as a slice with no
    /// README.md; each caught. The large milestone case holds every numbered name
    /// at once, and a harvested slice keeping a `transcript.txt`, which no rule judges.
    #[test]
    fn each_odd_shape_of_the_plans_layout_is_one_phase_two_finding() {
        let manifest = declaring_full(
            "",
            "[locations.side-notes]\npath = \"notes\"\nregisters = [\"issue\"]\n\n",
            "[]",
            "[]",
            "[]",
            "[]",
        );
        let base = || {
            let mut present = all_of("");
            for p in ["notes", "notes/open-issues", "notes/open-issues/README.md"] {
                present.push(p.to_string());
            }
            present.push("notes/open-issues/index.md".to_string());
            present
        };
        assert!(tree_findings(&manifest, &base()).is_empty());
        // Each expected kind names its path by `at`, the path it is reported at.
        let p = |path: &str| PathBuf::from(path);
        let entry_readme = |path: &str| TreeFinding::NoEntryReadme {
            path: p(path),
            register: MILESTONE_REGISTER.to_string(),
            listing: "milestones".to_string(),
        };
        let in_plan =
            |path: &str, dir: &str, kind: PlanKind, slice_file: bool| TreeFinding::StrayInPlan {
                path: p(path),
                dir: p(dir),
                kind,
                slice_file,
            };
        let numbered =
            |path: &str, dir: NumberedDir| TreeFinding::StrayInNumbered { path: p(path), dir };
        let not_anchor = |name: &str, why: EntryRefusal| TreeFinding::EntryNotAnchor {
            register: MILESTONE_REGISTER.to_string(),
            name: name.to_string(),
            why,
            parent: "plans".to_string(),
        };
        for (added, removed, at, kind) in [
            (
                vec!["docs/plans/README.md/inner.md"],
                vec!["docs/plans/README.md"],
                "docs/plans/README.md",
                TreeFinding::PlansReadmeIsDirectory {
                    readme: p("docs/plans/README.md"),
                },
            ),
            (
                vec!["docs/plans/milestones/m-one/README.md/inner.md"],
                vec![],
                "docs/plans/milestones/m-one",
                entry_readme("docs/plans/milestones/m-one"),
            ),
            (
                vec!["docs/plans/specs.md"],
                vec![],
                "docs/plans/specs.md",
                TreeFinding::StrayInPlans {
                    path: p("docs/plans/specs.md"),
                },
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one.md",
                ],
                vec![],
                "docs/plans/milestones/m-one.md",
                TreeFinding::StrayInEntries {
                    path: p("docs/plans/milestones/m-one.md"),
                    register: MILESTONE_REGISTER.to_string(),
                    listing: "milestones".to_string(),
                },
            ),
            (
                vec!["docs/plans/specs/a-spec.md"],
                vec![],
                "docs/plans/specs/a-spec.md",
                TreeFinding::SpecFile {
                    path: p("docs/plans/specs/a-spec.md"),
                },
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/a-slice.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/a-slice.md",
                in_plan(
                    "docs/plans/milestones/m-one/a-slice.md",
                    "docs/plans/milestones/m-one",
                    PlanKind::Milestone,
                    true,
                ),
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/notes.md",
                ],
                vec![],
                "docs/plans/specs/a-spec/notes.md",
                in_plan(
                    "docs/plans/specs/a-spec/notes.md",
                    "docs/plans/specs/a-spec",
                    PlanKind::Spec,
                    false,
                ),
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/a-slice/README.md",
                    "docs/plans/milestones/m-one/a-slice/search/discussion.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/a-slice/search/discussion.md",
                numbered(
                    "docs/plans/milestones/m-one/a-slice/search/discussion.md",
                    NumberedDir::Search,
                ),
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/harvested/loose.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/harvested/loose.md",
                TreeFinding::NotHarvestedSlice {
                    path: p("docs/plans/milestones/m-one/harvested/loose.md"),
                },
            ),
            (
                vec!["docs/plans/specs/group/inner/deep/README.md"],
                vec![],
                "docs/plans/specs/group/inner",
                TreeFinding::NoSpecInGroup {
                    path: p("docs/plans/specs/group/inner"),
                },
            ),
            (
                vec!["docs/plans/milestones/side-notes/README.md"],
                vec![],
                "docs/plans/milestones/side-notes",
                not_anchor("side-notes", EntryRefusal::LocationName),
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/deliberation.md",
                    "docs/plans/specs/a-spec/transcripts/1.txt",
                    "docs/plans/specs/a-spec/search/discussion-1.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec",
                TreeFinding::UnheadedSpec {
                    dir: p("docs/plans/specs/a-spec"),
                },
            ),
            (
                vec!["docs/plans/specs/a-group/a-spec/deliberation.md"],
                vec![],
                "docs/plans/specs/a-group/a-spec",
                TreeFinding::UnheadedSpec {
                    dir: p("docs/plans/specs/a-group/a-spec"),
                },
            ),
            (
                vec!["docs/plans/specs/a-spec/search/discussion-1.txt"],
                vec![],
                "docs/plans/specs/a-spec",
                TreeFinding::UnheadedSpec {
                    dir: p("docs/plans/specs/a-spec"),
                },
            ),
            (
                vec!["docs/plans/specs/a-spec/transcripts/1.txt"],
                vec![],
                "docs/plans/specs/a-spec",
                TreeFinding::UnheadedSpec {
                    dir: p("docs/plans/specs/a-spec"),
                },
            ),
            (
                vec!["docs/plans/specs/a-group/a-spec/transcripts/1.txt"],
                vec![],
                "docs/plans/specs/a-group/a-spec",
                TreeFinding::UnheadedSpec {
                    dir: p("docs/plans/specs/a-group/a-spec"),
                },
            ),
            (
                vec![
                    "docs/plans/specs/a-group/b-spec/README.md",
                    "docs/plans/specs/a-group/deliberation.md",
                ],
                vec![],
                "docs/plans/specs/a-group/deliberation.md",
                TreeFinding::StrayInSpecs {
                    path: p("docs/plans/specs/a-group/deliberation.md"),
                    in_group: true,
                },
            ),
            (
                vec!["docs/plans/specs/a-spec/README.md/x.md"],
                vec![],
                "docs/plans/specs/a-spec",
                TreeFinding::UnheadedSpec {
                    dir: p("docs/plans/specs/a-spec"),
                },
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/a-slice/README.md/x.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/a-slice",
                TreeFinding::NoSliceReadme {
                    path: p("docs/plans/milestones/m-one/a-slice"),
                },
            ),
            (
                vec!["docs/plans/specs/a-group/b-spec.md"],
                vec![],
                "docs/plans/specs/a-group/b-spec.md",
                TreeFinding::SpecFile {
                    path: p("docs/plans/specs/a-group/b-spec.md"),
                },
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/index.md",
                ],
                vec![],
                "docs/plans/specs/a-spec/index.md",
                in_plan(
                    "docs/plans/specs/a-spec/index.md",
                    "docs/plans/specs/a-spec",
                    PlanKind::Spec,
                    false,
                ),
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/a-slice/README.md",
                    "docs/plans/milestones/m-one/a-slice/index.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/a-slice/index.md",
                in_plan(
                    "docs/plans/milestones/m-one/a-slice/index.md",
                    "docs/plans/milestones/m-one/a-slice",
                    PlanKind::Slice,
                    false,
                ),
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/harvested/b-slice/README.md",
                ],
                vec![],
                "docs/plans/specs/a-spec/harvested",
                in_plan(
                    "docs/plans/specs/a-spec/harvested",
                    "docs/plans/specs/a-spec",
                    PlanKind::Spec,
                    false,
                ),
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/harvested/b-slice/notes.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/harvested/b-slice",
                TreeFinding::NotHarvestedSlice {
                    path: p("docs/plans/milestones/m-one/harvested/b-slice"),
                },
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/harvested/A-Landed/README.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/harvested/A-Landed",
                TreeFinding::UnspellableHarvestedSlice {
                    slice: "A-Landed".to_string(),
                },
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/search/notes.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec/search/notes.txt",
                numbered(
                    "docs/plans/specs/a-spec/search/notes.txt",
                    NumberedDir::Search,
                ),
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/transcript.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec/transcript.txt",
                in_plan(
                    "docs/plans/specs/a-spec/transcript.txt",
                    "docs/plans/specs/a-spec",
                    PlanKind::Spec,
                    false,
                ),
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/search/discussion.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec/search/discussion.txt",
                numbered(
                    "docs/plans/specs/a-spec/search/discussion.txt",
                    NumberedDir::Search,
                ),
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/search/design-audit.txt",
                ],
                vec![],
                "docs/plans/milestones/m-one/search/design-audit.txt",
                numbered(
                    "docs/plans/milestones/m-one/search/design-audit.txt",
                    NumberedDir::Search,
                ),
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/search/discussion-x.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec/search/discussion-x.txt",
                numbered(
                    "docs/plans/specs/a-spec/search/discussion-x.txt",
                    NumberedDir::Search,
                ),
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/transcripts/0.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec/transcripts/0.txt",
                numbered(
                    "docs/plans/specs/a-spec/transcripts/0.txt",
                    NumberedDir::Transcripts,
                ),
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/transcripts/a.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec/transcripts/a.txt",
                numbered(
                    "docs/plans/specs/a-spec/transcripts/a.txt",
                    NumberedDir::Transcripts,
                ),
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/a-slice/README.md",
                    "docs/plans/milestones/m-one/a-slice/transcripts/discussion-1.txt",
                ],
                vec![],
                "docs/plans/milestones/m-one/a-slice/transcripts/discussion-1.txt",
                numbered(
                    "docs/plans/milestones/m-one/a-slice/transcripts/discussion-1.txt",
                    NumberedDir::Transcripts,
                ),
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/transcripts/sub/1.txt",
                ],
                vec![],
                "docs/plans/milestones/m-one/transcripts/sub",
                numbered(
                    "docs/plans/milestones/m-one/transcripts/sub",
                    NumberedDir::Transcripts,
                ),
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/transcripts/1.txt/notes.md",
                ],
                vec![],
                "docs/plans/specs/a-spec/transcripts/1.txt",
                numbered(
                    "docs/plans/specs/a-spec/transcripts/1.txt",
                    NumberedDir::Transcripts,
                ),
            ),
            (
                vec!["docs/plans/milestones/plans/README.md"],
                vec![],
                "docs/plans/milestones/plans",
                not_anchor("plans", EntryRefusal::NotAnId),
            ),
            (
                vec!["docs/plans/milestones/index/README.md"],
                vec![],
                "docs/plans/milestones/index",
                not_anchor("index", EntryRefusal::NotAnId),
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/sub/a-slice.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/sub",
                TreeFinding::NoSliceReadme {
                    path: p("docs/plans/milestones/m-one/sub"),
                },
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/deliberation.md",
                    "docs/plans/milestones/m-one/transcripts/1.txt",
                    "docs/plans/milestones/m-one/transcripts/2.txt",
                    "docs/plans/milestones/m-one/search/discussion-1.txt",
                    "docs/plans/milestones/m-one/search/design-audit-1.txt",
                    "docs/plans/milestones/m-one/a-slice/transcripts/1.txt",
                    "docs/plans/milestones/m-one/a-slice/search/design-audit-2.txt",
                    "docs/plans/milestones/m-one/harvested/b-slice/transcript.txt",
                    "docs/plans/milestones/m-one/a-slice/README.md",
                    "docs/plans/milestones/m-one/a-slice/deliberation.md",
                    "docs/plans/milestones/m-one/harvested/b-slice/README.md",
                    "docs/plans/milestones/m-one/harvested/b-slice/notes.md",
                    "docs/plans/milestones/m-one/stray.txt",
                ],
                vec![],
                "docs/plans/milestones/m-one/stray.txt",
                in_plan(
                    "docs/plans/milestones/m-one/stray.txt",
                    "docs/plans/milestones/m-one",
                    PlanKind::Milestone,
                    false,
                ),
            ),
        ] {
            let mut present = base();
            present.retain(|p| !removed.contains(&p.as_str()));
            // A listing holds every directory above a file, as the survey's does.
            for path in &added {
                for ancestor in std::path::Path::new(path).ancestors() {
                    let a = ancestor.display().to_string();
                    if !a.is_empty() && !present.contains(&a) {
                        present.push(a);
                    }
                }
            }
            let found = tree_findings(&manifest, &present);
            assert_eq!(found, [(at.to_string(), kind)], "{added:?}");
        }
        // A milestone whose README is a directory is no anchor, so nothing defines it.
        let present: Vec<PathBuf> = ["docs/plans/milestones/m-one/README.md/inner.md"]
            .iter()
            .map(PathBuf::from)
            .collect();
        assert!(Anchors::of(&manifest, &present).by_name("m-one").is_none());
    }

    /// The claim: a spec named after a kind is reported by its name, as a milestone is, per
    /// `design@model@a-placed-name-reads-as-nothing-else`. Mutation checked:
    /// the kind test removed from the spec-name check reports nothing.
    #[test]
    fn a_spec_named_after_a_kind_is_reported_by_its_name() {
        let manifest = declaring("");
        for name in ["skill", "design"] {
            let mut present = all_of("");
            present.push(format!("docs/plans/specs/{name}/README.md"));
            present.push(format!("docs/plans/specs/{name}"));
            let found = tree_findings(&manifest, &present);
            let named = (
                format!("docs/plans/specs/{name}/README.md"),
                TreeFinding::SpecNameTaken {
                    id: name.to_string(),
                    clash: NameClash::Kind,
                },
            );
            assert!(found.contains(&named), "{name}: {found:#?}");
        }
    }

    /// The claim: a walk row that takes a milestone out of the walk is one finding, against its
    /// `spec` register, and none against the item registers, whose home is the same documents.
    /// Mutation checked: the guard of `outside_the_walk` on the Section shape removed.
    #[test]
    fn a_milestone_outside_the_walk_is_one_finding() {
        let manifest = declaring_full(
            "",
            "",
            "[\"docs/plans/milestones/m-one\"]",
            "[]",
            "[]",
            "[]",
        );
        let mut present = all_of("");
        for p in [
            "docs/plans/milestones/m-one",
            "docs/plans/milestones/m-one/README.md",
        ] {
            present.push(p.to_string());
        }
        let found: Vec<TreeFinding> = tree_findings(&manifest, &present)
            .into_iter()
            .map(|(_, kind)| kind)
            .filter(|kind| matches!(kind, TreeFinding::HomeOutsideWalk { .. }))
            .collect();
        assert_eq!(
            found,
            [TreeFinding::HomeOutsideWalk {
                list: WalkList::SkipDirs,
                path: PathBuf::from("docs/plans/milestones/m-one"),
                register: "spec".to_string(),
                anchor: "m-one".to_string(),
            }]
        );
    }

    /// The claim: a component register whose home at the root would be the plans directory is
    /// refused at the declaration, and the tool's `plans` stands.
    #[test]
    fn a_component_register_at_the_plans_directory_is_refused() {
        let manifest = declaring_full(
            "",
            "[registers.proposal]\nscope = \"component\"\nshape = \"file\"\ndir = \"plans\"\n\n",
            "[]",
            "[]",
            "[]",
            "[]",
        );
        let complaints: Vec<ManifestFinding> = manifest
            .complaints()
            .iter()
            .map(crate::manifest::tests::kind)
            .collect();
        assert_eq!(
            complaints,
            [ManifestFinding::RegisterHomeAtPlans {
                name: "proposal".to_string(),
                dir: "plans".to_string(),
            }]
        );
        assert!(manifest.plans());
        assert!(manifest.registers().by_name("proposal").is_none());
    }

    /// Each finding of phase 2, as its location and its kind; a finding of another family fails the
    /// test.
    fn kinds(found: &[ModelFinding]) -> Vec<(String, TreeFinding)> {
        found
            .iter()
            .map(|f| match f {
                ModelFinding::Tree(tree) => (f.location(), tree.kind.clone()),
                other => panic!("a finding of another family: {other:?}"),
            })
            .collect()
    }

    /// The findings of phase 2 alone, over a listing.
    fn tree_findings(manifest: &Manifest, present: &[String]) -> Vec<(String, TreeFinding)> {
        let present: HashSet<PathBuf> = present.iter().map(PathBuf::from).collect();
        let directories = crate::phases::testing::implied_directories(&present);
        let inputs = TreeInputs {
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
        };
        kinds(&check(
            &Model::from_documents(Vec::new()),
            manifest,
            &inputs,
        ))
    }

    /// The phase-2 findings over a listing whose walked documents and installed copies are
    /// named, each empty, under a manifest declaring `[walk.citation-free]` with `table`.
    fn citation_free_findings(
        table: &str,
        walked: &[&str],
        installed: &[&str],
    ) -> Vec<(String, TreeFinding)> {
        citation_free_over(table, walked, installed, &[])
    }

    /// The same, the listing also holding `listed`, files git lists that the model holds no
    /// document of, as an installed copy that is not text or that the working tree lacks.
    fn citation_free_over(
        table: &str,
        walked: &[&str],
        installed: &[&str],
        listed: &[&str],
    ) -> Vec<(String, TreeFinding)> {
        let text = format!(
            "[project]\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = []\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n\n[walk.citation-free]\n{table}\n"
        );
        let manifest = Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration");
        let mut present = all_of("");
        present.extend(
            walked
                .iter()
                .chain(installed)
                .chain(listed)
                .map(|p| p.to_string()),
        );
        let present: HashSet<PathBuf> = present.iter().map(PathBuf::from).collect();
        let directories = crate::phases::testing::implied_directories(&present);
        let inputs = TreeInputs {
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
        };
        let empty = |paths: &[&str]| -> Vec<(PathBuf, String)> {
            paths
                .iter()
                .map(|p| (PathBuf::from(p), String::new()))
                .collect()
        };
        let mut model = Model::from_documents(empty(walked));
        model.set_installed(empty(installed));
        kinds(&check(&model, &manifest, &inputs))
    }

    /// The claim: a glob of `[walk.citation-free]` that matches no file it is matched against is
    /// one phase-2 finding naming it: `all` against the walked files alone, `entries` against
    /// those and the installed copies. Mutations checked, each caught: the skip of a matching
    /// glob made never to hold, `if false && ...`; and the installed copies left out of what
    /// `entries` is matched against, `Level::Entries => walked.clone()`.
    #[test]
    fn a_citation_free_glob_that_matches_no_file_is_one_phase_two_finding() {
        let walked = ["crates/a/CRATES-IO.md"];
        let installed = [".claude/skills/knowledge-architect-x/SKILL.md"];
        let found = citation_free_findings(
            "all = [\"crates/*/CRATES-IO.md\", \".claude/skills/*/SKILL.md\"]\n\
             entries = [\".claude/skills/knowledge-architect-*/\", \"nowhere/*.md\"]",
            &walked,
            &installed,
        );
        let nothing = |glob: &str, level: Level| {
            (
                MANIFEST_NAME.to_string(),
                TreeFinding::GlobMatchesNothing {
                    glob: glob.to_string(),
                    level,
                },
            )
        };
        assert_eq!(
            found,
            [
                nothing(".claude/skills/*/SKILL.md", Level::All),
                nothing("nowhere/*.md", Level::Entries),
            ]
        );
    }

    /// The claim: a glob of `entries` is matched against the installed copies git lists, so one
    /// that names a copy the model could not read, as one that is not text or that the working
    /// tree lacks, is no finding here; and one that matches only installed files that are not
    /// markdown, the saved workflows, is a finding that says no level reads them. Mutations
    /// checked, each caught: the installed copies taken from `model.installed()` again, so the
    /// unread copy's glob matches nothing; and the arm of the files that are not markdown
    /// removed, so the workflows' glob is said to match no installed copy.
    #[test]
    fn an_entries_glob_is_matched_against_the_installed_copies_git_lists() {
        let found = citation_free_over(
            "entries = [\".claude/knowledge-architect/PRIMER.md\", \
             \".claude/workflows/knowledge-architect-*.js\"]",
            &[],
            &[],
            &[
                ".claude/knowledge-architect/PRIMER.md",
                ".claude/workflows/knowledge-architect-x.js",
            ],
        );
        assert_eq!(
            found,
            [(
                MANIFEST_NAME.to_string(),
                TreeFinding::GlobMatchesUnreadInstalled {
                    glob: ".claude/workflows/knowledge-architect-*.js".to_string(),
                },
            )]
        );
    }

    /// The claim: a walked file a glob of each level matches is one phase-2 finding at the file,
    /// naming both globs; a file one level matches is none. Mutation checked, caught: the
    /// finding's condition made to ask the level `all` twice, `(at(Level::All), at(Level::All))`.
    #[test]
    fn a_file_matched_at_both_levels_is_one_phase_two_finding() {
        let found = citation_free_findings(
            "all = [\"docs/all-*.md\", \"docs/b*.md\"]\nentries = [\"docs/both.md\", \"docs/entries-*.md\"]",
            &["docs/both.md", "docs/entries-only.md", "docs/all-only.md"],
            &[],
        );
        assert_eq!(
            found,
            [(
                "docs/both.md".to_string(),
                TreeFinding::MatchedAtBothLevels {
                    all: "docs/b*.md".to_string(),
                    entries: "docs/both.md".to_string(),
                },
            )]
        );
    }

    /// The claim: a missing plans directory, plans README or plans home is one phase-2
    /// finding each, at the path it belongs at, and a missing plans directory is one finding
    /// rather than one per part. Mutation checked: the README requirement skipped.
    #[test]
    fn each_missing_part_of_the_plans_layout_is_one_phase_two_finding() {
        let manifest = declaring("");
        let plan_home = |register: &str| TreeFinding::NoPlanHome {
            anchor: "plans".to_string(),
            register: register.to_string(),
        };
        for (gone, kind) in [
            (
                "docs/plans",
                TreeFinding::NoPlansDirectory {
                    path: PathBuf::from("docs/plans"),
                },
            ),
            ("docs/plans/README.md", TreeFinding::NoPlansReadme),
            ("docs/plans/specs", plan_home("spec")),
            ("docs/plans/milestones", plan_home("milestone")),
        ] {
            let mut present = all_of("");
            present.retain(|p| p != gone && !p.starts_with(&format!("{gone}/")));
            let found = tree_findings(&manifest, &present);
            assert_eq!(found, [(gone.to_string(), kind)], "{gone}");
        }
    }

    #[test]
    fn a_refused_name_is_one_finding_naming_the_file_on_one_line() {
        let manifest = declaring("");
        let present: HashSet<PathBuf> = all_of("").iter().map(PathBuf::from).collect();
        let directories = crate::phases::testing::implied_directories(&present);
        let refused = vec![
            PathBuf::from("docs/a\nb.md"),
            PathBuf::from("docs/c\rd.md"),
            PathBuf::from("docs/e:f.md"),
            PathBuf::from("docs/g\\h.md"),
        ];
        let inputs = TreeInputs {
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &refused,
            links: &[],
        };
        let found = check(&Model::from_documents(Vec::new()), &manifest, &inputs);
        let refused = |why: NameRefusal| TreeFinding::RefusedName { why: Some(why) };
        assert_eq!(
            kinds(&found),
            [
                ("docs/a\\nb.md".to_string(), refused(NameRefusal::LineBreak)),
                ("docs/c\\rd.md".to_string(), refused(NameRefusal::LineBreak)),
                (
                    "docs/e:f.md".to_string(),
                    refused(NameRefusal::Forbidden(':'))
                ),
                // Never respelled, as a path the checker joined is on Windows: the name would be
                // another file's.
                (
                    "docs/g\\h.md".to_string(),
                    refused(NameRefusal::Forbidden('\\'))
                ),
            ]
        );
        for finding in &found {
            assert_eq!(finding.to_string().lines().count(), 2, "{finding}");
        }
    }

    /// The claim: a document whose parse cannot be trusted is reported with the cause the parse
    /// names, which carries its own repair, and a file outside the walk whose bytes cannot be had is
    /// the kind whose repair names each of its two causes, with the reason it was given. Mutations:
    /// the trouble replaced by one cause for every document; the outside arm's reason dropped.
    #[test]
    fn an_unread_file_is_told_the_repair_of_its_cause() {
        let manifest = declaring("");
        let present: HashSet<PathBuf> = all_of("").iter().map(PathBuf::from).collect();
        let directories = crate::phases::testing::implied_directories(&present);
        let mut model = Model::from_documents(Vec::new());
        model.push_unreadable(PathBuf::from("docs/a.md"), Trouble::NoBlob);
        model.push_unreadable(PathBuf::from("docs/b.md"), Trouble::NotUtf8);
        let outside = [(
            PathBuf::from("notes/c.txt"),
            crate::survey::Outside::Unreadable("git's reason".to_string()),
        )];
        let inputs = TreeInputs {
            present: &present,
            directories: &directories,
            outside: &outside,
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
        };
        let found = kinds(&check(&model, &manifest, &inputs));
        let unparsed = |trouble: Trouble| TreeFinding::Unparsed { trouble };
        assert_eq!(
            found,
            [
                ("docs/a.md:1".to_string(), unparsed(Trouble::NoBlob)),
                ("docs/b.md:1".to_string(), unparsed(Trouble::NotUtf8)),
                (
                    "notes/c.txt".to_string(),
                    TreeFinding::OutsideUnreadable {
                        reason: "git's reason".to_string(),
                    },
                ),
            ]
        );
    }

    /// The claim: a symlink at a generated path, a register's index, is told to remove the link
    /// and write the generated file in its place, naming the command of each tree, while a symlink
    /// at any other path keeps the repair of a document read through a link. Mutation checked, and
    /// caught: the guard of the generated arm in `check` made `if false && generated.contains(..)`.
    #[test]
    fn a_symlink_at_a_generated_path_is_told_to_make_way_for_the_generated_file() {
        let manifest = declaring("");
        let present: HashSet<PathBuf> = all_of("").iter().map(PathBuf::from).collect();
        let directories = crate::phases::testing::implied_directories(&present);
        let links = [
            crate::git::Entry {
                rel: PathBuf::from("docs/open-issues/index.md"),
                kind: EntryKind::Symlink,
            },
            crate::git::Entry {
                rel: PathBuf::from("docs/notes.md"),
                kind: EntryKind::Symlink,
            },
        ];
        let inputs = TreeInputs {
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &links,
        };
        let found = kinds(&check(
            &Model::from_documents(Vec::new()),
            &manifest,
            &inputs,
        ));
        assert_eq!(
            found,
            [
                (
                    "docs/open-issues/index.md".to_string(),
                    TreeFinding::GeneratedSymlink {
                        path: PathBuf::from("docs/open-issues/index.md"),
                    },
                ),
                (
                    "docs/notes.md".to_string(),
                    TreeFinding::Symlink {
                        path: PathBuf::from("docs/notes.md"),
                    },
                ),
            ]
        );
    }

    /// The kinds of the tree findings at one path.
    fn findings_at(manifest: &Manifest, present: &[String], at: &str) -> Vec<TreeFinding> {
        tree_findings(manifest, present)
            .into_iter()
            .filter(|(location, _)| location == at)
            .map(|(_, kind)| kind)
            .collect()
    }

    /// The claim: a README.md that is missing is created, and a directory that wears its name is
    /// moved aside first, since no file can be created at its path; each case names its own
    /// repair, for the plans directory's README and a heading register's directory home alike.
    /// Mutation checked: the directory arm of `heading_home` folded back into the missing arm.
    #[test]
    fn a_readme_that_is_a_directory_is_moved_aside_before_it_is_created() {
        let manifest = declaring("");
        let goals_as_dir = |readme: &[&str]| {
            let mut present = all_of("");
            present.retain(|p| p != "docs/goals.md");
            present.push("docs/goals".to_string());
            present.push("docs/goals/aims.md".to_string());
            present.extend(readme.iter().map(|p| p.to_string()));
            present
        };
        let goals = || PathBuf::from("docs/goals");
        for (present, at, finding) in [
            (
                {
                    let mut p = all_of("");
                    p.retain(|p| p != "docs/plans/README.md");
                    p
                },
                "docs/plans/README.md",
                TreeFinding::NoPlansReadme,
            ),
            (
                {
                    let mut p = all_of("");
                    p.push("docs/plans/README.md/inner.md".to_string());
                    p
                },
                "docs/plans/README.md",
                TreeFinding::PlansReadmeIsDirectory {
                    readme: PathBuf::from("docs/plans/README.md"),
                },
            ),
            (
                goals_as_dir(&[]),
                "docs/goals/README.md",
                TreeFinding::NoHeadingReadme {
                    register: "goal".to_string(),
                    dir: goals(),
                },
            ),
            (
                goals_as_dir(&["docs/goals/README.md", "docs/goals/README.md/inner.md"]),
                "docs/goals/README.md",
                TreeFinding::HeadingReadmeIsDirectory {
                    register: "goal".to_string(),
                    dir: goals(),
                    readme: PathBuf::from("docs/goals/README.md"),
                },
            ),
        ] {
            assert_eq!(findings_at(&manifest, &present, at), [finding], "{at}");
        }
    }

    /// The claim: a root CLAUDE.md kept out of the walk names each cause that holds, a walk row and
    /// the generating extension's table, and its repair is each cause's, a walk row's removal and a
    /// change to that table, with the waiver of a project that runs no agent under `claude`.
    /// Mutations checked: the extension's cause set for a walk row too; in the texts, the
    /// extension's repair pushed for a walk row too.
    #[test]
    fn a_root_claude_md_outside_the_walk_names_the_repair_of_its_cause() {
        let waiver = "; or, where the project runs no agent under the `claude` harness, declare \
                      `harness = []` in [agents]";
        let row = "remove the row of [walk] that keeps it out";
        let extension = "change the table of the extension that generates it, so that it \
                         generates another file";
        let generating = |mut manifest: Manifest| {
            manifest.record_extensions(Vec::new(), Vec::new(), vec![PathBuf::from("CLAUDE.md")]);
            manifest
        };
        for (manifest, by_row, by_extension, repair) in [
            (
                declaring_full("", "", "[]", "[\"CLAUDE.md\"]", "[]", "[]"),
                true,
                false,
                row.to_string(),
            ),
            (
                generating(declaring("")),
                false,
                true,
                extension.to_string(),
            ),
            (
                generating(declaring_full("", "", "[]", "[\"CLAUDE.md\"]", "[]", "[]")),
                true,
                true,
                format!("{row}, and {extension}"),
            ),
        ] {
            let kind = TreeFinding::RootInstructionsOutsideWalk {
                by_row,
                by_extension,
            };
            assert_eq!(
                findings_at(&manifest, &all_of(""), "CLAUDE.md"),
                std::slice::from_ref(&kind)
            );
            // The repair each cause names is the texts' choice, from the two bricks.
            let (_, action) = kind.texts(&RenderContext::default());
            assert_eq!(action, format!("{repair}{waiver}"));
        }
    }

    /// The claim: an HTML comment that never closes is a finding over every line it parks, from
    /// its opening to the file's last line. Mutation checked: the region made `Region::line(1)`;
    /// caught.
    #[test]
    fn an_unclosed_comment_covers_the_lines_it_parks() {
        let manifest = declaring("");
        let present: HashSet<PathBuf> = all_of("").iter().map(PathBuf::from).collect();
        let directories = crate::phases::testing::implied_directories(&present);
        let inputs = TreeInputs {
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
        };
        let model = Model::from_documents(vec![(
            PathBuf::from("notes.md"),
            "# Notes\n\n<!-- parked\n\ntext\n".to_string(),
        )]);
        let found = check(&model, &manifest, &inputs);
        let regions: Vec<Option<Region>> = found
            .iter()
            .filter(|f| matches!(f, ModelFinding::Tree(t) if matches!(t.kind, TreeFinding::Unparsed { .. })))
            .map(|f| match f.source() {
                Some(crate::finding::Source::File { region, .. }) => *region,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(regions, [Some(Region::lines(3, 5))]);
    }

    /// The claim: a heading markdown reads and the checker does not names the repair for a line
    /// meant as a heading and for a line of `-` or `=` meant as none: one kind, whose texts name
    /// both. A regression guard: no logic chooses between the two.
    #[test]
    fn an_unread_heading_names_the_repair_for_an_underline_meant_as_none() {
        let manifest = declaring("");
        let present: HashSet<PathBuf> = all_of("").iter().map(PathBuf::from).collect();
        let directories = crate::phases::testing::implied_directories(&present);
        let inputs = TreeInputs {
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
        };
        let model = Model::from_documents(vec![(
            PathBuf::from("notes.md"),
            "# Notes\n\nA paragraph\n---\n".to_string(),
        )]);
        let found = kinds(&check(&model, &manifest, &inputs));
        assert_eq!(
            found,
            [("notes.md:3".to_string(), TreeFinding::UnreadHeading)]
        );
        // The two repairs are `design@model@headings-open-with-hash-marks`'s, so a fragment of
        // each is the claim, per `design@knowledge-architect@cause-text-by-fragment-unless-absence`.
        let (_, action) = TreeFinding::UnreadHeading.texts(&RenderContext::default());
        assert!(action.contains("opens with `#` marks"), "{action}");
        assert!(
            action.contains("put a blank line above that line"),
            "{action}"
        );
    }

    /// The phase-2 findings over a project whose Component `part` holds, beside every home it
    /// owes, `home` with `text`.
    fn foreign_home_findings(home: &str, text: &str) -> Vec<(String, TreeFinding)> {
        let manifest = declaring("\"part\"");
        let mut present = all_of("");
        for name in [
            "part",
            "part/README.md",
            "part/CLAUDE.md",
            "part/docs",
            "part/docs/design.md",
            "part/docs/tripwires.md",
            "part/docs/rejected.md",
            "part/docs/open-issues",
            "part/docs/open-issues/README.md",
            "part/docs/open-issues/index.md",
        ] {
            present.push(name.to_string());
        }
        present.push(home.to_string());
        let present: HashSet<PathBuf> = present.iter().map(PathBuf::from).collect();
        let directories = crate::phases::testing::implied_directories(&present);
        let inputs = TreeInputs {
            present: &present,
            directories: &directories,
            outside: &[],
            ignored: &HashSet::new(),
            tracked_and_ignored: &[],
            refused: &[],
            links: &[],
        };
        let model = Model::from_documents(vec![(PathBuf::from(home), text.to_string())]);
        kinds(&check(&model, &manifest, &inputs))
    }

    /// The claim: a home, in a Component other than the root, of a register the root alone
    /// carries is refused with the repair of its case: one holding a slugged heading, at the
    /// register's level or at another, has each entry moved, a goal through the goal-setting skill
    /// and a principle through the decision-recording skill; one holding none is deleted.
    /// Mutations checked, each caught: in `foreign_root_homes`, `let through = if register.name ==
    /// crate::manifest::PRINCIPLE_REGISTER {` made `let through = if true {`, which sends a goal
    /// through decision-recording, and made `let through = if false {`, which sends a principle
    /// through goal-setting; and `crate::scan::SlugSite::Heading(_),` made
    /// `crate::scan::SlugSite::Heading(3),`, which tells the home holding a level-2 principle, or a
    /// level-3 goal, to be deleted.
    #[test]
    fn a_foreign_root_home_holding_a_slugged_heading_at_any_level_has_its_entries_moved() {
        let foreign = |home: &str, register: &str, holds_entries: bool| {
            (
                home.to_string(),
                TreeFinding::ForeignRootHome {
                    home: PathBuf::from(home),
                    register: register.to_string(),
                    component: "part".to_string(),
                    holds_entries,
                },
            )
        };
        let goal = "a goal through the project's goal-setting";
        let principle = "a principle through the project's decision-recording";
        for (register, text, through) in [
            ("goals", "# Goals\n\n## A goal `##part-goal`\n\nIt.\n", goal),
            (
                "goals",
                "# Goals\n\n### A goal too deep `##part-goal`\n\nIt.\n",
                goal,
            ),
            (
                "principles",
                "# Principles\n\n### A rule `##part-rule`\n\nIt.\n",
                principle,
            ),
            (
                "principles",
                "# Principles\n\n## A rule too high `##part-rule`\n\nIt.\n",
                principle,
            ),
        ] {
            let home = format!("part/docs/{register}.md");
            let name = if register == "goals" {
                "goal"
            } else {
                "principle"
            };
            let found = foreign_home_findings(&home, text);
            assert_eq!(found, [foreign(&home, name, true)], "{text}");
            // The skill each register's entry moves through is the texts' choice, from the
            // register's brick.
            let (_, action) = found[0].1.texts(&RenderContext::default());
            assert_eq!(
                action,
                format!(
                    "move each entry to the root's home of the register, {through}, or turn it \
                     into a design head of `part`; then delete the home"
                ),
                "{text}"
            );
        }
        let found = foreign_home_findings(
            "part/docs/principles.md",
            "# Principles\n\n## No slug here\n\nIt.\n",
        );
        assert_eq!(
            found,
            [foreign("part/docs/principles.md", "principle", false)]
        );
    }
}
