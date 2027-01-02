//! `check`, `check --fix` and `generate` where AGENTS.md or a page of the handbook is edited, stale
//! or missing.
use crate::runner;
use crate::support::fixtures::{
    changed_lines, commit_all, index_lines, stale_page, tree_bytes, FIX_PAGE, UNRESOLVED_NOTE,
};
use crate::support::Sandbox;
use knowledge_architect_check::commands::{
    self, CheckMode, CheckOutcome, IndexMode, IndexState, Judgement,
};
use knowledge_architect_check::extension::configure;
use knowledge_architect_check::run::Phase;
use knowledge_architect_check::{
    AgentsFinding, Finding, Found, GeneratedFinding, Manifest, ReferencesFinding,
};
use std::path::{Path, PathBuf};

/// The judgement of a run that must reach one.
fn judged(outcome: &CheckOutcome) -> &Judgement {
    outcome
        .judgement()
        .unwrap_or_else(|| panic!("a judgement: {:?}", outcome.end))
}

/// `check` in `mode` over the project at `dir`, which must run.
fn check(dir: &Path, mode: CheckMode) -> CheckOutcome {
    runner::check(dir, mode).unwrap_or_else(|e| panic!("check {mode:?} runs: {e}"))
}

/// Whether `finding` reports AGENTS.md as out of date.
fn stale_entry(finding: &Finding) -> bool {
    finding.path() == Some(Path::new("AGENTS.md"))
        && matches!(
            finding,
            Finding::Generated(Found {
                kind: GeneratedFinding::OutOfDate { .. },
                ..
            })
        )
}

/// A project that publishes no handbook is asked to adopt it, whatever harness it serves. A commit
/// made before the adoption is not, since only rewriting history could repair it. See
/// `design@check@handbook-must-match-its-sources-and-the-running-tool`.
#[test]
fn adoption_is_asked_of_a_live_tree_and_never_of_a_commit() {
    for harness in ["[]", "[\"claude\"]"] {
        let sandbox = Sandbox::new("no-handbook", "core");
        commit_all(&sandbox, "the base");
        let manifest = std::fs::read_to_string(sandbox.path("knowledge-architect.toml"))
            .expect("the manifest")
            .replace("handbook = \"v1\"\n", "")
            .replace("harness = []", &format!("harness = {harness}"));
        sandbox.write("knowledge-architect.toml", &manifest);
        sandbox.write(".gitignore", "/.knowledge-architect/worktrees/\n");
        for dir in [".knowledge-architect", ".claude"] {
            if sandbox.path(dir).exists() {
                std::fs::remove_dir_all(sandbox.path(dir)).expect("the handbook removed");
            }
        }
        std::fs::remove_file(sandbox.path("AGENTS.md")).expect("the entry removed");
        sandbox.stage();
        let asked: Finding =
            Found::in_file(AgentsFinding::NoHandbook, "knowledge-architect.toml").into();
        for mode in [CheckMode::Working, CheckMode::Staged] {
            let outcome = check(&sandbox.dir, mode);
            assert_eq!(
                judged(&outcome).report.findings,
                std::slice::from_ref(&asked),
                "{harness}"
            );
        }
        commit_all(&sandbox, "A tree from before the handbook");
        let range = runner::commits(&sandbox.dir, "HEAD~1..HEAD").expect("commits runs");
        assert_eq!(range.findings, [], "{harness}");
        // Most repairs of an older layout come after the adoption, so a run that stops asks too.
        std::fs::remove_file(sandbox.path("README.md")).expect("a required document");
        sandbox.stage();
        for mode in [CheckMode::Working, CheckMode::Staged] {
            let outcome = check(&sandbox.dir, mode);
            let report = &judged(&outcome).report;
            assert_eq!(report.phase, Phase::Tree);
            assert_eq!(report.findings.first(), Some(&asked), "{harness}");
            assert_eq!(report.findings.len(), 2, "{:#?}", report.findings);
        }
        commit_all(&sandbox, "A required document is missing");
        let range = runner::commits(&sandbox.dir, "HEAD~1..HEAD").expect("commits runs");
        assert_eq!(range.findings.len(), 1, "{:#?}", range.findings);
        assert!(!range.findings.contains(&asked), "{harness}");
        // `setup` refuses a manifest with a mistake, so the mistake has to be repaired first.
        sandbox.write(
            "knowledge-architect.toml",
            &format!("{manifest}\n[bogus]\nkey = 1\n"),
        );
        let outcome = check(&sandbox.dir, CheckMode::Working);
        let report = &judged(&outcome).report;
        assert_eq!(report.phase, Phase::Resolution);
        assert!(!report.findings.contains(&asked), "{harness}");
    }
}

/// With a required document missing, the run stops in phase 2 and writes nothing. The stale page
/// and the edited AGENTS.md stay as they are. See `design@check@fixes-after-a-full-check`.
#[test]
fn check_fix_over_a_stopped_tree_writes_nothing() {
    let sandbox = stale_page("fix-before-the-gate");
    let rel = "AGENTS.md";
    sandbox.write(rel, "an edit\n");
    std::fs::remove_file(sandbox.path("README.md")).expect("a required document");
    sandbox.stage();
    let index = std::fs::read(sandbox.path(FIX_PAGE)).expect("the index");
    let outcome = check(&sandbox.dir, CheckMode::Fix);
    assert_eq!(outcome.fixed, []);
    let judgement = judged(&outcome);
    assert_eq!(judgement.report.phase, Phase::Tree);
    assert!(judgement.failed());
    assert_eq!(
        std::fs::read_to_string(sandbox.path(rel)).expect("the root entry"),
        "an edit\n"
    );
    assert_eq!(
        std::fs::read(sandbox.path(FIX_PAGE)).expect("the index"),
        index,
        "no generated file is written"
    );
}

/// An edited AGENTS.md does not hide a broken citation. Both are reported, AGENTS.md first.
#[test]
fn a_differing_entry_is_listed_beside_a_reference_finding() {
    let sandbox = Sandbox::new("entry-differs", "minimal");
    let rel = "AGENTS.md";
    sandbox.write(rel, "an edit\n");
    sandbox.write("docs/note.md", UNRESOLVED_NOTE);
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Working);
    let report = &judged(&outcome).report;
    assert_eq!(report.phase, Phase::Content);
    assert_eq!(report.findings.len(), 2, "{:#?}", report.findings);
    assert!(stale_entry(&report.findings[0]), "{:#?}", report.findings);
    let reference = &report.findings[1];
    assert!(
        matches!(
            reference,
            Finding::References(Found { kind: ReferencesFinding::Unresolved { span, .. }, .. })
                if span == "issue@minimal@no-such-entry"
        ),
        "{reference:#?}"
    );
    assert_eq!(reference.path(), Some(Path::new("docs/note.md")));
}

/// `generate` writes AGENTS.md and the handbook again after someone edited AGENTS.md. With
/// `--staged` it changes the index alone.
#[test]
fn generation_repairs_the_handbook_and_its_entry() {
    for mode in [IndexMode::Working, IndexMode::Staged] {
        let sandbox = stale_page("generate-stale-entry");
        sandbox.write("AGENTS.md", "an edit\n");
        sandbox.stage();
        let before = index_lines(&sandbox);
        let outcome = runner::index(&sandbox.dir, mode).expect("generation runs");
        assert_eq!(outcome.failure, None);
        let staged = matches!(mode, IndexMode::Staged);
        for path in [FIX_PAGE, "AGENTS.md"] {
            let state = if staged {
                IndexState::Staged
            } else {
                IndexState::Rewritten
            };
            assert!(outcome.files.contains(&(PathBuf::from(path), state)));
        }
        let changed = changed_lines(&before, &index_lines(&sandbox));
        assert_eq!(changed.len(), if staged { 2 } else { 0 });
        let page = std::fs::read_to_string(sandbox.path(FIX_PAGE)).unwrap();
        assert_eq!(page.contains("A retitled method"), !staged);
    }
}

/// A table that nobody claims stops the run in phase 1, and `--fix` writes nothing then either.
#[test]
fn check_fix_over_a_refused_manifest_writes_nothing() {
    let sandbox = Sandbox::new("fix-refused", "minimal");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &format!("{manifest}\n[bogus]\nkey = 1\n"),
    );
    sandbox.stage();
    let before = tree_bytes(&sandbox.dir);
    let outcome = check(&sandbox.dir, CheckMode::Fix);
    assert_eq!(outcome.fixed, []);
    let judgement = judged(&outcome);
    assert_eq!(judgement.report.phase, Phase::Resolution);
    assert!(judgement.failed());
    assert_eq!(tree_bytes(&sandbox.dir), before);
}

/// `check` with the directories of checker source that `klarch` gives it, as far as this crate
/// links them. The functions of `runner` give none, and the report then names no checker source.
fn check_with_checker_dirs(dir: &Path, mode: CheckMode) -> CheckOutcome {
    let dirs = [
        knowledge_architect::component_dir(),
        knowledge_architect_check::component_dir(),
        knowledge_architect_model::component_dir(),
    ];
    let checker: Vec<&Path> = dirs.iter().map(PathBuf::as_path).collect();
    let mut manifest: Manifest = Manifest::find(dir).expect("a manifest");
    configure(&mut manifest, &mut []);
    commands::check(&manifest, mode, &checker, &mut []).expect("check runs")
}

/// `check --staged` judges AGENTS.md as staged, even if the working copy is right. It also
/// recognises the checker's own source like `check` does.
#[test]
fn check_staged_compares_the_entry_and_names_the_checker_source() {
    let sandbox = Sandbox::new("staged-entry", "dirhome");
    commit_all(&sandbox, "the base");
    let entry = "AGENTS.md";
    let original = std::fs::read_to_string(sandbox.path(entry)).expect("the root entry");
    sandbox.write(entry, "edited\n");
    sandbox.git(&["add", entry]);
    sandbox.write(entry, &original);

    let plain = check_with_checker_dirs(&sandbox.dir, CheckMode::Working);
    let plain = &judged(&plain).report;
    assert!(
        !plain.failed(),
        "the working copy is the shipped one: {:#?}",
        plain.findings
    );
    let staged = check_with_checker_dirs(&sandbox.dir, CheckMode::Staged);
    let staged = &judged(&staged).report;
    assert_eq!(staged.phase, Phase::Content);
    assert_eq!(staged.findings.len(), 1, "{:#?}", staged.findings);
    assert!(stale_entry(&staged.findings[0]));
    assert!(!plain.structure.checker_sources.is_empty());
    assert_eq!(
        staged.structure.checker_sources,
        plain.structure.checker_sources
    );
    assert_eq!(
        staged.structure.checker_files,
        plain.structure.checker_files
    );
}
