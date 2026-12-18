//! Exercise both delivery paths with the same malformed consumer document.
use knowledge_architect_model::Manifest;
use knowledge_architect_orchestration::SearchState;
use knowledge_architect_query::SearchRequest;
use knowledge_architect_work::{Context, Store};
use std::process::Command;

/// The warning and selected identity survive even if the scope has been repaired
/// by the time the main session next inspects the search.
#[test]
fn direct_and_frozen_scope_warnings_agree() {
    let dir = tempfile::TempDir::with_prefix("klarch-search-warnings-").unwrap();
    let root = dir.path();
    let cli = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_klarch"))
            .args(args)
            .current_dir(root)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    cli(&["init", ".", "--name", "trial", "--component", "widget"]);
    let path = root.join("docs/assumptions.md");
    let text = "# Assumptions\n\n### Memory `##memory-budget`\n\n**Applies to:**\n- `widged`\n";
    std::fs::write(&path, text).unwrap();
    let listing = tempfile::TempDir::with_prefix("klarch-search-warnings-").unwrap();
    let direct = cli(&[
        "worklist",
        "--component",
        "trial",
        "--work",
        "README.md",
        "--out",
        listing.path().to_str().unwrap(),
    ]);
    let warning = direct
        .lines()
        .find(|line| line.contains("uncertain applicability: assumption@memory-budget"))
        .unwrap();
    assert!(
        warning.contains("docs/assumptions.md:3")
            && warning.contains("line 6")
            && warning.contains("widged")
    );
    let prepared = SearchRequest {
        bound: 40000,
        seeds: &[],
        pull_ins: &[],
        planned: &[],
        components: &["trial".into()],
        work: &[root.join("README.md")],
        subjects: &[],
        since: None,
        seeds_from: None,
    }
    .prepare(&Manifest::load(root).unwrap(), &[])
    .unwrap();
    let assignments = std::fs::read_to_string(listing.path().join("agents.txt")).unwrap();
    assert!(assignments.contains("assumption@memory-budget"));
    assert!(prepared.files.contains(&("agents.txt".into(), assignments)));
    let store = Store::open(root).unwrap();
    let work = store
        .create(
            "inspect search".into(),
            Context {
                checkout: root.display().to_string(),
                session: None,
                reference: None,
                commit: "fixture".into(),
            },
        )
        .unwrap();
    let search = SearchState::freeze("fixture".into(), prepared).unwrap();
    search
        .reserve(&store, &work, store.operation_id().unwrap())
        .unwrap();
    drop(store);
    std::fs::write(path, text.replace("widged", "widget")).unwrap();
    let id = serde_json::to_value(work.id()).unwrap();
    let inspected = cli(&["inspect", id.as_str().unwrap()]);
    assert_eq!(inspected.matches(warning).count(), 1, "{inspected}");
}
