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
        "assumptions.md",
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
        (
            "assumptions",
            "# Assumptions\n\n### A premise `##premise`\n",
            "an assumption through the project's decision-recording",
        ),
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
