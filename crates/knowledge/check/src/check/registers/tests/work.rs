//! Tests of docs/work/: its reserved paths, and the title that each working document's README.md
//! owes.

use super::*;

/// The listing and the model of a complete root component that holds `docs` under docs/work/.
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

/// Only the README.md owes a title. The other files of a working document are their authors' to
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
    // There is no issue, so every entry counted is a working document's README.md.
    assert_eq!(counts.entries, 2, "{counts:?}");
}

/// A saved report or a log must not have to carry a title or to be Markdown.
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

/// Retiring the last working document removes the directory from a fresh checkout, and the
/// introduction is optional.
#[test]
fn an_empty_plans_home_and_its_introduction_may_be_absent() {
    let manifest = declaring("");
    // The second case keeps a working document, so docs/work/ still exists there.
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

/// An archived listing in a document's material is the authors' own file. Only docs/work/index.md
/// is reserved.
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
