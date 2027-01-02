//! Generated files: what `check` finds on them, what `generate` writes and refuses, and what `check
//! --fix` does with them. Some tests are about registers that a project declares, at a location or
//! at a component.
//!
//! Most tests use the pages of a handbook and AGENTS.md. `commits` does not ask an old commit for
//! today's text of those. A test over commits uses the assembled changelog, which it does compare.

use std::path::{Path, PathBuf};

use knowledge_architect_check::commands::{
    self, CheckEnd, CheckMode, CheckOutcome, FixRefusal, FixedFile, IndexMode, IndexOutcome,
    IndexState, Judgement, RefusedDestination,
};
use knowledge_architect_check::extension::{
    configure, DumpRow, Extension, Prepared, Purpose, Resolution, Tree,
};
use knowledge_architect_check::run::Phase;
use knowledge_architect_check::{
    CommitId, Finding, Fix, Found, GeneratedFinding, GeneratedRepair, Judged, LevelRepair,
    Manifest, Model, ModelFinding, ReferencesFinding, Region, RegistersFinding, Source,
};
use knowledge_architect_model::document::Trouble;
use knowledge_architect_model::resolve::Cause;
use knowledge_architect_model::TreeFinding;

use crate::links::link_file;
use crate::runner;
use crate::support::fixtures::*;
use crate::support::Sandbox;

/// The assembled changelog of a `changelog_project`.
const ASSEMBLED: &str = "ALL-CHANGES.md";

/// The changelog of the component `lib` of a `changelog_project`.
const LIB_CHANGELOG: &str = "lib/CHANGELOG.md";

/// A changelog of `package` with one entry for the next release. Its opening has to be exactly the
/// one that the changelog check expects, and other test files spell it out too.
fn crate_changelog(package: &str, entry: &str) -> String {
    format!(
        "# Changelog of {package}\n\nThis file holds the entries of this crate only. The changelog \
         of the whole project is ALL-CHANGES.md in its repository.\n\nCategories, in order: \
         Migration, New features.\n\n## Next release\n\n- New features, patch: {entry}.\n"
    )
}

/// A copy of `core` with two crates, the root and `lib`, whose changelogs are assembled at
/// `ASSEMBLED`. The file is generated and everything is staged, so the project passes.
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
            "lib/docs/design/README.md",
            "# lib — design\n\nNo decision recorded yet.\n",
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

/// A committed `handbook_project` whose method source has one edit staged and a second one
/// unstaged, so the index and the working tree need different pages.
fn partial_commit(tag: &str) -> Sandbox {
    let sandbox = handbook_project(tag);
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, staged\n");
    sandbox.git(&["add", FIX_SOURCE]);
    sandbox.write(FIX_SOURCE, "# Measure, staged, then edited again\n");
    sandbox
}

/// The judgement of a run that must reach one.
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

/// The findings of `check` in `mode`, with the context that their texts are rendered with.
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

/// The finding without its fix, for tests that are not about the bytes a fix writes.
fn without_fix(finding: &Finding) -> Finding {
    match finding {
        Finding::Generated(found) => Finding::Generated(Found {
            fix: None,
            ..found.clone()
        }),
        other => other.clone(),
    }
}

/// The finding that a generated file is missing, without its fix.
fn missing(path: &str) -> Finding {
    Finding::from(Found::in_file(
        GeneratedFinding::Missing {
            repair: GeneratedRepair::Index,
        },
        path,
    ))
}

/// The same finding in the tree of `commit`.
fn of_commit(finding: &Finding, commit: &CommitId) -> Finding {
    let mut finding = finding.clone();
    finding
        .source_mut()
        .expect("a finding with a source")
        .set_commit(commit.clone());
    finding
}

/// The full object name of HEAD.
fn head(sandbox: &Sandbox) -> CommitId {
    let out = sandbox
        .git_command(&["rev-parse", "HEAD"])
        .output()
        .expect("git runs");
    CommitId(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// A citation on line `line` of `file` that does not resolve, for `cause`.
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

/// The findings of the family `references`.
fn references(findings: &[Finding]) -> Vec<Finding> {
    findings
        .iter()
        .filter(|f| matches!(f, Finding::References(_)))
        .cloned()
        .collect()
}

/// An extension that generates the file which `[changelog] assembled` names. The run stops before
/// it has anything to prepare.
struct TakesTheChangelog;

impl Extension for TakesTheChangelog {
    fn tables(&self) -> &'static [&'static str] {
        &[]
    }

    fn resolve(&mut self, _: &Manifest) -> Resolution {
        let mut resolution = Resolution::default();
        resolution.generated.push(PathBuf::from(ASSEMBLED));
        resolution
    }

    fn checks(&self) -> &'static [&'static str] {
        &[]
    }

    fn dump(&self, _: &Model) -> Vec<DumpRow> {
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        _: Tree<'_>,
        _: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        Err("the manifest is wrong before this is asked".into())
    }
}

/// Two writers of one file would undo each other at every run, and `check` would never pass. The
/// project hears which key to change instead. See `design@model@assembled-changelog-location`.
#[test]
fn an_assembled_path_that_an_extension_generates_is_refused() {
    let sandbox = changelog_project("assembled-taken");
    let before = std::fs::read(sandbox.path(ASSEMBLED)).expect("the assembled file");
    let mut manifest = Manifest::load(&sandbox.dir).expect("the manifest");
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(TakesTheChangelog)];
    configure(&mut manifest, &mut extensions);
    let outcome = commands::check(&manifest, CheckMode::Working, &[], &mut extensions);
    assert_eq!(
        judgement(&outcome.expect("the tree is judged"))
            .report
            .findings,
        [tree(
            TreeFinding::AssembledPathTaken {
                path: PathBuf::from(ASSEMBLED)
            },
            "knowledge-architect.toml"
        )]
    );
    let written = commands::index(&manifest, IndexMode::Working, &[], &mut extensions);
    assert!(written.map_or(true, |o| o.failure.is_some()));
    let after = std::fs::read(sandbox.path(ASSEMBLED)).expect("the assembled file");
    assert_eq!(before, after);
}

/// A symbolic link stands where the assembled changelog goes. The advice for an ordinary link, to
/// put its target in its place or keep it out of the walk, would be wrong. The link has to go and
/// `generate` writes the file. After that the index and the working tree pass.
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

    // `-f`, because the staged link differs from the committed file.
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

/// A project can run the checker under a command of its own. The repair names that command, in the
/// working tree, in the index and in `commits`.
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

/// `generate` writes nothing from an incomplete record. `unsound` stops in phase 2.
#[test]
fn index_over_an_incomplete_model_refuses_and_writes_nothing() {
    let sandbox = Sandbox::new("index-refuses", "unsound");
    let before = tree_bytes(&sandbox.dir);
    let refused = runner::index(&sandbox.dir, IndexMode::Working).expect_err("a refusal");
    assert!(
        refused.starts_with("the model is incomplete")
            && refused.contains("Nothing was answered or written."),
        "{refused}"
    );
    assert!(
        tree_bytes(&sandbox.dir) == before,
        "generate changed the tree"
    );
}

/// One `check --fix` repairs a stale page and passes. The finding carries the exact text that gets
/// written. Its advice ends with the command and guesses no cause, per
/// `design@check@finding-names-the-repair`. Before that it says where to move direct edits, because
/// they would be lost.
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
                repair: GeneratedRepair::Handbook
            },
            source: Some(Source::file(PathBuf::from(FIX_PAGE), Some(Region::line(1)))),
            fix: Some(Fix::Write {
                path: PathBuf::from(FIX_PAGE),
                text: page,
            }),
        })]
    );
    let advice = found[0].texts(&context).1;
    let (_, command) = advice
        .split_once(".knowledge-architect/handbook-src/")
        .expect("show where to preserve direct edits before regeneration");
    assert!(command.ends_with("run `klarch generate`"), "{advice}");
}

/// The advice on a stale page names the project's own command as well.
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
    // After the manifest, because writing that publishes the page again.
    sandbox.write(FIX_SOURCE, "# A method retitled once more\n");
    sandbox.stage();
    let (found, context) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(context.command, "probe klarch");
    // Another generated file may name the command and be stale too, so look for the page. It
    // repeats the title of its source, so it differs from its first line.
    let stale = found
        .iter()
        .find(|f| f.path() == Some(Path::new(FIX_PAGE)))
        .unwrap_or_else(|| panic!("a finding on the page: {found:?}"));
    assert_eq!(
        without_fix(stale),
        Finding::from(Found::at(
            GeneratedFinding::OutOfDate {
                repair: GeneratedRepair::Handbook
            },
            FIX_PAGE,
            1
        ))
    );
    assert!(stale
        .texts(&context)
        .1
        .ends_with("run `probe klarch generate`"));
}

/// With the goals missing the run stops in phase 2, and `--fix` writes no page from an incomplete
/// record.
#[test]
fn check_fix_writes_no_generated_file_over_an_incomplete_model() {
    let sandbox = stale_page("fix-incomplete");
    std::fs::remove_file(sandbox.path("docs/goals.md")).expect("a register home is removed");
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

/// A walk row hides the page, so phase 2 does not stop at the link. `--fix` must still not write
/// through it into a file outside the project. It refuses before it writes anything.
#[test]
fn check_fix_refuses_a_symlinked_destination_and_writes_nothing() {
    let sandbox = stale_page("fix-symlink");
    let outside = sandbox.outside("outside.md");
    std::fs::write(&outside, "outside the project\n").expect("a file outside the project");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-files = [\"notes/generated.md\"]",
            &format!("skip-files = [\"notes/generated.md\", \"{FIX_PAGE}\"]"),
        ),
    );
    // After the manifest, because writing that publishes the page again.
    std::fs::remove_file(sandbox.path(FIX_PAGE)).expect("the page is removed");
    link_file(&outside, sandbox.path(FIX_PAGE));
    sandbox.stage();
    let outcome = runner::check(&sandbox.dir, CheckMode::Fix).expect("the fix runs");
    assert_eq!(outcome.fixed, Vec::new());
    match &outcome.end {
        CheckEnd::Refused(FixRefusal::Destination(RefusedDestination::Symlink(path))) => {
            assert!(path.ends_with(FIX_PAGE), "{path:?}");
        }
        other => panic!("a refusal: {other:?}"),
    }
    assert_eq!(
        std::fs::read_to_string(&outside).expect("the outside file"),
        "outside the project\n"
    );
}

/// Here no walk row hides the link. The run ends with the finding of phase 2, as `check` would, and
/// not with the refusal of the destination that would come later. See
/// `design@check@fixes-after-a-full-check`.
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

/// `generate --staged` leaves the working copy of a page alone, which can then be out of date for
/// the working tree. The command names those files. In a partial commit the working copy can be
/// right although it differs from the staged page, and then nothing is named.
#[test]
fn index_staged_names_a_working_copy_out_of_date_for_the_working_tree() {
    let sandbox = handbook_project("index-staged-stale");
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, edited\n");
    sandbox.git(&["add", FIX_SOURCE]);
    let outcome = runner::index(&sandbox.dir, IndexMode::Staged).expect("generate --staged runs");
    assert_eq!(outcome.out_of_date, vec![PathBuf::from(FIX_PAGE)]);
    assert_eq!(outcome.command, "klarch");
    // Once `generate` has written the working copy, a second run names nothing.
    runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    let outcome = runner::index(&sandbox.dir, IndexMode::Staged).expect("generate --staged runs");
    assert_eq!(outcome.out_of_date, Vec::<PathBuf>::new());

    // A partial commit. The working page follows the second edit, so it is current for the working
    // tree.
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

/// Codex drops the end of a long AGENTS.md, so `check` and `generate` say it in time.
/// The run still passes, because the project can have raised the limit. See
/// `design@check@handbook-must-match-its-sources-and-the-running-tool`.
#[test]
fn a_long_agents_md_is_announced_to_a_project_that_serves_codex() {
    let sandbox = handbook_project("long-instructions");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    let serve = |harness: &str| {
        let declared = "harness = []";
        assert_eq!(manifest.matches(declared).count(), 1, "{manifest}");
        let text = manifest.replace(declared, &format!("harness = [{harness}]"));
        sandbox.write("knowledge-architect.toml", &text);
    };
    // Give AGENTS.md exactly this length, by the project's own text.
    let base = std::fs::metadata(sandbox.path(FIX_ENTRY))
        .expect("AGENTS.md")
        .len() as usize;
    let introduction = "Inspect the apparatus.\n";
    let resize = |bytes: usize| {
        let filler = "x".repeat(bytes - base);
        sandbox.write(FIX_INTRODUCTION, &format!("{filler}{introduction}"));
    };
    let announced = |expected: Option<usize>| {
        sandbox.stage();
        for mode in [IndexMode::Staged, IndexMode::Working] {
            let outcome = runner::index(&sandbox.dir, mode).expect("generate runs");
            assert_eq!(outcome.long_instructions, expected, "{mode:?}");
        }
        for mode in [CheckMode::Working, CheckMode::Staged] {
            let outcome = judged(&sandbox.dir, mode);
            assert!(!judgement(&outcome).failed(), "{outcome:?}");
            assert_eq!(
                judgement(&outcome).report.long_instructions,
                expected,
                "{mode:?}"
            );
        }
    };
    serve("\"claude\", \"codex\"");
    resize(30_000);
    announced(None);
    resize(30_001);
    announced(Some(30_001));
    for command in ["check", "generate"] {
        let (out, err, code) = sandbox.run(&[command]);
        assert_eq!(code, 0, "{out}{err}");
        assert!(
            out.contains("AGENTS.md has 30001 bytes, and Codex reads the first 32768 by default."),
            "{out}"
        );
    }
    serve("\"claude\"");
    announced(None);
}

/// `generate --staged` changes exactly the staged generated files that are out of date or missing,
/// and no file on disk. The staged tree then passes. See `design@check@generate-staged-writes-only-the-index`.
#[test]
fn index_staged_stages_the_generated_files_and_touches_no_working_file() {
    let sandbox = handbook_project("index-staged");
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, staged\n");
    sandbox.git(&["add", FIX_SOURCE]);
    sandbox.write(FIX_INTRODUCTION, "Inspect the apparatus later.\n");
    // AGENTS.md leaves the index, so it is missing from the staged tree.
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

/// The repair of a missing file names the one command that writes it into the tree that was judged,
/// per `design@check@finding-names-the-repair`. That is `generate --staged` for `check --staged`,
/// and `generate` for `check` and `commits`.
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

/// Git still lists a file that was deleted without staging. The finding has to say that it is
/// missing, and not that it cannot be read as text.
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

/// A `register.toml` that is not UTF-8 is the only finding. We cannot tell which groups it
/// declares, so no directory is reported as undeclared. A file that a walk row skips is read
/// separately, and gives a finding of its own.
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
    let unread = |trouble| {
        let kind = TreeFinding::Unparsed { trouble };
        vec![Finding::from(ModelFinding::Tree(Found::at(
            kind, options, 1,
        )))]
    };
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    let error = "stream did not contain valid UTF-8".to_string();
    assert_eq!(found, unread(Trouble::NotText { error }), "check");

    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Staged);
    assert_eq!(found, unread(Trouble::NotUtf8), "check --staged");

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

/// If another process holds Git's lock, or the staged tree stops early, `generate --staged` leaves
/// the index as it was. See `design@check@generate-staged-writes-only-the-index`.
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
    let refused = refusal(Ok(outcome));
    assert!(
        refused
            .ends_with(". Nothing was staged.\n       repair what the reason names, and run again"),
        "{refused}"
    );
    assert!(
        !refused.contains(".."),
        "one period after Git's reason: {refused}"
    );
    std::fs::remove_file(&lock).expect("the lock released");
    assert_eq!(index_lines(&sandbox), before, "the index is as it was");

    // A submodule stops the staged tree in phase 2, per `design@model@symbolic-links-and-submodules-are-not-read`.
    let head = head(&sandbox).0;
    sandbox.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("160000,{head},docs/sub"),
    ]);
    let before = index_lines(&sandbox);
    let refused = runner::index(&sandbox.dir, IndexMode::Staged).expect_err("a refusal");
    assert!(
        refused.starts_with("the staged model is incomplete"),
        "{refused}"
    );
    assert_eq!(index_lines(&sandbox), before, "the index is as it was");
}

/// Git would accept an ignored file into the index, and `check --staged` would then stop because the
/// file is both tracked and ignored. On the working tree, a project may keep the file out of Git.
#[test]
fn index_staged_refuses_a_changelog_that_git_ignores() {
    let sandbox = changelog_project("index-staged-ignored");
    sandbox.write(".gitignore", &format!("/{ASSEMBLED}\n"));
    sandbox.git(&["rm", "-q", "--cached", ASSEMBLED]);
    sandbox.git(&["add", ".gitignore"]);
    runner::index(&sandbox.dir, IndexMode::Working).expect("no refusal on the working tree");
    let refused = runner::index(&sandbox.dir, IndexMode::Staged).expect_err("a refusal");
    assert!(
        refused.starts_with("ALL-CHANGES.md: Git ignores this generated file"),
        "{refused}"
    );
    assert!(refused.contains("Nothing was written."), "{refused}");
}

/// Staged and unstaged edits are no reason to refuse while both trees need the same generated
/// files.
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

/// The page that `--fix` would write includes the unstaged edit, and staging it would spoil the
/// partial commit. So nothing is written, and the refusal names the page. See
/// `design@check@fix-refuses-to-spoil-a-partial-commit`.
#[test]
fn fix_refuses_where_the_two_trees_need_different_generated_files() {
    let sandbox = partial_commit("fix-differs");
    let before = working_files(&sandbox);
    let outcome = runner::check(&sandbox.dir, CheckMode::Fix).expect("the fix runs");
    assert_eq!(outcome.fixed, Vec::new());
    match &outcome.end {
        CheckEnd::Refused(FixRefusal::StagedDiffers { paths, .. }) => {
            assert_eq!(*paths, [PathBuf::from(FIX_PAGE)]);
        }
        other => panic!("a refusal: {other:?}"),
    }
    assert_eq!(working_files(&sandbox), before, "nothing is written");
}

/// The refusal names only the files that `--fix` would write. A page that is already current on
/// disk is not one of them, even if the staged tree needs another.
#[test]
fn fix_refuses_naming_only_the_files_it_would_write() {
    let sandbox = partial_commit("fix-differs-current");
    // The page is now current on disk, while the staged tree needs the one with the first edit
    // alone.
    let generated = runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    assert_eq!(generated.failure, None);
    // This introduction is not staged and leaves AGENTS.md for `--fix` to write.
    sandbox.write(FIX_INTRODUCTION, "Inspect the apparatus later.\n");
    let outcome = runner::check(&sandbox.dir, CheckMode::Fix).expect("the fix runs");
    match &outcome.end {
        CheckEnd::Refused(FixRefusal::StagedDiffers { paths, .. }) => {
            assert_eq!(*paths, [PathBuf::from(FIX_ENTRY)]);
        }
        other => panic!("a refusal: {other:?}"),
    }
}

/// With nothing staged there is no partial commit to protect, and `--fix` writes.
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

/// The failure of a run of `generate` that started and wrote nothing.
fn refusal(outcome: Result<IndexOutcome, String>) -> String {
    let outcome = outcome.unwrap_or_else(|e| panic!("the run starts: {e}"));
    assert!(!outcome.wrote(), "{outcome:?}");
    outcome
        .failure
        .unwrap_or_else(|| panic!("a failure: {:?}", outcome.files))
}

/// A walk row hides the page, so only the writer can notice that the index holds a submodule, a
/// symbolic link or a directory in its place. It must not replace such an entry, or those below the
/// directory. The directory is already refused while the handbook is assembled, so `index` returns
/// an error for it.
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

    // A directory in the index at the path of the page.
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

/// With the page current on disk `--fix` has nothing to write, so a partial commit is no reason to
/// refuse. Otherwise `generate`, one of the two remedies that the refusal names, could never clear
/// it.
#[test]
fn fix_refuses_nothing_where_it_would_write_nothing() {
    let sandbox = partial_commit("fix-writes-nothing");
    runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    let outcome = judged(&sandbox.dir, CheckMode::Fix);
    assert_eq!(outcome.fixed, Vec::new());
    assert!(!judgement(&outcome).failed(), "{:?}", outcome.end);
}

/// With `core.autocrlf=true` a clone holds CRLF in every text file, and it has to pass before
/// anyone edits it. So a generated file that differs only in its line endings is current for
/// `check`, for `check --fix`, and for the working copies that `generate --staged` names. See
/// `design@check@generated-text-compared-without-line-endings`. `generate` and `generate --staged`
/// compare bytes in the tree they write, and write such a file again.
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

    // A partial commit. The staged changelog gains an entry that the working copy lacks, so the two
    // trees need different assembled files. The one on disk is right for the working tree.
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

/// A register can occupy a location's own directory and be divided into areas. All its citations
/// then use the name of that location. What `list` and `show` answer about it is in the test of
/// the same name in `path@testing@tests/lookups.rs`.
#[test]
fn a_subject_register_at_a_location_s_path_keeps_its_areas_under_one_anchor() {
    let sandbox = game_sandbox("subject-register");
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(found, Vec::new());
    assert!(
        !sandbox.path("game-design/index.md").exists(),
        "no listing is generated for the home"
    );
}

/// If a register occupies a location's directory, that directory and its README.md are the
/// register. Citing either by its path is refused, from every anchor and also as `planned`, and the
/// finding names the `register` form.
#[test]
fn every_path_to_a_home_at_its_carrier_s_path_names_the_register() {
    let sandbox = game_sandbox("carrier-home-forms");
    sandbox.write(
        "README.md",
        "# core-mock\n\nSee `path@core-mock@game-design/`, `path@gdd@README.md` and \
         `path@elsewhere@game-design/README.md`.\n",
    );
    let plan = "docs/work/a-plan/README.md";
    sandbox.write(plan, "# A plan\n\nIt creates `planned@gdd@README.md`.\n");
    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    let by_path = |span: &str| {
        unresolved(
            "README.md",
            3,
            span,
            Cause::HomeByPath {
                anchor: "gdd".to_string(),
                register: "game-design".to_string(),
            },
        )
    };
    assert_eq!(
        references(&found),
        vec![
            by_path("path@core-mock@game-design/"),
            by_path("path@gdd@README.md"),
            by_path("path@elsewhere@game-design/README.md"),
            unresolved(
                plan,
                3,
                "planned@gdd@README.md",
                Cause::NowExists {
                    target: PathBuf::from("game-design/README.md"),
                    form: "register@gdd@game-design".to_string(),
                }
            ),
        ]
    );
}

/// A register attached to a component lies under its docs/ and needs no location, per
/// `design@model@a-component-carries-what-a-project-attaches`. The directory may be absent while
/// there is no entry, but a file in its place is reported. What `list` and `show` answer is in
/// the test of the same name in `path@testing@tests/lookups.rs`.
#[test]
fn a_component_carries_the_register_a_project_attaches_to_it() {
    let sandbox = attached_game_sandbox("component-attached");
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
            TreeFinding::NoFileHome {
                anchor: "core-mock".to_string(),
                register: "game-design".to_string(),
            },
            "docs/game-design"
        )]
    );
}

/// A register that occupies its location's directory cannot be a single file instead. So `rules.md`
/// and `notes.md` here are ordinary documents, per `design@model@register-in-a-location-s-own-directory`.
#[test]
fn a_register_at_its_carrier_s_path_claims_no_file_beside_it() {
    let manifest =
        "[project]\nhandbook = \"v1\"\nchecker-version = \"fixture\"\nname = \"core-mock\"\n\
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

/// No citation names a register at every component it is attached to, neither by `register` nor by
/// `path`, and the finding says what to write. The third citation is about an entry that is not
/// defined, and the finding has to say that its register occupies the location's own directory.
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
        "# core-mock\n\nSee `register@*@lore`, `path@*@docs/lore/` and \
         `game-design@gdd@nowhere`.\n",
    );
    sandbox.stage();
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(
        found,
        vec![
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
                "game-design@gdd@nowhere",
                Cause::Undefined {
                    anchor: "gdd".to_string(),
                    kind: "game-design".to_string(),
                    id: "nowhere".to_string(),
                    home: "home at its own directory".to_string(),
                    one_file_each: false,
                }
            ),
        ]
    );
}

/// A register can have two homes, and one that every component carries can sit at the root. Neither
/// raises a finding, and no listing is written for the homes. What `show` and `list` answer about
/// them is in the test of the same name in `path@testing@tests/lookups.rs`.
#[test]
fn each_home_of_a_subject_register_lists_its_own_subjects() {
    let sandbox = two_homes_sandbox("subject-two-homes");
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(found, Vec::new());
    for home in ["game-design", "aa-lore"] {
        assert!(
            !sandbox.path(&format!("{home}/index.md")).exists(),
            "no listing is generated for {home}"
        );
    }

    let sandbox = component_subject_sandbox("subject-component-scope");
    let (found, _) = findings(&sandbox.dir, CheckMode::Working);
    assert_eq!(found, Vec::new());
}

/// Keeps a directory read-only while it lives, so that no generated file can be written there. A
/// read-only file alone would not do, because the run replaces files instead of writing into them.
/// Dropping it restores the permissions, or the sandbox could not be removed. Windows has no such
/// permissions, per `design@knowledge-architect@platform-skips`, so the tests that need them are left
/// out there.
#[cfg(unix)]
struct ReadOnlyDir(PathBuf);

#[cfg(unix)]
impl ReadOnlyDir {
    /// Makes the parent directory of `rel` read-only. Returns `None` for a user such as root, whom
    /// permissions do not stop.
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

/// Changes the end of a generated file and leaves its first line. Without that line a reading copy
/// counts as written by hand, and the run would refuse it instead of writing.
#[cfg(unix)]
fn make_stale(sandbox: &Sandbox, rel: &Path) {
    let path = sandbox.dir.join(rel);
    let text = std::fs::read_to_string(&path).expect("the generated file");
    std::fs::write(&path, format!("{text}stale\n")).expect("the stale file");
}

/// `generate` stops at the first file it cannot write. It lists none after it, since it never
/// reached them. It needs a [`ReadOnlyDir`].
#[cfg(unix)]
#[test]
fn index_lists_no_file_after_the_one_it_failed_to_write() {
    let sandbox = handbook_project("index-stops-at-a-failure");
    let all = runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    let failing = all
        .files
        .iter()
        .position(|(path, _)| path.starts_with(".knowledge-architect/handbook"))
        .expect("a handbook page");
    assert!(failing + 1 < all.files.len(), "{:?}", all.files);
    let (page, _) = &all.files[failing];
    make_stale(&sandbox, page);
    let Some(_read_only) = ReadOnlyDir::of(&sandbox, page) else {
        return;
    };
    let outcome = runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    assert!(outcome.failure.is_some(), "{outcome:?}");
    // In `all` every file was current, so the files before the page are listed as they were.
    assert_eq!(outcome.files, all.files[..failing]);
}

/// A full disk must not cut a generated file short. Without its first line, the next run would take
/// a reading copy for handwritten and refuse to replace it. A limit on the size of files stands in
/// for the full disk, since the file can then be opened and only the write fails. Windows has no such
/// limit, per `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
#[test]
fn a_write_that_fails_leaves_the_old_file_and_the_next_fix_succeeds() {
    let sandbox = handbook_project("fix-full-disk");
    let copy = Path::new("docs/principles.md");
    make_stale(&sandbox, copy);
    sandbox.stage();
    let old = std::fs::read(sandbox.dir.join(copy)).expect("the reading copy");
    let names = || {
        let mut names: Vec<_> = std::fs::read_dir(sandbox.path("docs"))
            .expect("docs/")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        names.sort();
        names
    };
    let before = names();

    // Without the trap, the signal kills the process before the write can return its error.
    let out = std::process::Command::new("sh")
        .args(["-c", "trap '' XFSZ; ulimit -f 0; exec \"$@\"", "sh"])
        .arg(crate::support::klarch())
        .args(["check", "--fix"])
        .current_dir(&sandbox.dir)
        .output()
        .expect("the limited run");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{err}");
    assert!(err.contains("docs/principles.md"), "{err}");
    assert_eq!(
        std::fs::read(sandbox.dir.join(copy)).expect("the copy"),
        old
    );
    assert_eq!(names(), before, "a temporary file was left");

    let outcome = judged(&sandbox.dir, CheckMode::Fix);
    assert_eq!(outcome.fixed, [FixedFile::Regenerated(copy.to_path_buf())]);
}

/// The new file replaces the old one, so its permissions have to be copied. Git would otherwise show
/// an executable file as changed after each `generate`. Windows has no Unix mode bits, per
/// `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
#[test]
fn a_rewritten_file_keeps_its_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let sandbox = handbook_project("fix-permissions");
    let copy = Path::new("docs/principles.md");
    make_stale(&sandbox, copy);
    let path = sandbox.dir.join(copy);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("executable");
    let outcome = judged(&sandbox.dir, CheckMode::Fix);
    assert_eq!(outcome.fixed, [FixedFile::Regenerated(copy.to_path_buf())]);
    let mode = std::fs::metadata(&path).expect("the copy").permissions();
    assert_eq!(mode.mode() & 0o777, 0o755);
}

/// The first file is written and the second fails. The exit code has to be 1, because 2 would
/// promise that nothing changed. See `design@check@fix-exit-code-after-a-write`. It needs a
/// [`ReadOnlyDir`].
#[cfg(unix)]
#[test]
fn check_fix_exits_one_when_a_write_fails_after_a_write() {
    let sandbox = handbook_project("fix-partway");
    let all = runner::index(&sandbox.dir, IndexMode::Working).expect("generate runs");
    let first = &all.files[0].0;
    // In another directory, so that the first file stays writable.
    let second = &all
        .files
        .iter()
        .map(|(path, _)| path)
        .find(|path| path.parent() != first.parent())
        .expect("a generated file in another directory");
    make_stale(&sandbox, second);
    let Some(_read_only) = ReadOnlyDir::of(&sandbox, second) else {
        return;
    };
    make_stale(&sandbox, first);
    sandbox.stage();
    let outcome = runner::check(&sandbox.dir, CheckMode::Fix).unwrap();
    assert_eq!(outcome.fixed, [FixedFile::Regenerated(first.clone())]);
    assert!(
        matches!(outcome.end, CheckEnd::WriteFailed(_)),
        "{:?}",
        outcome.end
    );

    make_stale(&sandbox, first);
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(err.contains(&second.to_string_lossy()[..]), "{err}");
}
