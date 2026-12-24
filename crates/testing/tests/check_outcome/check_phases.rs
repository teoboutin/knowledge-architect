//! `check` through phases 1 to 3, the walk and what it reads, the untracked files of a run's
//! findings, `--staged` as a reader of the index, and the root's register `goal`: each test runs
//! `check` through the library and asserts on the judgement it returns, the phase that stopped
//! the run, the findings as variants with their sources, the walked count, the untracked set and
//! the tree judged.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use knowledge_architect_check::commands::{
    CheckEnd, CheckMode, CommitCause, CommitVerdict, IndexMode, Judgement,
};
use knowledge_architect_check::run::Phase;
use knowledge_architect_check::{
    CommitId, Finding, Found, LevelRepair, ModelFinding, ReferencesFinding, Region, Source,
};
use knowledge_architect_model::document::Trouble;
use knowledge_architect_model::resolve::Cause;
use knowledge_architect_model::{
    EntityFinding, ManifestFinding, Misplacement, NameRefusal, TreeFinding,
};

use crate::links::link_file;
use crate::runner;
use crate::support::fixtures::{commit_all, git, tiny_project, History, DANGLING};
use crate::support::{core_with_a_part, project, source, Sandbox};

use CheckMode::{Staged, Working};

/// The judgement of `check` in `mode` over the project at `dir`, which must run and judge a tree.
fn judge(dir: &Path, mode: CheckMode) -> Judgement {
    match runner::check(dir, mode)
        .unwrap_or_else(|e| panic!("the check could not run: {e}"))
        .end
    {
        CheckEnd::Judged(judgement) => *judgement,
        other => panic!("no judgement: {other:?}"),
    }
}

/// A file of the tree judged, as a whole.
fn whole(path: &str) -> Option<Source> {
    Some(Source::file(PathBuf::from(path), None))
}

/// One line of a file of the tree judged.
fn at(path: &str, line: u32) -> Option<Source> {
    Some(Source::file(PathBuf::from(path), Some(Region::line(line))))
}

/// A finding of phase 2 about the file `path` as a whole.
fn tree(kind: TreeFinding, path: &str) -> Finding {
    Finding::Model(ModelFinding::Tree(Found {
        kind,
        source: whole(path),
        fix: None,
    }))
}

/// A finding of phase 1, which names the manifest.
fn manifest(kind: ManifestFinding) -> Finding {
    Finding::Model(ModelFinding::Manifest(Found {
        kind,
        source: whole("knowledge-architect.toml"),
        fix: None,
    }))
}

/// The reference [`DANGLING`] holds, as the finding on it in `file` of `anchor`'s project.
fn dangling(anchor: &str, id: &str, file: &str, line: u32) -> Finding {
    Finding::References(Found {
        kind: ReferencesFinding::Unresolved {
            span: format!("design@{anchor}@{id}"),
            cause: Cause::Undefined {
                anchor: anchor.to_string(),
                kind: "design".to_string(),
                id: id.to_string(),
                home: "design home".to_string(),
            },
            file: PathBuf::from(file),
            goals_home: false,
            level: LevelRepair::default(),
        },
        source: at(file, line),
        fix: None,
    })
}

/// Each unresolved reference of `findings`, by its span, with its cause.
fn unresolved(findings: &[Finding]) -> Vec<(&str, &Cause)> {
    findings
        .iter()
        .filter_map(|finding| match finding {
            Finding::References(Found {
                kind: ReferencesFinding::Unresolved { span, cause, .. },
                ..
            }) => Some((span.as_str(), cause)),
            _ => None,
        })
        .collect()
}

/// The file the manifest names, rewritten with `from` replaced by `to`, which it must hold.
fn edit_manifest(dir: &Path, from: &str, to: &str) -> String {
    let text = std::fs::read_to_string(dir.join("knowledge-architect.toml")).expect("the manifest");
    assert!(text.contains(from), "{text}");
    text.replace(from, to)
}

/// The full object name of HEAD in `dir`.
fn head(dir: &Path) -> String {
    let out = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(dir)
        .output()
        .expect("git runs");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// The claim: a table no extension of the run reads is a phase-1 finding on the manifest, naming
/// its key, when the run registers no extension, as the binary registers none. The exit code and
/// the summary's phase line stay tested in `path@testing@tests/binary.rs`.
#[test]
fn the_binary_refuses_a_table_no_extension_of_it_claims() {
    let sandbox = project("core");
    let path = sandbox.path("knowledge-architect.toml");
    let mut text = std::fs::read_to_string(&path).expect("the mock manifest");
    text.push_str(
        "\n[rules]\ndir = \"r\"\ntext = \"t\"\nbody-starts-at = 0\nversion = \"v\"\n\
         past = \"p\"\nmanifest = \"m\"\n",
    );
    std::fs::write(&path, text).expect("the manifest written");
    sandbox.stage();
    let judgement = judge(&sandbox.dir, Working);
    assert_eq!(judgement.report.phase, Phase::Resolution);
    assert_eq!(
        judgement.report.findings,
        vec![manifest(ManifestFinding::UnreadExtensionKey {
            key: "rules".to_string(),
            table: true,
        })]
    );
}

/// The claim: a definition-site defect alone stops the run at phase 3, and the references
/// that would dangle because of it are not judged. Tried on a slug at a level its register does
/// not declare, and on a design area its map does not list.
#[test]
fn a_definition_site_defect_stops_the_run_at_phase_three() {
    let only_finding = |tag: &str, file: &str, text: &str| {
        let sandbox = Sandbox::seeded(tag, "dirhome", &[(file, text)]);
        let judgement = judge(&sandbox.dir, Working);
        let mut findings = judgement.report.findings;
        assert_eq!(judgement.report.phase, Phase::Definitions, "{findings:#?}");
        // One finding, the definition's: no finding of phase 4 on the reference to it.
        assert_eq!(findings.len(), 1, "{findings:#?}");
        findings.remove(0)
    };

    let slug = only_finding(
        "phase-three-level",
        "docs/goals/misplaced.md",
        "# Misplaced\n\n#### Too deep `##too-deep`\n\nIt points at `goal@too-deep`.\n",
    );
    assert!(
        matches!(
            &slug,
            Finding::Model(ModelFinding::Entities(Found {
                kind: EntityFinding::MisplacedSlug { id, at: Misplacement::Level(4), .. },
                source,
                ..
            })) if id == "too-deep" && *source == at("docs/goals/misplaced.md", 3)
        ),
        "{slug:#?}"
    );

    let area = only_finding(
        "phase-three-unmapped",
        "docs/design/unmapped.md",
        "# Unmapped\n\n## Not reachable `subject:not-reachable`\n\n### Why\n\n\
         It points at `design@dirhome@no-such-entry`.\n",
    );
    assert!(
        matches!(
            &area,
            Finding::Model(ModelFinding::Entities(Found {
                kind: EntityFinding::SubjectStructure { reason },
                source,
                ..
            })) if reason.contains("`design-area@dirhome@unmapped`")
                && *source == at("docs/design/README.md", 1)
        ),
        "{area:#?}"
    );
}

/// The claim: a symlink at a walked name is read as no document and is a phase-2 finding,
/// whether the index records it or only the working tree holds it, and a `skip-files` row keeps
/// it.
#[test]
fn a_symlink_is_a_phase_two_finding_in_both_readers_and_a_skip_row_keeps_it() {
    let link = || {
        tree(
            TreeFinding::Symlink {
                path: PathBuf::from("notes/link.md"),
            },
            "notes/link.md",
        )
    };
    let sandbox = Sandbox::new("symlink", "minimal");
    link_file("a.md", sandbox.path("notes/link.md"));
    sandbox.stage();
    let judgement = judge(&sandbox.dir, Working);
    assert_eq!(judgement.report.phase, Phase::Tree);
    assert_eq!(judgement.report.findings, vec![link()]);
    // Untracked, the same: the kind is read off the working tree where the index has none.
    let untracked = Sandbox::new("symlink-untracked", "minimal");
    link_file("a.md", untracked.path("notes/link.md"));
    assert_eq!(judge(&untracked.dir, Working).report.findings, vec![link()]);

    sandbox.write(
        "knowledge-architect.toml",
        &edit_manifest(
            &sandbox.dir,
            "skip-files = [\"notes/generated.md\"]",
            "skip-files = [\"notes/link.md\", \"notes/generated.md\"]",
        ),
    );
    sandbox.stage();
    let judgement = judge(&sandbox.dir, Working);
    assert!(!judgement.failed(), "{:#?}", judgement.report.findings);
}

/// The claim: a submodule's gitlink is a phase-2 finding naming it, `commits` reports the same
/// finding in the commit that adds it, and an `exclude` row is the declared silence. The entry is
/// written straight into the index, since a submodule needs no checkout to be one.
#[test]
fn a_gitlink_is_a_phase_two_finding_and_an_exclude_row_declares_the_silence() {
    let history = History::new("gitlink");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // A gitlink names a commit, which need not be reachable; the empty directory is what an
    // uninitialised submodule looks like, and what keeps the staging step from removing it.
    std::fs::create_dir_all(history.dir.join("vendor/sub")).expect("the submodule's place");
    history.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        "160000,e69de29bb2d1d6434b8b29ae775ad8c2e48c5391,vendor/sub",
    ]);
    let gitlink = tree(
        TreeFinding::Gitlink {
            path: PathBuf::from("vendor/sub"),
        },
        "vendor/sub",
    );
    let judgement = judge(&history.dir, Working);
    assert_eq!(judgement.report.phase, Phase::Tree);
    assert_eq!(judgement.report.findings, vec![gitlink.clone()]);

    let sha = history.commit("A submodule is added\n");
    let commits = runner::commits(&history.dir, &format!("{base}..HEAD"))
        .unwrap_or_else(|e| panic!("commits could not run: {e}"));
    // The two readers agree: the same finding, in the commit's tree.
    let mut in_commit = gitlink;
    in_commit
        .source_mut()
        .expect("a source")
        .set_commit(CommitId(head(&history.dir)));
    assert_eq!(commits.findings, vec![in_commit]);
    match &commits.commits[..] {
        [(name, CommitVerdict::Failed { causes })] if *name == sha => assert_eq!(
            causes,
            &[CommitCause::Stopped {
                phase: Phase::Tree,
                findings: 1
            }]
        ),
        other => panic!("{other:?}"),
    }

    history.write(
        "knowledge-architect.toml",
        &edit_manifest(&history.dir, "exclude = []", "exclude = [\"vendor/sub\"]"),
    );
    let judgement = judge(&history.dir, Working);
    assert!(!judgement.failed(), "{:#?}", judgement.report.findings);
}

/// The claim: a tracked document a `.gitignore` line covers is still walked, and the pair is a
/// finding naming the file.
///
/// The recipe is the one the tracker entry this closed carried, and the entry is gone with the
/// defect. Under the hand-rolled matcher the second run found nothing:
/// the ignore line pruned the document from the walk AND from the inverse assertion, so the
/// dangling reference in it was read by no check and the run passed. Git's tracked listing is
/// unaffected by the ignore rules, so the reference is still found, and the contradiction
/// between the index and the ignore rules is reported instead of being silent.
#[test]
fn a_tracked_document_an_ignore_line_covers_is_walked_and_reported() {
    let sandbox = Sandbox::new("tracked-ignored", "minimal");
    sandbox.write("notes/b.md", DANGLING);
    sandbox.stage();

    let before = judge(&sandbox.dir, Working);
    assert_eq!(
        before.report.findings,
        vec![dangling("minimal", "no-such-thing", "notes/b.md", 3)],
        "the dangling reference is a finding"
    );

    // The recipe: one root gitignore line holding the document's bare filename. The document
    // is already tracked, so `git add -A` leaves it tracked.
    sandbox.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\n/.knowledge-architect/local.md\nb.md\n",
    );
    sandbox.stage();
    let after = judge(&sandbox.dir, Working);
    // The contradiction is a phase-2 fact, so the run stops there and the dangling reference
    // is not judged: nothing later is judged over an incomplete model. That the document is still
    // walked is what the walk count says.
    assert_eq!(after.report.phase, Phase::Tree);
    assert_eq!(
        after.report.findings,
        vec![tree(TreeFinding::TrackedAndIgnored, "notes/b.md")],
        "the tracked-and-ignored pair must be named"
    );
    assert_eq!(
        after.report.structure.walked, before.report.structure.walked,
        "the document must still be walked"
    );
    // The report counts what was walked, on a failing run as readily as a passing one.
    assert!(after.report.structure.walked > 0);
}

/// The claim: a file outside the walk that cannot be read stops the run at phase 2, in one finding
/// on it.
///
/// The read is made to fail by a loop, not by a mode: the tracked file is replaced on disk by a
/// symlink to itself, which every user fails to open, root included, where root reads through a
/// mode of 000. The index still records a regular file, so the listing does not report a
/// symlink and the file reaches the read.
#[test]
fn an_unreadable_file_outside_the_walk_is_a_phase_two_finding_naming_it() {
    let sandbox = Sandbox::seeded("unreadable-outside", "minimal", &[("notes/old.txt", "x\n")]);
    let path = sandbox.path("notes/old.txt");
    std::fs::remove_file(&path).expect("the file");
    link_file("old.txt", &path);
    assert!(
        std::fs::read(&path).is_err(),
        "the loop must fail every read, or this test asserts nothing"
    );
    let judgement = judge(&sandbox.dir, Working);
    let findings = &judgement.report.findings;
    assert_eq!(judgement.report.phase, Phase::Tree, "{findings:#?}");
    assert!(
        matches!(
            &findings[..],
            [Finding::Model(ModelFinding::Tree(Found {
                kind: TreeFinding::OutsideUnreadable { .. },
                source,
                ..
            }))] if *source == whole("notes/old.txt")
        ),
        "{findings:#?}"
    );

    // Readable again, it is an ordinary file outside the walk, and the run passes.
    std::fs::remove_file(&path).expect("the symlink");
    std::fs::write(&path, "x\n").expect("the file");
    let judgement = judge(&sandbox.dir, Working);
    assert!(!judgement.failed(), "{:#?}", judgement.report.findings);
}

/// The claim: a file outside the walk that git lists and the disk does not hold, and an untracked
/// nested repository, are each one phase-2 finding of a kind of its own, not the one for a file
/// that could not be read.
#[test]
fn a_missing_file_and_a_nested_repository_outside_the_walk_are_named_for_what_they_are() {
    let sandbox = Sandbox::seeded("missing-outside", "minimal", &[("notes/old.txt", "x\n")]);
    std::fs::remove_file(sandbox.path("notes/old.txt")).expect("the file");
    assert_eq!(
        judge(&sandbox.dir, Working).report.findings,
        vec![tree(TreeFinding::OutsideMissing, "notes/old.txt")]
    );

    let nested = Sandbox::new("nested-outside", "minimal");
    nested.write("sub/a.txt", "x\n");
    git(&nested.path("sub"), &["init", "-q"]);
    assert_eq!(
        judge(&nested.dir, Working).report.findings,
        vec![tree(TreeFinding::OutsideDirectory, "sub/")]
    );
}

/// The claim: a name the walk refuses is reported as git lists it, by `check --staged` and in a
/// commit's tree by `commits`, a link's as a file's, and is reported beside a file whose path
/// differs from it by the separator alone. The index and the commit hold the names, so every
/// system runs it, though Windows alone can take one for the other; there a path compares equal
/// whatever its separator, so the spelling is asserted on the location a run prints. Mutation
/// checked: `Source::location` of `path@model@src/finding.rs` respelling `\` as `/`; caught.
#[test]
fn a_refused_name_of_an_index_or_a_commit_is_printed_as_listed() {
    let history = History::new("refused-listed");
    tiny_project(&history, false);
    history.write("notes/b.md", "# B\n\nA note.\n");
    let base = history.commit("The project is created\n");
    // Git for Windows refuses such a name otherwise.
    history.git(&["config", "core.protectNTFS", "false"]);
    let blob = {
        let out = Command::new("git")
            .args(["rev-parse", "HEAD:notes/b.md"])
            .current_dir(&history.dir)
            .output()
            .expect("git runs");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    for entry in [
        format!("100644,{blob},notes\\b.md"),
        format!("120000,{blob},notes\\link.md"),
    ] {
        history.git(&["update-index", "--add", "--cacheinfo", &entry]);
    }
    let listed = vec![
        tree(
            TreeFinding::RefusedName {
                why: Some(NameRefusal::Forbidden('\\')),
            },
            "notes\\b.md",
        ),
        tree(
            TreeFinding::Symlink {
                path: PathBuf::from("notes\\link.md"),
            },
            "notes\\link.md",
        ),
    ];
    let locations =
        |findings: &[Finding]| findings.iter().map(Finding::location).collect::<Vec<_>>();
    let judgement = judge(&history.dir, Staged);
    assert_eq!(judgement.report.findings, listed);
    assert_eq!(
        locations(&judgement.report.findings),
        ["notes\\b.md", "notes\\link.md"]
    );

    history.git(&["commit", "-q", "-m", "The names are committed"]);
    let commits = runner::commits(&history.dir, &format!("{base}..HEAD"))
        .unwrap_or_else(|e| panic!("commits could not run: {e}"));
    let id = CommitId(head(&history.dir));
    let in_commit: Vec<Finding> = listed
        .into_iter()
        .map(|mut finding| {
            finding
                .source_mut()
                .expect("a source")
                .set_commit(id.clone());
            finding
        })
        .collect();
    assert_eq!(commits.findings, in_commit);
    let short = id.short();
    assert_eq!(
        locations(&commits.findings),
        [
            format!("commit {short}: notes\\b.md"),
            format!("commit {short}: notes\\link.md")
        ]
    );
}

/// The claim: an untracked file whose name is not UTF-8 and that is no text is among the run's
/// untracked files, which asks git's listing for the finding's file by the bytes the name has.
/// Windows and macOS refuse the name, per `design@knowledge-architect@platform-skips`. Mutation:
/// `spelled` of `path@model@src/finding.rs` giving the text of `slashed` on every system; caught.
#[cfg(target_os = "linux")]
#[test]
fn an_untracked_file_whose_name_is_not_utf_eight_is_named_as_untracked() {
    use std::os::unix::ffi::OsStrExt;
    let sandbox = Sandbox::new("untracked-bytes", "minimal");
    sandbox.stage();
    let name = std::ffi::OsStr::from_bytes(b"notes/b\xff.md");
    std::fs::write(sandbox.path("").join(name), b"\xff\xfe").expect("the file");
    let judgement = judge(&sandbox.dir, Working);
    assert!(judgement.failed());
    assert_eq!(
        judgement.untracked,
        BTreeSet::from([PathBuf::from(name)]),
        "{:#?}",
        judgement.report.findings
    );
}

/// The claim: a symlink whose name the walk refuses is one finding, the link's, and not a second
/// for its name. Windows refuses the name, per `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
#[test]
fn a_symlink_with_a_refused_name_is_one_finding() {
    let sandbox = Sandbox::new("symlink-refused", "minimal");
    link_file("README.md", sandbox.path("a:b"));
    sandbox.stage();
    assert_eq!(
        judge(&sandbox.dir, Working).report.findings,
        vec![tree(
            TreeFinding::Symlink {
                path: PathBuf::from("a:b"),
            },
            "a:b"
        )]
    );
}

/// The claim: a name holding a line break is one finding, whose location a run prints on one
/// line, and the file is read by nothing; a `skip-files` row keeps it. Windows refuses the name,
/// per `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
#[test]
fn a_name_holding_a_newline_is_one_finding_on_one_line_and_its_contents_are_read_by_nothing() {
    // The reproduction the issue named: a markdown file whose name holds a newline, holding a
    // reference that would be a finding if the file were read. The refusal is the one finding,
    // its location on one line with the newline escaped; the reference inside is reported by
    // nothing.
    let sandbox = Sandbox::seeded("newline-name", "minimal", &[("notes/a\nb.md", DANGLING)]);
    let judgement = judge(&sandbox.dir, Working);
    assert_eq!(
        judgement.report.findings,
        vec![tree(
            TreeFinding::RefusedName {
                why: Some(NameRefusal::LineBreak),
            },
            "notes/a\nb.md"
        )]
    );
    assert_eq!(judgement.report.findings[0].location(), "notes/a\\nb.md");

    // The declared way to keep such a file: a `skip-files` row, which a TOML string spells
    // with an escape. The row takes the file out of the walk like any other, so the run
    // passes and the file is still read by nothing.
    let kept = Sandbox::seeded("newline-kept", "minimal", &[("notes/a\nb.md", DANGLING)]);
    kept.write(
        "knowledge-architect.toml",
        &edit_manifest(
            &kept.dir,
            "skip-files = [\"notes/generated.md\"]",
            "skip-files = [\"notes/a\\nb.md\", \"notes/generated.md\"]",
        ),
    );
    kept.stage();
    let judgement = judge(&kept.dir, Working);
    assert!(!judgement.failed(), "{:#?}", judgement.report.findings);
}

/// The claim: a `.gitignore` below the root decides the walk too.
///
/// The matcher this replaced read the root file alone, so a document under a nested ignore was
/// walked and its planted defect reported. Both halves are asserted, because a test that only
/// showed the silence would pass over a walk that had stopped reading anything at all.
#[test]
fn a_nested_gitignore_is_honoured() {
    let ignored = Sandbox::seeded(
        "nested-ignored",
        "minimal",
        &[
            ("notes/.gitignore", "scratch.md\n"),
            ("notes/scratch.md", DANGLING),
        ],
    );
    let silent = judge(&ignored.dir, Working);
    assert!(
        !silent.failed(),
        "the nested ignore rule covers it: {:#?}",
        silent.report.findings
    );

    let walked = Sandbox::seeded(
        "nested-walked",
        "minimal",
        &[("notes/scratch.md", DANGLING)],
    );
    let live = judge(&walked.dir, Working);
    assert_eq!(
        live.report.findings,
        vec![dangling("minimal", "no-such-thing", "notes/scratch.md", 3)],
        "without the rule the file is live"
    );
    // Exactly one file separates the two copies, and the count says so. A count that did not
    // follow the walk would read alike here.
    assert_eq!(
        live.report.structure.walked,
        silent.report.structure.walked + 1
    );
}

/// The claim: a path reference whose target the ignore rules cover is exempt from the existence
/// assertion, and the exemption is decided by the rules rather than by what is on disk.
///
/// The target below is on no disk at all: it is a generated path, which is the case the
/// exemption exists for. A run that asked the filesystem, or that asked git nothing, reports it
/// as dangling — so the second half of the test is the same tree without the ignore line.
#[test]
fn a_reference_to_an_ignored_target_is_exempt_and_the_rules_decide_it() {
    let pointer = "# A mock document\n\nIt points at `path@minimal@build-output/out.txt` and at \
                   `path@minimal@build-output/`.\n";
    let exempt = Sandbox::seeded(
        "ignored-target",
        "minimal",
        &[
            (
                ".gitignore",
                "/.knowledge-architect/worktrees/\n/.knowledge-architect/local.md\nbuild-output/\n",
            ),
            ("notes/a.md", pointer),
        ],
    );
    let judgement = judge(&exempt.dir, Working);
    assert!(
        !judgement.failed(),
        "the ignore rules cover the target: {:#?}",
        judgement.report.findings
    );

    let asserted = Sandbox::seeded("unignored-target", "minimal", &[("notes/a.md", pointer)]);
    let judgement = judge(&asserted.dir, Working);
    let findings = &judgement.report.findings;
    // Both the file claim and the directory claim, and nothing else.
    assert_eq!(findings.len(), 2, "{findings:#?}");
    assert_eq!(
        unresolved(findings),
        [
            (
                "path@minimal@build-output/out.txt",
                &Cause::Missing {
                    target: PathBuf::from("build-output/out.txt")
                }
            ),
            (
                "path@minimal@build-output/",
                &Cause::Missing {
                    target: PathBuf::from("build-output")
                }
            ),
        ]
    );
}

/// The claim: a tracked file the working tree does not hold is reported, not dropped.
///
/// An unstaged deletion leaves a path in git's listing with no bytes behind it. Dropping it
/// would take a live document out of every check on the strength of a working-tree state, which
/// is the shape `design@model@a-failed-parse-is-loud` refuses. The finding names the deletion
/// rather than reporting an encoding failure, because the two need different repairs.
#[test]
fn a_tracked_file_the_working_tree_does_not_hold_is_reported() {
    let sandbox = Sandbox::new("deleted-tracked", "minimal");
    let before = judge(&sandbox.dir, Working);
    assert!(
        !before.failed(),
        "the fixture starts clean under this family: {:#?}",
        before.report.findings
    );

    std::fs::remove_file(sandbox.path("notes/b.md")).expect("a staged fixture file");
    let deleted = judge(&sandbox.dir, Working);
    assert_eq!(
        deleted.report.findings,
        vec![tree_at(
            TreeFinding::Unparsed {
                trouble: Trouble::Missing,
            },
            "notes/b.md",
            1
        )]
    );
    assert_eq!(
        deleted.report.structure.walked, before.report.structure.walked,
        "the path stays in the walk while the index holds it"
    );

    // Staging the deletion is the repair, and it takes the path out of the listing. What is
    // then reported is the fixture's own pointer at the file, dangling, which is the tree's
    // fact and not the walk's.
    sandbox.stage();
    let after = judge(&sandbox.dir, Working);
    assert_eq!(
        unresolved(&after.report.findings),
        [(
            "path@notes@b.md",
            &Cause::Missing {
                target: PathBuf::from("notes/b.md")
            }
        )]
    );
    assert_eq!(
        after.report.findings.len(),
        1,
        "{:#?}",
        after.report.findings
    );
    assert_eq!(
        after.report.structure.walked,
        before.report.structure.walked - 1
    );
}

/// A finding of phase 2 at one line of `path`.
fn tree_at(kind: TreeFinding, path: &str, line: u32) -> Finding {
    Finding::Model(ModelFinding::Tree(Found {
        kind,
        source: at(path, line),
        fix: None,
    }))
}

/// The claim: the files of a run's findings that git does not track are the run's untracked
/// files, each once, since the walk reads such a file whether or not it is committed; a finding in
/// a tracked file adds none. The note that names them, its repair and its place above the verdict
/// stay tested in `path@testing@tests/binary.rs`.
#[test]
fn a_finding_in_an_untracked_file_is_followed_by_a_note_naming_it() {
    // Each finding is an unanchored path into `docs/`, a directory the mock holds.
    let sandbox = Sandbox::seeded("untracked-note", "core", &[("tracked.md", "`docs/a`\n")]);
    let judgement = judge(&sandbox.dir, Working);
    let files = |judgement: &Judgement| {
        judgement
            .report
            .findings
            .iter()
            .map(|finding| finding.location())
            .collect::<Vec<_>>()
    };
    assert_eq!(files(&judgement), ["tracked.md:1"]);
    assert!(judgement.untracked.is_empty(), "{:?}", judgement.untracked);

    // Written after the copy was staged, so git does not track it.
    sandbox.write("scratch.md", "`docs/c`\n");
    let judgement = judge(&sandbox.dir, Working);
    assert!(
        files(&judgement).contains(&"scratch.md:1".to_string()),
        "{:#?}",
        judgement.report.findings
    );
    assert_eq!(
        judgement.untracked,
        BTreeSet::from([PathBuf::from("scratch.md")])
    );

    // Two findings in one file name it once, beside a second file.
    sandbox.write("scratch.md", "`docs/c`\n`docs/e`\n");
    sandbox.write("other.md", "`docs/g`\n");
    let judgement = judge(&sandbox.dir, Working);
    assert_eq!(
        judgement.untracked,
        BTreeSet::from([PathBuf::from("other.md"), PathBuf::from("scratch.md")])
    );
}

/// The claim: a finding with no line, from a run stopped at phase 2, puts its file among the
/// untracked files like any other, its name kept whole where it holds a line break. The note's
/// escaping of that name stays tested in `path@testing@tests/binary.rs`.
#[test]
fn the_untracked_note_covers_a_phase_two_stop_and_escapes_the_name() {
    let mut cases = vec![("bytes", "bytes.md", &b"\xff\xfe\n"[..])];
    // Windows refuses a name that holds a line break, per `design@knowledge-architect@platform-skips`.
    if cfg!(unix) {
        cases.push(("name", "nl\nname.md", b"text\n"));
    }
    for (tag, file, bytes) in cases {
        let sandbox = Sandbox::new(&format!("untracked-note-phase-two-{tag}"), "core");
        std::fs::write(sandbox.path(file), bytes).expect("an untracked file");
        let judgement = judge(&sandbox.dir, Working);
        assert_eq!(judgement.report.phase, Phase::Tree, "{tag}");
        assert_eq!(
            judgement.untracked,
            BTreeSet::from([PathBuf::from(file)]),
            "{tag}: {:#?}",
            judgement.report.findings
        );
    }
}

/// The claim: an untracked manifest is no untracked file of the run, since it is read whatever git
/// says of it and neither moving it out nor ignoring it is a way out.
#[test]
fn an_untracked_manifest_brings_no_untracked_note() {
    let sandbox = Sandbox::new("untracked-note-manifest", "core");
    sandbox.git(&["rm", "-q", "--cached", "knowledge-architect.toml"]);
    let text =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write("knowledge-architect.toml", &format!("{text}\n[bogus]\n"));
    let judgement = judge(&sandbox.dir, Working);
    assert_eq!(
        judgement.report.findings,
        vec![manifest(ManifestFinding::UnreadExtensionKey {
            key: "bogus".to_string(),
            table: true,
        })]
    );
    assert!(judgement.untracked.is_empty(), "{:?}", judgement.untracked);
}

/// The claim: `check --staged` judges the tree git's index would commit and nothing of the
/// working tree, in both directions, and plain `check` judges the working tree and names no tree.
/// With nothing staged it says it judged HEAD's tree. Per `design@check@staged-tree-source`.
#[test]
fn check_staged_judges_the_index_and_not_the_working_tree() {
    let sandbox = Sandbox::new("staged-verdict", "dirhome");
    commit_all(&sandbox, "the base");
    let readme = std::fs::read_to_string(sandbox.path("README.md")).expect("the README");
    let dangling_text = format!("{readme}\nIt leans on `design@dirhome@no-such-entry` too.\n");
    let line = u32::try_from(readme.lines().count() + 2).expect("a line number");
    let finding = dangling("dirhome", "no-such-entry", "README.md", line);

    // A dangling reference staged, and the working tree restored: the index fails alone.
    sandbox.write("README.md", &dangling_text);
    sandbox.git(&["add", "README.md"]);
    sandbox.write("README.md", &readme);
    let working = judge(&sandbox.dir, Working);
    assert!(
        !working.failed(),
        "the working tree passes: {:#?}",
        working.report.findings
    );
    assert_eq!(working.tree, None, "plain `check` names no tree");
    let staged = judge(&sandbox.dir, Staged);
    assert_eq!(
        staged.report.findings,
        vec![finding.clone()],
        "the staged tree fails"
    );
    assert_eq!(staged.tree, Some("staged"));

    // The reverse: the index holds HEAD's README, the working tree the dangling one.
    sandbox.git(&["add", "README.md"]);
    sandbox.write("README.md", &dangling_text);
    let working = judge(&sandbox.dir, Working);
    assert_eq!(
        working.report.findings,
        vec![finding],
        "the working tree fails"
    );
    let staged = judge(&sandbox.dir, Staged);
    assert!(
        !staged.failed(),
        "the staged tree passes: {:#?}",
        staged.report.findings
    );
    assert_eq!(
        staged.tree,
        Some("staged (nothing staged: the tree of HEAD)"),
        "nothing is staged, and the run says so"
    );
}

/// The claim: a required document missing at the root Component is a finding that marks it the
/// root's, which takes the one repair that applies, creating it: the root is no member of
/// `[project] components`, so the repair a listed Component's finding names, to stop listing it,
/// cannot be carried out there.
#[test]
fn a_root_missing_a_required_document_is_told_only_to_create_it() {
    let sandbox = Sandbox::new("root-readme", "dirhome");
    std::fs::remove_file(sandbox.path("README.md")).expect("the root README");
    sandbox.stage();
    assert_eq!(
        judge(&sandbox.dir, Working).report.findings,
        vec![tree(
            TreeFinding::ComponentDocumentMissing {
                component: "dirhome".to_string(),
                document: "README.md".to_string(),
                root: true,
            },
            "README.md"
        )]
    );
}

/// The claim, per `design@model@escape-anchor-elsewhere`: an escape whose target is a working
/// document's directory or any file inside it, a nested document or a file of its `material/`
/// included, is told the working document's own form, never a `path` the next run refuses; and a
/// path opening with `..` is read from its document first, so the form names the file its writer
/// meant.
#[test]
fn an_escape_resolving_here_names_a_form_the_next_run_accepts() {
    let sandbox = Sandbox::new("escape-forms", "dirhome");
    sandbox.write(
        "docs/work/a-probe-plan/README.md",
        "# A probe plan\n\n- [Detail](notes/detail.md)\n- [Old notes](material/old.txt)\n",
    );
    sandbox.write("docs/work/a-probe-plan/notes/detail.md", "# Detail\n");
    sandbox.write("docs/work/a-probe-plan/material/old.txt", "earlier notes\n");
    let plan = "work@a-probe-plan";
    let cases = [
        ("docs/work/a-probe-plan/", plan),
        ("docs/work/a-probe-plan/README.md", plan),
        ("docs/work/a-probe-plan/notes/detail.md", plan),
        ("docs/work/a-probe-plan/material/old.txt", plan),
        ("../README.md", "path@dirhome@README.md"),
    ];
    let text: String = cases
        .iter()
        .map(|(path, _)| format!("See `path@elsewhere@{path}`.\n\n"))
        .collect();
    sandbox.write("docs/probe.md", &format!("# Probe\n\n{text}"));
    sandbox.stage();
    // The working documents' index lists the new working document, so the one stale file is not
    // among the findings.
    let indexed = runner::index(&sandbox.dir, IndexMode::Working).expect("index runs");
    assert_eq!(indexed.failure, None);
    sandbox.stage();
    let judgement = judge(&sandbox.dir, Working);
    let findings = &judgement.report.findings;
    assert_eq!(findings.len(), cases.len(), "{findings:#?}");
    let spans: Vec<String> = cases
        .iter()
        .map(|(path, _)| format!("path@elsewhere@{path}"))
        .collect();
    let causes: Vec<Cause> = cases
        .iter()
        .map(|(_, form)| Cause::ResolvesHere {
            form: form.to_string(),
        })
        .collect();
    let expected: Vec<(&str, &Cause)> = spans.iter().map(String::as_str).zip(&causes).collect();
    assert_eq!(unresolved(findings), expected);
}

// A `path` reference into a working document is refused in turn, so that advice would not help.
#[test]
fn a_link_into_another_working_document_is_told_its_identity() {
    let sandbox = Sandbox::new("link-into-a-plan", "minimal");
    sandbox.write("docs/work/one-plan/README.md", "# One plan\n");
    sandbox.write(
        "docs/work/other-plan/README.md",
        "# Other plan\n\nSee [one](../one-plan/README.md).\n",
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("cite it as `work@one-plan`"), "{out}");
}

/// The claim: `check --staged` reads a staged file outside the walk whose bytes are not UTF-8 as
/// `check` reads it on disk, binary, and so judges it no differently. Mutation checked: `read_tree`
/// keeping no state for a blob that does not decode reports the file as unreadable.
#[test]
fn check_staged_reads_a_staged_binary_file_as_check_does() {
    let sandbox = Sandbox::new("staged-binary", "minimal");
    std::fs::write(
        sandbox.path("notes/img.png"),
        b"\x89PNG\r\n\x1a\n\0\0\xff\xfe",
    )
    .expect("a binary file");
    sandbox.stage();
    for mode in [Working, Staged] {
        let judgement = judge(&sandbox.dir, mode);
        assert!(
            !judgement.failed(),
            "{mode:?}: {:#?}",
            judgement.report.findings
        );
    }
}

/// The claim: `check --staged` reports a file git both tracks and ignores, as `check` does,
/// since the question is about the index.
#[test]
fn check_staged_reports_a_tracked_file_the_ignore_rules_cover() {
    let sandbox = Sandbox::new("staged-tracked-ignored", "dirhome");
    // Staged first, then covered: the add finds the file already in the index.
    sandbox.write("notes.txt", "kept\n");
    sandbox.stage();
    sandbox.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\n/.knowledge-architect/local.md\nnotes.txt\n",
    );
    sandbox.git(&["add", ".gitignore"]);
    let expected = vec![tree(TreeFinding::TrackedAndIgnored, "notes.txt")];
    assert_eq!(judge(&sandbox.dir, Working).report.findings, expected);
    assert_eq!(judge(&sandbox.dir, Staged).report.findings, expected);
}

/// The claim: a path reference whose path holds a shape the resolver refuses, a leading slash or
/// an upward segment, at a named anchor or at `*`, is one finding at its line, and the rest of the
/// run goes on: git is asked nothing about such a path, since `git check-ignore` fails the whole
/// batch over a path outside the repository. Mutation checked: removing the test of `refused` from
/// the span arm of `ignore_queries` makes the run fail with git's `outside repository`.
#[test]
fn a_refused_path_shape_is_one_finding_and_the_run_goes_on() {
    let sandbox = Sandbox::seeded(
        "refused-span",
        "core",
        &[(
            "README.md",
            "# core-mock\n\nA mock project for the binary.\n\n\
             See `path@core-mock@/etc/passwd`, `path@core-mock@../outside.md` and `path@*@/x.md`.\n",
        )],
    );
    // `judge` panics on a run that could not run, which is git's failure.
    let judgement = judge(&sandbox.dir, Working);
    let findings = &judgement.report.findings;
    assert_eq!(findings.len(), 3, "{findings:#?}");
    assert!(
        findings.iter().all(|f| f.line() == Some(5)),
        "{findings:#?}"
    );
    let slash = "a leading slash is outside the project's namespace";
    assert_eq!(
        unresolved(findings),
        [
            ("path@core-mock@/etc/passwd", &Cause::Refused { why: slash }),
            (
                "path@core-mock@../outside.md",
                &Cause::Refused {
                    why: "an upward segment is anchored at the wrong place by definition"
                }
            ),
            ("path@*@/x.md", &Cause::EveryRefused { why: slash }),
        ]
    );
}

// --- the register `goal` is the root's alone, and is cited with no anchor ----------------------

/// A goals home at `home` in the Component `part`, which holds an entry or none.
fn foreign_goals_home(home: &str, holds_entries: bool) -> Finding {
    tree(
        TreeFinding::ForeignRootHome {
            home: PathBuf::from(home),
            register: "goal".to_string(),
            component: "part".to_string(),
            holds_entries,
        },
        home,
    )
}

/// The claim: a goals home in a Component other than the root is refused, at phase 2, with the
/// repair of its case, which `holds_entries` chooses: inspect for useful prose before removal where it holds no goal, its goals
/// moved where it holds one; and the same Component with no goals home passes. Mutations checked,
/// in `foreign_root_homes` of `path@model@src/tree.rs`: the presence test made `if true {`, which
/// reports nothing; and `holds_entries` made `false`, which misses the move for a home holding
/// a goal; each caught.
#[test]
fn a_goals_home_in_a_component_is_refused_with_the_repair_of_its_case() {
    let none = judge(&core_with_a_part("goals-home-none", &[]).dir, Working);
    assert!(!none.failed(), "{:#?}", none.report.findings);

    let empty = core_with_a_part(
        "goals-home-empty",
        &[("part/docs/goals.md", "# Goals — part\n\nNo entry.\n")],
    );
    let judgement = judge(&empty.dir, Working);
    assert_eq!(judgement.report.phase, Phase::Tree);
    assert_eq!(
        judgement.report.findings,
        vec![foreign_goals_home("part/docs/goals.md", false)]
    );

    let holding = core_with_a_part(
        "goals-home-holding",
        &[(
            "part/docs/goals.md",
            "# Goals — part\n\n### A goal of the part `##part-goal`\n\nIt.\n",
        )],
    );
    assert_eq!(
        judge(&holding.dir, Working).report.findings,
        vec![foreign_goals_home("part/docs/goals.md", true)]
    );

    // A heading with no slug defines no goal, so its prose needs inspection before removal.
    let unslugged = core_with_a_part(
        "goals-home-unslugged",
        &[(
            "part/docs/goals.md",
            "# Goals — part\n\n### Notes\n\nProse.\n",
        )],
    );
    assert_eq!(
        judge(&unslugged.dir, Working).report.findings,
        vec![foreign_goals_home("part/docs/goals.md", false)]
    );
}

/// The claim: a goals home in a Component in its directory shape is refused too, its repair by
/// what its files hold. Mutations checked, in `foreign_root_homes` of `path@model@src/tree.rs`:
/// `for home in [file, base] {` made `for home in [file] {`, which leaves the directory unreported;
/// and the file filter `d.rel == home || d.rel.starts_with(&home)` made `d.rel == home`, which tells
/// a directory holding a goal to be deleted; each caught.
#[test]
fn a_goals_home_in_a_component_in_its_directory_shape_is_refused() {
    let empty = core_with_a_part(
        "goals-dir-empty",
        &[("part/docs/goals/README.md", "# Goals — part\n\nNo entry.\n")],
    );
    assert_eq!(
        judge(&empty.dir, Working).report.findings,
        vec![foreign_goals_home("part/docs/goals", false)]
    );

    let holding = core_with_a_part(
        "goals-dir-holding",
        &[
            (
                "part/docs/goals/README.md",
                "# Goals — part\n\n- [One](one.md)\n",
            ),
            (
                "part/docs/goals/one.md",
                "# One\n\n### A goal of the part `##part-goal`\n\nIt.\n",
            ),
        ],
    );
    assert_eq!(
        judge(&holding.dir, Working).report.findings,
        vec![foreign_goals_home("part/docs/goals", true)]
    );
}

/// The claim: a goal is cited `goal@<id>` whichever theme file of the root's goals home in its
/// directory shape holds it. Test: the `dirhome` mock, whose goals home is a directory, with a
/// second theme file and a design head citing a goal of each.
#[test]
fn a_goal_is_cited_with_no_anchor_whatever_theme_file_holds_it() {
    let sandbox = Sandbox::seeded(
        "goal-theme-files",
        "dirhome",
        &[(
            "docs/goals/two-goal.md",
            "# Two\n\n### A second goal `##second-goal`\n\nIt.\n",
        )],
    );
    let readme = std::fs::read_to_string(sandbox.path("docs/goals/README.md")).expect("a README");
    sandbox.write(
        "docs/goals/README.md",
        &format!("{readme}- [Two](two-goal.md)\n"),
    );
    let first = std::fs::read_to_string(sandbox.path("docs/goals/one-goal.md")).expect("one goal");
    let slug = first
        .lines()
        .find_map(|l| {
            l.split("`##")
                .nth(1)
                .map(|s| s.trim_end_matches('`').to_string())
        })
        .expect("a slug");
    let design =
        std::fs::read_to_string(sandbox.path("docs/design/README.md")).expect("a design home");
    sandbox.write(
        "docs/design/README.md",
        &format!("{design}\nIt serves `goal@{slug}` and `goal@second-goal`.\n"),
    );
    sandbox.stage();
    let judgement = judge(&sandbox.dir, Working);
    assert!(!judgement.failed(), "{:#?}", judgement.report.findings);
}

/// The claim: a location that declares the register `goal` is refused, the register dropped from
/// its row and the run stopped at phase 1, the manifest's phase. Mutation checked: the refusal in
/// `resolve_anchors` of `path@model@src/manifest.rs`, `if known.scope == Scope::Root {` made
/// `if false {`; caught.
#[test]
fn a_location_that_declares_the_goal_register_is_refused() {
    let text = std::fs::read_to_string(source("core").join("knowledge-architect.toml"))
        .expect("the core manifest");
    let text = format!("{text}\n[locations.notes]\ndescription = \"Test notes records\"\npath = \"notes\"\nregisters = [\"goal\"]\n");
    let sandbox = Sandbox::seeded(
        "goal-location",
        "core",
        &[
            ("knowledge-architect.toml", &text),
            ("notes/goals.md", "# Goals — notes\n\nNo entry.\n"),
        ],
    );
    let judgement = judge(&sandbox.dir, Working);
    assert_eq!(judgement.report.phase, Phase::Resolution);
    // One finding, the manifest's: none on notes/goals.md.
    assert_eq!(
        judgement.report.findings,
        vec![manifest(ManifestFinding::LocationRootRegister {
            location: "notes".to_string(),
            register: "goal".to_string(),
        })]
    );
}

/// The claim: a goal is cited `goal@<id>` and the root's goals home `register@goal`, and each
/// anchored form is refused with the form with no anchor as its repair. Mutations checked, in
/// `candidate` of `path@model@src/entity.rs`: the arm of a root-scoped register made to fall
/// through, `if anchors.registers.is_root_register(kind.name()) {` made `if false {`, which
/// refuses `goal@<id>` as two segments; the `register` arm's no-anchor case made to fall
/// through, `None if anchors.registers.is_root_register(rest)` made `None if false`, which refuses
/// `register@goal`; and its anchored case, `Some((_, id)) if anchors.registers.is_root_register(id)`
/// made `Some((_, id)) if false`, which accepts `register@core-mock@goal`; each caught.
#[test]
fn a_goal_is_cited_with_no_anchor_and_each_anchored_form_is_refused() {
    let goals = "# Goals — core-mock\n\n### A goal of the root `##core-goal`\n\nIt.\n";
    let cited = core_with_a_part(
        "goal-forms-ok",
        &[
            ("docs/goals.md", goals),
            (
                "part/docs/design/README.md",
                "# part — design\n\nIt serves `goal@core-goal`, in `register@goal`.\n",
            ),
        ],
    );
    let judgement = judge(&cited.dir, Working);
    assert!(!judgement.failed(), "{:#?}", judgement.report.findings);

    let anchored = core_with_a_part(
        "goal-forms-anchored",
        &[
            ("docs/goals.md", goals),
            (
                "part/docs/design/README.md",
                "# part — design\n\nIt serves `goal@core-mock@core-goal`, in \
                 `register@core-mock@goal`, or `register@*@goal`.\n",
            ),
        ],
    );
    let judgement = judge(&anchored.dir, Working);
    let malformed: Vec<(&str, &str)> = judgement
        .report
        .findings
        .iter()
        .map(|finding| match finding {
            Finding::References(Found {
                kind: ReferencesFinding::Malformed { span, repair, .. },
                ..
            }) => (span.as_str(), *repair),
            other => panic!("not a malformed span: {other:?}"),
        })
        .collect();
    let entry = "write `<kind>@<id>` with no anchor: the project's root alone carries the \
                 register, so its entries are named by their id alone";
    let home = "write `register@<register>` with no anchor: the root alone carries it, so its \
                home is named by the register alone";
    assert_eq!(
        malformed,
        [
            ("goal@core-mock@core-goal", entry),
            ("register@core-mock@goal", home),
            ("register@*@goal", home),
        ]
    );
}
