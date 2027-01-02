//! `check` in the phases before the last: what the walk reads, what stops a run, `--staged`, the
//! untracked files among the findings, and the register `goal`, which the root alone carries. A few
//! references whose judgement depends on the walk or on an anchor are here too.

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

use crate::links::{link_dir, link_file};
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

/// The finding on a reference to the design `id` of `anchor`, which nothing defines, at a line of
/// `file`.
fn dangling(anchor: &str, id: &str, file: &str, line: u32) -> Finding {
    Finding::References(Found {
        kind: ReferencesFinding::Unresolved {
            span: format!("design@{anchor}@{id}"),
            cause: Cause::Undefined {
                anchor: anchor.to_string(),
                kind: "design".to_string(),
                id: id.to_string(),
                home: "design home".to_string(),
                one_file_each: false,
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

/// The text of the manifest with `from`, which it must hold, replaced by `to`. Nothing is written.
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

/// A table that no registered extension reads is a finding of phase 1 on the manifest.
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

/// A defect where something is defined stops the run at phase 3. No reference is judged then, since
/// it may dangle only because of that defect and need no repair. Tried on an identifier at a
/// heading level its register does not declare, and on a design area that its map does not list.
#[test]
fn a_definition_site_defect_stops_the_run_at_phase_three() {
    let only_finding = |tag: &str, file: &str, text: &str| {
        let sandbox = Sandbox::seeded(tag, "dirhome", &[(file, text)]);
        let judgement = judge(&sandbox.dir, Working);
        let mut findings = judgement.report.findings;
        assert_eq!(judgement.report.phase, Phase::Definitions, "{findings:#?}");
        // The finding on the definition, and none on the reference in the same file.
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

/// A symbolic link at a walked name is a finding and is not read as a document, whether the index
/// records it or only the working tree has it, also in place of a tracked file. A `skip-files` row
/// keeps it. See `design@model@symbolic-links-and-submodules-are-not-read`.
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
    // Untracked, so the kind is read off the working tree.
    let untracked = Sandbox::new("symlink-untracked", "minimal");
    link_file("a.md", untracked.path("notes/link.md"));
    assert_eq!(judge(&untracked.dir, Working).report.findings, vec![link()]);
    // The index still records an ordinary file here. Followed, the link would pass, since a.md is
    // a sound document.
    let replaced = Sandbox::seeded(
        "symlink-replaced",
        "minimal",
        &[("notes/link.md", "A note.\n")],
    );
    std::fs::remove_file(replaced.path("notes/link.md")).expect("the tracked file");
    link_file("a.md", replaced.path("notes/link.md"));
    assert_eq!(judge(&replaced.dir, Working).report.findings, vec![link()]);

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

/// `check` and `commits` report a submodule alike, and an `exclude` row silences the finding. The
/// entry is written straight into the index, since a submodule needs no checkout to be one.
#[test]
fn a_gitlink_is_a_phase_two_finding_and_an_exclude_row_declares_the_silence() {
    let history = History::new("gitlink");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // The commit it names need not exist. The empty directory is what an uninitialised submodule
    // looks like, and without it `History::commit` would stage the removal of the entry.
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
    // The same finding as `check`, in the commit's tree.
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

/// An ignore rule must not take a tracked document out of every check in silence. The document is
/// still walked, and the pair is a finding.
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

    // The document is already tracked, so `git add -A` leaves it tracked.
    sandbox.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\n/.knowledge-architect/local.md\nb.md\n",
    );
    sandbox.stage();
    let after = judge(&sandbox.dir, Working);
    // The run stops in phase 2, before the dangling reference would be judged. The number of walked
    // files says that the document is still among them.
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
    assert!(after.report.structure.walked > 0);
}

/// A file outside the walk that cannot be read stops the run at phase 2.
///
/// Its directory is replaced on disk by a link to itself, through which nobody can open anything.
/// Root would read through a mode of 000. A link in place of the file would be reported as a link,
/// and the file never read. So the directory's link is a second finding here.
#[test]
fn an_unreadable_file_outside_the_walk_is_a_phase_two_finding_naming_it() {
    let sandbox = Sandbox::seeded("unreadable-outside", "minimal", &[("old/a.txt", "x\n")]);
    // Readable, it is an ordinary file outside the walk, and the run passes.
    let judgement = judge(&sandbox.dir, Working);
    assert!(!judgement.failed(), "{:#?}", judgement.report.findings);
    let (dir, path) = (sandbox.path("old"), sandbox.path("old/a.txt"));
    std::fs::rename(&dir, sandbox.outside("old")).expect("the directory");
    link_dir("old", &dir);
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
            [
                Finding::Model(ModelFinding::Tree(Found {
                    kind: TreeFinding::Symlink { .. },
                    ..
                })),
                Finding::Model(ModelFinding::Tree(Found {
                    kind: TreeFinding::OutsideUnreadable { .. },
                    source,
                    ..
                }))
            ] if *source == whole("old/a.txt")
        ),
        "{findings:#?}"
    );
}

/// A listed file that is not on disk and an untracked nested repository each have a finding of
/// their own kind, since neither is repaired like a file that cannot be read.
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

/// A name that the walk refuses is reported as Git lists it. On Windows two paths compare equal
/// whichever separator they hold. So notes/b.md stands beside `notes\b.md`, which could be taken
/// for it, and the spelling is asserted on the location that a run prints. The refused names exist
/// only in the index and in the commit, so every system can run this.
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

/// An untracked file is recognised by the bytes of its name, even if they are not UTF-8. Text made
/// from the name would no longer match Git's listing. Windows and macOS refuse such a name, per
/// `design@knowledge-architect@platform-skips`.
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

/// A symbolic link whose name the walk refuses is one finding, the link's, and not a second for its
/// name. Windows refuses the name, per `design@knowledge-architect@platform-skips`.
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

/// A name with a line break is one finding, whose location is printed on one line, and nothing
/// reads the file. Windows refuses the name, per `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
#[test]
fn a_name_holding_a_newline_is_one_finding_on_one_line_and_its_contents_are_read_by_nothing() {
    // The reference in the file would be a finding if the file were read.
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

    // A `skip-files` row keeps such a file. A TOML string writes the line break as an escape.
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

/// A `.gitignore` below the root decides the walk too. A second copy without the rule shows that
/// the file is read there, since a walk that read nothing would be silent as well.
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
    // Exactly one file separates the two copies.
    assert_eq!(
        live.report.structure.walked,
        silent.report.structure.walked + 1
    );
}

/// The ignore rules decide whether a target may be missing, and not what is on disk. The targets
/// here exist nowhere, like a build output in a fresh clone. The same tree without the rule reports
/// both.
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
    // Both the file and the directory, and nothing else.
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

    // Clones on macOS and Windows are usually configured to fold case. They must report what Linux
    // reports.
    let rules = exempt.path(".gitignore");
    let other_case = std::fs::read_to_string(&rules)
        .expect("the ignore rules")
        .replace("build-output", "Build-Output");
    std::fs::write(&rules, other_case).expect("the rule in another case");
    exempt.git(&["config", "core.ignorecase", "true"]);
    assert_eq!(judge(&exempt.dir, Working).report.findings, *findings);
}

/// A rule such as `build/` covers `build` for Git only once the directory exists. The writer who
/// leaves the slash out must not pass after a build and fail in a fresh clone.
#[test]
fn an_ignored_directory_cited_without_its_slash_gets_one_verdict_before_and_after_a_build() {
    let sandbox = Sandbox::seeded(
        "ignored-no-slash",
        "minimal",
        &[
            (
                ".gitignore",
                "/.knowledge-architect/worktrees/\n/.knowledge-architect/local.md\nout/\n",
            ),
            (
                "notes/a.md",
                "# A mock document\n\nIt points at `path@minimal@out`.\n",
            ),
        ],
    );
    assert_eq!(judge(&sandbox.dir, Working).report.findings, []);
    sandbox.write("out/made.txt", "built\n");
    assert_eq!(judge(&sandbox.dir, Working).report.findings, []);

    // A tracked file of that name is no directory, so the rule does not cover it.
    std::fs::remove_dir_all(sandbox.path("out")).expect("the build output");
    sandbox.write("out", "a file\n");
    sandbox.write(
        "notes/a.md",
        "# A mock document\n\nIt points at `path@minimal@out/`.\n",
    );
    sandbox.write("notes/README.md", "# Notes\n\nThey name `path@*@out`.\n");
    sandbox.stage();
    assert_eq!(judge(&sandbox.dir, Working).report.findings, []);
}

/// Git refuses a whole batch of paths over one that leads through a link or into a submodule, or
/// that begins like a pattern of its own. Each still has to be a finding on its own line, and the
/// others have to be judged.
#[test]
fn a_path_git_would_refuse_is_a_finding_at_its_line() {
    let history = History::new("odd-paths");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    // Somebody keeps the build output on another disk.
    link_dir("docs", history.dir.join("target"));
    link_dir("docs", history.dir.join("link"));
    std::fs::create_dir_all(history.dir.join("sub")).expect("the submodule's place");
    history.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        "160000,e69de29bb2d1d6434b8b29ae775ad8c2e48c5391,sub",
    ]);
    history.write(
        "knowledge-architect.toml",
        &edit_manifest(
            &history.dir,
            "skip-files = []\nexclude = []",
            "skip-files = [\"link\"]\nexclude = [\"sub\"]",
        ),
    );
    let mut rules =
        std::fs::read_to_string(history.dir.join(".gitignore")).expect("the ignore rules");
    rules.push_str("/gen.md\n/target\n");
    history.write(".gitignore", &rules);
    let paths = ["link/goals.md", "sub/a.md", ":!a.md", ":/gen.md"];
    let mut text =
        "# A note\n\nThe rules cover `path@tiny@gen.md` and `path@tiny@target/a.md`.\n".to_string();
    for path in paths {
        text.push_str(&format!("One is `path@tiny@{path}`.\n"));
    }
    history.write("docs/note.md", &text);
    history.git(&["add", "-A"]);
    for mode in [Working, Staged] {
        let judgement = judge(&history.dir, mode);
        let expected: Vec<Finding> = (4..)
            .zip(paths)
            .map(|(line, path)| {
                Finding::References(Found {
                    kind: ReferencesFinding::Unresolved {
                        span: format!("path@tiny@{path}"),
                        cause: Cause::Missing {
                            target: PathBuf::from(path),
                        },
                        file: PathBuf::from("docs/note.md"),
                        goals_home: false,
                        level: LevelRepair::default(),
                    },
                    source: at("docs/note.md", line),
                    fix: None,
                })
            })
            .collect();
        assert_eq!(judgement.report.findings, expected);
    }
}

/// An unstaged deletion leaves a path in Git's listing with no file behind it. Dropping it would
/// take a document out of every check in silence, per `design@model@a-failed-parse-is-loud`.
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

    // Staging the deletion repairs it and takes the path out of the listing. What is reported then
    // is the mock's own reference to the file.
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

/// The untracked files of a run are those with a finding, each once. A finding in a tracked file
/// adds none.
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

/// A finding without a line, in a run stopped at phase 2, puts its file among the untracked ones
/// too. A line break in the name is kept here and escaped only when printed.
#[test]
fn the_untracked_note_covers_a_phase_two_stop_and_escapes_the_name() {
    let mut cases = vec![("bytes", "bytes.md", &b"\xff\xfe\n"[..])];
    // Windows refuses a name that holds a line break, per
    // `design@knowledge-architect@platform-skips`.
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

/// The manifest is read whether or not Git tracks it. Neither moving it out nor ignoring it is a
/// way out, so it does not count as an untracked file of the run.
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

/// `check --staged` judges the tree that git's index would commit, and `check` the working tree.
/// Each has to fail where only its own tree is wrong. See `design@check@staged-tree-source`.
#[test]
fn check_staged_judges_the_index_and_not_the_working_tree() {
    let sandbox = Sandbox::new("staged-verdict", "dirhome");
    commit_all(&sandbox, "the base");
    let readme = std::fs::read_to_string(sandbox.path("README.md")).expect("the README");
    let dangling_text = format!("{readme}\nIt leans on `design@dirhome@no-such-entry` too.\n");
    let line = u32::try_from(readme.lines().count() + 2).expect("a line number");
    let finding = dangling("dirhome", "no-such-entry", "README.md", line);

    // A dangling reference staged, and the working tree restored. The index fails alone.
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

/// A listed component without a required document can also be repaired by no longer listing it. The
/// root is in no list, so its finding is marked and offers only to create the document.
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

/// An escape for a path that exists here is told the form to write. That form has to pass the next
/// run, so for anything inside a working document it is the document's own reference, since a
/// `path` there is refused. A path that begins with `..` is read from the document that holds it.
/// See `design@model@escape-anchor-elsewhere`.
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

/// A staged file outside the walk whose bytes are not UTF-8 counts as binary, as it does on disk.
/// It must not be reported as unreadable.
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

/// A file that git both tracks and ignores is a fact about the index, so `check --staged` reports
/// it as `check` does.
#[test]
fn check_staged_reports_a_tracked_file_the_ignore_rules_cover() {
    let sandbox = Sandbox::new("staged-tracked-ignored", "dirhome");
    // Staged first, then covered, since `git add` passes over an ignored file.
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

/// `git check-ignore` fails the whole batch over one path outside the repository. The run must
/// therefore not ask about a path that is refused anyway, or one bad reference would stop it.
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

// The register `goal` belongs to the root alone and is cited with no anchor.

/// The finding on a goals home at `home` in the component `part`.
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

/// Goals belong to the root. A goals home in another component is a finding of phase 2, whose
/// repair depends on whether it holds a goal: move the goals, or look for useful prose before
/// removing the file.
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

/// The same for a goals home that is a directory. Its goals are in the files below it, and missing
/// them would lead to the advice for an empty home.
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

/// A goal is cited in the same way whichever file of docs/goals/ holds it.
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

/// A location that declares the register `goal` is refused in phase 1.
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
    // One finding, the manifest's, and none on notes/goals.md.
    assert_eq!(
        judgement.report.findings,
        vec![manifest(ManifestFinding::LocationRootRegister {
            location: "notes".to_string(),
            register: "goal".to_string(),
        })]
    );
}

/// A goal and the goals home are cited with no anchor. Each form with an anchor is refused, and the
/// repair gives the form without one.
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

/// Only the comments of a TOML or YAML file are prose. A template of such a file need not parse, and
/// its comments are judged too.
#[test]
fn a_dangling_citation_in_a_comment_of_toml_or_yaml_is_a_finding() {
    let sandbox = project("dirhome");
    let gone = "`design@dirhome@gone`";
    sandbox.write("a/b.toml", &format!("# {gone}\na = \"{gone}\"\n"));
    sandbox.write("a/c.yml", &format!("a: \"{gone}\"\nb: 1 # {gone}\n"));
    sandbox.write("a/d.yaml", &format!("a: |\n  # {gone}\n# {gone}\n"));
    sandbox.write(
        "a/e.toml",
        &format!("[{{{{x}}}}]\na = {{{{y}}}} # {gone}\n"),
    );
    sandbox.stage();
    assert_eq!(
        judge(&sandbox.dir, Working).report.findings,
        vec![
            dangling("dirhome", "gone", "a/b.toml", 1),
            dangling("dirhome", "gone", "a/c.yml", 2),
            dangling("dirhome", "gone", "a/d.yaml", 3),
            dangling("dirhome", "gone", "a/e.toml", 2),
        ]
    );
}

/// A string that never closes hides the comments after it, so nobody may take the file for a clean
/// one.
#[test]
fn a_toml_or_yaml_file_that_can_hide_a_comment_stops_the_run() {
    let sandbox = project("dirhome");
    sandbox.write("a/b.toml", "a = 1\nb = '''\n# `design@dirhome@gone`\n");
    sandbox.write("a/c.yml", "a: [1\nb: }\n# `design@dirhome@gone`\n");
    sandbox.stage();
    let report = judge(&sandbox.dir, Working).report;
    let texts: Vec<String> = report.findings.iter().map(|f| f.to_string()).collect();
    assert_eq!(texts.len(), 2, "{texts:#?}");
    for (text, says) in texts.iter().zip([
        "a/b.toml:2  the string on line 2 never closes",
        "a/c.yml:1  this YAML file could not be parsed",
    ]) {
        assert!(text.contains(says), "{text}");
    }
}
