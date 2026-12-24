//! The tests of the directory of working documents: its own files, and the title each working
//! document's `README.md` owes.

use super::*;

/// The listing and the model of a directory of working documents holding `docs`, each a working
/// document or a file of a working document's material, its directories implied.
fn plans_holding(docs: &[(&str, &str)]) -> (Vec<String>, Model) {
    let mut present = all_of("");
    for (p, _) in docs {
        for path in Path::new(p)
            .ancestors()
            .take_while(|d| *d != Path::new("docs/work"))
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

/// The claim: a working document's `README.md` opens with its level-one title, and owes no section;
/// a working document's other documents, nested ones included, owe nothing here, whatever their
/// shape.
#[test]
fn a_plan_s_readme_owes_its_title_and_no_section() {
    let docs = [
        (
            "docs/work/worker-execution/README.md",
            "# Worker execution\n\nWhat remains.\n\n### Delivery `##delivery-order`\n",
        ),
        (
            "docs/work/worker-execution/steps/ordering.md",
            "Prose with no title.\n\n#### A deep heading\n",
        ),
        (
            "docs/work/agent-operations/README.md",
            "Prose before any title.\n\n## A section\n",
        ),
    ];
    let manifest = declaring("");
    let (present, model) = plans_holding(&docs);
    let found = kinds_over(&manifest, &present, model, &[]);
    assert_eq!(
        found,
        [(
            "docs/work/agent-operations/README.md".to_string(),
            RegistersFinding::NoTitle {
                register: "work".to_string(),
            }
        )]
    );
    // Both working documents are judged, and nothing else under them.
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
    // The open-issues home holds no entry, so every entry judged is a working document.
    assert_eq!(counts.entries, 2, "{counts:?}");
}

/// The claim: a working document's `material/` is no document of the working document here: a
/// markdown file there with no title, and a file of any other kind, raise nothing.
#[test]
fn a_plan_s_material_owes_nothing() {
    let docs = [(
        "docs/work/a-plan/README.md",
        "# A plan\n\nSee [the survey](material/survey.md).\n",
    )];
    let (mut present, model) = plans_holding(&docs);
    for p in [
        "docs/work/a-plan/material/survey.md",
        "docs/work/a-plan/material/run.log",
        "docs/work/a-plan/material/previous/README.md",
    ] {
        for path in Path::new(p)
            .ancestors()
            .take_while(|d| *d != Path::new("docs/work"))
        {
            present.push(path.display().to_string());
        }
    }
    let found = kinds_over(&declaring(""), &present, model, &[]);
    assert!(found.is_empty(), "{found:#?}");
}

/// The claim: a directory of working documents with no working document may be absent, and its
/// introduction is optional, so neither a missing directory of working documents nor a missing
/// README of docs/work/ is a finding of any phase.
#[test]
fn an_empty_plans_home_and_its_introduction_may_be_absent() {
    let manifest = declaring("");
    // The directory of working documents holds a working document in each case, so the home is a
    // directory wherever it is listed.
    for gone in ["docs/work", "docs/work/README.md"] {
        let (mut present, model) = plans_holding(&[("docs/work/a-plan/README.md", "# A plan\n")]);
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

/// The claim: the directory of working documents owes no index, and an `index.md` inside a working
/// document, an archived listing in its material say, is the working document's own file rather
/// than the home's reserved path.
#[test]
fn a_plans_home_owes_no_index_and_a_plan_s_own_index_is_its_authors() {
    let manifest = declaring("");
    let (mut present, model) = plans_holding(&[("docs/work/a-plan/README.md", "# A plan\n")]);
    assert!(!present.iter().any(|p| p == "docs/work/index.md"));
    for p in [
        "docs/work/a-plan/index.md",
        "docs/work/a-plan/material/old/index.md",
    ] {
        for path in Path::new(p)
            .ancestors()
            .take_while(|d| *d != Path::new("docs/work"))
        {
            present.push(path.display().to_string());
        }
    }
    assert!(phases_pass(&manifest, &present));
    let found = kinds_over(&manifest, &present, model, &[]);
    assert!(found.is_empty(), "{found:#?}");
}
