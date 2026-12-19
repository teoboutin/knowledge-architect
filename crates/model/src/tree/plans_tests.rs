use super::*;
use crate::citation_free::Level;
use crate::entity::EntryRefusal;
use crate::finding::RenderContext;
use crate::manifest::{ITEM_REGISTER, PLAN_REGISTER};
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
        "assumptions.md",
        "tripwires.md",
        "rejected.md",
    ] {
        out.push(at(&format!("docs/{name}")));
    }
    out.push(at("docs/open-issues"));
    out.push(at("docs/open-issues/README.md"));
    out.push(at("docs/open-issues/index.md"));
    // The plans directory with its README and its generated index, and no plan.
    if dir.is_empty() {
        for name in ["docs/plans", "docs/plans/README.md", "docs/plans/index.md"] {
            out.push(name.to_string());
        }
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
    Manifest::parse_legacy(Path::new("/nowhere"), &text).expect("a declaration")
}

/// The claim: the plans anchor's name is reserved, and the two plan registers are the
/// tool's to place, so a declaration of either, or a location naming one, is a phase-1
/// complaint. Mutation checked: `plans` left out of `entity::is_reserved_anchor`.
#[test]
fn the_plans_name_and_the_plan_registers_are_refused_in_a_declaration() {
    let manifest = declaring_full(
        "",
        "[locations.plans]\npath = \"x\"\nregisters = []\n\n\
             [locations.notes]\npath = \"notes\"\nregisters = [\"plan\", \"issue\"]\n\n\
             [registers.plan]\nscope = \"opt-in\"\n\n\
             [registers.item]\n\n",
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
        register: PLAN_REGISTER.to_string(),
    });
    for register in [PLAN_REGISTER, ITEM_REGISTER] {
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
        known.iter().any(|r| r == "issue") && !known.iter().any(|r| r == PLAN_REGISTER),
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
        "[locations.papers]\npath = \"docs/plans/a-plan/inner\"\nregisters = []\n\n",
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

/// The claims of the layout's odd shapes, each one finding in phase 2: a plans README that is
/// a directory; a plan whose README is a directory, and a directory of the plans directory
/// holding markdown and no README.md, each no plan; a file in the plans directory and a plan
/// written as a file beside its own directory; a plan named like a location and one whose name
/// is no id; a file of a plan that is no markdown and sits outside its material/, directly in
/// the plan, in a nested directory, a `register.toml`, and one in a directory that only starts
/// with `material`.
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
        register: PLAN_REGISTER.to_string(),
        listing: "plans".to_string(),
    };
    let in_plan = |path: &str| TreeFinding::StrayInPlan {
        path: p(path),
        plan: p("docs/plans/p-one"),
    };
    let not_anchor = |name: &str, why: EntryRefusal| TreeFinding::EntryNotAnchor {
        register: PLAN_REGISTER.to_string(),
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
            vec!["docs/plans/p-one/README.md/inner.md"],
            vec![],
            "docs/plans/p-one",
            entry_readme("docs/plans/p-one"),
        ),
        (
            vec!["docs/plans/p-one/notes.md"],
            vec![],
            "docs/plans/p-one",
            entry_readme("docs/plans/p-one"),
        ),
        (
            vec!["docs/plans/notes.txt"],
            vec![],
            "docs/plans/notes.txt",
            TreeFinding::StrayInEntries {
                path: p("docs/plans/notes.txt"),
                register: PLAN_REGISTER.to_string(),
                listing: "plans".to_string(),
            },
        ),
        (
            vec!["docs/plans/p-one/README.md", "docs/plans/p-one.md"],
            vec![],
            "docs/plans/p-one.md",
            TreeFinding::StrayInEntries {
                path: p("docs/plans/p-one.md"),
                register: PLAN_REGISTER.to_string(),
                listing: "plans".to_string(),
            },
        ),
        (
            vec!["docs/plans/side-notes/README.md"],
            vec![],
            "docs/plans/side-notes",
            not_anchor("side-notes", EntryRefusal::LocationName),
        ),
        (
            vec!["docs/plans/p-one/README.md", "docs/plans/p-one/sketch.png"],
            vec![],
            "docs/plans/p-one/sketch.png",
            in_plan("docs/plans/p-one/sketch.png"),
        ),
        (
            vec![
                "docs/plans/p-one/README.md",
                "docs/plans/p-one/notes/deep/a.md",
                "docs/plans/p-one/notes/deep/log.txt",
            ],
            vec![],
            "docs/plans/p-one/notes/deep/log.txt",
            in_plan("docs/plans/p-one/notes/deep/log.txt"),
        ),
        (
            vec![
                "docs/plans/p-one/README.md",
                "docs/plans/p-one/register.toml",
            ],
            vec![],
            "docs/plans/p-one/register.toml",
            in_plan("docs/plans/p-one/register.toml"),
        ),
        (
            vec![
                "docs/plans/p-one/README.md",
                "docs/plans/p-one/material-old/log.txt",
            ],
            vec![],
            "docs/plans/p-one/material-old/log.txt",
            in_plan("docs/plans/p-one/material-old/log.txt"),
        ),
        (
            vec!["docs/plans/plans/README.md"],
            vec![],
            "docs/plans/plans",
            not_anchor("plans", EntryRefusal::NotAnId),
        ),
        (
            vec!["docs/plans/index/README.md"],
            vec![],
            "docs/plans/index",
            not_anchor("index", EntryRefusal::NotAnId),
        ),
        (
            vec![
                "docs/plans/p-one/README.md",
                "docs/plans/p-one/index.md",
                "docs/plans/p-one/design/README.md",
                "docs/plans/p-one/design/notes/deep.md",
                "docs/plans/p-one/material/survey.md",
                "docs/plans/p-one/material/diagram.png",
                "docs/plans/p-one/material/previous/old/transcripts/1.txt",
                "docs/plans/p-one/stray.txt",
            ],
            vec![],
            "docs/plans/p-one/stray.txt",
            in_plan("docs/plans/p-one/stray.txt"),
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
    // A plan whose README is a directory is no anchor, so nothing defines it.
    let present: Vec<PathBuf> = ["docs/plans/p-one/README.md/inner.md"]
        .iter()
        .map(PathBuf::from)
        .collect();
    assert!(Anchors::of(&manifest, &present).by_name("p-one").is_none());
}

/// The claim: a plan holding authored markdown at any depth and files of any kind under its
/// material/ raises no phase-2 finding, so material stays linkable and nothing asks it to be
/// markdown.
#[test]
fn a_plan_with_nested_documents_and_material_is_no_finding() {
    let manifest = declaring("");
    let mut present = all_of("");
    for path in [
        "docs/plans/worker-execution/README.md",
        "docs/plans/worker-execution/delivery.md",
        "docs/plans/worker-execution/slices/order/README.md",
        "docs/plans/worker-execution/material/survey.md",
        "docs/plans/worker-execution/material/search/discussion-1.txt",
        "docs/plans/worker-execution/material/previous/old-plan/README.md",
        "docs/plans/worker-execution/material/figure.svg",
    ] {
        for ancestor in Path::new(path).ancestors() {
            let a = ancestor.display().to_string();
            if !a.is_empty() && !present.contains(&a) {
                present.push(a);
            }
        }
    }
    let found = tree_findings(&manifest, &present);
    assert!(found.is_empty(), "{found:#?}");
}

/// The claim: a plan named after a kind is no anchor, reported by its name as any entry is,
/// per `design@model@a-placed-name-reads-as-nothing-else`; and a declared Directory entry
/// sharing a plan's name is the one refused, since the plans come first.
#[test]
fn a_plan_name_reads_as_nothing_else() {
    let manifest = declaring_full(
        "",
        "[registers.field-note]\nscope = \"opt-in\"\nshape = \"file\"\n\n\
         [registers.note]\nscope = \"opt-in\"\nshape = \"heading\"\nlevel = 3\n\n\
         [registers.subject]\nscope = \"opt-in\"\nshape = \"directory\"\ncarries = [\"note\"]\n\n\
         [locations.notes]\npath = \"notes\"\nregisters = [\"subject\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    assert_eq!(
        manifest.complaints().len(),
        0,
        "{:#?}",
        manifest.complaints()
    );
    let mut present = all_of("");
    for path in [
        "docs/plans/field-note",
        "docs/plans/field-note/README.md",
        "docs/plans/p-one",
        "docs/plans/p-one/README.md",
        "notes",
        "notes/subject",
        "notes/subject/README.md",
        "notes/subject/index.md",
        "notes/subject/p-one",
        "notes/subject/p-one/README.md",
    ] {
        present.push(path.to_string());
    }
    assert_eq!(
        findings_at(&manifest, &present, "docs/plans/field-note"),
        [TreeFinding::EntryNotAnchor {
            register: PLAN_REGISTER.to_string(),
            name: "field-note".to_string(),
            why: EntryRefusal::KindName,
            parent: "plans".to_string(),
        }]
    );
    assert_eq!(
        findings_at(&manifest, &present, "notes/subject/p-one"),
        [TreeFinding::EntryNotAnchor {
            register: "subject".to_string(),
            name: "p-one".to_string(),
            why: EntryRefusal::PlanName,
            parent: "notes".to_string(),
        }]
    );
    assert!(findings_at(&manifest, &present, "docs/plans/p-one").is_empty());
}

/// The claim: a walk row that takes a plan out of the walk is one finding, against the item
/// register the plan carries, whose home is the plan's own directory.
#[test]
fn a_plan_outside_the_walk_is_one_finding() {
    let manifest = declaring_full("", "", "[\"docs/plans/p-one\"]", "[]", "[]", "[]");
    let mut present = all_of("");
    for p in ["docs/plans/p-one", "docs/plans/p-one/README.md"] {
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
            path: PathBuf::from("docs/plans/p-one"),
            register: ITEM_REGISTER.to_string(),
            anchor: "p-one".to_string(),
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
    let manifest = Manifest::parse_legacy(Path::new("/nowhere"), &text).expect("a declaration");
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

/// The claim: a missing plans directory or plans README is one phase-2 finding each, at the
/// path it belongs at, and a missing plans directory is one finding rather than one per part.
#[test]
fn each_missing_part_of_the_plans_layout_is_one_phase_two_finding() {
    let manifest = declaring("");
    for (gone, kind) in [
        (
            "docs/plans",
            TreeFinding::NoPlansDirectory {
                path: PathBuf::from("docs/plans"),
            },
        ),
        ("docs/plans/README.md", TreeFinding::NoPlansReadme),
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
/// level-2 goal, to be deleted.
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
        (
            "assumptions",
            "# Assumptions\n\n### A premise `##premise`\n",
            "an assumption through the project's decision-recording",
        ),
        (
            "goals",
            "# Goals\n\n### A goal `##part-goal`\n\nIt.\n",
            goal,
        ),
        (
            "goals",
            "# Goals\n\n## A goal too high `##part-goal`\n\nIt.\n",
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
        let name = register.strip_suffix('s').unwrap();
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
    let prose = foreign_home_findings("part/docs/assumptions.md", "# Notes\n\nOwner prose.\n");
    assert_eq!(
        prose,
        [foreign("part/docs/assumptions.md", "assumption", false)]
    );
    assert!(prose[0]
        .1
        .texts(&RenderContext::default())
        .1
        .contains("preserve"));
    let found = foreign_home_findings(
        "part/docs/principles.md",
        "# Principles\n\n## No slug here\n\nIt.\n",
    );
    assert_eq!(
        found,
        [foreign("part/docs/principles.md", "principle", false)]
    );
}
