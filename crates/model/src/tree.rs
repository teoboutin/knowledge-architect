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
use crate::finding::{slashed, ModelFinding};
use crate::git::EntryKind;
use crate::manifest::{
    Manifest, Register, Shape, MANIFEST_NAME, MILESTONE_REGISTER, PLANS_DIR, SPEC_REGISTER,
};
use crate::model::Model;

use crate::phases::TreeInputs;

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
        let mut repairs = Vec::new();
        if by_row {
            repairs.push("remove the row of [walk] that keeps it out");
        }
        if by_extension {
            repairs.push(
                "change the table of the extension that generates it, so that it generates \
                 another file",
            );
        }
        out.push(ModelFinding::in_file(
            "tree",
            "check",
            root_document,
            "the root CLAUDE.md is outside the walk, so the model lacks what it defines and its \
             import of the installed primer cannot be read",
            format!(
                "{}; or, where the project runs no agent under the `claude` harness, declare \
                 `harness = []` in [agents]",
                repairs.join(", and ")
            ),
        ));
    }

    // A parse that could not be trusted must be LOUD. Silently it removes every citation in
    // the file from the walk while the run reports success — indistinguishable from a clean
    // file, and the guard the premortem named for a grammar that changes under an upgrade.
    for doc in model.documents() {
        if let Some(trouble) = &doc.parsed.trouble {
            out.push(ModelFinding::at(
                "tree",
                "check",
                &doc.rel,
                1,
                trouble.what.clone(),
                trouble.action.clone(),
            ));
        }
        // A heading markdown shows and the scanner does not read opens a section no check
        // sees: a slug on it defines nothing, and in a plan document the items under it are
        // read under the section before it. So the model is incomplete, which is this phase's,
        // per `design@model@headings-open-with-hash-marks`.
        for line in crate::scan::unread_headings(&doc.parsed) {
            out.push(ModelFinding::at(
                "tree",
                "check",
                &doc.rel,
                line,
                "markdown reads a heading here that the checker does not read",
                "write it as a line that opens with `#` marks and holds text, with no list or \
                 block-quote marker before them; where a line of `-` or `=` under it is meant \
                 as no heading, put a blank line above that line",
            ));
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
            out.push(ModelFinding::in_file(
                "tree",
                "check",
                &anchor.path,
                format!(
                    "the plans directory `{}` does not exist",
                    slashed(&anchor.path)
                ),
                "create it with a README.md, specs/ and milestones/; the tool constructs the \
                 anchor `plans` there in every project, and its two homes are where plan \
                 documents live",
            ));
            continue;
        }
        if !anchor.is_root() && !inputs.present.contains(&anchor.path) {
            out.push(ModelFinding::in_file(
                "tree",
                "check",
                &anchor.path,
                format!(
                    "`{}` is declared an anchor and does not exist",
                    slashed(&anchor.path)
                ),
                format!("create it, or stop declaring it in {MANIFEST_NAME}"),
            ));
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
                    // The root is no member of `[project] components`, so the repair that
                    // stops listing a Component cannot be carried out there.
                    let repair = if anchor.is_root() {
                        "create it; every component carries the same documents, the project's \
                         root included"
                            .to_string()
                    } else {
                        format!(
                            "create it, or stop listing the component in {MANIFEST_NAME} \
                             [project]; every component carries the same documents"
                        )
                    };
                    out.push(ModelFinding::in_file(
                        "tree",
                        "check",
                        &path,
                        format!("the component `{}` carries no {name}", anchor.name),
                        repair,
                    ));
                } else if inputs.directories.contains(&path) {
                    // A directory wearing the document's name satisfies a presence test and is
                    // read by nothing: the walk never reads a directory as a document, so every
                    // claim that should live in it is outside every check.
                    out.push(ModelFinding::in_file(
                        "tree",
                        "check",
                        &path,
                        format!(
                            "`{}` is a directory wearing the document's name",
                            slashed(&path)
                        ),
                        "the component documents are files; move the directory aside and \
                         create the file",
                    ));
                }
            }
        }
        if anchor.is_component && !anchor.is_root() {
            foreign_root_homes(&mut out, model, manifest, inputs, anchor);
        }
        if anchor.constructed == Some(Constructed::Plans) {
            let readme = anchor.path.join("README.md");
            if !inputs.present.contains(&readme) {
                out.push(ModelFinding::in_file(
                    "tree",
                    "check",
                    &readme,
                    "the plans directory has no README.md".to_string(),
                    "create it; it says what the plans directory holds, and keeps it in git \
                     while no plan document is open",
                ));
            } else if inputs.directories.contains(&readme) {
                // The file cannot be created while the directory holds its name.
                out.push(ModelFinding::in_file(
                    "tree",
                    "check",
                    &readme,
                    format!(
                        "the plans directory has no README.md: `{}` is a directory",
                        slashed(&readme)
                    ),
                    "move the directory aside and create the file; it says what the plans \
                     directory holds",
                ));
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
        out.push(ModelFinding::in_file(
            "tree",
            "directory_home",
            &home.dir,
            format!(
                "the anchor `{}` carries no {} directory",
                anchor.name, register.name
            ),
            "create it with a README.md and an index.md; each of its entries is a directory \
             holding a README.md",
        ));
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
        out.push(ModelFinding::in_file(
            "tree",
            "plan_home",
            &home.dir,
            format!(
                "the anchor `{}` carries no {} directory",
                anchor.name, register.name
            ),
            "create it with a README.md and an index.md; each plan document is a directory \
             holding its README.md",
        ));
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
        out.push(ModelFinding::in_file(
            "tree",
            "plans_layout",
            path,
            format!(
                "`{}` sits in the plans directory, which holds its README.md, specs/ and \
                 milestones/ and nothing else",
                slashed(path)
            ),
            format!(
                "move a spec into a directory of {PLANS_DIR}/specs/ and a milestone into a \
                 directory of {PLANS_DIR}/milestones/, and anything else out of the plans \
                 directory"
            ),
        ));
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
        let why = if entity::is_reserved_anchor(id) {
            Some("is a word the tool reserves")
        } else if entity::is_kind_name(id, manifest.registers()) {
            Some("is the name of a kind")
        } else if manifest.components().all().iter().any(|c| c.name == *id) {
            Some("is the name of a component")
        } else if manifest.locations().contains_key(id) {
            Some("is the name of a location")
        } else if placed.contains_key(id) {
            Some("is also the name of a milestone")
        } else {
            None
        };
        if let Some(why) = why {
            out.push(ModelFinding::in_file(
                "tree",
                "plans_layout",
                dir.readme(),
                format!("the spec `{id}`'s name {why}"),
                "rename the spec's directory; a plan's name is cited in an anchor's place, so it \
                 must not read as another anchor or another plan",
            ));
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
        out.push(ModelFinding::in_file(
            "tree",
            "unheaded_plan",
            dir,
            format!(
                "`{}` holds the files of a plan document and no README.md, so it is a spec \
                 missing its head",
                slashed(dir)
            ),
            format!(
                "create `{}` as a file, the spec document; a spec's directory holds its \
                 README.md beside its deliberation.md, its search/ and its transcripts/",
                slashed(&dir.join(crate::plan::README))
            ),
        ));
    }
    plans_own
}

/// What specs/ holds: its README.md, its index.md, its register.toml, a spec's directory, or a
/// group holding specs' directories. A spec file is refused, its repair naming the directory; that
/// a group is declared is phase 4's, which reads the register.toml.
fn specs_layout(out: &mut Vec<ModelFinding>, specs: &Home, inputs: &TreeInputs) {
    let spec_file = |out: &mut Vec<ModelFinding>, path: &Path| {
        let dir = path.with_extension("");
        out.push(ModelFinding::in_file(
            "tree",
            "specs_layout",
            path,
            format!(
                "`{}` is a spec file, and a spec is a directory",
                slashed(path)
            ),
            format!(
                "move it to `{}/README.md`, and its Threads and Arguments sections into `{}/{}` \
                 beside it; a spec's directory holds its README.md and the files of its \
                 discussion",
                slashed(&dir),
                slashed(&dir),
                crate::manifest::DELIBERATION_FILE
            ),
        ));
    };
    let other = |out: &mut Vec<ModelFinding>, path: &Path, place: &str| {
        out.push(ModelFinding::in_file(
            "tree",
            "specs_layout",
            path,
            format!(
                "`{}` sits in {place}, which holds {}one directory per spec",
                slashed(path),
                if place == "specs/" {
                    "its README.md, its index.md, its register.toml, its groups and "
                } else {
                    ""
                }
            ),
            "move it out; a spec is a directory holding its README.md",
        ));
    };
    for path in children(inputs, &specs.dir) {
        if *path == specs.readme || *path == specs.index || *path == specs.config {
            continue;
        }
        if !inputs.directories.contains(path) {
            if path.extension().is_some_and(|e| e == "md") {
                spec_file(out, path);
            } else {
                other(out, path, "specs/");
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
                    other(out, inner, "a group of specs/");
                }
            } else if headed(inputs, inner) {
                plan_directory(out, inner, crate::manifest::PlanKind::Spec, inputs);
            } else if !unheaded_plan(out, inner, inputs) {
                out.push(ModelFinding::in_file(
                    "tree",
                    "specs_layout",
                    inner,
                    format!(
                        "`{}` holds no README.md, so it is no spec, and groups are one level deep",
                        slashed(inner)
                    ),
                    "create its README.md, the spec document, or move its specs into a group \
                     of their own beside this one",
                ));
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
    let noun = match kind {
        PlanKind::Spec => "spec",
        PlanKind::Milestone => "milestone",
        PlanKind::Slice => "slice",
    };
    let holds = if milestone {
        "its README.md, its index.md, its deliberation.md, its search/, its transcripts/, one \
         directory per slice and its harvested/"
    } else {
        "its README.md, its deliberation.md, its search/ and its transcripts/"
    };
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
        // gives the test of a name, what the directory holds, and the repair of a name it refuses.
        type Numbered = (fn(&str) -> bool, &'static str, &'static str);
        let numbered: Option<Numbered> = match name.as_str() {
            SEARCH_DIR if is_dir => Some((
                crate::plan::is_search_file,
                "`discussion-<n>.txt` and `design-audit-<n>.txt` alone, <n> a number from 1",
                "move it out, or name it by its occasion and its number; search/ holds the \
                 generated lines of each search, `discussion-<n>.txt` at the grounding of the n-th \
                 design discussion and `design-audit-<n>.txt` at the n-th design audit",
            )),
            TRANSCRIPTS_DIR if is_dir => Some((
                crate::plan::is_transcript_file,
                "`<n>.txt` alone, <n> a number from 1",
                "move it out, or name it by the number of its discussion; transcripts/ holds the \
                 trimmed transcript of the n-th design discussion as `<n>.txt`",
            )),
            _ => None,
        };
        if let Some((admits, alone, repair)) = numbered {
            for inner in children(inputs, path) {
                let file = inner.file_name().unwrap_or_default().to_string_lossy();
                if inputs.directories.contains(inner) || !admits(&file) {
                    out.push(ModelFinding::in_file(
                        "tree",
                        "plan_directory",
                        inner,
                        format!(
                            "`{}` sits in a {name}/ directory, which holds {alone}",
                            slashed(inner)
                        ),
                        repair,
                    ));
                }
            }
            continue;
        }
        if milestone && is_dir && name == HARVESTED_DIR {
            for inner in children(inputs, path) {
                let slice = inner.file_name().unwrap_or_default().to_string_lossy();
                if !inputs.directories.contains(inner) || !headed(inputs, inner) {
                    out.push(ModelFinding::in_file(
                        "tree",
                        "plan_directory",
                        inner,
                        format!(
                            "`{}` is no harvested slice: harvested/ holds one directory per \
                             landed slice, each holding its README.md",
                            slashed(inner)
                        ),
                        "move it out of harvested/; a landed slice's whole directory is moved \
                         there, in a commit of its own",
                    ));
                } else if !entity::is_entry_id(&slice) {
                    // Reported here, in phase 2, since a frozen file raises no finding of its
                    // own once the run reaches the entity table.
                    out.push(ModelFinding::in_file(
                        "tree",
                        "plan_directory",
                        inner,
                        format!(
                            "`{slice}` cannot be an entry id of the spec register, so this \
                             harvested slice is one nothing can cite"
                        ),
                        "move it back out of harvested/, rename its directory in two or more \
                         lower-case words joined by hyphens, and move it again; the rename is a \
                         commit of its own, before the move",
                    ));
                }
            }
            continue;
        }
        if milestone && is_dir {
            if headed(inputs, path) {
                plan_directory(out, path, PlanKind::Slice, inputs);
            } else {
                out.push(ModelFinding::in_file(
                    "tree",
                    "plan_directory",
                    path,
                    format!("`{}` holds no README.md, so it is no slice", slashed(path)),
                    "create its README.md, the slice's spec, or move the directory out of the \
                     milestone",
                ));
            }
            continue;
        }
        let slice_file = milestone && !is_dir && path.extension().is_some_and(|e| e == "md");
        out.push(ModelFinding::in_file(
            "tree",
            "plan_directory",
            path,
            format!(
                "`{}` sits in the {noun} directory `{}`, which holds {holds}, and nothing else",
                slashed(path),
                slashed(dir)
            ),
            if slice_file {
                format!(
                    "a slice is a directory: move it to `{}/README.md`, and its Threads and \
                     Arguments sections into `{}/{}` beside it",
                    slashed(&path.with_extension("")),
                    slashed(&path.with_extension("")),
                    crate::manifest::DELIBERATION_FILE
                )
            } else {
                "move it out, or into the file the plans layout names for it".to_string()
            },
        ));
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
    let noun = if milestone {
        "milestone".to_string()
    } else {
        format!("{} entry", register.name)
    };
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
                None => out.push(ModelFinding::in_file(
                    "tree",
                    "directory_layout",
                    path,
                    format!("`{}` holds no README.md, so it is no {noun}", slashed(path)),
                    if milestone {
                        "create its README.md, the milestone document, or move the directory \
                         out of milestones/"
                            .to_string()
                    } else {
                        format!(
                            "create its README.md, the entry's document, or move the directory \
                             out of {listing}/"
                        )
                    },
                )),
                Some(entry) => {
                    if let Some(why) = &entry.refusal {
                        out.push(ModelFinding::in_file(
                            "tree",
                            "directory_layout",
                            path,
                            format!("the {noun} `{name}` is no anchor: its name {why}"),
                            if milestone {
                                "rename the directory; a milestone is cited \
                                 `milestone@plans@<id>` and its slices `spec@<id>@<slice>`, so \
                                 its name must not read as anything else"
                                    .to_string()
                            } else {
                                format!(
                                    "rename the directory; the entry is cited `{}@{}@<id>` and \
                                     what it carries `<kind>@<id>@<entry>`, so its name must not \
                                     read as anything else",
                                    register.name, entry.parent
                                )
                            },
                        ));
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
                            out.push(ModelFinding::in_file(
                                "tree",
                                "directory_layout",
                                inner,
                                format!("`{}` is a subdirectory of a {noun}", slashed(inner)),
                                "move its files up beside the entry's README; an entry holds \
                                 its README and the files of what it carries, ungrouped",
                            ));
                        }
                    }
                }
            }
            let config = path.join("register.toml");
            // A milestone's directory is `plan_directory`'s, which names every file it refuses.
            if !milestone && inputs.present.contains(&config) {
                out.push(ModelFinding::in_file(
                    "tree",
                    "directory_layout",
                    &config,
                    format!("a {noun} directory holds no register.toml"),
                    "delete it; what an entry carries sits beside its README, ungrouped",
                ));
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
        out.push(ModelFinding::in_file(
            "tree",
            "directory_layout",
            path,
            format!(
                "`{}` sits in {listing}/, which holds its README.md, its index.md and one \
                 directory per {noun}",
                slashed(path)
            ),
            if milestone {
                "a milestone is a directory holding its README.md; move a single-file plan into \
                 a directory of specs/, and anything else out"
            } else {
                "an entry is a directory holding its README.md; move anything else out"
            },
        ));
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
        (false, false) => out.push(ModelFinding::in_file(
            "tree",
            "heading_home",
            &home.file,
            format!(
                "the anchor `{}` carries no {} home",
                anchor.name, register.name
            ),
            format!(
                "create `{}`, or `{}/` with a README.md; a heading register keeps its entries \
                 in exactly one of the two",
                slashed(&home.file),
                slashed(&home.dir)
            ),
        )),
        (true, true) => out.push(ModelFinding::in_file(
            "tree",
            "heading_home",
            &home.dir,
            format!(
                "the anchor `{}` carries both `{}` and `{}`",
                anchor.name,
                slashed(&home.file),
                slashed(&home.dir)
            ),
            "keep exactly one home; with two, an entry lands in either and the reader who \
             finds the other acts on half the register",
        )),
        (false, true) => {
            // Without a head nothing can list the subdocuments, so the per-subdocument
            // findings would bury the one repair that fixes them all. A directory wearing
            // the README's name is no head either: the walk never reads a directory.
            if !inputs.present.contains(&home.readme) {
                out.push(ModelFinding::in_file(
                    "tree",
                    "heading_home",
                    &home.readme,
                    format!(
                        "the {} directory `{}` has no README.md",
                        register.name,
                        slashed(&home.dir)
                    ),
                    "create it; the README is the directory home's head — an introduction, \
                     and a bullet list of markdown links naming every subdocument",
                ));
            } else if inputs.directories.contains(&home.readme) {
                // The file cannot be created while the directory holds its name.
                out.push(ModelFinding::in_file(
                    "tree",
                    "heading_home",
                    &home.readme,
                    format!(
                        "the {} directory `{}` has no README.md: `{}` is a directory",
                        register.name,
                        slashed(&home.dir),
                        slashed(&home.readme)
                    ),
                    "move the directory aside and create the file; the README is the directory \
                     home's head — an introduction, and a bullet list of markdown links naming \
                     every subdocument",
                ));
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
        out.push(ModelFinding::in_file(
            "tree",
            "file_home",
            &home.file,
            format!(
                "`{}` is the retired file shape of the {} register",
                slashed(&home.file),
                register.name
            ),
            format!(
                "split it into `{}/`, one file per entry, with a README.md and an index.md",
                slashed(&home.dir)
            ),
        ));
    }
    if !inputs.directories.contains(&home.dir) {
        out.push(ModelFinding::in_file(
            "tree",
            "file_home",
            &home.dir,
            format!(
                "the anchor `{}` carries no {} directory",
                anchor.name, register.name
            ),
            "create it with a README.md and an index.md; a file register keeps one file per \
             entry, and the README is what keeps the directory in git",
        ));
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
        .map(|p| ("[walk] skip-dirs", p))
        .or_else(|| covers(&walk.exclude).map(|p| ("[walk] exclude", p)))
        .or_else(|| covers(&walk.skip_files).map(|p| ("[walk] skip-files", p)));
    if let Some((list, path)) = hit {
        out.push(ModelFinding::in_file(
            "tree",
            "outside_the_walk",
            MANIFEST_NAME,
            format!(
                "`{}` in {list} takes the {} register of `{}` out of the walk",
                slashed(&path),
                register.name,
                anchor.name
            ),
            "delete the row, or move the register home out from under it; a home no \
             document of is walked is a register every assertion passes over in silence",
        ));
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
            out.push(ModelFinding::in_file(
                "tree",
                "citation_free",
                MANIFEST_NAME,
                format!(
                    "`{}` in [walk.citation-free] entries matches only installed files that are \
                     not markdown, which no level reads",
                    glob.as_str()
                ),
                "delete the glob, or correct it so it matches a file the walk reads or an \
                 installed markdown copy: the level reads the installed primer, skills and \
                 agents, and no saved workflow",
            ));
            continue;
        }
        let (what, files) = match level {
            Level::All => ("matches no file the walk reads", "a file the walk reads"),
            Level::Entries => (
                "matches no file the walk reads and no installed copy",
                "a file the walk reads or an installed markdown copy",
            ),
        };
        out.push(ModelFinding::in_file(
            "tree",
            "citation_free",
            MANIFEST_NAME,
            format!(
                "`{}` in [walk.citation-free] {} {what}",
                glob.as_str(),
                level.key()
            ),
            format!(
                "delete the glob, or correct it so it matches {files}; a glob that matches \
                 nothing declares nothing, and silently covers whatever is created at a matching \
                 path next. An installed copy is matched by `entries` alone"
            ),
        ));
    }
    for rel in walked {
        let at = |level: Level| {
            free.globs()
                .find(|(l, g)| *l == level && g.matches(rel))
                .map(|(_, g)| g.as_str())
        };
        if let (Some(all), Some(entries)) = (at(Level::All), at(Level::Entries)) {
            out.push(ModelFinding::in_file(
                "tree",
                "citation_free",
                rel,
                format!(
                    "the file is matched by `{all}` in [walk.citation-free] all and by \
                     `{entries}` in [walk.citation-free] entries"
                ),
                "narrow one of the two globs so that the file is declared at one level: `all` \
                 refuses every reference, and `entries` admits what every installing project \
                 holds",
            ));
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
            out.push(ModelFinding::in_file(
                "tree",
                "declarations",
                MANIFEST_NAME,
                format!(
                    "{} names `{}`, which is a file",
                    crate::manifest::keyed_table("locations", name),
                    slashed(&decl.path)
                ),
                "a location is a directory carrying register homes; point it at one",
            ));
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
            out.push(ModelFinding::in_file(
                "tree",
                "declarations",
                MANIFEST_NAME,
                format!(
                    "`{}` is declared in {list} and does not exist",
                    slashed(path)
                ),
                "delete the row, or restore what it names; a declaration nothing checks \
                 silently covers whatever is created at that path next. What git ignores is \
                 outside the listing the walk reads and is never declared here",
            ));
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
        out.push(ModelFinding::in_file(
            "tree",
            "declarations",
            path,
            "git tracks this file and the ignore rules also cover it".to_string(),
            "untrack the file, or narrow the ignore rule that covers it; while both hold, the \
             walk reads the file and a path reference to it is asserted, which is the reverse \
             of what the ignore rule says",
        ));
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
            out.push(ModelFinding::in_file(
                "tree",
                "declarations",
                MANIFEST_NAME,
                format!(
                    "[changelog] assembled names `{}`, which another generated file takes",
                    slashed(assembled)
                ),
                "name a path no register index and no extension's generated file takes",
            ));
        }
    }
    let regenerate = format!(
        "remove the link, from the index too where it is staged, then write the generated file \
         in its place: `{command} index` writes it into the working tree, and \
         `{command} index --staged` into the index",
        command = manifest.command()
    );
    for entry in inputs.links {
        // Printed as git lists it: a link's name can be one the walk refuses.
        let name = entry.rel.to_string_lossy();
        let (what, action) = match entry.kind {
            EntryKind::Symlink if generated.contains(&entry.rel) => (
                format!("`{name}` is a symlink where a generated file belongs"),
                regenerate.as_str(),
            ),
            EntryKind::Symlink => (
                format!("`{name}` is a symlink, and the walk reads no document through one"),
                "replace it with the file it points at, or with a reference to that file; a \
                 checkout without symlinks holds the target's path as text here, so two readers \
                 of this tree would judge two documents. Name it in [walk] skip-files to keep it",
            ),
            EntryKind::Gitlink => (
                format!("`{name}` is a submodule, and the walk reads nothing under it"),
                "name it in [walk] exclude to declare the silence; the tool models no \
                 submodule, and the checker's open issues hold the question",
            ),
            EntryKind::File => continue,
        };
        out.push(ModelFinding::of_a_listed_name(
            "tree",
            "declarations",
            &entry.rel,
            what,
            action,
        ));
    }

    // **A file outside the walk that could not be read is a finding naming it.** An extension
    // may assert that no unwalked file says something, and a file it cannot read is one it
    // cannot judge; the run stops here rather than pass it over.
    for (path, read) in inputs.outside {
        use crate::survey::Outside;
        let (what, action) = match read {
            Outside::Text(_) | Outside::Binary => continue,
            Outside::Missing => (
                "git lists this file and the working tree does not hold it".to_string(),
                "stage the deletion, or restore the file",
            ),
            Outside::Directory => (
                "git lists this path and the working tree holds a directory there: a repository \
                 nested in this one, whose files no check reads, or a tracked file replaced by a \
                 directory"
                    .to_string(),
                "for a nested repository, name it in an ignore rule or in [walk] skip-dirs to \
                 declare the silence; for a replaced file, stage the change or restore the file",
            ),
            Outside::Unreadable(why) => (
                format!(
                    "this file is outside the walk and could not be read, so no check judged \
                     what it says: {why}"
                ),
                // Two causes, two repairs, per `principle@finding-names-the-repair`: the
                // working tree refuses the file, as a permission does, or, in a snapshot, git's
                // object store lacks its blob, which only git can restore. The reason says which.
                "where the working tree refuses the file, make it readable to the user running \
                 the check, or name it in [walk] skip-files to keep it unchecked; where git's \
                 object store holds no blob for it, restore the missing object, which `git fsck` \
                 names, from a remote or another clone that holds it",
            ),
        };
        out.push(ModelFinding::in_file(
            "tree",
            "declarations",
            path,
            what,
            action,
        ));
    }

    // **A name the walk refuses is a finding naming the file**, per `walk::refused`. The file
    // was read by no check, so a rule quote in it is verified by nothing, and a reference is
    // one backticked span, so nothing can point at it either.
    for path in inputs.refused {
        let why = crate::walk::refusal(path).unwrap_or_else(|| "is refused".to_string());
        out.push(ModelFinding::of_a_listed_name(
            "tree",
            "declarations",
            path,
            format!("this file's name {why}, and no check read it"),
            "rename the file; a name with a line break in it fits on no output line and in no \
             reference, and Windows creates no file under a name it forbids. Name it in [walk] \
             skip-files or in an ignore rule to keep it as it is",
        ));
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
            let what = format!(
                "`{}` is a home of the {} register in the component `{}`, which the project's \
                 root alone carries",
                slashed(&home),
                register.name,
                anchor.name
            );
            let action = if holds_entries {
                // The skill that moves an entry is the one its register's entries are written
                // under: a goal is the owner's, a principle a decision like a head.
                let through = if register.name == crate::manifest::PRINCIPLE_REGISTER {
                    "a principle through the project's decision-recording"
                } else {
                    "a goal through the project's goal-setting"
                };
                format!(
                    "move each entry to the root's home of the register, {through}, or turn it \
                     into a design head of `{}`; then delete the home",
                    anchor.name
                )
            } else {
                "delete it; it holds no entry, and the root's home is the register's one home"
                    .to_string()
            };
            out.push(ModelFinding::in_file(
                "tree",
                "foreign_root_homes",
                &home,
                what,
                action,
            ));
        }
    }
}

#[cfg(test)]
mod plans_tests {
    use super::*;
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
        assert_eq!(found, Vec::<String>::new());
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
        let complaints: Vec<String> = manifest
            .complaints()
            .iter()
            .map(|f| f.custom().expect("a custom").what.clone())
            .collect();
        let one = |needle: &str| {
            let hits = complaints.iter().filter(|c| c.contains(needle)).count();
            assert_eq!(hits, 1, "{needle:?} in {complaints:#?}");
        };
        one("gives the anchor the reserved name `plans`");
        one("[locations.notes] carries `spec`, a plan register");
        one("[registers.spec] declares a plan register");
        one("[registers.milestone] declares a plan register");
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
        let action = &manifest.complaints()[0].custom().expect("a custom").action;
        assert!(
            action.contains("issue") && !action.contains("spec"),
            "{action}"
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
        for (added, removed, at, what) in [
            (
                vec!["docs/plans/README.md/inner.md"],
                vec!["docs/plans/README.md"],
                "docs/plans/README.md",
                "the plans directory has no README.md",
            ),
            (
                vec!["docs/plans/milestones/m-one/README.md/inner.md"],
                vec![],
                "docs/plans/milestones/m-one",
                "holds no README.md, so it is no milestone",
            ),
            (
                vec!["docs/plans/specs.md"],
                vec![],
                "docs/plans/specs.md",
                "sits in the plans directory",
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one.md",
                ],
                vec![],
                "docs/plans/milestones/m-one.md",
                "one directory per milestone",
            ),
            (
                vec!["docs/plans/specs/a-spec.md"],
                vec![],
                "docs/plans/specs/a-spec.md",
                "is a spec file, and a spec is a directory  → move it to \
                 `docs/plans/specs/a-spec/README.md`, and its Threads and Arguments sections into \
                 `docs/plans/specs/a-spec/deliberation.md`",
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/a-slice.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/a-slice.md",
                "a slice is a directory: move it to \
                 `docs/plans/milestones/m-one/a-slice/README.md`, and its Threads and Arguments \
                 sections into `docs/plans/milestones/m-one/a-slice/deliberation.md`",
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/notes.md",
                ],
                vec![],
                "docs/plans/specs/a-spec/notes.md",
                "sits in the spec directory `docs/plans/specs/a-spec`",
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/a-slice/README.md",
                    "docs/plans/milestones/m-one/a-slice/search/discussion.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/a-slice/search/discussion.md",
                "sits in a search/ directory, which holds `discussion-<n>.txt` and \
                 `design-audit-<n>.txt` alone",
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/harvested/loose.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/harvested/loose.md",
                "is no harvested slice",
            ),
            (
                vec!["docs/plans/specs/group/inner/deep/README.md"],
                vec![],
                "docs/plans/specs/group/inner",
                "groups are one level deep",
            ),
            (
                vec!["docs/plans/milestones/side-notes/README.md"],
                vec![],
                "docs/plans/milestones/side-notes",
                "is the name of a location",
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/deliberation.md",
                    "docs/plans/specs/a-spec/transcripts/1.txt",
                    "docs/plans/specs/a-spec/search/discussion-1.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec",
                "is a spec missing its head  → create `docs/plans/specs/a-spec/README.md`",
            ),
            (
                vec!["docs/plans/specs/a-group/a-spec/deliberation.md"],
                vec![],
                "docs/plans/specs/a-group/a-spec",
                "is a spec missing its head",
            ),
            (
                vec!["docs/plans/specs/a-spec/search/discussion-1.txt"],
                vec![],
                "docs/plans/specs/a-spec",
                "is a spec missing its head",
            ),
            (
                vec!["docs/plans/specs/a-spec/transcripts/1.txt"],
                vec![],
                "docs/plans/specs/a-spec",
                "is a spec missing its head",
            ),
            (
                vec!["docs/plans/specs/a-group/a-spec/transcripts/1.txt"],
                vec![],
                "docs/plans/specs/a-group/a-spec",
                "is a spec missing its head",
            ),
            (
                vec![
                    "docs/plans/specs/a-group/b-spec/README.md",
                    "docs/plans/specs/a-group/deliberation.md",
                ],
                vec![],
                "docs/plans/specs/a-group/deliberation.md",
                "sits in a group of specs/, which holds one directory per spec",
            ),
            (
                vec!["docs/plans/specs/a-spec/README.md/x.md"],
                vec![],
                "docs/plans/specs/a-spec",
                "is a spec missing its head",
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/a-slice/README.md/x.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/a-slice",
                "holds no README.md, so it is no slice",
            ),
            (
                vec!["docs/plans/specs/a-group/b-spec.md"],
                vec![],
                "docs/plans/specs/a-group/b-spec.md",
                "is a spec file, and a spec is a directory  → move it to \
                 `docs/plans/specs/a-group/b-spec/README.md`",
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/index.md",
                ],
                vec![],
                "docs/plans/specs/a-spec/index.md",
                "sits in the spec directory `docs/plans/specs/a-spec`",
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/a-slice/README.md",
                    "docs/plans/milestones/m-one/a-slice/index.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/a-slice/index.md",
                "sits in the slice directory",
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/harvested/b-slice/README.md",
                ],
                vec![],
                "docs/plans/specs/a-spec/harvested",
                "sits in the spec directory `docs/plans/specs/a-spec`",
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/harvested/b-slice/notes.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/harvested/b-slice",
                "is no harvested slice",
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/harvested/A-Landed/README.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/harvested/A-Landed",
                "`A-Landed` cannot be an entry id of the spec register",
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/search/notes.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec/search/notes.txt",
                "sits in a search/ directory",
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/transcript.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec/transcript.txt",
                "sits in the spec directory `docs/plans/specs/a-spec`, which holds its README.md, \
                 its deliberation.md, its search/ and its transcripts/",
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/search/discussion.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec/search/discussion.txt",
                "sits in a search/ directory",
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/search/design-audit.txt",
                ],
                vec![],
                "docs/plans/milestones/m-one/search/design-audit.txt",
                "sits in a search/ directory",
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/search/discussion-x.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec/search/discussion-x.txt",
                "sits in a search/ directory",
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/transcripts/0.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec/transcripts/0.txt",
                "sits in a transcripts/ directory, which holds `<n>.txt` alone, <n> a number \
                 from 1  → move it out, or name it by the number of its discussion",
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/transcripts/a.txt",
                ],
                vec![],
                "docs/plans/specs/a-spec/transcripts/a.txt",
                "sits in a transcripts/ directory",
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/a-slice/README.md",
                    "docs/plans/milestones/m-one/a-slice/transcripts/discussion-1.txt",
                ],
                vec![],
                "docs/plans/milestones/m-one/a-slice/transcripts/discussion-1.txt",
                "sits in a transcripts/ directory",
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/transcripts/sub/1.txt",
                ],
                vec![],
                "docs/plans/milestones/m-one/transcripts/sub",
                "sits in a transcripts/ directory",
            ),
            (
                vec![
                    "docs/plans/specs/a-spec/README.md",
                    "docs/plans/specs/a-spec/transcripts/1.txt/notes.md",
                ],
                vec![],
                "docs/plans/specs/a-spec/transcripts/1.txt",
                "sits in a transcripts/ directory",
            ),
            (
                vec!["docs/plans/milestones/plans/README.md"],
                vec![],
                "docs/plans/milestones/plans",
                "is not two or more lower-case words",
            ),
            (
                vec!["docs/plans/milestones/index/README.md"],
                vec![],
                "docs/plans/milestones/index",
                "is not two or more lower-case words",
            ),
            (
                vec![
                    "docs/plans/milestones/m-one/README.md",
                    "docs/plans/milestones/m-one/sub/a-slice.md",
                ],
                vec![],
                "docs/plans/milestones/m-one/sub",
                "holds no README.md, so it is no slice",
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
                "sits in the milestone directory",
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
            assert_eq!(found.len(), 1, "{added:?}: {found:#?}");
            assert!(
                found[0].starts_with(at) && found[0].contains(what),
                "{added:?}: {found:#?}"
            );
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
            assert!(
                found
                    .iter()
                    .any(|f| f.contains(&format!("the spec `{name}`'s name is the name of a kind"))),
                "{name}: {found:#?}"
            );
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
        let found: Vec<String> = tree_findings(&manifest, &present)
            .into_iter()
            .filter(|f| f.contains("out of the walk"))
            .collect();
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].contains("the spec register of `m-one`"),
            "{found:#?}"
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
        let complaints: Vec<&str> = manifest
            .complaints()
            .iter()
            .map(|f| f.custom().expect("a custom").what.as_str())
            .collect();
        assert_eq!(complaints.len(), 1, "{complaints:#?}");
        assert!(
            complaints[0].contains("[registers.proposal]")
                || complaints[0].contains("proposal register")
        );
        assert!(manifest.plans());
        assert!(manifest.registers().by_name("proposal").is_none());
    }

    /// The findings of phase 2 alone, over a listing.
    fn tree_findings(manifest: &Manifest, present: &[String]) -> Vec<String> {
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
        check(&Model::from_documents(Vec::new()), manifest, &inputs)
            .iter()
            .map(|f| {
                format!(
                    "{}  {}  → {}",
                    f.location(),
                    f.custom().expect("a custom").what,
                    f.custom().expect("a custom").action
                )
            })
            .collect()
    }

    /// The phase-2 findings over a listing whose walked documents and installed copies are
    /// named, each empty, under a manifest declaring `[walk.citation-free]` with `table`.
    fn citation_free_findings(table: &str, walked: &[&str], installed: &[&str]) -> Vec<String> {
        citation_free_over(table, walked, installed, &[])
    }

    /// The same, the listing also holding `listed`, files git lists that the model holds no
    /// document of, as an installed copy that is not text or that the working tree lacks.
    fn citation_free_over(
        table: &str,
        walked: &[&str],
        installed: &[&str],
        listed: &[&str],
    ) -> Vec<String> {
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
        check(&model, &manifest, &inputs)
            .iter()
            .map(|f| {
                format!(
                    "{}  {}  → {}",
                    f.location(),
                    f.custom().expect("a custom").what,
                    f.custom().expect("a custom").action
                )
            })
            .collect()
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
        assert_eq!(found.len(), 2, "{found:#?}");
        assert!(
            found[0].contains("`.claude/skills/*/SKILL.md` in [walk.citation-free] all matches no file the walk reads"),
            "{found:#?}"
        );
        assert!(
            found[1].contains("`nowhere/*.md` in [walk.citation-free] entries matches no file the walk reads and no installed copy"),
            "{found:#?}"
        );
        assert!(
            found.iter().all(|f| f.starts_with(MANIFEST_NAME)),
            "{found:#?}"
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
            vec![format!(
                "{MANIFEST_NAME}  `.claude/workflows/knowledge-architect-*.js` in \
                 [walk.citation-free] entries matches only installed files that are not markdown, \
                 which no level reads  → delete the glob, or correct it so it matches a file the \
                 walk reads or an installed markdown copy: the level reads the installed primer, \
                 skills and agents, and no saved workflow"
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
            vec![
                "docs/both.md  the file is matched by `docs/b*.md` in [walk.citation-free] all and \
                 by `docs/both.md` in [walk.citation-free] entries  → narrow one of the two \
                 globs so that the file is declared at one level: `all` refuses every \
                 reference, and `entries` admits what every installing project holds"
                    .to_string()
            ]
        );
    }

    /// The claim: a missing plans directory, plans README or plans home is one phase-2
    /// finding each, at the path it belongs at, and a missing plans directory is one finding
    /// rather than one per part. Mutation checked: the README requirement skipped.
    #[test]
    fn each_missing_part_of_the_plans_layout_is_one_phase_two_finding() {
        let manifest = declaring("");
        for (gone, at, what) in [
            (
                "docs/plans",
                "docs/plans",
                "the plans directory `docs/plans` does not exist",
            ),
            (
                "docs/plans/README.md",
                "docs/plans/README.md",
                "the plans directory has no README.md",
            ),
            (
                "docs/plans/specs",
                "docs/plans/specs",
                "the anchor `plans` carries no spec directory",
            ),
            (
                "docs/plans/milestones",
                "docs/plans/milestones",
                "the anchor `plans` carries no milestone directory",
            ),
        ] {
            let mut present = all_of("");
            present.retain(|p| p != gone && !p.starts_with(&format!("{gone}/")));
            let found = tree_findings(&manifest, &present);
            assert_eq!(found.len(), 1, "{gone}: {found:#?}");
            assert!(
                found[0].starts_with(at) && found[0].contains(what),
                "{gone}: {found:#?}"
            );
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
        assert_eq!(found.len(), 4, "{found:#?}");
        for (finding, (head, why)) in found.iter().zip([
            ("docs/a\\nb.md  ", "holds a line break"),
            ("docs/c\\rd.md  ", "holds a line break"),
            ("docs/e:f.md  ", "holds `:`, which Windows forbids"),
            // Never respelled, as a path the checker joined is on Windows: the name would be another
            // file's.
            ("docs/g\\h.md  ", "holds `\\`, which Windows forbids"),
        ]) {
            assert!(
                finding.custom().expect("a custom").what.contains(why),
                "{found:#?}"
            );
            assert_eq!(finding.to_string().lines().count(), 2, "{finding}");
            assert!(finding.to_string().starts_with(head), "{finding}");
        }
    }

    /// The claim: a document whose parse cannot be trusted is reported with the repair its own
    /// cause carries, a file outside the walk whose bytes cannot be had names the repair of
    /// each of its two causes, and neither statement holds a repair. Mutations: the trouble's
    /// action replaced by one text for every cause; the outside arm's second case dropped.
    #[test]
    fn an_unread_file_is_told_the_repair_of_its_cause() {
        let manifest = declaring("");
        let present: HashSet<PathBuf> = all_of("").iter().map(PathBuf::from).collect();
        let directories = crate::phases::testing::implied_directories(&present);
        let mut model = Model::from_documents(Vec::new());
        model.push_unreadable(
            PathBuf::from("docs/a.md"),
            "the statement".to_string(),
            "the repair".to_string(),
        );
        model.push_not_utf8(PathBuf::from("docs/b.md"));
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
        let found = check(&model, &manifest, &inputs);
        let at = |rel: &str| {
            found
                .iter()
                .find(|f| f.path().expect("a path") == std::path::Path::new(rel))
                .unwrap_or_else(|| panic!("no finding at {rel}: {found:#?}"))
        };
        assert_eq!(
            at("docs/a.md").custom().expect("a custom").what,
            "the statement"
        );
        assert_eq!(
            at("docs/a.md").custom().expect("a custom").action,
            "the repair"
        );
        assert_eq!(
            at("docs/b.md").custom().expect("a custom").what,
            "this file's bytes are not UTF-8, so no check reads it"
        );
        assert!(
            at("docs/b.md")
                .custom()
                .expect("a custom")
                .action
                .starts_with("re-encode it as UTF-8"),
            "{found:#?}"
        );
        let outside = at("notes/c.txt");
        assert!(
            outside
                .custom()
                .expect("a custom")
                .what
                .ends_with(": git's reason"),
            "{outside:#?}"
        );
        assert!(
            outside
                .custom()
                .expect("a custom")
                .action
                .contains("make it readable to the user running the check")
                && outside
                    .custom()
                    .expect("a custom")
                    .action
                    .contains("restore the missing object"),
            "{outside:#?}"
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
        let found = check(&Model::from_documents(Vec::new()), &manifest, &inputs);
        let at = |rel: &str| {
            let hits: Vec<_> = found
                .iter()
                .filter(|f| f.path().expect("a path") == Path::new(rel))
                .collect();
            assert_eq!(hits.len(), 1, "{rel}: {found:#?}");
            hits[0].clone()
        };
        let generated = at("docs/open-issues/index.md");
        assert_eq!(
            generated.custom().expect("a custom").what,
            "`docs/open-issues/index.md` is a symlink where a generated file belongs"
        );
        assert!(
            generated
                .custom()
                .expect("a custom")
                .action
                .starts_with("remove the link")
                && generated
                    .custom()
                    .expect("a custom")
                    .action
                    .contains(" index` writes it into the working tree")
                && generated
                    .custom()
                    .expect("a custom")
                    .action
                    .contains(" index --staged` into the index"),
            "{generated:#?}"
        );
        let other = at("docs/notes.md");
        assert!(
            other
                .custom()
                .expect("a custom")
                .action
                .starts_with("replace it with the file it points at"),
            "{other:#?}"
        );
    }

    /// The tree findings at one path, as `what  → action`.
    fn findings_at(manifest: &Manifest, present: &[String], at: &str) -> Vec<String> {
        tree_findings(manifest, present)
            .into_iter()
            .filter_map(|f| f.strip_prefix(&format!("{at}  ")).map(str::to_string))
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
        for (present, at, finding) in [
            (
                {
                    let mut p = all_of("");
                    p.retain(|p| p != "docs/plans/README.md");
                    p
                },
                "docs/plans/README.md",
                "the plans directory has no README.md  → create it; it says what the plans \
                 directory holds, and keeps it in git while no plan document is open",
            ),
            (
                {
                    let mut p = all_of("");
                    p.push("docs/plans/README.md/inner.md".to_string());
                    p
                },
                "docs/plans/README.md",
                "the plans directory has no README.md: `docs/plans/README.md` is a directory  \
                 → move the directory aside and create the file; it says what the plans \
                 directory holds",
            ),
            (
                goals_as_dir(&[]),
                "docs/goals/README.md",
                "the goal directory `docs/goals` has no README.md  → create it; the README is \
                 the directory home's head — an introduction, and a bullet list of markdown \
                 links naming every subdocument",
            ),
            (
                goals_as_dir(&["docs/goals/README.md", "docs/goals/README.md/inner.md"]),
                "docs/goals/README.md",
                "the goal directory `docs/goals` has no README.md: `docs/goals/README.md` is a \
                 directory  → move the directory aside and create the file; the README is the \
                 directory home's head — an introduction, and a bullet list of markdown links \
                 naming every subdocument",
            ),
        ] {
            assert_eq!(findings_at(&manifest, &present, at), [finding], "{at}");
        }
    }

    /// The claim: a root CLAUDE.md kept out of the walk names the repair of each cause that holds,
    /// a walk row's removal and a change to the generating extension's table, and the waiver of a
    /// project that runs no agent under `claude`. Mutation checked: the extension's repair pushed
    /// for a walk row too.
    #[test]
    fn a_root_claude_md_outside_the_walk_names_the_repair_of_its_cause() {
        let waiver = "; or, where the project runs no agent under the `claude` harness, declare \
                      `harness = []` in [agents]";
        let what = "the root CLAUDE.md is outside the walk, so the model lacks what it defines \
                    and its import of the installed primer cannot be read";
        let row = "remove the row of [walk] that keeps it out";
        let extension = "change the table of the extension that generates it, so that it \
                         generates another file";
        let generating = |mut manifest: Manifest| {
            manifest.record_extensions(Vec::new(), Vec::new(), vec![PathBuf::from("CLAUDE.md")]);
            manifest
        };
        for (manifest, repair) in [
            (
                declaring_full("", "", "[]", "[\"CLAUDE.md\"]", "[]", "[]"),
                row.to_string(),
            ),
            (generating(declaring("")), extension.to_string()),
            (
                generating(declaring_full("", "", "[]", "[\"CLAUDE.md\"]", "[]", "[]")),
                format!("{row}, and {extension}"),
            ),
        ] {
            assert_eq!(
                findings_at(&manifest, &all_of(""), "CLAUDE.md"),
                [format!("{what}  → {repair}{waiver}")],
            );
        }
    }

    /// The claim: a heading markdown reads and the checker does not names the repair for a line
    /// meant as a heading and for a line of `-` or `=` meant as none. A regression guard on the
    /// text: no logic chooses between the two.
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
        let found: Vec<String> = check(&model, &manifest, &inputs)
            .iter()
            .map(|f| {
                format!(
                    "{}  {}  → {}",
                    f.location(),
                    f.custom().expect("a custom").what,
                    f.custom().expect("a custom").action
                )
            })
            .collect();
        assert_eq!(
            found,
            ["notes.md:3  markdown reads a heading here that the checker does not read  → write \
              it as a line that opens with `#` marks and holds text, with no list or block-quote \
              marker before them; where a line of `-` or `=` under it is meant as no heading, put \
              a blank line above that line"]
        );
    }

    /// The phase-2 findings over a project whose Component `part` holds, beside every home it
    /// owes, `home` with `text`.
    fn foreign_home_findings(home: &str, text: &str) -> Vec<String> {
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
        check(&model, &manifest, &inputs)
            .iter()
            .map(|f| {
                format!(
                    "{}  {}  → {}",
                    f.location(),
                    f.custom().expect("a custom").what,
                    f.custom().expect("a custom").action
                )
            })
            .collect()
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
        let moved =
            |register: &str, through: &str| {
                format!(
                "`part/docs/{register}.md` is a home of the {} register in the component `part`, \
                 which the project's root alone carries  → move each entry to the root's home of \
                 the register, {through}, or turn it into a design head of `part`; then delete the \
                 home",
                if register == "goals" { "goal" } else { "principle" }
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
            let found = foreign_home_findings(&home, text);
            assert_eq!(
                found,
                [format!("{home}  {}", moved(register, through))],
                "{text}"
            );
        }
        let found = foreign_home_findings(
            "part/docs/principles.md",
            "# Principles\n\n## No slug here\n\nIt.\n",
        );
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].ends_with(
                "→ delete it; it holds no entry, and the root's home is the register's one home"
            ),
            "{found:#?}"
        );
    }
}
