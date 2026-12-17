//! The installed set over the library: `install-agent-skills`, the family `agents` that compares
//! the installed files with the shipped set, and `check --fix` on installed files. Each test
//! asserts on the outcome a command returns: the findings as variants with their sources and fixes,
//! the files the install or the fix wrote, and the phase a run stopped at.

use std::path::{Path, PathBuf};

use knowledge_architect_agent_skills::FILES;
use knowledge_architect_check::commands::{
    self, CheckEnd, CheckMode, CheckOutcome, FixedFile, IndexMode, IndexState, InstallOutcome,
    Judgement,
};
use knowledge_architect_check::extension::configure;
use knowledge_architect_check::run::Phase;
use knowledge_architect_check::{
    AgentsFinding, Finding, Fix, Found, IdForm, Manifest, ModelFinding, ReferencesFinding, Shipper,
};
use knowledge_architect_model::{sort_by_source, EntityFinding, SectionFile};

use crate::links::link_file;
use crate::runner;
use crate::support::fixtures::{
    changed_lines, commit_all, index_lines, tiny_project, tiny_project_serving_claude, tree_bytes,
    History, FIX_ISSUE, STAGED_ENTRY, UNRESOLVED_NOTE, WORKING_ENTRY,
};
use crate::support::{harnessed, Sandbox};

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

/// The shipped text of `rel` for the project at `dir`, rendered with its declared command.
fn shipped(dir: &Path, rel: &str) -> String {
    commands::shipped(&runner::manifest(dir))
        .into_iter()
        .find(|(p, _)| p == Path::new(rel))
        .map(|(_, text)| text)
        .unwrap_or_else(|| panic!("{rel} ships"))
}

/// The finding of the family `agents` of `kind` on the file `rel` as a whole, carrying `fix`.
fn agents(kind: AgentsFinding, rel: &str, fix: Option<Fix>) -> Finding {
    Found {
        fix,
        ..Found::in_file(kind, rel)
    }
    .into()
}

/// The install's write of the shipped text of `rel`, as a finding on it carries it.
fn write(dir: &Path, rel: &str) -> Option<Fix> {
    Some(Fix::Write {
        path: PathBuf::from(rel),
        text: shipped(dir, rel),
    })
}

/// A copy is pinned to this checker's version, so a finding names the version, not the build.
const SHIPPER: Shipper = Shipper::ThisVersion;

/// The first file this version ships.
fn first_shipped() -> &'static str {
    FILES.first().expect("this version ships a file").0
}

/// The claim: a file in the installer's namespace that this version does not ship fails the check
/// in the last phase, and is not walked as a document: the run's findings are that file's and one
/// for each shipped file the copy does not hold yet, all of the family `agents`, though the stray
/// file holds a reference nothing defines. `install-agent-skills` removes it and leaves a project's
/// own skill; the check then reports the deletion unstaged, and once it is staged, passes. Per
/// `design@check@owned-namespace-check` and `design@check@installed-files-compared-by-bytes`.
/// Mutations: dropping the namespace from the walk's exclusions walks the stray file as a
/// document; dropping the unshipped branch of the installed-file check lets the first run pass.
#[test]
fn a_stray_file_in_the_installers_namespace_fails_the_check_and_the_install_removes_it() {
    let stray = ".claude/agents/knowledge-architect-stray.md";
    let sandbox = Sandbox::seeded(
        "stray-installed",
        "minimal",
        &[
            (
                stray,
                "a reference `design@nowhere@nothing` that is read by nothing\n",
            ),
            (".claude/skills/project-own/SKILL.md", "# Project skill\n"),
        ],
    );
    sandbox.serve_claude();
    let outcome = check(&sandbox.dir, CheckMode::Working);
    let judgement = judged(&outcome);
    assert_eq!(judgement.report.phase, Phase::Content);
    let mut expected: Vec<Finding> = FILES
        .iter()
        .map(|(rel, _)| {
            agents(
                AgentsFinding::ShippedNotListed { shipper: SHIPPER },
                rel,
                write(&sandbox.dir, rel),
            )
        })
        .collect();
    expected.push(agents(
        AgentsFinding::Unshipped { shipper: SHIPPER },
        stray,
        Some(Fix::Remove {
            path: PathBuf::from(stray),
        }),
    ));
    sort_by_source(&mut expected, Finding::source);
    assert_eq!(judgement.report.findings, expected);

    let installed = runner::install(&sandbox.dir).expect("the install runs");
    let InstallOutcome::Installed { deleted, .. } = installed else {
        panic!("the harness is served: {installed:?}");
    };
    assert_eq!(deleted, [PathBuf::from(stray)]);
    assert!(!sandbox.path(stray).exists());
    assert!(sandbox.path(".claude/skills/project-own/SKILL.md").exists());
    // git still lists the deleted file until the deletion is staged, and the check says so.
    let outcome = check(&sandbox.dir, CheckMode::Working);
    assert_eq!(
        judged(&outcome).report.findings,
        [agents(AgentsFinding::UnshippedDeletedUnstaged, stray, None)]
    );
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Working);
    assert!(!judged(&outcome).failed(), "{:?}", outcome.end);
}

/// The claim: `commits` does not compare a commit's installed files, so a commit holding a file of
/// the installer's namespace that the running version does not ship is judged on its message and
/// its documents alone, while `check` on the working tree still reports it. Per
/// `design@check@only-check-compares-installed-files`. Mutation: giving the per-commit inputs the
/// installed set fails the range.
#[test]
fn commits_does_not_compare_installed_files_and_check_does() {
    let history = History::new("commit-installed");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // The harness is declared after the base commit: the range is judged with nothing of the
    // shipped set installed, which `check` reports and `commits` does not.
    let manifest = std::fs::read_to_string(history.dir.join("knowledge-architect.toml"))
        .expect("the manifest");
    history.write(
        "knowledge-architect.toml",
        &manifest.replace("harness = []", "harness = [\"claude\"]"),
    );
    history.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\nCLAUDE.local.md\n",
    );
    let older = ".claude/agents/knowledge-architect-older.md";
    history.write(older, "an installed file of another version\n");
    history.commit("An installed file of another version is committed\n");
    let range = runner::commits(&history.dir, &format!("{base}..HEAD")).expect("commits runs");
    assert!(!range.failed(), "{:?}", range.findings);
    let outcome = check(&history.dir, CheckMode::Working);
    let unshipped = agents(
        AgentsFinding::Unshipped { shipper: SHIPPER },
        older,
        Some(Fix::Remove {
            path: PathBuf::from(older),
        }),
    );
    let findings = &judged(&outcome).report.findings;
    assert!(findings.contains(&unshipped), "{findings:#?}");
}

/// The claim: under `harness = []` a component owes no CLAUDE.md, the namespace is walked like any
/// other path, and the install writes and deletes nothing. Mutations: requiring the compiled
/// document set regardless of the harness, or running the install without its harness guard,
/// each fail a case.
#[test]
fn no_harness_owes_no_claude_md_and_installs_nothing() {
    let kept = ".claude/agents/knowledge-architect-kept.md";
    let sandbox = Sandbox::seeded(
        "no-harness",
        "minimal",
        &[(kept, "# A file the project keeps\n")],
    );
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    assert!(manifest.contains("[agents]\nharness = []\n"), "{manifest}");
    std::fs::remove_file(sandbox.path("CLAUDE.md")).expect("the root CLAUDE.md is removed");
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Working);
    assert!(!judged(&outcome).failed(), "{:?}", outcome.end);
    assert_eq!(
        runner::install(&sandbox.dir).expect("the install runs"),
        InstallOutcome::NoHarness
    );
    assert!(sandbox.path(kept).exists());
}

/// The claim: the check and the install receive the files this version ships. Before the install,
/// the check reports each one not listed, with the install's write as its fix; the install writes
/// each of them, rendered with the project's command, here the default; then the
/// check passes. Per `design@check@installed-files-compared-by-bytes`. Rendering with a declared
/// command is a unit test of `agents`. Mutations: handing `Gathered` an empty set instead of
/// `agents::shipped` lets the first check pass; handing the install an empty set writes nothing.
#[test]
fn the_check_and_the_install_receive_the_shipped_set() {
    assert!(
        !FILES.is_empty(),
        "this version ships no file, so the test proves nothing"
    );
    let sandbox = Sandbox::new("shipped-set", "minimal");
    sandbox.serve_claude();
    let outcome = check(&sandbox.dir, CheckMode::Working);
    let mut expected: Vec<Finding> = FILES
        .iter()
        .map(|(rel, _)| {
            agents(
                AgentsFinding::ShippedNotListed { shipper: SHIPPER },
                rel,
                write(&sandbox.dir, rel),
            )
        })
        .collect();
    sort_by_source(&mut expected, Finding::source);
    assert_eq!(judged(&outcome).report.findings, expected);
    let installed = runner::install(&sandbox.dir).expect("the install runs");
    let InstallOutcome::Installed {
        mut written,
        deleted,
        ..
    } = installed
    else {
        panic!("the harness is served: {installed:?}");
    };
    written.sort();
    let mut shipped_paths: Vec<PathBuf> = FILES.iter().map(|(rel, _)| PathBuf::from(rel)).collect();
    shipped_paths.sort();
    assert_eq!(written, shipped_paths);
    assert!(deleted.is_empty(), "{deleted:?}");
    for (rel, template) in FILES {
        let installed = std::fs::read_to_string(sandbox.path(rel)).expect("an installed file");
        assert_eq!(
            installed,
            template
                .replace("{{command}}", "klarch")
                .replace("\r\n", "\n"),
            "{rel}"
        );
    }
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Working);
    assert!(!judged(&outcome).failed(), "{:?}", outcome.end);
}

/// The claim: `check --fix` installs an installed file that differs from the shipped text, lists
/// it as the one file it fixed, and the run passes. Mutation checked: in `check` of
/// `path@check@src/check/agents.rs`, the fix of `ShippedDiffers`, `write(),` made `None,`; caught.
#[test]
fn check_fix_installs_a_differing_installed_file() {
    let sandbox = Sandbox::new("fix-installed", "minimal");
    sandbox.serve_claude();
    runner::install(&sandbox.dir).expect("the install runs");
    let rel = first_shipped();
    sandbox.write(rel, "an edit the install overwrites\n");
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Working);
    assert_eq!(
        judged(&outcome).report.findings,
        [agents(
            AgentsFinding::ShippedDiffers { shipper: SHIPPER },
            rel,
            write(&sandbox.dir, rel)
        )]
    );
    let fixed = check(&sandbox.dir, CheckMode::Fix);
    assert_eq!(fixed.fixed, [FixedFile::Installed(PathBuf::from(rel))]);
    assert!(!judged(&fixed).failed(), "{:?}", fixed.end);
}

/// The claim: `check --fix` over a tree that stops at phases 1 to 3 writes nothing, an installed
/// file and a stale generated file included, and its judgement is the stop, per
/// `design@check@fixes-after-a-full-check`: the fixes are those a full check's findings carry, and a
/// stopped run carries none. Mutation checked: in `foundation` of
/// `path@model@src/phases.rs`, the phase-2 stop's `if !findings.is_empty() {` made `if false {`
/// writes the installed file and the index; caught. The gate of `fix_then_check` made `if false {`
/// survives, since no finding of a stopped run carries a fix: it guards no write here.
#[test]
fn check_fix_over_a_stopped_tree_writes_nothing() {
    let sandbox = harnessed("fix-before-the-gate");
    let rel = first_shipped();
    sandbox.write(rel, "an edit\n");
    retitle_the_issue(&sandbox);
    std::fs::remove_file(sandbox.path("README.md")).expect("a required document");
    sandbox.stage();
    let index = std::fs::read(sandbox.path("docs/open-issues/index.md")).expect("the index");
    let outcome = check(&sandbox.dir, CheckMode::Fix);
    assert_eq!(outcome.fixed, []);
    let judgement = judged(&outcome);
    assert_eq!(judgement.report.phase, Phase::Tree);
    assert!(judgement.failed());
    assert_eq!(
        std::fs::read_to_string(sandbox.path(rel)).expect("the installed file"),
        "an edit\n"
    );
    assert_eq!(
        std::fs::read(sandbox.path("docs/open-issues/index.md")).expect("the index"),
        index,
        "no generated file is written"
    );
}

/// The claim: an installed file that differs is a finding of the last phase, listed first, with a
/// reference finding of the same tree after it: the run's findings are in the order `render`
/// prints them, the family `agents` first. Mutation checked: `foundation` of the checks stopping
/// on the family's findings lists the install finding alone, in phase 2.
#[test]
fn a_differing_installed_file_is_listed_beside_a_reference_finding() {
    let sandbox = harnessed("installed-differs");
    let rel = first_shipped();
    sandbox.write(rel, "an edit\n");
    sandbox.write("docs/note.md", UNRESOLVED_NOTE);
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Working);
    let report = &judged(&outcome).report;
    assert_eq!(report.phase, Phase::Content);
    assert_eq!(report.findings.len(), 2, "{:#?}", report.findings);
    assert_eq!(
        report.findings[0],
        agents(
            AgentsFinding::ShippedDiffers { shipper: SHIPPER },
            rel,
            write(&sandbox.dir, rel)
        )
    );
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

/// The claim: a shipped file deleted with the deletion staged is a finding of the last phase, and a
/// reference to the skill it defined is reported beside it as unresolved, since the model is built
/// over the tree as it is; the reference's repair, rendered against the run's context, names the
/// install, which is the claim the text carries. Mutations checked: `foundation` of the checks
/// stopping on the family's findings lists the install finding alone, in phase 2; in
/// `missing_owner_repair` of `path@model@src/resolver.rs`,
/// `if name.starts_with(crate::manifest::OWNED_PREFIX) {` made `if false {`, caught by the last
/// assertion.
#[test]
fn a_missing_shipped_file_is_listed_beside_the_references_to_what_it_defined() {
    let sandbox = harnessed("installed-missing");
    let (rel, name) = FILES
        .iter()
        .find_map(|(path, _)| {
            let name = path
                .strip_prefix(".claude/skills/")?
                .strip_suffix("/SKILL.md")?;
            Some((*path, name))
        })
        .expect("this version ships a skill");
    sandbox.write("docs/note.md", &format!("See `skill@{name}`.\n"));
    std::fs::remove_file(sandbox.path(rel)).expect("the installed skill");
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Working);
    let judgement = judged(&outcome);
    let report = &judgement.report;
    assert_eq!(report.phase, Phase::Content);
    assert!(
        report.findings.contains(&agents(
            AgentsFinding::ShippedNotListed { shipper: SHIPPER },
            rel,
            write(&sandbox.dir, rel)
        )),
        "{:#?}",
        report.findings
    );
    let span = format!("skill@{name}");
    let reference = report
        .findings
        .iter()
        .find(|f| {
            matches!(
                f,
                Finding::References(Found {
                    kind: ReferencesFinding::Unresolved { span: s, .. },
                    ..
                }) if *s == span
            )
        })
        .unwrap_or_else(|| panic!("the reference is unresolved: {:#?}", report.findings));
    assert_eq!(reference.path(), Some(Path::new("docs/note.md")));
    let (_, action) = reference.texts(&judgement.context);
    assert!(
        action.contains("run `install-agent-skills` if the installed skill is missing"),
        "{action}"
    );
}

/// A copy of `minimal` serving the harness, with its first shipped file edited and its issue
/// retitled, so that its install is stale and its issue index too; staged.
fn stale_install_and_index(tag: &str) -> Sandbox {
    let sandbox = harnessed(tag);
    sandbox.write(first_shipped(), "an edit\n");
    retitle_the_issue(&sandbox);
    sandbox.stage();
    sandbox
}

/// Retitle the mock's issue, so that its index is stale.
fn retitle_the_issue(sandbox: &Sandbox) {
    let issue = std::fs::read_to_string(sandbox.path(FIX_ISSUE)).expect("the mock's issue");
    sandbox.write(
        FIX_ISSUE,
        &issue.replace(
            "# The mock has one issue so the register is not empty",
            "# A retitled issue",
        ),
    );
}

/// The claim: `index` writes over a stale install, since the family is no part of the gate of
/// phases 1 to 3: it rewrites the issue index, which then lists the retitled issue. Mutation
/// checked: the foundation of the gate stopping on the family refuses the run and writes nothing.
#[test]
fn index_writes_over_a_stale_install() {
    let sandbox = stale_install_and_index("index-stale-install");
    let outcome = runner::index(&sandbox.dir, IndexMode::Working).expect("index runs");
    assert!(
        outcome.files.contains(&(
            PathBuf::from("docs/open-issues/index.md"),
            IndexState::Rewritten
        )),
        "{:?}",
        outcome.files
    );
    assert_eq!(outcome.failure, None);
    let index = std::fs::read_to_string(sandbox.path("docs/open-issues/index.md"))
        .expect("the register's index");
    assert!(index.contains("A retitled issue"), "{index}");
}

/// The claim: `index --staged` writes into git's index over a stale install staged, the issue index
/// alone. Mutation checked: the foundation of `commit_tree` stopping on the family refuses the run
/// and stages nothing.
#[test]
fn index_staged_writes_over_a_stale_install() {
    let sandbox = stale_install_and_index("index-staged-stale-install");
    let before = index_lines(&sandbox);
    let outcome = runner::index(&sandbox.dir, IndexMode::Staged).expect("index --staged runs");
    let written: Vec<&(PathBuf, IndexState)> = outcome
        .files
        .iter()
        .filter(|(_, state)| *state != IndexState::Current)
        .collect();
    assert_eq!(
        written,
        [&(
            PathBuf::from("docs/open-issues/index.md"),
            IndexState::Staged
        )]
    );
    let changed: Vec<String> = changed_lines(&before, &index_lines(&sandbox))
        .into_iter()
        .map(|l| l.split('\t').nth(1).unwrap_or_default().to_string())
        .collect();
    assert_eq!(changed, vec!["docs/open-issues/index.md".to_string()]);
    assert_eq!(outcome.failure, None);
}

/// The claim: on a harnessed tree the check passes, and `check --fix` fixes nothing, touches
/// nothing and passes. Mutation checked: putting every listed shipped file in the repairs, whatever
/// its bytes, lists them in `fixed`.
#[test]
fn check_fix_on_a_clean_harnessed_tree_is_a_plain_check() {
    let sandbox = harnessed("fix-harnessed");
    let before = tree_bytes(&sandbox.path(".claude"));
    let plain = check(&sandbox.dir, CheckMode::Working);
    assert!(!judged(&plain).failed(), "{:?}", plain.end);
    let fixed = check(&sandbox.dir, CheckMode::Fix);
    assert_eq!(fixed.fixed, []);
    assert!(!judged(&fixed).failed(), "{:?}", fixed.end);
    assert_eq!(tree_bytes(&sandbox.path(".claude")), before);
}

/// The claim: `check --fix` never deletes a file of the installer's namespace that git does not
/// list, such as an ignored editor swap file the check never reports. Mutation checked: judging
/// the namespace from the filesystem, as the install does, deletes it.
#[test]
fn check_fix_never_deletes_an_ignored_file_in_the_namespace() {
    let sandbox = harnessed("fix-ignored");
    sandbox.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\n*.swp\nCLAUDE.local.md\n",
    );
    let swap = ".claude/skills/knowledge-architect-design/.SKILL.md.swp";
    sandbox.write(swap, "my unsaved edits\n");
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Fix);
    assert_eq!(outcome.fixed, []);
    assert!(!judged(&outcome).failed(), "{:?}", outcome.end);
    assert!(sandbox.path(swap).exists());
}

/// The claim: `check --fix` deletes an unshipped file git lists in the namespace and lists the
/// removal; the deletion is unstaged, so the check reports it in the last phase, which the run
/// reaches, so the stale generated file is written in that same run; after `git add` a second run
/// passes. Mutations checked: dropping the removal fails it; stopping `foundation` on the
/// family's findings leaves the index unwritten. Not counting a removal as a write survives here:
/// it changes how the run ends only when a later write fails, which this case does not reach.
#[test]
fn check_fix_removes_an_unshipped_file_and_writes_the_generated_files_in_that_run() {
    let sandbox = harnessed("fix-removed");
    let stray = ".claude/agents/knowledge-architect-retired.md";
    sandbox.write(stray, "a file an older version shipped\n");
    retitle_the_issue(&sandbox);
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Fix);
    assert_eq!(
        outcome.fixed,
        [
            FixedFile::RemovedInstalled(PathBuf::from(stray)),
            FixedFile::Regenerated(PathBuf::from("docs/open-issues/index.md")),
        ]
    );
    let report = &judged(&outcome).report;
    assert_eq!(report.phase, Phase::Content);
    assert_eq!(
        report.findings,
        [agents(AgentsFinding::UnshippedDeletedUnstaged, stray, None)]
    );
    assert!(!sandbox.path(stray).exists());
    let index = std::fs::read_to_string(sandbox.path("docs/open-issues/index.md"))
        .expect("the register's index");
    assert!(index.contains("A retitled issue"), "{index}");
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Fix);
    assert_eq!(outcome.fixed, []);
    assert!(!judged(&outcome).failed(), "{:?}", outcome.end);
}

/// The claim: when a write fails after another file was written, `check --fix` lists what it
/// wrote, every file of it installed, and ends with no judgement, its message naming the path
/// that refused the write. The write fails because a file stands where the last shipped file's
/// directory goes. Mutation checked: dropping the error fails it. The exit code that ending
/// takes is `binary.rs`'s test of the same name.
#[test]
fn check_fix_exits_one_when_a_write_fails_after_a_write() {
    let sandbox = Sandbox::new("fix-partway", "minimal");
    sandbox.serve_claude();
    let (last, _) = FILES.last().expect("this version ships a file");
    let parent = Path::new(last)
        .parent()
        .and_then(Path::to_str)
        .expect("the last shipped file sits in a directory");
    sandbox.write(parent, "a file where a directory goes\n");
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Fix);
    assert!(!outcome.fixed.is_empty(), "{outcome:?}");
    assert!(
        outcome
            .fixed
            .iter()
            .all(|f| matches!(f, FixedFile::Installed(_))),
        "{:?}",
        outcome.fixed
    );
    match &outcome.end {
        CheckEnd::Refused(message) | CheckEnd::NotJudged(message) => {
            assert!(message.contains(parent), "{message}")
        }
        CheckEnd::Judged(judgement) => panic!("the write failed: {judgement:?}"),
    }
}

/// The claim: when a write fails after another file was written, `install-agent-skills` returns
/// what it wrote before the failure, and the failure naming the path that refused the write, per
/// `design@check@fix-exit-code-after-a-write`. The write fails because a directory stands at the
/// last shipped file's path, after the files before it in the shipped order. Mutation checked: the
/// failure returned as an `Err` whatever was written fails it. The exit code is `binary.rs`'s test
/// of the same name.
#[test]
fn install_lists_what_it_wrote_when_a_write_fails_after_a_write() {
    let sandbox = Sandbox::new("install-partway", "minimal");
    sandbox.serve_claude();
    let (last, _) = FILES.last().expect("this version ships a file");
    std::fs::create_dir_all(sandbox.path(last)).expect("a directory in the file's place");
    match runner::install(&sandbox.dir) {
        Ok(InstallOutcome::Installed {
            written,
            failure: Some(message),
            ..
        }) => {
            assert!(!written.is_empty(), "{message}");
            assert!(message.contains(last), "{message}");
        }
        other => panic!("the install writes, then fails: {other:?}"),
    }
}

/// An installed project holding an unshipped skill of the installer's namespace in each of
/// `names`, each in a directory of its own, the last made read-only, so its removal fails; `None`
/// where the permissions do not bind the user, such as root.
#[cfg(unix)]
fn unshipped_skills_the_last_read_only(name: &str, names: &[&str]) -> Option<Sandbox> {
    use std::os::unix::fs::PermissionsExt;
    let sandbox = Sandbox::new(name, "minimal");
    sandbox.serve_claude();
    runner::install(&sandbox.dir).expect("the first install runs");
    let mut last = None;
    for skill in names {
        let dir = sandbox.path(&format!(".claude/skills/{skill}"));
        std::fs::create_dir_all(&dir).expect("the skill's directory");
        std::fs::write(dir.join("SKILL.md"), "unshipped\n").expect("the skill");
        last = Some(dir);
    }
    let last = last.expect("a skill named");
    std::fs::set_permissions(&last, std::fs::Permissions::from_mode(0o555)).expect("read-only");
    if std::fs::write(last.join("probe"), "").is_ok() {
        std::fs::set_permissions(&last, std::fs::Permissions::from_mode(0o755)).expect("writable");
        return None;
    }
    Some(sandbox)
}

/// The claim: an install whose removal fails after another removal lists what it removed, with the
/// failure, and returns no `Err`, as a write that fails after a write does. Mutation checked: in
/// `install_agent_skills`, the guard `done.written.is_empty() && done.deleted.is_empty()` made
/// `done.written.is_empty()`, which returns an `Err` after the removal; caught.
#[cfg(unix)]
#[test]
fn install_lists_what_it_removed_when_a_removal_fails_after_a_removal() {
    let names = ["knowledge-architect-aaa", "knowledge-architect-zzz"];
    let Some(sandbox) = unshipped_skills_the_last_read_only("install-remove-partway", &names)
    else {
        return;
    };
    let outcome = runner::install(&sandbox.dir);
    restore_writable(&sandbox, names[1]);
    match outcome {
        Ok(InstallOutcome::Installed {
            written,
            deleted,
            failure: Some(message),
            ..
        }) => {
            assert_eq!(written, Vec::<PathBuf>::new());
            assert_eq!(
                deleted,
                [PathBuf::from(
                    ".claude/skills/knowledge-architect-aaa/SKILL.md"
                )]
            );
            assert!(message.contains("knowledge-architect-zzz"), "{message}");
        }
        other => panic!("the install removes, then fails: {other:?}"),
    }
}

/// The claim: an install whose first removal fails, with nothing written or removed before it, is
/// a could-not-run `Err` naming the path, per `design@check@fix-exit-code-after-a-write`. Mutation
/// checked: in `install_agent_skills`, the guard made `false`, which returns the failure in the
/// outcome; caught.
#[cfg(unix)]
#[test]
fn install_whose_first_removal_fails_could_not_run() {
    let names = ["knowledge-architect-zzz"];
    let Some(sandbox) = unshipped_skills_the_last_read_only("install-remove-first", &names) else {
        return;
    };
    let outcome = runner::install(&sandbox.dir);
    restore_writable(&sandbox, names[0]);
    match outcome {
        Err(message) => assert!(message.contains("knowledge-architect-zzz"), "{message}"),
        other => panic!("the install could not run: {other:?}"),
    }
}

/// The directory of the skill `name` made writable again, so the sandbox's removal can delete it.
#[cfg(unix)]
fn restore_writable(sandbox: &Sandbox, name: &str) {
    use std::os::unix::fs::PermissionsExt;
    let dir = sandbox.path(&format!(".claude/skills/{name}"));
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).expect("writable");
}

/// The claim: a directory at the path of a shipped file is left alone by `check --fix` and named
/// by the run's finding on that path, whether git lists the path or not: the run is judged, writes
/// nothing over it, and its finding is the one whose repair handles a directory, with no fix, which
/// the install never applies over a directory. Mutations checked: the unlisted arm of `repairs`
/// writing over a directory fails the run; the listed-directory arm of the check reporting the file
/// as differing gives another variant.
#[test]
fn check_fix_leaves_a_directory_at_a_shipped_path_and_names_it() {
    let rel = first_shipped();
    for listed in [false, true] {
        let sandbox = harnessed(if listed {
            "fix-dir-listed"
        } else {
            "fix-dir-unlisted"
        });
        if !listed {
            sandbox.git(&["rm", "-q", "--cached", rel]);
        }
        std::fs::remove_file(sandbox.path(rel)).expect("the installed file");
        std::fs::create_dir_all(sandbox.path(rel)).expect("a directory in the file's place");
        let outcome = check(&sandbox.dir, CheckMode::Fix);
        assert_eq!(outcome.fixed, [], "listed {listed}");
        let kind = if listed {
            AgentsFinding::ShippedDirectory { shipper: SHIPPER }
        } else {
            AgentsFinding::ShippedNotListed { shipper: SHIPPER }
        };
        assert_eq!(
            judged(&outcome).report.findings,
            [agents(kind, rel, None)],
            "listed {listed}"
        );
        assert!(sandbox.path(rel).is_dir());
    }
}

/// The claim: a manifest holding a refused declaration makes `check --fix` write nothing, not even
/// the agent files, since the shipped text is rendered with the declared command; the run stops at
/// phase 1. Mutation checked: in `foundation` of `path@model@src/phases.rs`,
/// `if !complaints.is_empty() {` made `if false {` judges the last phase; caught. The early return
/// of `fix_then_check` made `if false {` survives, here and in the binary test this one was moved
/// from: the gate after it stops the run at phase 1 with no fix to apply.
#[test]
fn check_fix_over_a_refused_manifest_writes_nothing() {
    let sandbox = Sandbox::new("fix-refused", "minimal");
    sandbox.serve_claude();
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &format!("{manifest}\n[bogus]\nkey = 1\n"),
    );
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Fix);
    assert_eq!(outcome.fixed, []);
    let judgement = judged(&outcome);
    assert_eq!(judgement.report.phase, Phase::Resolution);
    assert!(judgement.failed());
    assert!(!sandbox
        .path(".claude/knowledge-architect/PRIMER.md")
        .exists());
}

/// The claim, per `design@check@import-on-first-line`: `install-agent-skills` says the primer is
/// not imported exactly when the root CLAUDE.md's first line, read as it is on disk, is not the
/// import line; not over a file that cannot be read as text, which `check` reports with its own
/// cause. Mutations: the condition made `if false` fails the second and third cases; the text
/// trimmed at its start fails the third; a failed read taken as an empty file fails the last.
#[test]
fn the_install_names_an_import_line_off_the_first_line_and_nothing_else() {
    let history = History::new("install-import-line");
    tiny_project_serving_claude(&history);
    let not_imported = |history: &History| match runner::install(&history.dir) {
        Ok(InstallOutcome::Installed {
            primer_not_imported,
            ..
        }) => primer_not_imported,
        other => panic!("the install runs: {other:?}"),
    };
    assert!(!not_imported(&history));
    for text in [
        "# tiny\n\n@.claude/knowledge-architect/PRIMER.md\n",
        "    @.claude/knowledge-architect/PRIMER.md\n\n# tiny\n",
    ] {
        history.write("CLAUDE.md", text);
        assert!(not_imported(&history), "{text:?}");
    }
    history.write_bytes(
        "CLAUDE.md",
        b"@.claude/knowledge-architect/PRIMER.md\n\n# tiny\n\ncaf\xe9\n",
    );
    assert!(!not_imported(&history));
}

/// The claim, per `design@model@section-homes-carry-slugs`: a project skill with a level-two
/// heading that carries no slug fails the check, with the finding on that heading whose repair is
/// to end it with its slug, which its variant renders. Mutations checked, in
/// `path@model@src/entity.rs`: the arm `Observation::Heading { level: 2, text }` made
/// `level: 7`, which raises nothing, and the finding's line made `l.line + 1`; each caught. The
/// mutation the binary test named, the repair's text emptied, is of the renderer, which this
/// comparison of variants does not reach.
#[test]
fn an_unslugged_heading_of_a_project_skill_is_reported_with_its_repair() {
    let sandbox = harnessed("unslugged-skill");
    let skill = ".claude/skills/tiny-own/SKILL.md";
    sandbox.write(
        skill,
        "---\nname: tiny-own\ndescription: a project skill\n---\n# Own\n\n## A section\n",
    );
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Working);
    let report = &judged(&outcome).report;
    assert_eq!(
        report.findings,
        [Finding::Model(ModelFinding::Entities(Found::at(
            EntityFinding::UnsluggedSection {
                text: "A section".to_string(),
                file: SectionFile::Skill,
            },
            skill,
            7
        )))]
    );
}

/// The claim: a walk row that skips the installer's namespace leaves `check` and `commits` judging
/// one tree alike, both reading the installed copies for definitions. Mutation checked: `read_tree`
/// fetching no installed blob a walk row skips makes `commits` report the primer's section missing.
#[test]
fn a_skipped_installed_namespace_defines_alike_under_check_and_commits() {
    let history = History::new("skipped-installed");
    tiny_project_serving_claude(&history);
    runner::install(&history.dir).expect("install the full suite for the live comparison");
    history.write(
        "knowledge-architect.toml",
        "[project]\nname = \"tiny\"\ncomponents = []\n\n\
         [walk]\nskip-dirs = [\".claude/knowledge-architect\"]\nskip-files = []\nexclude = []\n\n\
         [agents]\nharness = [\"claude\"]\n",
    );
    let base = history.commit("The project is created\n");
    history.write(
        "docs/rejected.md",
        "# tiny — rejected designs\n\nNothing has lost yet; see `primer@room-to-judge`.\n",
    );
    history.commit("Cite a section of the primer\n");
    let outcome = check(&history.dir, CheckMode::Working);
    assert!(!judged(&outcome).failed(), "{:?}", outcome.end);
    let range = runner::commits(&history.dir, &format!("{base}..HEAD")).expect("commits runs");
    assert!(!range.failed(), "{:?}", range.findings);
}

/// The claim: the bare-name lint reports under the `claude` harness and nothing under
/// `harness = []`, where no skill is an entity. Mutation checked: the skills' definitions taken
/// whatever the harness makes the unharnessed copy report the span.
#[test]
fn a_bare_skill_name_is_silent_under_no_harness() {
    let plant = |sandbox: &Sandbox| {
        sandbox.write(
            ".claude/skills/tiny-own/SKILL.md",
            "---\nname: tiny-own\ndescription: a project skill\n---\n# Own\n",
        );
        sandbox.write(
            "README.md",
            &format!(
                "{}\nRun `tiny-own`.\n",
                std::fs::read_to_string(sandbox.path("README.md")).expect("the README")
            ),
        );
        sandbox.stage();
    };
    let harnessed = harnessed("bare-skill-harnessed");
    plant(&harnessed);
    let outcome = check(&harnessed.dir, CheckMode::Working);
    let findings = &judged(&outcome).report.findings;
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert!(
        matches!(
            &findings[0],
            Finding::References(Found {
                kind: ReferencesFinding::IdOutsideForm { id, how: IdForm::Bare, forms, .. },
                ..
            }) if id == "tiny-own" && *forms == ["skill@tiny-own"]
        ),
        "{findings:#?}"
    );
    assert_eq!(findings[0].path(), Some(Path::new("README.md")));
    let bare = Sandbox::new("bare-skill-unharnessed", "minimal");
    plant(&bare);
    let outcome = check(&bare.dir, CheckMode::Working);
    assert!(!judged(&outcome).failed(), "{:?}", outcome.end);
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

/// The claim: `check --staged` compares the staged installed files against the shipped set, as
/// `check` does on disk, and its report holds the checker's directories and their file count
/// `check`'s holds, which the `checker source:` line prints.
#[test]
fn check_staged_compares_the_staged_installed_files_and_names_the_checker_source() {
    let sandbox = Sandbox::new("staged-installed", "dirhome");
    sandbox.serve_claude();
    runner::install(&sandbox.dir).expect("the install runs");
    commit_all(&sandbox, "the base, installed");
    let primer = ".claude/knowledge-architect/PRIMER.md";
    let shipped = std::fs::read_to_string(sandbox.path(primer)).expect("the primer");
    sandbox.write(
        primer,
        &format!("{shipped}\nA line the version does not ship.\n"),
    );
    sandbox.git(&["add", primer]);
    sandbox.write(primer, &shipped);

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
    // The one finding is the staged primer's: every other installed file is staged as shipped.
    assert_eq!(
        staged.findings,
        [agents(
            AgentsFinding::ShippedDiffers { shipper: SHIPPER },
            primer,
            write(&sandbox.dir, primer)
        )]
    );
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

/// The claim, per `design@check@staged-check-semantics`: `check --staged` compares every staged
/// installed file, a workflow script that a walk row skips included, as `check` compares it on
/// disk. Mutation checked: `read_tree` reading under the index only the installed files whose
/// name ends in `.md` reports each shipped workflow as differing.
#[test]
fn check_staged_compares_an_installed_file_a_walk_row_skips() {
    let sandbox = harnessed("staged-skipped-installed");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    // Asserted, since a row missed by the replacement leaves this test the existing staged one,
    // which the mutation survives.
    assert_eq!(
        manifest.matches("skip-dirs = [\"build\"]").count(),
        1,
        "{manifest}"
    );
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-dirs = [\"build\"]",
            "skip-dirs = [\"build\", \".claude/workflows\"]",
        ),
    );
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Staged);
    assert!(!judged(&outcome).failed(), "{:?}", outcome.end);
    let (workflow, template) = FILES
        .iter()
        .find(|(path, _)| path.starts_with(".claude/workflows/"))
        .expect("this version ships a workflow");
    sandbox.write(workflow, &format!("{template}\n// an edit\n"));
    sandbox.git(&["add", workflow]);
    let outcome = check(&sandbox.dir, CheckMode::Staged);
    assert_eq!(
        judged(&outcome).report.findings,
        [agents(
            AgentsFinding::ShippedDiffers { shipper: SHIPPER },
            workflow,
            write(&sandbox.dir, workflow)
        )]
    );
}

/// The claim: a symbolic link in the installer's namespace that a `skip-files` row keeps is
/// still judged by the installed-file check, which reads the namespace whatever the walk rows
/// say: the row silences the link's own finding and no other, so the run's one finding is the
/// unshipped one. Ownership is decided by the name, per `design@check@owned-namespace-check`, and
/// the installed files are outside the walk, so no walk row governs them, per
/// `design@check@installed-files-outside-the-walk`. Mutation checked: `from_listing` leaving a
/// link out of `installed` at the owned test makes the stray pass.
#[test]
fn a_link_in_the_installers_namespace_a_skip_row_keeps_is_still_judged() {
    let sandbox = harnessed("owned-link");
    let link = ".claude/agents/knowledge-architect-linked.md";
    link_file("../../notes/a.md", sandbox.path(link));
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-files = [\"notes/generated.md\"]",
            &format!("skip-files = [\"{link}\", \"notes/generated.md\"]"),
        ),
    );
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Working);
    let findings = &judged(&outcome).report.findings;
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert!(
        matches!(
            &findings[0],
            Finding::Agents(Found {
                kind: AgentsFinding::Unshipped { .. },
                ..
            })
        ),
        "{findings:#?}"
    );
    assert_eq!(findings[0].path(), Some(Path::new(link)));
}

/// The claim: `check --fix` removes the skill directory its deletion of an unshipped skill left
/// empty, as the install does, and the run ends failed on that deletion alone, which is unstaged. Mutation checked: `apply` not calling `remove_empty_owned_dirs`
/// leaves the directory.
#[test]
fn check_fix_removes_the_skill_directory_its_deletion_empties() {
    let sandbox = harnessed("fix-empty-skill");
    let stray = ".claude/skills/knowledge-architect-retired/SKILL.md";
    sandbox.write(stray, "a skill an older version shipped\n");
    sandbox.stage();
    let outcome = check(&sandbox.dir, CheckMode::Fix);
    assert_eq!(
        outcome.fixed,
        [FixedFile::RemovedInstalled(PathBuf::from(stray))]
    );
    assert!(!sandbox
        .path(".claude/skills/knowledge-architect-retired")
        .exists());
    let findings = &judged(&outcome).report.findings;
    assert!(
        matches!(
            findings.as_slice(),
            [Finding::Agents(found)] if found.kind == AgentsFinding::UnshippedDeletedUnstaged
        ),
        "{findings:?}"
    );
}

/// The claim: the refusal of a partial commit's mismatch comes before every write, per
/// `design@check@fixes-after-a-full-check` and `design@check@fix-refusal-mixed-state`: a run with an
/// installed file to repair that refuses ends refused, fixes nothing, and writes neither that file
/// nor a generated one. Mutation checked: the installed fixes applied before the refusal write the
/// primer. The exit code of the refusal is `binary.rs`'s test of the same name.
#[test]
fn fix_refuses_before_the_installed_repairs_with_exit_two() {
    let sandbox = Sandbox::new("fix-differs-installed", "dirhome");
    sandbox.serve_claude();
    runner::install(&sandbox.dir).expect("the install runs");
    commit_all(&sandbox, "the base, installed");
    let primer = ".claude/knowledge-architect/PRIMER.md";
    let edited = "A primer the version does not ship.\n";
    sandbox.write(primer, edited);
    sandbox.write("docs/open-issues/staged-entry.md", STAGED_ENTRY);
    sandbox.git(&["add", "docs/open-issues/staged-entry.md"]);
    sandbox.write("docs/open-issues/working-entry.md", WORKING_ENTRY);
    let index = std::fs::read(sandbox.path("docs/open-issues/index.md")).expect("the index");
    let outcome = check(&sandbox.dir, CheckMode::Fix);
    assert_eq!(outcome.fixed, []);
    assert!(
        matches!(outcome.end, CheckEnd::Refused(_)),
        "{:?}",
        outcome.end
    );
    assert_eq!(
        std::fs::read_to_string(sandbox.path(primer)).expect("the primer"),
        edited
    );
    assert_eq!(
        std::fs::read(sandbox.path("docs/open-issues/index.md")).expect("the index"),
        index,
        "no generated file is written"
    );
}

/// The claim: `install-agent-skills` over a manifest holding a declaration the tool refused is a
/// could-not-run that installs nothing. Mutation checked: in `install_agent_skills` of
/// `path@check@src/commands/mod.rs`, `if !manifest.complaints().is_empty() {` made `if false {`,
/// which installs the shipped set. Its exit code and its message are `binary.rs`'s test of the
/// same name.
#[test]
fn install_agent_skills_refuses_a_manifest_holding_a_refused_declaration() {
    let sandbox = Sandbox::new("install-refused", "core");
    sandbox.serve_claude();
    let path = sandbox.path("knowledge-architect.toml");
    let manifest = std::fs::read_to_string(&path).expect("the manifest");
    std::fs::write(&path, format!("{manifest}\n[rules]\nkept = true\n")).expect("a table added");
    sandbox.stage();
    let installed = runner::install(&sandbox.dir);
    assert!(installed.is_err(), "{installed:?}");
    assert!(!sandbox.path(".claude").exists(), "nothing is installed");
}

/// The claim: an install with nothing to write or remove still removes an empty directory of the
/// installer's namespace under `.claude/skills`, as every install did before the one applier wrote
/// its files. Mutation: the call of `remove_empty_owned_dirs` that ends `install_into` deleted
/// leaves the directory.
#[test]
fn an_install_with_nothing_to_change_removes_an_empty_owned_directory() {
    let sandbox = Sandbox::new("install-empty-dir", "minimal");
    sandbox.serve_claude();
    runner::install(&sandbox.dir).expect("the first install runs");
    let empty = sandbox.path(".claude/skills/knowledge-architect-left-empty/nested");
    std::fs::create_dir_all(&empty).expect("an empty owned directory");
    let installed = runner::install(&sandbox.dir).expect("the second install runs");
    let InstallOutcome::Installed {
        written, deleted, ..
    } = installed
    else {
        panic!("the harness is served: {installed:?}");
    };
    assert!(
        written.is_empty() && deleted.is_empty(),
        "{written:?} {deleted:?}"
    );
    assert!(
        !sandbox
            .path(".claude/skills/knowledge-architect-left-empty")
            .exists(),
        "the empty owned directory is left"
    );
}

/// The claim: `check --fix` with a fix of the installed set refuses, before any write, where
/// `.claude/skills` is a symbolic link, though no fix writes through it: the removal of the empty
/// directories of the namespace that ends such a fix would follow it. Here the link is ignored and
/// its shipped copies are current, so the one fix is the primer's. Mutation checked: in `apply`,
/// `refuse_a_link(root, Path::new(".claude/skills"), Kind::Installed)?;` removed; caught.
#[test]
fn check_fix_refuses_a_linked_skills_directory_it_would_tidy() {
    let sandbox = harnessed("fix-skills-link");
    let outside = tempfile::TempDir::with_prefix("klarch-skills-elsewhere-").expect("a scratch");
    sandbox.git(&["rm", "-r", "-q", "--cached", ".claude/skills"]);
    sandbox.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\n.claude/skills\n",
    );
    sandbox.git(&["add", ".gitignore"]);
    let target = outside.path().join("skills");
    std::fs::rename(sandbox.path(".claude/skills"), &target).expect("the skills moved out");
    crate::links::link_dir(&target, sandbox.path(".claude/skills"));
    let primer = ".claude/knowledge-architect/PRIMER.md";
    sandbox.write(primer, "A primer the version does not ship.\n");
    let outcome = check(&sandbox.dir, CheckMode::Fix);
    assert_eq!(outcome.fixed, []);
    assert!(
        matches!(&outcome.end, CheckEnd::Refused(why)
            if why.contains(".claude/skills is a symbolic link")),
        "{:?}",
        outcome.end
    );
    assert_eq!(
        std::fs::read_to_string(sandbox.path(primer)).expect("the primer"),
        "A primer the version does not ship.\n"
    );
}
