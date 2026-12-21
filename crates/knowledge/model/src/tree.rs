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
use crate::manifest::{Manifest, Register, Shape, MANIFEST_NAME};
use crate::model::Model;
use crate::source::Trouble;

use crate::phases::TreeInputs;

mod finding;
pub use finding::{TreeFinding, WalkList};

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
            if !inputs.present.contains(&anchor.path) {
                continue;
            }
            out.push(ModelFinding::from(Found::in_file(
                TreeFinding::NoPlansDirectory {
                    path: anchor.path.clone(),
                },
                &anchor.path,
            )));
            continue;
        }
        if !anchor.is_root() && !inputs.present.contains(&anchor.path) {
            // Git drops the location itself when its last entry disappears.
            // A location declared only to carry optional directories still
            // identifies the destination where the next entry belongs.
            if !anchor.is_component
                && anchor.constructed.is_none()
                && !anchor.registers.is_empty()
                && anchor.registers.iter().all(|name| {
                    anchors.registers().by_name(name).is_some_and(|r| {
                        matches!(r.shape, Shape::Subject | Shape::File | Shape::Directory)
                    })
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
            if inputs.directories.contains(&readme) {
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
            // A plan carries the item register alone, whose home is the plan's own directory, so
            // a walk row that takes a plan out is one finding, against that register.
            outside_the_walk(&mut out, manifest, anchor, register, &home);
            match register.shape {
                Shape::Heading => heading_home(&mut out, anchor, register, &home, inputs),
                Shape::Subject | Shape::File => {
                    file_home(&mut out, anchor, register, &home, inputs)
                }
                Shape::Directory => directory_home(&mut out, anchor, register, &home, inputs),
                // An item register's home is the plan's own documents, which exist when the
                // plan anchor does; the plan register's home is the plans directory, whose absence
                // and README are judged above.
                Shape::Section | Shape::Plan => {}
            }
        }
    }
    // What each home of entry directories holds: the plans directory, and every declared
    // Directory home, by one rule.
    let entries = entity::placed_entries(manifest, &inputs.present.iter().collect::<Vec<_>>());
    for (_, register, home) in anchors.instances() {
        if matches!(register.shape, Shape::Directory | Shape::Plan) {
            directory_layout(&mut out, manifest, register, &home, &entries, inputs);
        }
    }
    out
}

/// An empty Directory register may have no directory. What it holds is `directory_layout`'s question.
fn directory_home(
    out: &mut Vec<ModelFinding>,
    anchor: &Anchor,
    register: &Register,
    home: &Home,
    inputs: &TreeInputs,
) {
    if inputs.present.contains(&home.dir) && !inputs.directories.contains(&home.dir) {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::NoEntryDirectoryHome {
                anchor: anchor.name.clone(),
                register: register.name.clone(),
            },
            &home.dir,
        )));
    }
}

/// What one plan's directory holds: authored markdown at any depth, its `README.md` among it,
/// and under its `material/` any file at all, which `crate::model::plan_material` says. Every
/// other file is refused: it is read by no check and is no plan material either, so nothing
/// says what it is for. A directory is judged by the files under it, so nested documents keep
/// whatever grouping the author gives them.
///
/// Phase 2, as the plan's own anchor is read off the tree.
fn plan_directory(
    out: &mut Vec<ModelFinding>,
    manifest: &Manifest,
    plan: &Path,
    inputs: &TreeInputs,
) {
    let mut held: Vec<&PathBuf> = inputs
        .present
        .iter()
        .filter(|p| p.starts_with(plan) && p.as_path() != plan)
        .filter(|p| !inputs.directories.contains(*p))
        .filter(|p| !p.extension().is_some_and(|e| e == "md"))
        .filter(|p| !crate::model::plan_material(manifest, p))
        .collect();
    held.sort();
    for path in held {
        out.push(ModelFinding::from(Found::in_file(
            TreeFinding::StrayInPlan {
                path: path.clone(),
                plan: plan.to_path_buf(),
            },
            path,
        )));
    }
}

/// What one home of entry directories holds: a declared Directory home, per
/// `design@model@declarable-directory-register`, or the plans directory. Its README.md, its
/// index.md and one directory per entry, each holding a README.md; an entry's name is no other
/// anchor's, per `design@model@a-placed-name-reads-as-nothing-else`, and an entry it refuses is
/// no anchor. A declared register's entry holds no register.toml and no subdirectory; a plan's
/// directory holds what `plan_directory` admits.
///
/// Phase 2, because the entries are anchors read off the tree: a later phase over a tree that
/// breaks one would judge documents no anchor owns. The `plan` register keeps the wording of
/// the plans layout, whose words its findings and planning guidance share.
fn directory_layout(
    out: &mut Vec<ModelFinding>,
    manifest: &Manifest,
    register: &Register,
    home: &Home,
    entries: &[entity::PlacedEntry],
    inputs: &TreeInputs,
) {
    if !inputs.directories.contains(&home.dir) {
        return;
    }
    let plan = register.shape == Shape::Plan;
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
        // The plans home already diagnoses a directory standing in for its README.
        if plan && path == &home.readme {
            continue;
        }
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
                    } else if plan {
                        plan_directory(out, manifest, path, inputs);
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
            // A plan's directory is `plan_directory`'s, which names every file it refuses.
            if !plan && inputs.present.contains(&config) {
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
        // A plan carries what it holds inside its own directory, so nothing beside it is its.
        let beside = !plan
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
/// repair has two cases, per `design@check@finding-names-the-repair`: a home that holds no
/// slugged heading is inspected for useful prose before removal; one that holds one has each entry moved, since a
/// repair the checker names loses nothing the project wrote, per
/// `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`, which for `goal` is the
/// goals activity's and for `principle` and `assumption` the recording activity's, or turned into a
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

// The tests are a file of their own, a child module, which keeps every item's reach, so that
// this module and its tests each read whole in one pass, per
// `design@methodology@module-split-guidelines`.
#[cfg(test)]
mod plans_tests;
