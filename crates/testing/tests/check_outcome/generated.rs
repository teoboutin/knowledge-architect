//! The generated files: what `check` finds on them in each reader, what `generate` and
//! `generate --staged` write and refuse, what `check --fix` writes and refuses on them, and the
//! declared Directory registers.
//!
//! Register indexes are no longer generated, so the generated files here are the ones that remain:
//! a handbook's pages and root entry, which `check` and `check --staged` compare, and an assembled
//! changelog, which `commits` compares as well.

use std::path::{Path, PathBuf};

use knowledge_architect_check::commands::{
    CheckEnd, CheckMode, CheckOutcome, FixedFile, IndexMode, IndexOutcome, IndexState, Judgement,
};
use knowledge_architect_check::run::Phase;
use knowledge_architect_check::{
    CommitId, Finding, Fix, Found, GeneratedFinding, GeneratedRepair, Judged, LevelRepair,
    ModelFinding, ReferencesFinding, Region, RegistersFinding, RenderContext, Source,
};
use knowledge_architect_model::resolve::Cause;
use knowledge_architect_model::{
    EntityFinding, EntryRefusal, HeadingHome, Misplacement, TreeFinding,
};

use crate::links::link_file;
use crate::runner;
use crate::support::fixtures::*;
use crate::support::Sandbox;

/// The assembled changelog of a `changelog_project`.
const ASSEMBLED: &str = "ALL-CHANGES.md";

/// The changelog of the Component `lib` of a `changelog_project`.
const LIB_CHANGELOG: &str = "lib/CHANGELOG.md";

/// A changelog of `package` in the layout the manifest of a `changelog_project` determines, with
/// one entry of the next release.
fn crate_changelog(package: &str, entry: &str) -> String {
    format!(
        "# Changelog of {package}\n\nThis file holds the entries of this crate only. The changelog \
         of the whole project is ALL-CHANGES.md in its repository.\n\nCategories, in order: \
         Migration, New features.\n\n## Next release\n\n- New features, patch: {entry}.\n"
    )
}

/// A copy of `core` grown into a project of two changelog crates, the root's package and the
/// Component `lib`, whose manifest assembles their changelogs at `ASSEMBLED`, the file written by
/// `generate` and staged, so the tree passes. The assembled changelog is the generated file every
/// reader compares, `commits` included.
fn changelog_project(tag: &str) -> Sandbox {
    let sandbox = Sandbox::new(tag, "core");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    assert_eq!(manifest.matches("components = []").count(), 1, "{manifest}");
    sandbox.write(
        "knowledge-architect.toml",
        &format!(
            "{}\n[changelog]\nassembled = \"{ASSEMBLED}\"\n\
             categories = [\"Migration\", \"New features\"]\n",
            manifest.replace(
                "components = []",
                "components = [{ path = \"lib\", description = \"Test lib records\" }]"
            )
        ),
    );
    for (rel, text) in [
        ("lib/README.md", "# lib\n\nThe library crate.\n"),
        (
            "lib/docs/design.md",
            "# lib — design\n\nNo decision recorded yet.\n",
        ),
        (
            "lib/docs/rejected.md",
            "# lib — rejected designs\n\nNo design rejected yet.\n",
        ),
        (
            "lib/docs/tripwires.md",
            "# Tripwires — lib\n\nNo tripwire yet.\n",
        ),
        (
            "Cargo.toml",
            "[package]\nname = \"core-root\"\nversion.workspace = true\n\n[workspace]\n\
             members = [\"lib\"]\n\n[workspace.package]\nversion = \"0.1.0\"\n",
        ),
        (
            "lib/Cargo.toml",
            "[package]\nname = \"core-lib\"\nversion.workspace = true\n\
             include = [\"/src/**\", \"/CHANGELOG.md\"]\n",
        ),
    ] {
        sandbox.write(rel, text);
    }
    sandbox.write(
        "CHANGELOG.md",
        &crate_changelog("core-root", "the root adds"),
    );
    sandbox.write(
        LIB_CHANGELOG,
        &crate_changelog("core-lib", "the library adds"),
    );
    sandbox.stage();
    let outcome = runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    assert_eq!(outcome.failure, None);
    assert!(sandbox.path(ASSEMBLED).is_file(), "{outcome:?}");
    sandbox.stage();
    sandbox
}

/// A `handbook_project`, committed, whose method source is then edited twice: the first edit
/// staged, the second left in the working tree, so the two trees need different pages.
fn partial_commit(tag: &str) -> Sandbox {
    let sandbox = handbook_project(tag);
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, staged\n");
    sandbox.git(&["add", FIX_SOURCE]);
    sandbox.write(FIX_SOURCE, "# Measure, staged, then edited again\n");
    sandbox
}

/// The judgement a run reached, or a panic naming how it ended.
fn judgement(outcome: &CheckOutcome) -> &Judgement {
    outcome
        .judgement()
        .unwrap_or_else(|| panic!("a judged tree: {:?}", outcome.end))
}

/// `check` in `mode` over `dir`, which must run and reach a judgement.
fn judged(dir: &Path, mode: CheckMode) -> CheckOutcome {
    let outcome = runner::check(dir, mode).unwrap_or_else(|e| panic!("{mode:?} runs: {e}"));
    judgement(&outcome);
    outcome
}

/// The findings of `check` in `mode` over `dir`, with the context they render against.
fn findings(
    dir: &Path,
    mode: CheckMode,
) -> (Vec<Finding>, knowledge_architect_check::RenderContext) {
    let outcome = judged(dir, mode);
    let judgement = judgement(&outcome);
    (judgement.report.findings.clone(), judgement.context.clone())
}

/// A finding of phase 2 about `path` as a whole.
fn tree(kind: TreeFinding, path: &str) -> Finding {
    Finding::from(ModelFinding::from(Found::in_file(kind, path)))
}

/// A finding with its fix left out, for a claim to which the bytes a fix writes are incidental.
fn without_fix(finding: &Finding) -> Finding {
    match finding {
        Finding::Generated(found) => Finding::Generated(Found {
            fix: None,
            ..found.clone()
        }),
        other => other.clone(),
    }
}

/// The finding of the family `generated` on a missing file, its fix left out.
fn missing(path: &str) -> Finding {
    Finding::from(Found::in_file(
        GeneratedFinding::Missing {
            repair: GeneratedRepair::Index,
        },
        path,
    ))
}

/// The same finding as one commit's: its source names the commit.
fn of_commit(finding: &Finding, commit: &CommitId) -> Finding {
    let mut finding = finding.clone();
    finding
        .source_mut()
        .expect("a finding with a source")
        .set_commit(commit.clone());
    finding
}

/// HEAD's full object name in the sandbox.
fn head(sandbox: &Sandbox) -> CommitId {
    let out = sandbox
        .git_command(&["rev-parse", "HEAD"])
        .output()
        .expect("git runs");
    CommitId(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// A reference of `file`, on line `line`, that the resolver refuses for `cause`.
fn unresolved(file: &str, line: u32, span: &str, cause: Cause) -> Finding {
    Finding::from(Found::at(
        ReferencesFinding::Unresolved {
            span: span.to_string(),
            cause,
            file: PathBuf::from(file),
            goals_home: false,
            level: LevelRepair::default(),
        },
        file,
        line,
    ))
}

/// The findings of the family `references`, the others left out.
fn references(findings: &[Finding]) -> Vec<Finding> {
    findings
        .iter()
        .filter(|f| matches!(f, Finding::References(_)))
        .cloned()
        .collect()
}

/// A declared entry's name refused as an anchor.
fn entry_not_anchor(
    register: &str,
    name: &str,
    why: EntryRefusal,
    parent: &str,
    path: &str,
) -> Finding {
    tree(
        TreeFinding::EntryNotAnchor {
            register: register.to_string(),
            name: name.to_string(),
            why,
            parent: parent.to_string(),
        },
        path,
    )
}

/// The claim: a symlink at a generated path is told to leave and the file to be generated in its
/// place, not to be replaced by its target or kept by a walk row, in both readers: the variant is
/// the generated path's, not the one of a symlink at any walked name; and the repair it names makes
/// each reader pass.
#[test]
fn a_symlink_at_a_generated_path_is_told_to_make_way_for_the_generated_file() {
    let sandbox = changelog_project("symlink-generated");
    commit_all(&sandbox, "the base");
    let assembled = sandbox.path(ASSEMBLED);
    std::fs::remove_file(&assembled).expect("the assembled file removed");
    link_file("README.md", &assembled);
    sandbox.stage();
    for mode in [CheckMode::Working, CheckMode::Staged] {
        let (found, _) = findings(&sandbox.dir, mode);
        assert_eq!(
            found,
            vec![tree(
                TreeFinding::GeneratedSymlink {
                    path: PathBuf::from(ASSEMBLED)
                },
                ASSEMBLED
            )],
            "{mode:?}"
        );
    }

    // `-f`, since the link is staged over the committed file.
    sandbox.git(&["rm", "-q", "-f", ASSEMBLED]);
    let staged = runner::index(&sandbox.dir, IndexMode::Staged).expect("generate --staged runs");
    assert_eq!(staged.failure, None);
    assert!(
        !judgement(&judged(&sandbox.dir, CheckMode::Staged)).failed(),
        "the staged tree passes"
    );
    let working = runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    assert_eq!(working.failure, None);
    assert!(
        !judgement(&judged(&sandbox.dir, CheckMode::Working)).failed(),
        "the working tree passes"
    );
}

/// The claim: a symlink at a generated path is told to make way for the file that the project's
/// declared command writes, in each reader and in `commits`, so a finding's repair is rendered with
/// the command of the run. The claim is the repair a run's context renders, so the finding's texts
/// are rendered against the outcome's `context`. Mutation checked: in `working_tree` of
/// `path@check@src/commands/mod.rs`, the context's command made `klarch`; caught.
#[test]
fn a_symlink_at_a_generated_path_names_the_declared_command() {
    let sandbox = changelog_project("symlink-generated-command");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "name = \"core-mock\"\n",
            "name = \"core-mock\"\ncommand = \"probe klarch\"\n",
        ),
    );
    sandbox.write(
        "AGENTS.md",
        &include_str!("../projects/core/AGENTS.md").replace("klarch", "probe klarch"),
    );
    commit_all(&sandbox, "the base");
    let assembled = sandbox.path(ASSEMBLED);
    std::fs::remove_file(&assembled).expect("the assembled file removed");
    link_file("README.md", &assembled);
    sandbox.stage();
    for mode in [CheckMode::Working, CheckMode::Staged] {
        let (found, context) = findings(&sandbox.dir, mode);
        assert_eq!(context.command, "probe klarch", "{mode:?}");
        assert_eq!(found.len(), 1, "{mode:?}: {found:?}");
        let (_, action) = found[0].texts(&context);
        assert!(
            action.contains(
                "`probe klarch generate` writes it into the working tree, and \
                 `probe klarch generate --staged` into the index"
            ),
            "{mode:?}: {action}"
        );
    }
    commit_all(&sandbox, "A symlink where the assembled changelog belongs");
    let outcome = runner::commits(&sandbox.dir, "HEAD~1..HEAD").expect("commits runs");
    assert_eq!(outcome.context.command, "probe klarch");
    let on_the_file: Vec<&Finding> = outcome
        .findings
        .iter()
        .filter(|f| f.path() == Some(Path::new(ASSEMBLED)))
        .collect();
    assert_eq!(on_the_file.len(), 1, "{:?}", outcome.findings);
    let (_, action) = on_the_file[0].texts(&outcome.context);
    assert!(
        action.contains("`probe klarch generate` writes it into the working tree"),
        "{action}"
    );
}

/// The claim: a writer refuses over an incomplete model. `generate` over `unsound`, which stops at
/// phase 2, cannot run, and writes nothing.
#[test]
fn index_over_an_incomplete_model_refuses_and_writes_nothing() {
    let sandbox = Sandbox::new("index-refuses", "unsound");
    let before = tree_bytes(&sandbox.dir);
    let refused = runner::index(&sandbox.dir, IndexMode::Working);
    assert!(refused.is_err(), "{refused:?}");
    assert!(
        tree_bytes(&sandbox.dir) == before,
        "generate changed the tree"
    );
}

/// The claim: `check --fix` rewrites a stale generated file, lists it, and the run then passes,
/// so an edit cycle is one command; and the finding the run reports before carries as its fix the
/// bytes `--fix` writes. Mutation checked: skipping the write of the generated list leaves the
/// file stale, and the run fails.
///
/// The claim: the stale file's finding names the repair and no cause, per
/// `principle@finding-names-the-repair`. The claim is the repair a run's context renders, so the
/// finding's action is rendered against the outcome's `context` and compared whole: a cause
/// appended to it fails the test.
#[test]
fn check_fix_rewrites_a_stale_generated_file_and_the_run_passes() {
    let sandbox = stale_page("fix-stale");
    let (found, context) = findings(&sandbox.dir, CheckMode::Working);

    let outcome = judged(&sandbox.dir, CheckMode::Fix);
    assert_eq!(
        outcome.fixed,
        vec![FixedFile::Regenerated(PathBuf::from(FIX_PAGE))]
    );
    assert!(!judgement(&outcome).failed(), "{:?}", outcome.end);
    let page = std::fs::read_to_string(sandbox.path(FIX_PAGE)).expect("the page");
    assert!(page.contains("A retitled method"), "{page}");

    assert_eq!(
        found,
        vec![Finding::from(Found {
            kind: GeneratedFinding::OutOfDate {
                repair: GeneratedRepair::Index
            },
            source: Some(Source::file(PathBuf::from(FIX_PAGE), Some(Region::line(1)))),
            fix: Some(Fix::Write {
                path: PathBuf::from(FIX_PAGE),
                text: page,
            }),
        })]
    );
    assert_eq!(found[0].texts(&context).1, "run `klarch generate`");
}

/// The claim: the stale file's action names the command the project declares, not the
/// default one, so a project that runs the checker through its own command is told that one. The
/// claim is the repair a run's context renders, so the action is rendered against the outcome's
/// `context`. Mutation checked: in `working_tree` of `path@check@src/commands/mod.rs`, the context's
/// command made `klarch`; caught.
#[test]
fn the_stale_file_action_names_the_declared_command() {
    let sandbox = stale_page("stale-command");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "name = \"minimal\"\n",
            "name = \"minimal\"\ncommand = \"probe klarch\"\n",
        ),
    );
    sandbox.stage();
    let (found, context) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(context.command, "probe klarch");
    // Another generated file may name the command and be stale too; the page copies its retitled
    // source, so it is out of date from its first line.
    let stale = found
        .iter()
        .find(|f| f.path() == Some(Path::new(FIX_PAGE)))
        .unwrap_or_else(|| panic!("a finding on the page: {found:?}"));
    assert_eq!(
        without_fix(stale),
        Finding::from(Found::at(
            GeneratedFinding::OutOfDate {
                repair: GeneratedRepair::Index
            },
            FIX_PAGE,
            1
        ))
    );
    assert_eq!(stale.texts(&context).1, "run `probe klarch generate`");
}

/// The claim: a finding of phases 1 to 3 stops a `--fix` run before any generated file is
/// written, so no writer writes over an incomplete model. Mutation checked: removing the gate's
/// stop writes the page over the incomplete model.
#[test]
fn check_fix_writes_no_generated_file_over_an_incomplete_model() {
    let sandbox = stale_page("fix-incomplete");
    std::fs::remove_file(sandbox.path("docs/design.md")).expect("a register home is removed");
    sandbox.stage();
    let before = std::fs::read(sandbox.path(FIX_PAGE)).expect("the page");
    let outcome = judged(&sandbox.dir, CheckMode::Fix);
    let judgement = judgement(&outcome);
    assert_eq!(judgement.report.phase, Phase::Tree);
    assert!(judgement.failed());
    assert_eq!(outcome.fixed, Vec::new());
    assert_eq!(
        std::fs::read(sandbox.path(FIX_PAGE)).expect("the page"),
        before
    );
}

/// The claim: a generated destination that is a symlink is refused before anything is written,
/// naming the symlink, and nothing is written through it. Mutation checked: in
/// `check_destinations` of `path@check@src/commands/mod.rs`, the symlink refusal made `false &&`;
/// caught, the applier's own refusal of the link then ending the run as a could-not-run rather than
/// as the outcome's refusal.
#[test]
fn check_fix_refuses_a_symlinked_destination_and_writes_nothing() {
    let sandbox = stale_page("fix-symlink");
    let outside = sandbox.outside("outside.md");
    std::fs::write(&outside, "outside the project\n").expect("a file outside the project");
    std::fs::remove_file(sandbox.path(FIX_PAGE)).expect("the page is removed");
    link_file(&outside, sandbox.path(FIX_PAGE));
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-files = [\"notes/generated.md\"]",
            &format!("skip-files = [\"notes/generated.md\", \"{FIX_PAGE}\"]"),
        ),
    );
    sandbox.stage();
    let outcome = runner::check(&sandbox.dir, CheckMode::Fix).expect("the fix runs");
    assert_eq!(outcome.fixed, Vec::new());
    match &outcome.end {
        CheckEnd::Refused(why) => assert!(why.contains("symlink"), "{why}"),
        other => panic!("a refusal: {other:?}"),
    }
    assert_eq!(
        std::fs::read_to_string(&outside).expect("the outside file"),
        "outside the project\n"
    );
}

/// The claim: `check --fix` over a tree that stops at phases 1 to 3 ends with the judgement of the
/// stop, and refuses nothing a later step would refuse over the incomplete model, per
/// `design@check@fixes-after-a-full-check`. The case is a symlink at a generated path that no walk row
/// keeps out: it is a phase-2 finding, and the same path is one `check_destinations` refuses.
/// Mutation checked: in `fix_then_check` of `path@check@src/commands/mod.rs`, the stop
/// `if report.phase != crate::model::foundation::Phase::Content {` made `if false {` ends the run
/// with the destination's refusal; caught.
#[test]
fn check_fix_over_a_stopped_tree_ends_with_the_stop_and_refuses_nothing() {
    let sandbox = changelog_project("fix-stopped-symlink");
    commit_all(&sandbox, "the base");
    let assembled = sandbox.path(ASSEMBLED);
    std::fs::remove_file(&assembled).expect("the assembled file removed");
    link_file("README.md", &assembled);
    sandbox.stage();
    let outcome = judged(&sandbox.dir, CheckMode::Fix);
    assert_eq!(outcome.fixed, Vec::new());
    let report = &judgement(&outcome).report;
    assert_eq!(report.phase, Phase::Tree);
    assert_eq!(
        report.findings,
        vec![tree(
            TreeFinding::GeneratedSymlink {
                path: PathBuf::from(ASSEMBLED)
            },
            ASSEMBLED
        )]
    );
}

/// The claim: `generate --staged` names each generated file whose working copy is out of date for
/// the working tree, with the command that rewrites it, and names no other. The case named is a
/// source edit staged whole, after which the working copy of its page is stale for both trees; the
/// case not named is the partial commit the command serves, where the working copy holds the
/// working tree's page and the staged file the staged tree's.
#[test]
fn index_staged_names_a_working_copy_out_of_date_for_the_working_tree() {
    let sandbox = handbook_project("index-staged-stale");
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, edited\n");
    sandbox.git(&["add", FIX_SOURCE]);
    let outcome = runner::index(&sandbox.dir, IndexMode::Staged).expect("generate --staged runs");
    assert_eq!(outcome.out_of_date, vec![PathBuf::from(FIX_PAGE)]);
    assert_eq!(outcome.command, "klarch");
    // After `generate`, the working copy matches, and a second run names nothing.
    runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    let outcome = runner::index(&sandbox.dir, IndexMode::Staged).expect("generate --staged runs");
    assert_eq!(outcome.out_of_date, Vec::<PathBuf>::new());

    // A partial commit: one edit of the source staged, another left in the working tree, whose
    // page copies the second. The working copy is current for the working tree, so nothing is
    // named.
    commit_all(&sandbox, "the method is edited");
    sandbox.write(FIX_SOURCE, "# Measure, staged\n");
    sandbox.git(&["add", FIX_SOURCE]);
    sandbox.write(FIX_SOURCE, "# Measure, staged, then edited again\n");
    runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    let outcome = runner::index(&sandbox.dir, IndexMode::Staged).expect("generate --staged runs");
    assert!(
        outcome
            .files
            .iter()
            .any(|(_, state)| *state == IndexState::Staged),
        "{outcome:?}"
    );
    assert_eq!(
        outcome.out_of_date,
        Vec::<PathBuf>::new(),
        "a partial commit"
    );

    // A working copy that cannot be read is out of date as well.
    std::fs::remove_file(sandbox.path(FIX_ENTRY)).expect("the root entry");
    let outcome = runner::index(&sandbox.dir, IndexMode::Staged).expect("generate --staged runs");
    assert_eq!(
        outcome.out_of_date,
        vec![PathBuf::from(FIX_ENTRY)],
        "a deleted copy"
    );
}

/// The claim of `design@check@index-staged-write`: `generate --staged` changes exactly the staged
/// entries of the generated files whose staged bytes differ, a missing one included, and no
/// working-tree file. After it the staged tree passes, while the working tree still needs its own
/// generation.
#[test]
fn index_staged_stages_the_generated_files_and_touches_no_working_file() {
    let sandbox = handbook_project("index-staged");
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, staged\n");
    sandbox.git(&["add", FIX_SOURCE]);
    sandbox.write(FIX_INTRODUCTION, "Inspect the apparatus later.\n");
    // The root entry leaves the index, so it is a missing generated file of the staged tree.
    sandbox.git(&["rm", "-q", "--cached", FIX_ENTRY]);
    assert!(
        judgement(&judged(&sandbox.dir, CheckMode::Staged)).failed(),
        "the staged tree needs its generated files"
    );

    let files_before = working_files(&sandbox);
    let index_before = index_lines(&sandbox);
    let outcome = runner::index(&sandbox.dir, IndexMode::Staged).expect("generate --staged runs");
    assert_eq!(outcome.failure, None);
    let mut staged: Vec<&Path> = outcome
        .files
        .iter()
        .filter(|(_, state)| *state == IndexState::Staged)
        .map(|(path, _)| path.as_path())
        .collect();
    staged.sort();
    let mut expected = vec![Path::new(FIX_PAGE), Path::new(FIX_ENTRY)];
    expected.sort();
    assert_eq!(staged, expected, "{outcome:?}");
    let mut changed: Vec<String> = changed_lines(&index_before, &index_lines(&sandbox))
        .into_iter()
        .map(|l| l.split('\t').nth(1).unwrap_or_default().to_string())
        .collect();
    changed.sort();
    let mut expected = vec![FIX_PAGE.to_string(), FIX_ENTRY.to_string()];
    expected.sort();
    assert_eq!(
        changed, expected,
        "exactly the generated files whose staged bytes differed"
    );
    assert_eq!(
        working_files(&sandbox),
        files_before,
        "no working-tree file changes"
    );
    assert!(
        !judgement(&judged(&sandbox.dir, CheckMode::Staged)).failed(),
        "the staged tree passes"
    );
    let outcome = runner::index(&sandbox.dir, IndexMode::Staged).expect("generate --staged runs");
    assert!(!outcome.wrote(), "a second run stages nothing: {outcome:?}");
}

/// The claim, per `principle@finding-names-the-repair`: the finding on a missing generated file
/// names the one command that writes it into the tree the run judges: `generate --staged` under
/// `check --staged`, which then passes, and `generate` under `check` and under `commits`, whose
/// repair is a history edit running it. The claim is the repair a run's context renders, so the
/// finding's action is rendered against the outcome's `context`.
#[test]
fn a_missing_generated_file_names_the_command_that_writes_the_tree_judged() {
    let sandbox = changelog_project("index-repair-per-tree");
    commit_all(&sandbox, "the base");
    let expected = vec![missing(ASSEMBLED)];
    let repairs = |found: &[Finding], context| -> Vec<String> {
        found.iter().map(|f| f.texts(context).1).collect()
    };

    sandbox.git(&["rm", "-q", "--cached", ASSEMBLED]);
    let (found, context) = findings(&sandbox.dir, CheckMode::Staged);
    assert_eq!(found.iter().map(without_fix).collect::<Vec<_>>(), expected);
    assert_eq!(context.judged, Judged::Index);
    for repair in repairs(&found, &context) {
        assert!(repair.ends_with("`klarch generate --staged`"), "{repair}");
    }
    runner::index(&sandbox.dir, IndexMode::Staged).expect("generate --staged runs");
    assert!(
        !judgement(&judged(&sandbox.dir, CheckMode::Staged)).failed(),
        "the repair it named repairs the staged tree"
    );

    sandbox.git(&["rm", "-q", ASSEMBLED]);
    let (found, context) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(found.iter().map(without_fix).collect::<Vec<_>>(), expected);
    assert_eq!(context.judged, Judged::WorkingTree);
    for repair in repairs(&found, &context) {
        assert!(repair.ends_with("`klarch generate`"), "{repair}");
    }

    commit_all(&sandbox, "the assembled changelog leaves");
    let commit = head(&sandbox);
    let outcome = runner::commits(&sandbox.dir, "HEAD~1..HEAD").expect("commits runs");
    assert_eq!(
        outcome.findings.iter().map(without_fix).collect::<Vec<_>>(),
        expected
            .iter()
            .map(|f| of_commit(f, &commit))
            .collect::<Vec<_>>()
    );
    assert_eq!(outcome.context.judged, Judged::Commit);
    for repair in repairs(&outcome.findings, &outcome.context) {
        assert!(repair.ends_with("`klarch generate`"), "{repair}");
    }
}

/// The claim: a generated file deleted from the working tree alone, which git still lists, is
/// reported as missing, not as a file that cannot be read as UTF-8 text: the working tree's read
/// tells an absent file from one that does not decode, since the listing holds both.
#[test]
fn a_generated_file_deleted_from_the_working_tree_alone_is_missing() {
    let sandbox = changelog_project("index-deleted-unstaged");
    commit_all(&sandbox, "the base");
    std::fs::remove_file(sandbox.path(ASSEMBLED)).expect("the assembled file removed");
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(
        found.iter().map(without_fix).collect::<Vec<_>>(),
        vec![missing(ASSEMBLED)]
    );
}

/// The claim: a `register.toml` whose bytes are not UTF-8 is one finding, on the options not being
/// text, under `check`, `check --staged`, with the file skipped by a walk row so the snapshot reads
/// it apart from the walk, and `commits`; its group directory is not reported as undeclared, since
/// what the file declares is unknown.
#[test]
fn a_register_s_options_that_are_not_utf8_are_one_finding_in_every_reader() {
    let options = "docs/open-issues/register.toml";
    let not_text = Finding::from(Found::in_file(
        RegistersFinding::ConfigNotText {
            register: "issue".to_string(),
        },
        options,
    ));
    let sandbox = Sandbox::new("options-not-utf8", "dirhome");
    commit_all(&sandbox, "the base");
    std::fs::write(
        sandbox.path(options),
        b"# caf\xe9\ngroups = [\"housekeeping\"]\n",
    )
    .expect("the options written");
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(found, vec![not_text.clone()], "check");

    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Staged);
    assert_eq!(found, vec![not_text.clone()], "check --staged");

    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replacen(
            "skip-files = []",
            "skip-files = [\"docs/open-issues/register.toml\"]",
            1,
        ),
    );
    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Staged);
    assert_eq!(found, vec![not_text.clone()], "a skipped file");

    commit_all(&sandbox, "the options are not UTF-8");
    let commit = head(&sandbox);
    let outcome = runner::commits(&sandbox.dir, "HEAD~1..HEAD").expect("commits runs");
    assert_eq!(
        outcome.findings,
        vec![of_commit(&not_text, &commit)],
        "commits"
    );
}

/// `design@check@index-staged-write`: `generate --staged` stages nothing when git's index lock is
/// held, the failure its outcome's, and cannot run when phases 1 to 3 of the staged tree find
/// anything; git's index is unchanged in both.
#[test]
fn index_staged_refuses_with_the_index_unchanged() {
    let sandbox = handbook_project("index-staged-refused");
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, staged\n");
    sandbox.git(&["add", FIX_SOURCE]);

    let lock = sandbox.path(".git/index.lock");
    std::fs::write(&lock, "").expect("a held lock");
    let before = index_lines(&sandbox);
    let outcome = runner::index(&sandbox.dir, IndexMode::Staged).expect("generate --staged runs");
    assert!(outcome.failure.is_some(), "{outcome:?}");
    assert!(!outcome.wrote(), "{outcome:?}");
    std::fs::remove_file(&lock).expect("the lock released");
    assert_eq!(index_lines(&sandbox), before, "the index is as it was");

    // A gitlink staged in the index stops the staged tree in phase 2, per
    // `design@model@links-are-no-documents`.
    let head = head(&sandbox).0;
    sandbox.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("160000,{head},docs/sub"),
    ]);
    let before = index_lines(&sandbox);
    let refused = runner::index(&sandbox.dir, IndexMode::Staged);
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(index_lines(&sandbox), before, "the index is as it was");
}

/// The claim: `check --fix` runs where the staged tree and the working tree need the
/// same generated files, though the index differs from HEAD.
#[test]
fn fix_runs_where_both_trees_need_the_same_generated_files() {
    let sandbox = handbook_project("fix-same");
    commit_all(&sandbox, "the base");
    let readme = std::fs::read_to_string(sandbox.path("README.md")).expect("the README");
    sandbox.write("README.md", &format!("{readme}\nStaged.\n"));
    sandbox.git(&["add", "README.md"]);
    sandbox.write("README.md", &format!("{readme}\nStaged.\n\nNot staged.\n"));
    let outcome = judged(&sandbox.dir, CheckMode::Fix);
    assert!(!judgement(&outcome).failed(), "{:?}", outcome.end);
}

/// The claim: `check --fix` refuses, with nothing written, where the index differs from HEAD and
/// the two trees need different generated files, naming each and both repairs.
#[test]
fn fix_refuses_where_the_two_trees_need_different_generated_files() {
    let sandbox = partial_commit("fix-differs");
    let before = working_files(&sandbox);
    let outcome = runner::check(&sandbox.dir, CheckMode::Fix).expect("the fix runs");
    assert_eq!(outcome.fixed, Vec::new());
    match &outcome.end {
        CheckEnd::Refused(why) => {
            assert!(
                why.contains(&format!(
                    "these generated files would differ between the working tree and the staged \
                     tree: {FIX_PAGE}\n"
                )),
                "{why}"
            );
            assert!(why.contains("generate --staged, then"), "{why}");
            assert!(why.contains("to fix the working tree as a whole"), "{why}");
        }
        other => panic!("a refusal: {other:?}"),
    }
    assert_eq!(working_files(&sandbox), before, "nothing is written");
}

/// The claim: the refusal of a partial commit names only the generated files `--fix` would write,
/// never one already current on disk that differs between the two trees, per
/// `design@check@fix-refusal-mixed-state`. Mutation checked: in `fix_then_check`, the filter
/// `written_here.contains(&path.as_path())` removed; caught.
#[test]
fn fix_refuses_naming_only_the_files_it_would_write() {
    let sandbox = partial_commit("fix-differs-current");
    // The page is made current on disk, so `--fix` does not write it, though the staged tree,
    // which holds the first edit alone, needs another.
    let generated = runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    assert_eq!(generated.failure, None);
    // An introduction the working tree alone holds leaves the root entry for `--fix` to write.
    sandbox.write(FIX_INTRODUCTION, "Inspect the apparatus later.\n");
    let outcome = runner::check(&sandbox.dir, CheckMode::Fix).expect("the fix runs");
    match &outcome.end {
        CheckEnd::Refused(why) => {
            assert!(why.contains(&format!("tree: {FIX_ENTRY}\n")), "{why}");
            assert!(!why.contains(FIX_PAGE), "{why}");
        }
        other => panic!("a refusal: {other:?}"),
    }
}

/// The claim: with the index equal to HEAD, `check --fix` compares nothing and writes the working
/// tree's generated files as before.
#[test]
fn fix_writes_the_working_trees_files_where_nothing_is_staged() {
    let sandbox = handbook_project("fix-unstaged");
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, not staged\n");
    let outcome = judged(&sandbox.dir, CheckMode::Fix);
    assert_eq!(
        outcome.fixed,
        vec![FixedFile::Regenerated(PathBuf::from(FIX_PAGE))]
    );
    assert!(!judgement(&outcome).failed(), "{:?}", outcome.end);
}

/// The failure of a run of `generate` that started and wrote nothing, which the run stops at, or a
/// panic naming what it did.
fn refusal(outcome: Result<IndexOutcome, String>) -> String {
    let outcome = outcome.unwrap_or_else(|e| panic!("the run starts: {e}"));
    assert!(!outcome.wrote(), "{outcome:?}");
    outcome
        .failure
        .unwrap_or_else(|| panic!("a failure: {:?}", outcome.files))
}

/// The claim: `generate --staged` refuses, with the index unchanged, a generated path the index
/// holds as a gitlink, a symlink or a directory, naming which, though a walk row hides the path
/// from the survey: it never writes a generated file's text under another kind of entry, nor
/// replaces the entries under a directory. A directory at a handbook page stops the edition before
/// anything is staged, so that case is the edition's refusal rather than the stage's.
#[test]
fn index_staged_refuses_a_destination_staged_as_another_kind_of_entry() {
    let sandbox = handbook_project("index-staged-kinds");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-files = [\"notes/generated.md\"]",
            &format!("skip-files = [\"notes/generated.md\", \"{FIX_PAGE}\"]"),
        ),
    );
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, staged\n");
    sandbox.git(&["add", FIX_SOURCE]);
    let head = head(&sandbox).0;
    for mode in ["160000", "120000"] {
        sandbox.git(&[
            "update-index",
            "--cacheinfo",
            &format!("{mode},{head},{FIX_PAGE}"),
        ]);
        let before = index_lines(&sandbox);
        let refused = refusal(runner::index(&sandbox.dir, IndexMode::Staged));
        assert!(
            refused.contains("is staged as a symlink or a gitlink"),
            "mode {mode}: {refused}"
        );
        assert_eq!(
            index_lines(&sandbox),
            before,
            "mode {mode}: the index is as it was"
        );
    }

    // A directory in the index at the generated path.
    sandbox.git(&["rm", "-q", "-f", "--cached", FIX_PAGE]);
    let blob = sandbox
        .git_command(&["hash-object", "-w", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child
                .stdin
                .take()
                .expect("stdin")
                .write_all(b"a staged note\n")?;
            child.wait_with_output()
        })
        .expect("a blob");
    let blob = String::from_utf8_lossy(&blob.stdout).trim().to_string();
    sandbox.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("100644,{blob},{FIX_PAGE}/note.txt"),
    ]);
    let before = index_lines(&sandbox);
    match runner::index(&sandbox.dir, IndexMode::Staged) {
        Err(why) => assert!(why.contains(&format!("blocks {FIX_PAGE}")), "{why}"),
        Ok(outcome) => panic!("a refusal: {outcome:?}"),
    }
    assert_eq!(index_lines(&sandbox), before, "the index is as it was");
}

/// The claim: `check --fix` refuses only for a generated file it would write. With the working
/// tree's page already current, a partial stage makes it write nothing, and the repair the refusal
/// names, `generate`, leaves nothing to refuse: `--fix` runs as `check` does.
#[test]
fn fix_refuses_nothing_where_it_would_write_nothing() {
    let sandbox = partial_commit("fix-writes-nothing");
    runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    let outcome = judged(&sandbox.dir, CheckMode::Fix);
    assert_eq!(outcome.fixed, Vec::new());
    assert!(!judgement(&outcome).failed(), "{:?}", outcome.end);
}

/// The claim: in a clone under `core.autocrlf=true`, whose every text file holds CRLF, `check`
/// passes, `check --fix` writes no generated file and refuses nothing, over a partial commit
/// included, and `generate --staged` names no working copy out of date, since a generated file that
/// differs by its line endings alone is current at each place that asks. `generate` and what
/// `generate --staged` stages are asked to write, so they compare bytes: such a file is rewritten,
/// and such a blob staged again. Mutations checked: in `index_working`, the comparison made
/// `is_current(&path, &text)`; in `index_staged`, the filter on the committed text made one of
/// `current`; each caught.
#[test]
fn a_clone_that_converts_line_endings_holds_current_generated_files() {
    let source = changelog_project("autocrlf");
    source.git(&["config", "core.autocrlf", "false"]);
    commit_all(&source, "the base");
    let clone = source.outside("clone");
    let to = clone.to_str().expect("a UTF-8 path");
    source.git(&["clone", "-q", "-c", "core.autocrlf=true", ".", to]);
    let text = std::fs::read_to_string(clone.join(ASSEMBLED)).expect("the clone's file");
    assert!(text.contains("\r\n"), "the clone converts: {text:?}");

    assert!(!judgement(&judged(&clone, CheckMode::Working)).failed());
    let outcome = judged(&clone, CheckMode::Fix);
    assert_eq!(outcome.fixed, Vec::new());
    assert!(!judgement(&outcome).failed(), "{:?}", outcome.end);
    let outcome = runner::index(&clone, IndexMode::Staged).expect("generate --staged runs");
    assert_eq!(outcome.out_of_date, Vec::<PathBuf>::new());

    // A partial commit: the staged tree gains an entry that the working tree lacks, so the two
    // need different assembled files, and the one on disk is current for the working tree.
    let lib = std::fs::read_to_string(clone.join(LIB_CHANGELOG)).expect("the clone's changelog");
    std::fs::write(
        clone.join(LIB_CHANGELOG),
        format!("{lib}- New features, patch: staged alone.\r\n"),
    )
    .expect("the staged edit");
    git(&clone, &["add", LIB_CHANGELOG]);
    std::fs::write(clone.join(LIB_CHANGELOG), &lib).expect("the working copy restored");
    let outcome = judged(&clone, CheckMode::Fix);
    assert_eq!(outcome.fixed, Vec::new());
    assert!(!judgement(&outcome).failed(), "{:?}", outcome.end);
    let outcome = runner::index(&clone, IndexMode::Staged).expect("generate --staged runs");
    assert!(
        outcome.files.iter().any(|(_, s)| *s == IndexState::Staged),
        "{outcome:?}"
    );
    assert_eq!(outcome.out_of_date, Vec::<PathBuf>::new());
    let text_after = std::fs::read_to_string(clone.join(ASSEMBLED)).expect("the clone's file");
    assert_eq!(text_after, text, "the working copy is left as it was");

    let outcome = runner::index(&clone, IndexMode::Working).expect("generate runs");
    assert!(
        outcome
            .files
            .contains(&(PathBuf::from(ASSEMBLED), IndexState::Rewritten)),
        "{outcome:?}"
    );
    let text_after = std::fs::read_to_string(clone.join(ASSEMBLED)).expect("the clone's file");
    assert_eq!(text_after, text.replace("\r\n", "\n"));

    source.write(ASSEMBLED, &text);
    source.git(&["add", ASSEMBLED]);
    assert!(!judgement(&judged(&source.dir, CheckMode::Staged)).failed());
    let outcome = runner::index(&source.dir, IndexMode::Staged).expect("generate --staged runs");
    assert!(
        outcome
            .files
            .contains(&(PathBuf::from(ASSEMBLED), IndexState::Staged)),
        "{outcome:?}"
    );
}

/// The claim: a declared Directory register places one anchor per entry directory, named by its
/// basename and carrying what the register's `carries` names at its own directory, so an entry of
/// another subject, the subject as a whole, the home and a file beside the README all resolve. The
/// anchors, the citations `anchors` and `show` print, and the inventory `show` lists of the home
/// are `path@testing@tests/binary.rs`'s test of the same name.
#[test]
fn a_declared_directory_register_places_one_anchor_per_entry_carrying_its_registers() {
    let sandbox = game_sandbox("directory-register");
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(found, Vec::new());
    assert!(
        !sandbox.path("game-design/index.md").exists(),
        "no listing is generated for the home"
    );
}

/// The claim: a declared Directory home holds its optional README and one directory per entry,
/// each holding a README and no subdirectory or register.toml, and each departure is a phase-2
/// finding naming the register's entry.
#[test]
fn a_declared_directory_home_holds_its_entries_and_nothing_else() {
    let sandbox = game_sandbox("directory-layout");
    sandbox.write("game-design/lore/notes.md", "# Notes\n");
    sandbox.write("game-design/stray.md", "# Stray\n");
    sandbox.write("game-design/close-combat/extra/deep.md", "# Deep\n");
    sandbox.write("game-design/war-economy/register.toml", "groups = []\n");
    sandbox.stage();
    let outcome = judged(&sandbox.dir, CheckMode::Working);
    let report = &judgement(&outcome).report;
    assert_eq!(report.phase, Phase::Tree);
    let subject = || "subject".to_string();
    assert_eq!(
        report.findings,
        vec![
            tree(
                TreeFinding::EntrySubdirectory {
                    path: PathBuf::from("game-design/close-combat/extra"),
                    register: subject(),
                },
                "game-design/close-combat/extra"
            ),
            tree(
                TreeFinding::NoEntryReadme {
                    path: PathBuf::from("game-design/lore"),
                    register: subject(),
                    listing: "game-design".to_string(),
                },
                "game-design/lore"
            ),
            tree(
                TreeFinding::StrayInEntries {
                    path: PathBuf::from("game-design/stray.md"),
                    register: subject(),
                    listing: "game-design".to_string(),
                },
                "game-design/stray.md"
            ),
            tree(
                TreeFinding::EntryConfig {
                    register: subject()
                },
                "game-design/war-economy/register.toml"
            ),
        ]
    );
}

/// The claim: an entry's name is refused when it reads as another anchor, and of two entries of
/// one name the anchor is decided by the order `design@model@a-placed-name-reads-as-nothing-else`
/// states, a plan first, then the Directory registers by name, whatever the order of the
/// declarations: AC3 of the discussion that made the shape declarable. The findings are compared
/// whole, so neither the area entry `close-combat` nor the plan `war-economy` is refused.
#[test]
fn an_entry_named_like_another_anchor_is_refused_in_a_fixed_order() {
    let sandbox = game_sandbox("directory-names");
    // A second Directory register, declared after `subject` and named before it.
    let manifest = GAME_MANIFEST.replace(
        "[walk]",
        "[locations.world]\ndescription = \"Test world records\"\npath = \"world\"\nregisters = [\"area\"]\n\n\
         [registers.area]\nscope = \"opt-in\"\nshape = \"directory\"\ncarries = [\"game-design\"]\n\n\
         [walk]",
    );
    sandbox.write("knowledge-architect.toml", &manifest);
    sandbox.write("world/README.md", "# World\n");
    sandbox.write("world/area/README.md", "# Areas\n");
    sandbox.write("world/area/close-combat/README.md", "# Combat areas\n");
    sandbox.write("world/area/war-economy/README.md", "# Market\n");
    sandbox.write("docs/plans/war-economy/README.md", "# A war-economy plan\n");
    sandbox.write(
        "game-design/game-design/README.md",
        "# A subject named like a kind\n",
    );
    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(
        found,
        vec![
            // `area` sorts before `subject`, so its `close-combat` is the anchor.
            entry_not_anchor(
                "subject",
                "close-combat",
                EntryRefusal::EntryName("area".to_string()),
                "gdd",
                "game-design/close-combat"
            ),
            entry_not_anchor(
                "subject",
                "game-design",
                EntryRefusal::KindName,
                "gdd",
                "game-design/game-design"
            ),
            // A plan comes first of all.
            entry_not_anchor(
                "subject",
                "war-economy",
                EntryRefusal::PlanName,
                "gdd",
                "game-design/war-economy"
            ),
            entry_not_anchor(
                "area",
                "war-economy",
                EntryRefusal::PlanName,
                "world",
                "world/area/war-economy"
            ),
        ]
    );
}

/// The claim: an entry's README is the head of what it carries, so a slug there defines nothing
/// and is reported: AC4 of the discussion that made the shape declarable.
#[test]
fn a_slug_in_an_entry_s_readme_defines_nothing() {
    let sandbox = game_sandbox("directory-readme-slug");
    sandbox.write(
        "game-design/close-combat/README.md",
        "# Combat\n\n- [Melee](melee.md)\n- [Ranged](ranged.md)\n\n### Parry `##parry`\n",
    );
    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(
        found,
        vec![Finding::from(ModelFinding::from(Found::at(
            EntityFinding::MisplacedSlug {
                id: "parry".to_string(),
                at: Misplacement::DirectoryReadme(PathBuf::from("game-design/close-combat")),
                homes: vec![HeadingHome {
                    register: "game-design".to_string(),
                    level: Some(3),
                    dir: "game-design".to_string(),
                }],
                forms: Vec::new(),
            },
            "game-design/close-combat/README.md",
            6
        )))]
    );
}

/// The claim: what an entry carries is named by the entry's own reference, so a `register` or a
/// `path` reference to an entry's directory or README is refused with that reference as the
/// repair, and a path to a file beside the README resolves.
#[test]
fn an_entry_s_directory_is_cited_by_the_entry_and_by_nothing_else() {
    let sandbox = game_sandbox("directory-forms");
    sandbox.write(
        "README.md",
        "# core-mock\n\nSee `register@close-combat@game-design`, `path@gdd@close-combat/` and \
         `path@close-combat@README.md`.\n",
    );
    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    let form = || "subject@gdd@close-combat".to_string();
    assert_eq!(
        found,
        vec![
            unresolved(
                "README.md",
                3,
                "register@close-combat@game-design",
                Cause::RegisterAtEntry {
                    name: "close-combat".to_string(),
                    form: form(),
                }
            ),
            unresolved(
                "README.md",
                3,
                "path@gdd@close-combat/",
                Cause::EntryByPath { form: form() }
            ),
            unresolved(
                "README.md",
                3,
                "path@close-combat@README.md",
                Cause::EntryByPath { form: form() }
            ),
        ]
    );
}

/// The claim: an `opt-in` register the project attaches to a Component is carried by that
/// Component at its `docs/<dir>/`, so the same game design sits under the root's docs/ with no
/// location, its subjects cited as entries of the root, per
/// `design@model@a-component-carries-what-a-project-attaches`. A Component whose home holds no
/// entry may lack the directory, which the first entry creates, and a file standing where that
/// directory belongs is reported. The anchors and the citations `anchors` and `show` print are
/// `path@testing@tests/binary.rs`'s test of the same name.
#[test]
fn a_component_carries_the_register_a_project_attaches_to_it() {
    let manifest = GAME_MANIFEST
        .replace(
            "[locations.gdd]\ndescription = \"Test gdd records\"\npath = \"game-design\"\nregisters = [\"subject\"]\n\n",
            "",
        )
        .replace(
            "dir = \".\"\ncarries = [\"game-design\"]\n",
            "dir = \"game-design\"\ncarries = [\"game-design\"]\ncomponents = [\"core-mock\"]\n",
        );
    assert!(
        manifest.contains("components = [\"core-mock\"]"),
        "{manifest}"
    );
    let files: Vec<(String, String)> = GAME_FILES[1..]
        .iter()
        .map(|(rel, text)| {
            (
                format!("docs/{rel}"),
                text.replace("subject@gdd@", "subject@core-mock@")
                    .replace("register@gdd@", "register@core-mock@"),
            )
        })
        .chain(std::iter::once((
            "knowledge-architect.toml".to_string(),
            manifest,
        )))
        .collect();
    let seeded: Vec<(&str, &str)> = files
        .iter()
        .map(|(rel, text)| (rel.as_str(), text.as_str()))
        .collect();
    let sandbox = Sandbox::seeded("component-attached", "core", &seeded);
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(found, Vec::new());

    std::fs::remove_dir_all(sandbox.path("docs/game-design")).expect("the home removed");
    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(found, Vec::new(), "an empty home needs no directory");

    sandbox.write("docs/game-design", "Not a directory.\n");
    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(
        found,
        vec![tree(
            TreeFinding::NoEntryDirectoryHome {
                anchor: "core-mock".to_string(),
                register: "subject".to_string(),
            },
            "docs/game-design"
        )]
    );
}

/// The claim: a register at its carrier's own path has no single-file shape, so a file beside the
/// location named like it is an ordinary document of the anchor that holds it, never a second
/// home, for a heading register and for a file register alike, per
/// `design@model@home-at-the-carrier-path`.
#[test]
fn a_register_at_its_carrier_s_path_claims_no_file_beside_it() {
    let manifest =
        "[project]\nlegacy-records = true\nchecker-version = \"fixture\"\nname = \"core-mock\"\n\
        components = []\n\n\
        [locations.rules]\ndescription = \"Test rules records\"\npath = \"rules\"\nregisters = [\"rule\"]\n\n\
        [locations.notes]\ndescription = \"Test notes records\"\npath = \"notes\"\nregisters = [\"note\"]\n\n\
        [registers.rule]\nscope = \"opt-in\"\nshape = \"heading\"\nlevel = 3\ndir = \".\"\n\n\
        [registers.note]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \".\"\n\n\
        [walk]\nskip-dirs = []\nskip-files = []\n\n[agents]\nharness = []\n";
    let sandbox = Sandbox::seeded(
        "carrier-path-no-file",
        "core",
        &[
            ("knowledge-architect.toml", manifest),
            ("rules/README.md", "# Rules\n\n- [Core](core.md)\n"),
            ("rules/core.md", "# Core\n\n### A rule `##a-rule`\n"),
            ("notes/README.md", "# Notes\n"),
            (
                "rules.md",
                "# About the rules\n\nSee `rule@rules@a-rule`.\n",
            ),
            ("notes.md", "# About the notes\n"),
        ],
    );
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(found, Vec::new());
}

/// The claim: what has no `register` form is refused with the form that names it: a register only
/// entries carry is named by the entry, and a register attached to Components by one of them,
/// under `register` and under a `path` through `*`; and a register at its carrier's own path is
/// named by the repair of an undefined entry as that carrier's own directory.
#[test]
fn a_home_with_no_register_form_is_refused_with_the_form_that_names_it() {
    let manifest = GAME_MANIFEST.replace(
        "[walk]",
        "[registers.lore]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"lore\"\n\
         components = [\"core-mock\"]\n\n[walk]",
    );
    let sandbox = game_sandbox("no-register-form");
    sandbox.write("knowledge-architect.toml", &manifest);
    sandbox.write("docs/lore/README.md", "# Lore\n");
    sandbox.write(
        "README.md",
        "# core-mock\n\nSee `register@gdd@game-design`, `register@*@lore`, `path@*@docs/lore/` \
         and `subject@gdd@nowhere`.\n",
    );
    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(
        found,
        vec![
            unresolved(
                "README.md",
                3,
                "register@gdd@game-design",
                Cause::CarriedByEntries {
                    id: "game-design".to_string(),
                    by: "subject".to_string(),
                }
            ),
            unresolved(
                "README.md",
                3,
                "register@*@lore",
                Cause::RegisterEveryAttached {
                    id: "lore".to_string(),
                    components: "core-mock".to_string(),
                    carriers: "core-mock".to_string(),
                }
            ),
            unresolved(
                "README.md",
                3,
                "path@*@docs/lore/",
                Cause::AttachedHomesByPath {
                    register: "lore".to_string(),
                    components: "core-mock".to_string(),
                }
            ),
            unresolved(
                "README.md",
                3,
                "subject@gdd@nowhere",
                Cause::Undefined {
                    anchor: "gdd".to_string(),
                    kind: "subject".to_string(),
                    id: "nowhere".to_string(),
                    home: "home at its own directory".to_string(),
                }
            ),
        ]
    );
}

/// The claim: the order of `design@model@a-placed-name-reads-as-nothing-else` decides every
/// clash: a plan before any declared entry, even where a refused entry of another register holds
/// the name first; among one register's entries, the first by path, whichever home holds it, so
/// the later path is the one refused, and once; and an entry named `index` is refused, since it is
/// no id of two segments and would read as its own home's listing.
#[test]
fn an_entry_s_name_gives_way_to_a_plan_and_to_an_earlier_path() {
    let sandbox = game_sandbox("entry-name-order");
    let manifest = two_homes_manifest().replace(
        "[walk]",
        "[locations.world]\ndescription = \"Test world records\"\npath = \"world\"\nregisters = [\"area\"]\n\n\
         [registers.area]\nscope = \"opt-in\"\nshape = \"directory\"\ndir = \".\"\n\
         carries = [\"game-design\"]\n\n[walk]",
    );
    sandbox.write("knowledge-architect.toml", &manifest);
    sandbox.write("aa-lore/README.md", "# Lore\n");
    sandbox.write("aa-lore/close-combat/README.md", "# Combat lore\n");
    sandbox.write("world/README.md", "# World\n");
    sandbox.write("world/war-economy/README.md", "# A market\n");
    sandbox.write(
        "docs/plans/war-economy/README.md",
        "# A plan named war-economy\n",
    );
    sandbox.write("game-design/index/README.md", "# An entry named index\n");
    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(
        found,
        vec![
            // aa-lore/close-combat sorts before game-design/close-combat.
            entry_not_anchor(
                "subject",
                "close-combat",
                EntryRefusal::EntryName("subject".to_string()),
                "gdd",
                "game-design/close-combat"
            ),
            entry_not_anchor(
                "subject",
                "index",
                EntryRefusal::NotAnId,
                "gdd",
                "game-design/index"
            ),
            // The area entry is refused for the plan, and the subject entry too, for the plan
            // rather than for the refused area entry.
            entry_not_anchor(
                "subject",
                "war-economy",
                EntryRefusal::PlanName,
                "gdd",
                "game-design/war-economy"
            ),
            entry_not_anchor(
                "area",
                "war-economy",
                EntryRefusal::PlanName,
                "world",
                "world/war-economy"
            ),
        ]
    );
}

/// The claim: a Directory register kept by two homes, and an entry of a component-scoped Directory
/// register placed under every component's `docs/<dir>/`, leave nothing found in either tree, and
/// no listing is generated for either home. The inventory `show` lists of each home, its own entries
/// alone, and the anchor `anchors` prints for the component's entry are
/// `path@testing@tests/binary.rs`'s test of the same name.
#[test]
fn each_home_of_a_directory_register_lists_its_own_entries() {
    let sandbox = game_sandbox("directory-two-homes");
    sandbox.write("knowledge-architect.toml", &two_homes_manifest());
    sandbox.write("aa-lore/README.md", "# Lore\n");
    sandbox.write("aa-lore/high-magic/README.md", "# Magic\n");
    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(found, Vec::new());
    for home in ["game-design", "aa-lore"] {
        assert!(
            !sandbox.path(&format!("{home}/index.md")).exists(),
            "no listing is generated for {home}"
        );
    }

    let manifest = GAME_MANIFEST.replace(
        "[walk]",
        "[registers.area]\nscope = \"component\"\nshape = \"directory\"\ndir = \"areas\"\n\
         carries = [\"game-design\"]\n\n[walk]",
    );
    sandbox.write("knowledge-architect.toml", &manifest);
    sandbox.write("docs/areas/README.md", "# Areas\n");
    sandbox.write(
        "docs/areas/far-north/README.md",
        "# North\n\n- [Paths](paths.md)\n",
    );
    sandbox.write(
        "docs/areas/far-north/paths.md",
        "# Paths\n\n### A path `##a-path`\n",
    );
    std::fs::remove_dir_all(sandbox.path("aa-lore")).expect("the second home");
    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(found, Vec::new());
}

/// The claim: an entry's name is no anchor word, so a span headed by it is silent, and a path of
/// either path kind to an entry's directory or README, through the escape anchor or as a
/// `planned` path the tree now holds, is refused with the entry's reference as the repair. The
/// findings of the family `references` are compared whole, and no finding of any family names
/// `close-combat@north`.
#[test]
fn every_path_to_an_entry_s_directory_names_the_entry() {
    let sandbox = game_sandbox("entry-path-forms");
    sandbox.write(
        "README.md",
        "# core-mock\n\nSee `close-combat@north` and `path@elsewhere@game-design/close-combat/README.md`.\n",
    );
    let plan = "docs/plans/a-plan/README.md";
    sandbox.write(
        plan,
        "# A plan\n\nIt creates `planned@gdd@close-combat/`.\n",
    );
    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    let form = || "subject@gdd@close-combat".to_string();
    assert_eq!(
        references(&found),
        vec![
            unresolved(
                "README.md",
                3,
                "path@elsewhere@game-design/close-combat/README.md",
                Cause::EntryByPath { form: form() }
            ),
            unresolved(
                plan,
                3,
                "planned@gdd@close-combat/",
                Cause::EntryByPath { form: form() }
            ),
        ]
    ); // No finding of any family names the span headed by the entry's name.
    let context = RenderContext::default();
    for finding in &found {
        let (what, action) = finding.texts(&context);
        assert!(
            !format!("{what}{action}").contains("close-combat@north"),
            "{finding:?}"
        );
    }
}

/// A directory made read-only while the guard lives, so a generated file written into it cannot be
/// created or replaced, and made writable again when it is dropped, so the sandbox can be removed.
/// The handbook's writer replaces a file rather than writing through it, so a read-only file alone
/// does not make its write fail.
#[cfg(unix)]
struct ReadOnlyDir(PathBuf);

#[cfg(unix)]
impl ReadOnlyDir {
    /// The parent directory of `rel` in `sandbox`, read-only, or `None` where the permissions do
    /// not bind the user, such as root, who cannot make the write fail.
    fn of(sandbox: &Sandbox, rel: &Path) -> Option<Self> {
        use std::os::unix::fs::PermissionsExt;
        let dir = sandbox
            .dir
            .join(rel)
            .parent()
            .expect("a parent")
            .to_path_buf();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).expect("read-only");
        let guard = ReadOnlyDir(dir);
        let probe = guard.0.join("klarch-probe");
        if std::fs::write(&probe, "").is_ok() {
            let _ = std::fs::remove_file(probe);
            return None;
        }
        Some(guard)
    }
}

#[cfg(unix)]
impl Drop for ReadOnlyDir {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
    }
}

/// The claim: `generate` that cannot write a generated file stops there, and lists no file after
/// it, since it never reached them. Mutation checked: in `index_working`, the `break` after a file it
/// did not write made `continue`; caught.
#[cfg(unix)]
#[test]
fn index_lists_no_file_after_the_one_it_failed_to_write() {
    let sandbox = handbook_project("index-stops-at-a-failure");
    let all = runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    assert!(all.files.len() >= 2, "{:?}", all.files);
    let (first, _) = all.files[0].clone();
    std::fs::write(sandbox.dir.join(&first), "stale\n").expect("the file");
    let Some(_read_only) = ReadOnlyDir::of(&sandbox, &first) else {
        return;
    };
    let outcome = runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    assert!(outcome.failure.is_some(), "{outcome:?}");
    assert_eq!(outcome.files, []);
}

/// The claim: when a second generated file refuses a write, check --fix
/// reports the first write, names the failure and exits 1. Returning 2
/// would promise an untouched tree. Mutation checked by making failed_after
/// return 2 even after a successful write.
#[cfg(unix)]
#[test]
fn check_fix_exits_one_when_a_write_fails_after_a_write() {
    let sandbox = handbook_project("fix-partway");
    let all = runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    let first = &all.files[0].0;
    // The first generated file after it in another directory, so the first stays writable.
    let second = &all
        .files
        .iter()
        .map(|(path, _)| path)
        .find(|path| path.parent() != first.parent())
        .expect("a generated file in another directory");
    let failing = sandbox.dir.join(second);
    std::fs::write(&failing, "stale\n").unwrap();
    let Some(_read_only) = ReadOnlyDir::of(&sandbox, second) else {
        return;
    };
    let written = sandbox.dir.join(first);
    std::fs::write(&written, "stale\n").unwrap();
    sandbox.stage();
    let outcome = runner::check(&sandbox.dir, CheckMode::Fix).unwrap();
    assert_eq!(outcome.fixed, [FixedFile::Regenerated(first.clone())]);
    assert!(
        matches!(outcome.end, CheckEnd::Refused(message) if message.contains(&second.to_string_lossy()[..]))
    );

    std::fs::write(&written, "stale\n").unwrap();
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(err.contains(&second.to_string_lossy()[..]), "{err}");
}
