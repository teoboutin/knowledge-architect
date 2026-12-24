use super::*;
use crate::citation_free::Level;
use crate::finding::RenderContext;
use crate::manifest::{WORK_HEADING, WORK_REGISTER};
use crate::source::Trouble;
use crate::walk::NameRefusal;
use crate::ManifestFinding;
use std::collections::HashSet;
use std::path::PathBuf;

/// Every path a component owes, under `dir`, with the file-shaped heading homes and the design
/// map.
fn all_of(dir: &str) -> Vec<String> {
    let at = |name: &str| {
        if dir.is_empty() {
            name.to_string()
        } else {
            format!("{dir}/{name}")
        }
    };
    let mut out: Vec<String> = crate::manifest::COMPONENT_DOCUMENTS
        .iter()
        .map(|n| at(n))
        .collect();
    out.push(at("docs"));
    for name in [
        "design",
        "design/README.md",
        "goals.md",
        "tripwires.md",
        "rejected.md",
    ] {
        out.push(at(&format!("docs/{name}")));
    }
    out.push(at("docs/open-issues"));
    out.push(at("docs/open-issues/README.md"));
    out.push(at("docs/open-issues/index.md"));
    // The directory of working documents with its README and a retired index, and no document.
    if dir.is_empty() {
        for name in ["docs/work", "docs/work/README.md", "docs/work/index.md"] {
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
// per `design@model@model-facade`.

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

/// The claim: the work register is the root's to carry and its storage the tool's to fix, so a table
/// that sets it, or a location naming it, is a phase-1 complaint, and the repair for an unknown
/// register offers only what a location may name. The names `plans` and `plan`, which earlier
/// versions reserved, are the project's to use.
#[test]
fn the_work_register_is_refused_in_a_declaration_and_plans_is_an_ordinary_name() {
    let manifest = declaring_full(
        "",
        "[locations.plans]\npath = \"x\"\nregisters = [\"plan\"]\n\n\
             [locations.notes]\npath = \"notes\"\nregisters = [\"work\", \"issue\"]\n\n\
             [locations.others]\npath = \"others\"\nregisters = [\"nonesuch\"]\n\n\
             [registers.plan]\nscope = \"opt-in\"\nshape = \"file\"\n\n\
             [registers.work]\nscope = \"opt-in\"\n\n",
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
    one(ManifestFinding::LocationRootRegister {
        location: "notes".to_string(),
        register: WORK_REGISTER.to_string(),
    });
    one(ManifestFinding::BuiltInSets {
        register: WORK_REGISTER.to_string(),
        keys: vec!["scope"],
    });
    let known = complaints.iter().find_map(|c| match c {
        ManifestFinding::LocationUnknownRegister { known, .. } => Some(known.as_slice()),
        _ => None,
    });
    assert_eq!(
        known.expect("the unknown register"),
        ["design", "grounding", "issue", "plan"]
    );
    assert_eq!(complaints.len(), 3, "{complaints:#?}");
    assert_eq!(manifest.locations()["plans"].registers, ["plan"]);
    assert_eq!(manifest.locations()["notes"].registers, ["issue"]);
}

/// The claim: a declared anchor at docs/work/ or inside it is refused, since a file there would
/// belong both to it and to a working document. So is a component register that would keep its
/// entries there, or one attached to the root, while another component may use the name.
#[test]
fn nothing_else_is_declared_at_the_directory_of_working_documents() {
    let location =
        |path: &str| format!("[locations.papers]\npath = \"{path}\"\nregisters = []\n\n");
    for row in [location("docs/work"), location("docs/work/a-plan/inner")] {
        let manifest = declaring_full("", &row, "[]", "[]", "[]", "[]");
        assert!(!manifest.locations().contains_key("papers"), "{row}");
        assert_eq!(manifest.complaints().len(), 1, "{row}");
    }
    let manifest = declaring("\"docs/work\"");
    assert_eq!(manifest.components().all().len(), 1);
    let register = |keys: &str| {
        let table = format!("[registers.proposal]\nshape = \"file\"\ndir = \"work\"\n{keys}\n\n");
        declaring_full("\"part\"", &table, "[]", "[]", "[]", "[]")
    };
    let manifest = register("scope = \"component\"");
    assert_eq!(manifest.complaints().len(), 1);
    assert!(manifest.registers().by_name("proposal").is_none());
    let manifest = register("scope = \"opt-in\"\ncomponents = [\"a-project\", \"part\"]");
    assert_eq!(manifest.complaints().len(), 1);
    let attached = manifest.registers().by_name("proposal").expect("kept");
    assert_eq!(attached.components, ["part"]);
}

/// The claim: working documents still at docs/plans/ are one phase-2 finding, which stops the run
/// before their citations fail one by one, in the layout of version 0.12.0 with nothing but its two
/// empty homes as in a later one. A directory of that name that holds no such document, one a
/// location claims and one the walk skips are the project's own. The texts name the present
/// directory and both forms.
#[test]
fn working_documents_left_at_docs_plans_are_told_where_to_go() {
    let finding = |declared: &str, skip: &str, files: &[&str]| {
        let manifest = declaring_full("", declared, skip, "[]", "[]", "[]");
        assert!(
            manifest.complaints().is_empty(),
            "{:?}",
            manifest.complaints()
        );
        let mut present = all_of("");
        for ancestor in files.iter().flat_map(|f| Path::new(f).ancestors()) {
            let a = ancestor.display().to_string();
            if !a.is_empty() && !present.contains(&a) {
                present.push(a);
            }
        }
        tree_findings(&manifest, &present)
    };
    let left = [("docs/plans".to_string(), TreeFinding::FormerWorkDirectory)];
    let empty_homes = [
        "docs/plans/README.md",
        "docs/plans/specs/README.md",
        "docs/plans/specs/index.md",
        "docs/plans/milestones/README.md",
    ];
    assert_eq!(finding("", "[]", &empty_homes), left);
    let one = ["docs/plans/a-plan/README.md"];
    assert_eq!(finding("", "[]", &one), left);
    assert_eq!(finding("", "[]", &["docs/plans/ground-floor.md"]), []);
    assert_eq!(finding("", "[\"docs/plans\"]", &one), []);
    let location = "[locations.floors]\npath = \"docs/plans\"\nregisters = [\"issue\"]\n\n";
    assert_eq!(finding(location, "[]", &one), []);
    let (what, action) = TreeFinding::FormerWorkDirectory.texts(&RenderContext::default());
    assert!(
        what.contains("`docs/plans/`") && what.contains("`docs/work/`"),
        "{what}"
    );
    for form in ["`work@<id>`", "`register@work`"] {
        assert!(action.contains(form), "{action}");
    }
}

/// The claims of the layout's odd shapes, each one finding in phase 2: a file at docs/work; an
/// introduction that is a directory; a working document whose README is a directory, and a directory
/// holding markdown and no README.md, each no document; a file in docs/work/ and a document
/// written as a file beside its own directory; one whose name is no id; a file of a document that is
/// no markdown and sits outside its material/, directly in it, in a nested directory, a
/// `register.toml`, and one in a directory that only starts with `material`.
#[test]
fn each_odd_shape_of_docs_work_is_one_phase_two_finding() {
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
    let entry_readme = |path: &str| TreeFinding::NoEntryReadme { path: p(path) };
    let in_document = |path: &str| TreeFinding::StrayInDocument {
        path: p(path),
        document: p("docs/work/p-one"),
    };
    let unspellable = |name: &str| TreeFinding::UnspellableDocument {
        name: name.to_string(),
    };
    for (added, removed, at, kind) in [
        (
            vec!["docs/work/README.md/inner.md"],
            vec!["docs/work/README.md"],
            "docs/work/README.md",
            TreeFinding::WorkReadmeIsDirectory,
        ),
        (
            vec!["docs/work/p-one/README.md/inner.md"],
            vec![],
            "docs/work/p-one",
            entry_readme("docs/work/p-one"),
        ),
        (
            vec!["docs/work/p-one/notes.md"],
            vec![],
            "docs/work/p-one",
            entry_readme("docs/work/p-one"),
        ),
        (
            vec!["docs/work/notes.txt"],
            vec![],
            "docs/work/notes.txt",
            TreeFinding::StrayInEntries {
                path: p("docs/work/notes.txt"),
            },
        ),
        (
            vec!["docs/work/p-one/README.md", "docs/work/p-one.md"],
            vec![],
            "docs/work/p-one.md",
            TreeFinding::StrayInEntries {
                path: p("docs/work/p-one.md"),
            },
        ),
        // Each holds several plans, so renaming it would make them one.
        (
            vec![
                "docs/work/specs/README.md",
                "docs/work/specs/s-one/README.md",
            ],
            vec![],
            "docs/work/specs",
            TreeFinding::RetiredPlanHome {
                path: p("docs/work/specs"),
            },
        ),
        (
            vec!["docs/work/milestones/m-one/README.md"],
            vec![],
            "docs/work/milestones",
            TreeFinding::RetiredPlanHome {
                path: p("docs/work/milestones"),
            },
        ),
        (
            vec!["docs/work/p-one/README.md", "docs/work/p-one/sketch.png"],
            vec![],
            "docs/work/p-one/sketch.png",
            in_document("docs/work/p-one/sketch.png"),
        ),
        (
            vec![
                "docs/work/p-one/README.md",
                "docs/work/p-one/notes/deep/a.md",
                "docs/work/p-one/notes/deep/log.txt",
            ],
            vec![],
            "docs/work/p-one/notes/deep/log.txt",
            in_document("docs/work/p-one/notes/deep/log.txt"),
        ),
        (
            vec!["docs/work/p-one/README.md", "docs/work/p-one/register.toml"],
            vec![],
            "docs/work/p-one/register.toml",
            in_document("docs/work/p-one/register.toml"),
        ),
        (
            vec![
                "docs/work/p-one/README.md",
                "docs/work/p-one/material-old/log.txt",
            ],
            vec![],
            "docs/work/p-one/material-old/log.txt",
            in_document("docs/work/p-one/material-old/log.txt"),
        ),
        (
            vec!["docs/work/plans/README.md"],
            vec![],
            "docs/work/plans",
            unspellable("plans"),
        ),
        (
            vec!["docs/work/index/README.md"],
            vec![],
            "docs/work/index",
            unspellable("index"),
        ),
        (
            vec![
                "docs/work/p-one/README.md",
                "docs/work/p-one/index.md",
                "docs/work/p-one/design/README.md",
                "docs/work/p-one/design/notes/deep.md",
                "docs/work/p-one/material/survey.md",
                "docs/work/p-one/material/diagram.png",
                "docs/work/p-one/material/previous/old/transcripts/1.txt",
                "docs/work/p-one/stray.txt",
            ],
            vec![],
            "docs/work/p-one/stray.txt",
            in_document("docs/work/p-one/stray.txt"),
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
    // A document whose README is a directory is no anchor, so nothing defines it.
    let present: Vec<PathBuf> = ["docs/work/p-one/README.md/inner.md"]
        .iter()
        .map(PathBuf::from)
        .collect();
    assert!(Anchors::of(&manifest, &present).by_name("p-one").is_none());
}

/// The claim: a working document holding authored markdown at any depth and files of any kind under
/// its material/ raises no phase-2 finding, so material stays linkable and nothing asks it to be
/// markdown.
#[test]
fn a_plan_with_nested_documents_and_material_is_no_finding() {
    let manifest = declaring("");
    let mut present = all_of("");
    for path in [
        "docs/work/worker-execution/README.md",
        "docs/work/worker-execution/delivery.md",
        "docs/work/worker-execution/slices/order/README.md",
        "docs/work/worker-execution/material/survey.md",
        "docs/work/worker-execution/material/search/discussion-1.txt",
        "docs/work/worker-execution/material/previous/old-plan/README.md",
        "docs/work/worker-execution/material/figure.svg",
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

/// The claim: a working document may share the name of a component, a location or a kind, per
/// `design@model@anchor-names-unique`. Its own forms reach it, and a citation naming that word as an
/// anchor still reaches the component.
#[test]
fn a_working_document_may_share_a_component_s_name() {
    let manifest = declaring_full(
        "\"parts/cost-model\"",
        "[registers.field-note]\nscope = \"opt-in\"\nshape = \"file\"\n\n\
         [locations.side-notes]\npath = \"notes\"\nregisters = [\"field-note\"]\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    assert!(manifest.complaints().is_empty());
    let mut present = all_of("");
    present.extend(all_of("parts/cost-model"));
    present.retain(|p| p != "parts/cost-model/docs/goals.md");
    present.extend(
        [
            "parts",
            "parts/cost-model",
            "notes",
            "notes/field-note",
            "notes/field-note/a-note.md",
        ]
        .map(String::from),
    );
    for name in ["cost-model", "side-notes", "field-note"] {
        present.push(format!("docs/work/{name}"));
        present.push(format!("docs/work/{name}/README.md"));
    }
    assert_eq!(tree_findings(&manifest, &present), []);

    let paths: Vec<PathBuf> = present.iter().map(PathBuf::from).collect();
    let anchors = Anchors::of(&manifest, &paths);
    let model = Model::from_documents(vec![
        (
            "docs/work/cost-model/README.md".into(),
            "# Cost model\n\n## Next step `##next-step`\n".to_string(),
        ),
        (
            "docs/work/field-note/README.md".into(),
            "# Field notes\n".to_string(),
        ),
    ]);
    let entities = crate::entity::Entities::build(&model, &anchors);
    let from = Path::new("docs/work/field-note/README.md");
    for span in [
        "work@cost-model",
        "work@cost-model@next-step",
        "work@field-note",
    ] {
        let crate::entity::Candidate::Reference { kind, anchor, id } =
            crate::entity::candidate(span, &anchors)
        else {
            panic!("{span} is no reference");
        };
        let outcome = crate::resolver::table(&kind, anchor, id, from, &anchors, &entities);
        assert!(outcome.is_ok(), "{span}: {outcome:?}");
    }
    let component = anchors.by_name("cost-model").expect("an anchor");
    assert_eq!(component.path, Path::new("parts/cost-model"));
}

/// The claim: a walk row that takes a working document out of the walk is one finding, naming it.
#[test]
fn a_working_document_outside_the_walk_is_one_finding() {
    let manifest = declaring_full("", "", "[\"docs/work/p-one\"]", "[]", "[]", "[]");
    let mut present = all_of("");
    for p in ["docs/work/p-one", "docs/work/p-one/README.md"] {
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
            path: PathBuf::from("docs/work/p-one"),
            register: WORK_HEADING.to_string(),
            anchor: "p-one".to_string(),
        }]
    );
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

#[test]
fn empty_registers_need_no_placeholder_but_a_file_blocks_the_first_entry() {
    let manifest = declaring("");
    for root in ["docs/work", "docs/open-issues"] {
        let mut present = all_of("");
        present.retain(|p| p != root && !p.starts_with(&format!("{root}/")));
        assert!(tree_findings(&manifest, &present).is_empty());
        present.push(root.to_string());
        let found = tree_findings(&manifest, &present);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, root);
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

/// The claim: a symlink at a generated path, an extension output, is told to remove the link
/// and write the generated file in its place, naming the command of each tree, while a symlink
/// at any other path keeps the repair of a document read through a link. Mutation checked, and
/// caught: the guard of the generated arm in `check` made `if false && generated.contains(..)`.
#[test]
fn a_symlink_at_a_generated_path_is_told_to_make_way_for_the_generated_file() {
    let mut manifest = declaring("");
    manifest.record_extensions(
        Vec::new(),
        Vec::new(),
        vec![PathBuf::from("docs/extension.md")],
    );
    let present: HashSet<PathBuf> = all_of("").iter().map(PathBuf::from).collect();
    let directories = crate::phases::testing::implied_directories(&present);
    let links = [
        crate::git::Entry {
            rel: PathBuf::from("docs/extension.md"),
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
                "docs/extension.md".to_string(),
                TreeFinding::GeneratedSymlink {
                    path: PathBuf::from("docs/extension.md"),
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
/// repair, for the README of docs/work/ and a heading register's directory home alike.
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
                p.push("docs/work/README.md/inner.md".to_string());
                p
            },
            "docs/work/README.md",
            TreeFinding::WorkReadmeIsDirectory,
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
    let mut present = all_of("");
    present.push("CLAUDE.md".into());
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
            findings_at(&manifest, &present, "CLAUDE.md"),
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
        "part/docs/design",
        "part/docs/design/README.md",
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

/// The claim: a home, in a Component other than the root, of the goal register, which the root
/// alone carries, is refused with the repair of its case: one holding a slugged heading, at the
/// register's level or at another, has each entry moved through the goal-setting activity; one
/// holding none is inspected before removal. Mutation checked, caught: in `foreign_root_homes`,
/// `crate::scan::SlugSite::Heading(_),` made `crate::scan::SlugSite::Heading(3),`, which tells
/// the home holding a level-2 goal that it holds no entry.
#[test]
fn a_foreign_root_home_holding_a_slugged_heading_at_any_level_has_its_entries_moved() {
    let foreign = |holds_entries: bool| {
        let home = "part/docs/goals.md";
        (
            home.to_string(),
            TreeFinding::ForeignRootHome {
                home: PathBuf::from(home),
                register: "goal".to_string(),
                component: "part".to_string(),
                holds_entries,
            },
        )
    };
    for text in [
        "# Goals\n\n### A goal `##part-goal`\n\nIt.\n",
        "# Goals\n\n## A goal too high `##part-goal`\n\nIt.\n",
    ] {
        let found = foreign_home_findings("part/docs/goals.md", text);
        assert_eq!(found, [foreign(true)], "{text}");
        let (_, action) = found[0].1.texts(&RenderContext::default());
        assert_eq!(
            action,
            "move each entry to the root's home of the register, a goal through the project's \
             goal-setting, or turn it into a design head of `part`; then delete the home",
            "{text}"
        );
    }
    for text in [
        "# Notes\n\nOwner prose.\n",
        "# Goals\n\n## No slug here\n\nIt.\n",
    ] {
        let found = foreign_home_findings("part/docs/goals.md", text);
        assert_eq!(found, [foreign(false)], "{text}");
        let (_, action) = found[0].1.texts(&RenderContext::default());
        assert!(action.contains("preserve"), "{action}");
    }
}

/// The claim: the single file that held a component's design is told to become a directory,
/// beside a directory already there or alone.
#[test]
fn a_design_written_as_a_single_file_is_told_of_its_directory() {
    let manifest = declaring("");
    let retired = TreeFinding::RetiredFileHome {
        file: PathBuf::from("docs/design.md"),
        register: "design".to_string(),
        dir: PathBuf::from("docs/design"),
    };
    for keeps_directory in [true, false] {
        let mut present = all_of("");
        present.retain(|p| keeps_directory || !p.starts_with("docs/design"));
        present.push("docs/design.md".to_string());
        assert_eq!(
            tree_findings(&manifest, &present),
            [("docs/design.md".to_string(), retired.clone())],
            "{keeps_directory}"
        );
    }
}
