//! The tests of the plans layout: the sections a plan document owes, the groups of specs, and the
//! plans home's own files.

use super::*;

/// The claim: the README.md of a spec of specs/ and of a milestone owe the plan sections in
/// order, the Threads and the Arguments apart, the README.md of a slice owes the slice
/// sections, and a deliberation.md owes the Threads and the Arguments, each missing one a
/// finding naming the list; a README.md holding a Threads or an Arguments section is a
/// finding per section, naming its deliberation.md. Mutations checked: a slice's README
/// checked against the plan sections; the `in_order` call over a deliberation.md dropped; the
/// `deliberation_in_readme` call dropped; its `with_file_name` made `join`, which names a
/// path inside the README.md; its `level: 2` made `level: _`, which reports a Threads or an
/// Arguments heading of another level; and its `l.line` made `1`, which names no heading.
#[test]
fn a_plan_document_owes_the_sections_of_its_kind() {
    let table = Anchors::of(
        &declaring(""),
        &[PathBuf::from("docs/plans/milestones/m-one/README.md")],
    );
    let spec = table.registers().by_name("spec").expect("built in");
    let plan = spec.sections.clone();
    let slice = table
        .by_name("m-one")
        .expect("the milestone's anchor")
        .sections_of(spec);
    let plan_sections: Vec<&str> = plan.iter().map(String::as_str).collect();
    let slice_sections: Vec<&str> = slice.iter().map(String::as_str).collect();
    let manifest = declaring("");
    let docs = |spec_sections: &[&str], slice_sections: &[&str]| {
        vec![
            (
                "docs/plans/specs/a-spec/README.md".to_string(),
                with_sections("A spec", spec_sections),
            ),
            (
                "docs/plans/milestones/m-one/README.md".to_string(),
                with_sections("A milestone", &plan_sections),
            ),
            (
                "docs/plans/milestones/m-one/a-slice/README.md".to_string(),
                with_sections("A slice", slice_sections),
            ),
        ]
    };
    let run = |docs: Vec<(String, String)>| {
        let mut present = all_of("");
        for (p, _) in &docs {
            present.push(p.clone());
        }
        for p in [
            "docs/plans/specs/a-spec",
            "docs/plans/milestones/m-one",
            "docs/plans/milestones/m-one/a-slice",
            "docs/plans/milestones/m-one/index.md",
        ] {
            present.push(p.to_string());
        }
        let model = Model::from_documents(
            docs.into_iter()
                .map(|(p, t)| (PathBuf::from(p), t))
                .collect(),
        );
        kinds_over(&manifest, &present, model, &[])
    };
    let missing = |at: &str, name: &str, owed: &[&str]| {
        (
            at.to_string(),
            RegistersFinding::HeadingMissing {
                register: "spec".to_string(),
                level: OwedLevel::Section,
                name: name.to_string(),
                owed: owed.iter().map(|s| s.to_string()).collect(),
                under: None,
            },
        )
    };
    let spec_readme = "docs/plans/specs/a-spec/README.md";
    let slice_readme = "docs/plans/milestones/m-one/a-slice/README.md";
    let clean = run(docs(&plan_sections, &slice_sections));
    assert!(clean.is_empty(), "{clean:#?}");
    let without_names: Vec<&str> = plan_sections
        .iter()
        .copied()
        .filter(|s| *s != "Names")
        .collect();
    let found = run(docs(&without_names, &slice_sections));
    assert_eq!(found, [missing(spec_readme, "Names", &plan_sections)]);
    // The second section is titled as written here, not as the constant says: a spec that
    // keeps the title it had before the rename, or writes it in another case, owes it. The
    // literal is what a document must hold, so deleting the title from the list fails here.
    for written in ["How a step is worked", "How the Work is Done"] {
        let renamed: Vec<&str> = plan_sections
            .iter()
            .map(|s| {
                if *s == "How the work is done" {
                    written
                } else {
                    *s
                }
            })
            .collect();
        let found = run(docs(&renamed, &slice_sections));
        assert_eq!(
            found,
            [missing(spec_readme, "How the work is done", &plan_sections)],
            "{written}"
        );
    }
    // A slice spec holding the plan sections but none of its own owes each of its own.
    let found = run(docs(&plan_sections, &plan_sections));
    let owed: Vec<_> = slice_sections
        .iter()
        .map(|name| missing(slice_readme, name, &slice_sections))
        .collect();
    assert_eq!(found, owed);
    // A README no longer owes the Threads and the Arguments, which its deliberation.md
    // holds, in a spec's directory and in a slice's alike; a deliberation.md missing one owes
    // it there.
    assert!(!plan_sections.contains(&"Threads") && !plan_sections.contains(&"Arguments"));
    let with_deliberation = |threads: &str| {
        let mut all = docs(&plan_sections, &slice_sections);
        for dir in [
            "docs/plans/specs/a-spec",
            "docs/plans/milestones/m-one/a-slice",
        ] {
            all.push((
                format!("{dir}/deliberation.md"),
                format!("# Its deliberation\n\n## {threads}\n\nNone.\n\n## Arguments\n\nNone.\n"),
            ));
        }
        all
    };
    let clean = run(with_deliberation("Threads"));
    assert!(clean.is_empty(), "{clean:#?}");
    let found = run(with_deliberation("Discussion"));
    assert_eq!(found.len(), 2, "{found:#?}");
    for dir in [
        "docs/plans/specs/a-spec",
        "docs/plans/milestones/m-one/a-slice",
    ] {
        let at = format!("{dir}/deliberation.md");
        assert!(
            found.contains(&missing(&at, "Threads", &["Threads", "Arguments"])),
            "{dir}: {found:#?}"
        );
    }
    // A README.md that holds a Threads or an Arguments section, a spec's, a milestone's or a
    // slice's, is one finding per section, its repair naming the deliberation.md beside it.
    let mut held = docs(&plan_sections, &slice_sections);
    let mut heading_lines = std::collections::HashMap::new();
    for (rel, text) in held.iter_mut() {
        let section = if rel.contains("a-spec") {
            "Threads"
        } else {
            "Arguments"
        };
        text.push_str(&format!("\n## {section}\n\nNone.\n"));
        let heading = format!("## {section}");
        let line = text
            .lines()
            .position(|l| l == heading)
            .expect("the heading")
            + 1;
        heading_lines.insert(rel.clone(), line);
    }
    let found = run(held);
    assert_eq!(found.len(), 3, "{found:#?}");
    // Only a level-two section is the deliberation's: a Threads or an Arguments heading at
    // another level, in any README.md, is the README.md's own and no finding.
    let mut other_levels = docs(&plan_sections, &slice_sections);
    for (_, text) in other_levels.iter_mut() {
        text.push_str("\n### Threads\n\nNone.\n\n#### Arguments\n\nNone.\n");
    }
    let clean = run(other_levels);
    assert!(clean.is_empty(), "{clean:#?}");
    for (dir, register, section) in [
        ("docs/plans/specs/a-spec", "spec", "Threads"),
        ("docs/plans/milestones/m-one", "milestone", "Arguments"),
        ("docs/plans/milestones/m-one/a-slice", "spec", "Arguments"),
    ] {
        let kind = RegistersFinding::DeliberationInReadme {
            register: register.to_string(),
            section: section.to_string(),
            deliberation: PathBuf::from(format!("{dir}/deliberation.md")),
        };
        let readme = format!("{dir}/README.md");
        let at = format!("{readme}:{}", heading_lines[&readme]);
        assert!(
            found.iter().any(|(on, found)| *on == at && *found == kind),
            "{at}: {found:#?}"
        );
        assert!(
            texts(&kind)
                .1
                .contains(&format!("into `{dir}/deliberation.md` beside it")),
            "{kind:?}"
        );
    }
}

/// The claim: a group of specs/ is a directory holding no README.md, asserted against the
/// groups specs/'s register.toml declares in both directions, and each spec it holds owes the
/// plan sections as a spec of specs/ does. Mutations checked, in the specs/ arm of
/// `plan_home`: the `dirs.extend` over a group's specs dropped, caught by the grouped spec's
/// missing section; the finding of an undeclared group dropped; and the finding of a declared
/// group with no directory dropped; each caught. And `Members::singular`'s
/// `Members::Specs => "spec",` given `Members::Specs => "entry",`, caught.
#[test]
fn a_group_of_specs_is_declared_and_its_specs_owe_their_sections() {
    let table = Anchors::of(&declaring(""), &[]);
    let spec = table.registers().by_name("spec").expect("built in");
    let plan_sections: Vec<&str> = spec.sections.iter().map(String::as_str).collect();
    let without_names: Vec<&str> = plan_sections
        .iter()
        .copied()
        .filter(|s| *s != "Names")
        .collect();
    let manifest = declaring("");
    let docs = [
        (
            "docs/plans/specs/a-group/b-spec/README.md",
            with_sections("A grouped spec", &without_names),
        ),
        (
            "docs/plans/specs/other/c-spec/README.md",
            with_sections("A spec of an undeclared group", &plan_sections),
        ),
    ];
    let mut present = all_of("");
    for (p, _) in &docs {
        present.push(p.to_string());
    }
    for p in [
        "docs/plans/specs/register.toml",
        "docs/plans/specs/a-group",
        "docs/plans/specs/a-group/b-spec",
        "docs/plans/specs/other",
        "docs/plans/specs/other/c-spec",
    ] {
        present.push(p.to_string());
    }
    let model = Model::from_documents(
        docs.into_iter()
            .map(|(p, t)| (PathBuf::from(p), t))
            .collect(),
    );
    let found = kinds_over(
        &manifest,
        &present,
        model,
        &[(
            "docs/plans/specs/register.toml",
            "groups = [\"a-group\", \"gone\"]\n",
        )],
    );
    assert_eq!(found.len(), 3, "{found:#?}");
    let absent = RegistersFinding::AbsentGroup {
        group: "gone".to_string(),
        dir: PathBuf::from("docs/plans/specs/gone"),
        register: "spec".to_string(),
        members: Members::Specs,
    };
    for (at, kind) in [
        (
            "docs/plans/specs/a-group/b-spec/README.md",
            RegistersFinding::HeadingMissing {
                register: "spec".to_string(),
                level: OwedLevel::Section,
                name: "Names".to_string(),
                owed: plan_sections.iter().map(|s| s.to_string()).collect(),
                under: None,
            },
        ),
        (
            "docs/plans/specs/other",
            RegistersFinding::UndeclaredGroup {
                name: "other".to_string(),
                register: "spec".to_string(),
                members: Members::Specs,
            },
        ),
        ("docs/plans/specs/gone", absent.clone()),
    ] {
        assert!(found.contains(&(at.to_string(), kind)), "{at}: {found:#?}");
    }
    assert!(
        texts(&absent)
            .1
            .starts_with("move or write the group's first spec under `docs/plans/specs/gone/`"),
        "{absent:?}"
    );
}

/// The claim: the item registers are the tool's, so a declaration of one, or a location
/// naming one, is refused as the plan registers are. Mutation checked: `thread` left out of
/// `Registers::is_plan_register`.
#[test]
fn an_item_register_is_refused_in_a_declaration() {
    let manifest = declaring_full(
        "",
        "[locations.notes]\npath = \"notes\"\nregisters = [\"criterion\", \"issue\"]\n\n\
             [registers.thread]\nscope = \"opt-in\"\n\n",
        "[]",
        "[]",
        "[]",
        "[]",
    );
    use crate::model::{ManifestFinding, ModelFinding};
    let complaints: Vec<&ManifestFinding> = manifest
        .complaints()
        .iter()
        .map(|f| match f {
            ModelFinding::Manifest(found) => &found.kind,
            other => panic!("not a finding of the manifest's resolution: {other:?}"),
        })
        .collect();
    assert_eq!(complaints.len(), 2, "{complaints:#?}");
    assert!(
        complaints.contains(&&ManifestFinding::PlanRegisterDeclared {
            register: "thread".to_string()
        })
    );
    assert!(
        complaints.contains(&&ManifestFinding::LocationPlanRegister {
            location: "notes".to_string(),
            register: "criterion".to_string()
        })
    );
}

/// The claim: over a missing part of the plans layout, the shapes add nothing to what the phases
/// report.
#[test]
fn a_missing_part_of_the_plans_layout_adds_nothing_after_its_phase() {
    let manifest = declaring("");
    for gone in [
        "docs/plans",
        "docs/plans/README.md",
        "docs/plans/specs",
        "docs/plans/milestones",
    ] {
        let mut present = all_of("");
        present.retain(|p| p != gone && !p.starts_with(&format!("{gone}/")));
        let found = tree_findings(&manifest, &present);
        assert_eq!(found.len(), 1, "{gone}: {found:#?}");
    }
}

/// Whether phases 1 to 3 pass over a listing.
fn phases_pass(manifest: &Manifest, present: &[String]) -> bool {
    let present: HashSet<PathBuf> = present.iter().map(PathBuf::from).collect();
    let directories = crate::check::testing::implied_directories(&present);
    let inputs = Inputs {
        committed: &HashMap::new(),
        configs: &HashMap::new(),
        configs_not_text: &std::collections::HashSet::new(),
        generated_unreadable: &std::collections::HashSet::new(),
        present: &present,
        directories: &directories,
        outside: &[],
        ignored: &HashSet::new(),
        tracked_and_ignored: &[],
        refused: &[],
        links: &[],
        installed: &[],
        shipped: &[],
        unlisted_shipped: &[],
        worktrees_ignored: true,
        local_document_ignored: None,
        local_document_committed: false,
        compare_entry: true,
    };
    crate::check::foundation(&Model::from_documents(Vec::new()), manifest, &inputs).is_ok()
}

/// The claim: a plans home's README and index are owed as every File home's are, and
/// reported in phase 4, for the milestones home whose shape is new too. Mutation checked:
/// the Directory arm of `check_under` skipping `navigation`.
#[test]
fn a_plans_home_without_its_readme_or_index_is_a_phase_four_finding() {
    let manifest = declaring("");
    for (gone, register, file) in [
        (
            "docs/plans/milestones/index.md",
            "milestone",
            NavigationFile::Index,
        ),
        (
            "docs/plans/milestones/README.md",
            "milestone",
            NavigationFile::Readme,
        ),
        ("docs/plans/specs/index.md", "spec", NavigationFile::Index),
    ] {
        let mut present = all_of("");
        present.retain(|p| p != gone);
        assert!(phases_pass(&manifest, &present), "{gone}");
        let found = kinds_over(&manifest, &present, Model::from_documents(Vec::new()), &[]);
        let dir = Path::new(gone).parent().expect("a home").to_path_buf();
        assert_eq!(
            found,
            [(
                gone.to_string(),
                RegistersFinding::NoNavigationFile {
                    register: register.to_string(),
                    dir,
                    file,
                    directory_in_place: false,
                }
            )]
        );
    }
}
