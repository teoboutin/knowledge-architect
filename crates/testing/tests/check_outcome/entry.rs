//! Current entry findings, their phase, and independence from index generation.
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
use knowledge_architect_check::{AgentsFinding, Finding, Found, Manifest, ReferencesFinding};
use std::path::{Path, PathBuf};

/// The judgement a run of `check` reached, which every test here expects it to.
fn judged(outcome: &CheckOutcome) -> &Judgement {
    outcome
        .judgement()
        .unwrap_or_else(|| panic!("a judgement: {:?}", outcome.end))
}

/// `check` in `mode` over the project at `dir`, which must run.
fn check(dir: &Path, mode: CheckMode) -> CheckOutcome {
    runner::check(dir, mode).unwrap_or_else(|e| panic!("check {mode:?} runs: {e}"))
}

fn introduction() -> Finding {
    Found::in_file(AgentsFinding::Introduction, "AGENTS.md").into()
}

/// The claim: `check --fix` over a tree that stops at phases 1 to 3 writes nothing, the root entry
/// and a stale generated file included, and its judgement is the stop, per
/// `design@check@fixes-after-a-full-check`: the fixes are those a full check's findings carry, and a
/// stopped run carries none. Mutation checked: in `foundation` of
/// `path@model@src/phases.rs`, the phase-2 stop's `if !findings.is_empty() {` made `if false {`
/// writes the index; caught. The gate of `fix_then_check` made `if false {`
/// survives, since no finding of a stopped run carries a fix: it guards no write here.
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

/// The claim: an edited root entry is reported first alongside a reference
/// finding. Stopping at the entry alone would hide the second defect.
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
    assert_eq!(report.findings[0], introduction());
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

/// Regeneration repairs the handbook even if its root introduction is damaged.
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

/// The claim: a refused declaration stops fixes in phase 1.
/// Mutation checked in foundation in model's phases.rs.
/// `if !complaints.is_empty() {` made `if false {` judges the last phase; caught. The early return
/// of `fix_then_check` made `if false {` survives, here and in the binary test this one was moved
/// from: the gate after it stops the run at phase 1 with no fix to apply.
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

/// `check` in `mode` over the project at `dir`, given the checker directories the binary hands
/// it: those of the libraries this crate links of the ones `klarch` compiles in, which is what
/// gives the summary its `checker source:` data. The runner gives none.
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

/// The claim: a damaged staged entry has no automatic fix. The working
/// copy passes independently and both runs report the same checker sources.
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
    assert_eq!(staged.findings, [introduction()]);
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
