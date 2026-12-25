//! Phase 2 compares what the tree holds with what the manifest declares, and reports what the walk
//! could not read.
//!
//! After most of these findings the model is incomplete. Whatever is computed from it could then be
//! wrong in either direction, so `foundation` stops here, per
//! `design@check@phases-gate-the-report`. The shape of what lies in a register home is for
//! `check::registers` in the check crate.

use std::path::{Path, PathBuf};

use crate::entity::{self, Anchor, Anchors, Home};
use crate::finding::{Found, ModelFinding, Region};
use crate::git::EntryKind;
use crate::manifest::{Manifest, Register, Shape, FORMER_WORK_DIR, MANIFEST_NAME};
use crate::model::Model;
use crate::source::Trouble;

use crate::phases::TreeInputs;

mod finding;
pub use finding::{TreeFinding, WalkList};

pub(crate) fn check(model: &Model, manifest: &Manifest, inputs: &TreeInputs) -> Vec<ModelFinding> {
    let mut out = Vec::new();

    // Where the files that an older version installed are in use, a CLAUDE.md kept out of the walk
    // takes its definitions with it. Each cause has its own repair. A `[walk]` row is the
    // project's, and an extension computes its list from the table the project gives it. A project
    // that runs no agent under `claude` can declare no harness instead.
    //
    // `issue@model@the-walk-may-exclude-a-file-the-model-requires` proposes a rule for every
    // required file.
    let root_document = std::path::Path::new(crate::manifest::AGENT_DOCUMENT);
    let by_row = crate::walk::kept_out(root_document, manifest.walk());
    let by_extension = manifest
        .extension_generated()
        .iter()
        .any(|g| g == root_document);
    if manifest.installed_suite()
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

    // A file nobody could read would otherwise look like a clean one, per
    // `design@model@a-failed-parse-is-loud`.
    for doc in model.documents() {
        if let Some(trouble) = &doc.parsed.trouble {
            // A comment that never closes hides every line to the end of the file. A new trouble
            // about particular lines needs an arm here too, or it points at line 1.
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
        // See `design@model@headings-open-with-hash-marks`.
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
        // One finding for a missing directory. Naming each document it lacks would bury it.
        if !anchor.is_root() && !inputs.present.contains(&anchor.path) {
            // Git drops a directory with its last file. A location that carries nothing but
            // registers whose directories may be absent is therefore complete without its own, and
            // its row still says where the next entry goes.
            if !anchor.is_component
                && !anchor.is_working_document
                && !anchor.registers.is_empty()
                && anchor.registers.iter().all(|name| {
                    anchors
                        .registers()
                        .by_name(name)
                        .is_some_and(|r| matches!(r.shape, Shape::Subject | Shape::File))
                })
            {
                continue;
            }
            out.push(ModelFinding::from(Found::in_file(
                TreeFinding::AnchorMissing {
                    path: anchor.path.clone(),
                },
                &anchor.path,
            )));
            continue;
        }
        // `declarations` reports a location that is a file.
        if !anchor.is_root() && !inputs.directories.contains(&anchor.path) {
            continue;
        }
        if anchor.is_component {
            for name in crate::manifest::COMPONENT_DOCUMENTS {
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
                    // A directory passes a test of presence, and the walk reads no directory as a
                    // document.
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
        for name in &anchor.registers {
            let Some(register) = anchors.registers().by_name(name) else {
                continue;
            };
            let home = anchor.home_of(register);
            // The headings of a working document have its directory as their home, so a row over
            // that directory gives one finding against it.
            outside_the_walk(&mut out, manifest, anchor, register, &home);
            match register.shape {
                Shape::Heading => heading_home(&mut out, anchor, register, &home, inputs),
                Shape::Subject | Shape::File => {
                    file_home(&mut out, anchor, register, &home, inputs)
                }
                Shape::Document => work_layout(&mut out, &home, inputs),
                // The headings live in the document's own files.
                Shape::Section => {}
            }
        }
    }
    former_work_directory(&mut out, manifest, &anchors, inputs);
    out
}

/// Report working documents still at docs/plans/, where version 0.12.0 kept them.
///
/// Nothing looks for working documents there now. Without this they would be missing from every
/// list and each citation of them would fail on its own. What counts as a sign, and which uses of
/// the name are left alone, is explained in `design@model@plans-dir-fixed`.
fn former_work_directory(
    out: &mut Vec<ModelFinding>,
    manifest: &Manifest,
    anchors: &Anchors,
    inputs: &TreeInputs,
) {
    let former = Path::new(FORMER_WORK_DIR);
    let declared = anchors.all().iter().any(|a| a.path.starts_with(former))
        || anchors
            .instances()
            .iter()
            .any(|(_, _, home)| home.dir.starts_with(former));
    if declared || crate::walk::kept_out(&former.join("README.md"), manifest.walk()) {
        return;
    }
    let retired = |name: &&str| inputs.directories.contains(&former.join(*name));
    if entity::directory_entries(former, inputs.present).is_empty()
        && !RETIRED_PLAN_HOMES.iter().any(retired)
    {
        return;
    }
    // Other findings below it wait for the move. Its material is read as ordinary records until
    // then, which it never was.
    out.retain(|f| !f.path().is_some_and(|path| path.starts_with(former)));
    out.push(ModelFinding::from(Found::in_file(
        TreeFinding::FormerWorkDirectory,
        former,
    )));
}

/// Report each file of a working document that is neither Markdown nor under `material/`, since
/// nothing says what it is for. See `design@model@plan-document-directory`.
fn document_directory(out: &mut Vec<ModelFinding>, document: &Path, inputs: &TreeInputs) {
    let mut held: Vec<&PathBuf> = inputs
        .present
        .iter()
        .filter(|p| p.starts_with(document) && p.as_path() != document)
        .filter(|p| !inputs.directories.contains(*p))
        .filter(|p| !p.extension().is_some_and(|e| e == "md"))
        .filter(|p| !crate::model::work_material(p))
        .collect();
    held.sort();
    for path in held {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::StrayInDocument {
                path: path.clone(),
                document: document.to_path_buf(),
            },
            path,
        )));
    }
}

/// The directories in which version 0.12 kept its plans. Neither name can be a working
/// document's, which takes two words or more.
const RETIRED_PLAN_HOMES: [&str; 2] = ["specs", "milestones"];

/// Check docs/work/ itself before inspecting each working document.
fn work_layout(out: &mut Vec<ModelFinding>, home: &Home, inputs: &TreeInputs) {
    if !inputs.directories.contains(&home.dir) {
        if inputs.present.contains(&home.dir) {
            out.push(ModelFinding::from(Found::in_file(
                TreeFinding::WorkDirectoryIsFile,
                &home.dir,
            )));
        }
        return;
    }
    if inputs.directories.contains(&home.readme) {
        // No file can be created while a directory holds its name.
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::WorkReadmeIsDirectory,
            &home.readme,
        )));
    }

    let entries = entity::placed_entries(&inputs.present.iter().collect::<Vec<_>>());
    let mut children: Vec<&PathBuf> = inputs
        .present
        .iter()
        .filter(|p| p.parent() == Some(home.dir.as_path()))
        .collect();
    children.sort();
    let placed = |name: &str| entries.iter().find(|e| e.path == home.dir.join(name));
    for path in children {
        // Reported above.
        if path == &home.readme {
            continue;
        }
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if inputs.directories.contains(path) {
            if RETIRED_PLAN_HOMES.contains(&name.as_str()) {
                out.push(ModelFinding::from(Found::in_file(
                    TreeFinding::RetiredPlanHome { path: path.clone() },
                    path,
                )));
                continue;
            }
            match placed(&name) {
                None => out.push(ModelFinding::from(Found::in_file(
                    TreeFinding::NoEntryReadme { path: path.clone() },
                    path,
                ))),
                Some(entry) if entry.spellable => document_directory(out, path, inputs),
                Some(_) => out.push(ModelFinding::from(Found::in_file(
                    TreeFinding::UnspellableDocument { name },
                    path,
                ))),
            }
            continue;
        }
        if name == "index.md" {
            continue;
        }
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::StrayInEntries { path: path.clone() },
            path,
        )));
    }
}

/// A heading register is kept in one file or in a directory with a README.md, never both.
fn heading_home(
    out: &mut Vec<ModelFinding>,
    anchor: &Anchor,
    register: &Register,
    home: &Home,
    inputs: &TreeInputs,
) {
    // A directory named like the file, or a file named like the directory, is no home.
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
            // Without a README.md nothing lists the documents beside it, and this one repair
            // settles them all.
            if !inputs.present.contains(&home.readme) {
                out.push(ModelFinding::from(Found::in_file(
                    TreeFinding::NoHeadingReadme {
                        register: register.name.clone(),
                        dir: home.dir.clone(),
                    },
                    &home.readme,
                )));
            } else if inputs.directories.contains(&home.readme) {
                // No file can be created while a directory holds its name.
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

/// A file register or a subject register lives in a directory, which may be absent while empty.
fn file_home(
    out: &mut Vec<ModelFinding>,
    anchor: &Anchor,
    register: &Register,
    home: &Home,
    inputs: &TreeInputs,
) {
    // A project that moves from the single file is the likeliest to leave it behind. A register at
    // its carrier's own path has no such file, and `Home` then repeats the directory.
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
    if inputs.present.contains(&home.dir) && !inputs.directories.contains(&home.dir) {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::NoFileHome {
                anchor: anchor.name.clone(),
                register: register.name.clone(),
            },
            &home.dir,
        )));
    }
}

/// Report a `[walk]` row that keeps a register home out. The home exists and no document in it
/// reaches the model, so every check of the register would pass having judged nothing. See
/// `design@check@the-regime-has-no-opt-out`.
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

/// Match each glob against the files its level reads, per `design@model@citation-free-globs`.
///
/// Installed Markdown copies count by the paths Git lists. A copy that is missing or cannot be
/// read can still be what the glob means, and calling the glob unused would suggest deleting it.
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

/// Report what is wrong with the paths the manifest declares, with the kinds of entry Git lists,
/// and with the files outside the walk that nobody could read.
fn declarations(
    out: &mut Vec<ModelFinding>,
    model: &Model,
    manifest: &Manifest,
    inputs: &TreeInputs,
) {
    for (name, decl) in manifest.locations() {
        if inputs.present.contains(&decl.path) && !inputs.directories.contains(&decl.path) {
            // Every home under a file reads as absent, and the repair would ask for a directory
            // inside a file.
            out.push(ModelFinding::from(Found::in_file(
                TreeFinding::LocationIsFile {
                    name: name.clone(),
                    path: decl.path.clone(),
                },
                MANIFEST_NAME,
            )));
        }
    }

    // See `design@model@every-declared-path-is-checkable`. Only presence is asked, since
    // `skip-dirs` names directories and `exclude` names either kind. A location's own path is left
    // to the loop over the anchors, which would report it a second time.
    //
    // A new list of `[walk]` has to be added here, in `outside_the_walk`, in `walk` and in
    // `survey`.
    let walk = manifest.walk();
    let mut declared: Vec<(&str, &Vec<PathBuf>)> = vec![
        ("[walk] skip-dirs", &walk.skip_dirs),
        ("[walk] skip-files", &walk.skip_files),
        ("[walk] exclude", &walk.exclude),
    ];
    // See `design@check@an-extension-plugs-in-through-phased-hooks`.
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

    // The walk reads such a file, against what the ignore rule tells a reader. See
    // `design@model@tracked-and-ignored-is-a-finding`.
    for path in inputs.tracked_and_ignored {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::TrackedAndIgnored,
            path,
        )));
    }

    // The walk reads through neither a symlink nor a gitlink, per
    // `design@model@links-are-no-documents`.
    //
    // A symlink at a generated path has its own repair. The link is removed and the file written
    // in its place. Which command writes it depends on whether the working tree or the index is
    // judged. This phase is not told, so the repair names both.
    let generated =
        crate::index::generated_paths(manifest, model.changelog_crates(), inputs.present);

    // Two writers must not share a path, and migration can delete a file at a reserved one. See
    // `design@model@assembled-changelog-location`. The reserved paths follow from the listing, so
    // this cannot be judged where the table is parsed.
    if let Some(assembled) = model.changelog_crates().assembled(manifest) {
        let index = crate::index::register_index_paths(manifest, inputs.present);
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
        // Named as Git lists it, since a link's name can be one the walk refuses.
        out.push(ModelFinding::from(Found::of_a_listed_name(
            kind, &entry.rel,
        )));
    }

    // An extension may assert that no unwalked file says something. It cannot judge a file that
    // nobody could read, so the run stops here.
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

    // No check read the file, per `design@model@unportable-names-refused`.
    for path in inputs.refused {
        out.push(ModelFinding::from(Found::of_a_listed_name(
            TreeFinding::RefusedName {
                why: crate::walk::refusal(path),
            },
            path,
        )));
    }
}

/// Report each home, in a component other than the root, of a register that the root alone
/// carries, in either shape.
///
/// The repair depends on whether a heading there has an identifier. See
/// `design@model@goal-register-carried-by-the-root-alone`. The listing has to be the one of the
/// tree being judged, so that each commit supplies its own evidence.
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
        // A component's docs/work/ can hold anything, since the name is an ordinary word.
        .filter(|r| r.scope == crate::manifest::Scope::Root && r.shape == Shape::Heading);
    for register in roots {
        let base = anchor.path.join("docs").join(&register.dir);
        let file = base.with_extension("md");
        for home in [file, base] {
            if !inputs.present.contains(&home) {
                continue;
            }
            // An identifier at the wrong level is still an entry somebody wrote, and the other
            // repair could lose it.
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
mod tests;
