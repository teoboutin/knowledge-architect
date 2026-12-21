//! The tests of the plans home: its own files, and the title each plan's `README.md` owes.

use super::*;

/// The listing and the model of a plans home holding `docs`, each a plan document or a file of a
/// plan's material, its directories implied.
fn plans_holding(docs: &[(&str, &str)]) -> (Vec<String>, Model) {
    let mut present = all_of("");
    for (p, _) in docs {
        for path in Path::new(p)
            .ancestors()
            .take_while(|d| *d != Path::new("docs/plans"))
        {
            present.push(path.display().to_string());
        }
    }
    let model = Model::from_documents(
        docs.iter()
            .map(|(p, t)| (PathBuf::from(p), t.to_string()))
            .collect(),
    );
    (present, model)
}

/// The claim: a plan's `README.md` opens with its level-one title, and owes no section; a plan's
/// other documents, nested ones included, owe nothing here, whatever their shape.
#[test]
fn a_plan_s_readme_owes_its_title_and_no_section() {
    let docs = [
        (
            "docs/plans/worker-execution/README.md",
            "# Worker execution\n\nWhat remains.\n\n### Delivery `##delivery-order`\n",
        ),
        (
            "docs/plans/worker-execution/steps/ordering.md",
            "Prose with no title.\n\n#### A deep heading\n",
        ),
        (
            "docs/plans/agent-operations/README.md",
            "Prose before any title.\n\n## A section\n",
        ),
    ];
    let manifest = declaring("");
    let (present, model) = plans_holding(&docs);
    let found = kinds_over(&manifest, &present, model, &[]);
    assert_eq!(
        found,
        [(
            "docs/plans/agent-operations/README.md".to_string(),
            RegistersFinding::NoTitle {
                register: "plan".to_string(),
            }
        )]
    );
    // Both plans are judged, and nothing else under them.
    let (present, model) = plans_holding(&docs);
    let present: HashSet<PathBuf> = present.iter().map(PathBuf::from).collect();
    let directories = crate::check::testing::implied_directories(&present);
    let inputs = Inputs {
        committed: &HashMap::new(),
        configs: &HashMap::new(),
        configs_not_text: &HashSet::new(),
        generated_unreadable: &HashSet::new(),
        present: &present,
        directories: &directories,
        outside: &[],
        ignored: &HashSet::new(),
        tracked_and_ignored: &[],
        refused: &[],
        links: &[],
        worktrees_ignored: true,
        local_document_ignored: None,
        local_document_committed: false,
        compare_entry: true,
    };
    let (_, counts) = check(&model, &manifest, &inputs);
    // The open-issues home holds no entry, so every entry judged is a plan.
    assert_eq!(counts.entries, 2, "{counts:?}");
}

/// The claim: a plan's `material/` is no document of the plan here: a markdown file there with
/// no title, and a file of any other kind, raise nothing.
#[test]
fn a_plan_s_material_owes_nothing() {
    let docs = [(
        "docs/plans/a-plan/README.md",
        "# A plan\n\nSee [the survey](material/survey.md).\n",
    )];
    let (mut present, model) = plans_holding(&docs);
    for p in [
        "docs/plans/a-plan/material/survey.md",
        "docs/plans/a-plan/material/run.log",
        "docs/plans/a-plan/material/previous/README.md",
    ] {
        for path in Path::new(p)
            .ancestors()
            .take_while(|d| *d != Path::new("docs/plans"))
        {
            present.push(path.display().to_string());
        }
    }
    let found = kinds_over(&declaring(""), &present, model, &[]);
    assert!(found.is_empty(), "{found:#?}");
}

/// The claim: the plan registers are the tool's, so a declaration of one, or a location naming
/// one, is refused.
#[test]
fn a_plan_register_is_refused_in_a_declaration() {
    let manifest = declaring_full(
        "",
        "[locations.notes]\npath = \"notes\"\nregisters = [\"plan\", \"issue\"]\n\n\
             [registers.item]\nscope = \"opt-in\"\n\n",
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
            register: "item".to_string()
        })
    );
    assert!(
        complaints.contains(&&ManifestFinding::LocationPlanRegister {
            location: "notes".to_string(),
            register: "plan".to_string()
        })
    );
}

/// The claim: a plans home with no plan may be absent, and its introduction is optional, so
/// neither a missing plans directory nor a missing plans README is a finding of any phase.
#[test]
fn an_empty_plans_home_and_its_introduction_may_be_absent() {
    let manifest = declaring("");
    // The plans home holds a plan in each case, so the home is a directory wherever it is listed.
    for gone in ["docs/plans", "docs/plans/README.md"] {
        let (mut present, model) = plans_holding(&[("docs/plans/a-plan/README.md", "# A plan\n")]);
        present.retain(|p| p != gone && !p.starts_with(&format!("{gone}/")));
        let found = kinds_over(&manifest, &present, model, &[]);
        assert!(found.is_empty(), "{gone}: {found:#?}");
    }
}

/// Whether phases 1 to 3 pass over a listing.
fn phases_pass(manifest: &Manifest, present: &[String]) -> bool {
    let model = with_design_maps(&Model::from_documents(Vec::new()), present);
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
        worktrees_ignored: true,
        local_document_ignored: None,
        local_document_committed: false,
        compare_entry: true,
    };
    crate::check::foundation(&model, manifest, &inputs).is_ok()
}

/// The claim: the plans home owes no index, and an `index.md` inside a plan, an archived listing
/// in its material say, is the plan's own file rather than the home's reserved path.
#[test]
fn a_plans_home_owes_no_index_and_a_plan_s_own_index_is_its_authors() {
    let manifest = declaring("");
    let (mut present, model) = plans_holding(&[("docs/plans/a-plan/README.md", "# A plan\n")]);
    assert!(!present.iter().any(|p| p == "docs/plans/index.md"));
    for p in [
        "docs/plans/a-plan/index.md",
        "docs/plans/a-plan/material/old/index.md",
    ] {
        for path in Path::new(p)
            .ancestors()
            .take_while(|d| *d != Path::new("docs/plans"))
        {
            present.push(path.display().to_string());
        }
    }
    assert!(phases_pass(&manifest, &present));
    let found = kinds_over(&manifest, &present, model, &[]);
    assert!(found.is_empty(), "{found:#?}");
}
