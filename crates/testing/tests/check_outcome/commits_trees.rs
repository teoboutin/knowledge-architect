//! The tests of `commits` on each commit's tree, the range's branch SHAs and the verdict of each
//! commit: what the library's `commits` returns, the verdicts, the findings with their sources, and
//! the generated files several commits fail on.

use std::path::{Path, PathBuf};
use std::process::Command;

use knowledge_architect_check::commands::{
    self, CheckMode, CommitCause, CommitVerdict, CommitsOutcome,
};
use knowledge_architect_check::run::Phase;
use knowledge_architect_check::{
    CommitId, CommitsFinding, Finding, Found, ModelFinding, ReferencesFinding, Region, Source,
    Unloadable,
};
use knowledge_architect_model::document::Trouble;
use knowledge_architect_model::TreeFinding;

use crate::links::link_file;
use crate::runner;
use crate::support::fixtures::*;

/// `commits <base>..HEAD --base <base>` over `history`'s project, which must run: the branch whose
/// SHAs are refused is then the range judged.
fn judged(history: &History, base: &str) -> CommitsOutcome {
    runner::commits_over(&history.dir, Some(&format!("{base}..HEAD")), Some(base))
        .expect("the run completes")
}

/// The verdict of the commit named `short`, which the range must hold.
fn verdict<'a>(outcome: &'a CommitsOutcome, short: &str) -> &'a CommitVerdict {
    outcome
        .commits
        .iter()
        .find(|(name, _)| name == short)
        .map(|(_, verdict)| verdict)
        .unwrap_or_else(|| panic!("{short} is in the range: {:?}", outcome.commits))
}

/// The verdict of a commit that failed for each of `causes`, in order.
fn failed<const N: usize>(causes: [CommitCause; N]) -> CommitVerdict {
    CommitVerdict::Failed {
        causes: causes.to_vec(),
    }
}

/// Whether `verdict` fails a commit for a manifest the tip checker refuses alone, whatever the
/// parser's reason.
fn does_not_parse(verdict: &CommitVerdict) -> bool {
    matches!(verdict, CommitVerdict::Failed { causes } if matches!(
        causes.as_slice(),
        [CommitCause::DoesNotLoad(Unloadable::ManifestRefused { .. })]
    ))
}

/// The full object name of the commit `short` names.
fn id(history: &History, short: &str) -> CommitId {
    let out = Command::new("git")
        .args(["rev-parse", short])
        .current_dir(history.repo.path())
        .output()
        .expect("git runs");
    assert!(out.status.success(), "{short} names a commit");
    CommitId(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// A file of the tree of `commit`, and the line its region starts at, or none for the whole file.
fn in_tree(commit: &CommitId, path: &str, line: Option<u32>) -> Option<Source> {
    Some(Source::File {
        commit: Some(commit.clone()),
        path: PathBuf::from(path),
        region: line.map(Region::line),
    })
}

/// The message of `commit`, and the line its region starts at, or none for the whole message.
fn in_message(commit: &CommitId, line: Option<u32>) -> Option<Source> {
    Some(Source::Message {
        commit: Some(commit.clone()),
        region: line.map(Region::line),
    })
}

/// A finding of phase 2 of `kind`, at `source`, with no fix.
fn tree(kind: TreeFinding, source: Option<Source>) -> Finding {
    Finding::Model(ModelFinding::Tree(Found {
        kind,
        source,
        fix: None,
    }))
}

/// A finding of the family `commits` of `kind`, at `source`, with no fix.
fn of_commits(kind: CommitsFinding, source: Option<Source>) -> Finding {
    Finding::Commits(Found {
        kind,
        source,
        fix: None,
    })
}

/// The citation of `cited` by its abbreviation, a commit of the branch over `base`, at `source`.
fn citation(cited: &CommitId, base: &str, source: Option<Source>) -> Finding {
    of_commits(
        CommitsFinding::BranchShaCited {
            word: cited.short().to_string(),
            commit: cited.clone(),
            base: base.to_string(),
        },
        source,
    )
}

/// The span of each finding of `references` that the resolver refuses, with its source; the cause
/// and the repair the file's level gives are incidental to these tests.
fn unresolved(outcome: &CommitsOutcome) -> Vec<(&str, Option<&Source>)> {
    outcome
        .findings
        .iter()
        .filter_map(|f| match f {
            Finding::References(Found {
                kind: ReferencesFinding::Unresolved { span, .. },
                source,
                ..
            }) => Some((span.as_str(), source.as_ref())),
            _ => None,
        })
        .collect()
}

/// The citations of the branch's commits by SHA among the outcome's findings.
fn citations(outcome: &CommitsOutcome) -> Vec<&Finding> {
    outcome
        .findings
        .iter()
        .filter(|f| {
            matches!(
                f,
                Finding::Commits(Found {
                    kind: CommitsFinding::BranchShaCited { .. },
                    ..
                })
            )
        })
        .collect()
}

/// The repair a finding names, rendered against the run's context, for a test whose claim is that
/// repair's wording.
fn repair(outcome: &CommitsOutcome, finding: &Finding) -> String {
    finding.texts(&outcome.context).1
}

/// The claim: a committed symlink at a walked name is one phase-2 finding in `commits` too,
/// read off the tree's mode, and is walked as no document there either.
#[test]
fn a_committed_symlink_is_one_phase_two_finding_in_commits() {
    let history = History::new("commit-symlink");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    link_file("goals.md", history.dir.join("docs/link.md"));
    let sha = history.commit("A symlink is added\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &sha),
        &failed([CommitCause::Stopped {
            phase: Phase::Tree,
            findings: 1
        }])
    );
    assert_eq!(
        outcome.findings,
        vec![tree(
            TreeFinding::Symlink {
                path: PathBuf::from("docs/link.md")
            },
            in_tree(&id(&history, &sha), "docs/link.md", None)
        )],
        "one finding, the symlink, and not a second for a document nothing could read"
    );
}

/// `tiny_project`, grown into a project of two changelog crates, the root's package and the
/// Component `lib`, whose changelogs the manifest has assembled at `ALL-CHANGES.md`; `commit`
/// writes the assembled file.
fn tiny_project_of_two_changelog_crates(history: &History) {
    tiny_project(history, false);
    let manifest = history.dir.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        format!(
            "{}\n[changelog]\nassembled = \"ALL-CHANGES.md\"\n\
             categories = [\"Migration\", \"New features\"]\n",
            text.replace(
                "components = []",
                "components = [{ path = \"lib\", description = \"Test lib records\" }]"
            )
        ),
    )
    .expect("the manifest is rewritten");
    let changelog = |package: &str, entries: &str| {
        format!(
            "# Changelog of {package}\n\nThis file holds the entries of this crate only. The \
             changelog of the whole project is ALL-CHANGES.md in its repository.\n\nCategories, \
             in order: Migration, New features.\n\n## Next release\n\n{entries}"
        )
    };
    for (rel, text) in [
        ("lib/README.md", "# lib\n\nThe library crate.\n".to_string()),
        (
            "lib/docs/design/README.md",
            "# lib — design\n\nNo decision recorded yet.\n".to_string(),
        ),
        (
            "Cargo.toml",
            "[package]\nname = \"tiny-root\"\nversion.workspace = true\n\n[workspace]\n\
             members = [\"lib\"]\n\n[workspace.package]\nversion = \"0.1.0\"\n"
                .to_string(),
        ),
        (
            "lib/Cargo.toml",
            "[package]\nname = \"tiny-lib\"\nversion.workspace = true\n\
             include = [\"/src/**\", \"/CHANGELOG.md\"]\n"
                .to_string(),
        ),
        (
            "CHANGELOG.md",
            changelog("tiny-root", "- Migration, minor: the root moves.\n"),
        ),
        (
            "lib/CHANGELOG.md",
            changelog("tiny-lib", "- New features, patch: the library adds.\n"),
        ),
    ] {
        history.write(rel, &text);
    }
}

/// The claim: where two or more commits of the range fail on one generated file, `commits` names
/// that file with the number of those commits, so the repair that reaches every one of them,
/// regenerating it at each and folding each regeneration into its commit, is named once, since
/// `generate` at the tip repairs the last alone; a file one commit fails on is not named, and
/// neither is a hand-written file several commits fail on, which `generate` does not repair. The
/// generated file is the assembled changelog of a project of two changelog crates.
#[test]
fn commits_names_the_repair_of_a_generated_file_several_commits_fail_on() {
    let history = History::new("commits-generated");
    tiny_project_of_two_changelog_crates(&history);
    let base = history.commit("The project is created\n");
    // Committed by hand, so nothing is regenerated: every commit holds the stale assembled file.
    let raw = |subject: &str| {
        history.git(&["-c", "core.excludesFile=/dev/null", "add", "-A"]);
        history.git(&["commit", "-q", "-m", subject]);
    };
    let assembled = "ALL-CHANGES.md";
    let generated =
        std::fs::read_to_string(history.dir.join(assembled)).expect("the assembled file");
    history.write(
        assembled,
        &format!("{generated}- patch: an entry no crate's changelog holds.\n"),
    );
    raw("The assembled changelog gains an entry");
    history.write("notes.txt", "one\n");
    raw("A note");
    history.write("notes.txt", "two\n");
    raw("The note again");
    let outcome = judged(&history, &base);
    assert!(outcome.failed(), "{:#?}", outcome.findings);
    assert_eq!(
        outcome.shared_generated,
        vec![(PathBuf::from(assembled), 3)]
    );
    let outcome = runner::commits(&history.dir, "HEAD~1..HEAD").expect("the run completes");
    assert!(outcome.failed(), "{:#?}", outcome.findings);
    assert_eq!(outcome.shared_generated, vec![], "one failing commit");

    // Two commits failing on a hand-written file are not named: `generate` is no repair there.
    history.write(assembled, &generated);
    let fixed = history.commit("The assembled changelog is regenerated\n");
    let readme = std::fs::read_to_string(history.dir.join("README.md")).expect("the README");
    history.write(
        "README.md",
        &format!("{readme}\nIt leans on `design@tiny@no-such-decision`.\n"),
    );
    raw("The README leans on nothing");
    history.write("notes.txt", "three\n");
    raw("The note a third time");
    let outcome = judged(&history, &fixed);
    assert!(outcome.failed(), "{:#?}", outcome.findings);
    assert_eq!(outcome.shared_generated, vec![], "a hand-written file");
}

/// The claim: under `refuse-branch-shas`, a message citing a commit of the branch by its SHA
/// fails, one finding per citation naming the commit and the line, and the citing commit is
/// failed, its verdict naming the citations and how many; the repair, whose wording is the claim
/// and is rendered against the run's context, names the subject, a stale base, and how a SHA
/// outside the branch that shares the digits is written. Mutations checked: the count off by one; the repair's
/// "write enough of its digits that no commit" made "cite it freely that no commit".
#[test]
fn a_message_citing_a_commit_of_the_range_by_sha_fails_under_refuse_branch_shas() {
    let history = History::new("commit-branch-sha");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    let second = history.commit(&format!(
        "A second change\n\nIt follows {first}.\nIt names {first} again.\n"
    ));
    let outcome = judged(&history, &base);
    let (cited, citing) = (id(&history, &first), id(&history, &second));
    assert_eq!(
        outcome.findings,
        vec![
            citation(&cited, &base, in_message(&citing, Some(3))),
            citation(&cited, &base, in_message(&citing, Some(4))),
        ]
    );
    assert_eq!(
        verdict(&outcome, &second),
        &failed([CommitCause::CitesShas { citations: 2 }])
    );
    assert_eq!(verdict(&outcome, &first), &CommitVerdict::Passed);
    assert_eq!(
        repair(&outcome, &outcome.findings[0]),
        format!(
            "name that commit by its subject; where it is already on the branch {base} names, \
             {base} is stale: fetch it and run again; where the word cites a commit outside the \
             branch whose first digits are the same, write enough of its digits that no commit of \
             the branch starts with them"
        ),
        "the repair of a stale base, and of a SHA outside the branch that shares the digits, is named"
    );
}

/// The claim: whether a commit is judged for branch SHAs is read from that commit's own
/// manifest, not from the working tree's. Mutation: reading the working tree's manifest, which
/// the last commit turns the option off in, lets the citing commit pass.
#[test]
fn a_commit_is_judged_for_branch_shas_under_its_own_manifest() {
    let history = History::new("commit-branch-sha-own-manifest");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    let second = history.commit(&format!("A second change\n\nIt follows {first}.\n"));
    let manifest = history.dir.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace("refuse-branch-shas = true", "refuse-branch-shas = false"),
    )
    .expect("the manifest is rewritten");
    let third = history.commit("The option is turned off\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &second),
        &failed([CommitCause::CitesShas { citations: 1 }])
    );
    assert_eq!(verdict(&outcome, &third), &CommitVerdict::Passed);
}

/// The claim: a commit whose tree carries a finding of its own is still judged for branch SHAs,
/// and both are reported. Mutation: judging citations only where the tree is clean drops them.
#[test]
fn a_citation_in_a_commit_whose_tree_fails_is_reported_beside_the_tree_finding() {
    let history = History::new("commit-branch-sha-failing-tree");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    history.write(
        "README.md",
        "# tiny\n\nA project a test builds. It names `design@tiny@no-such-decision`.\n",
    );
    let second = history.commit(&format!("A second change\n\nIt follows {first}.\n"));
    let outcome = judged(&history, &base);
    let citing = id(&history, &second);
    assert_eq!(
        unresolved(&outcome),
        vec![(
            "design@tiny@no-such-decision",
            in_tree(&citing, "README.md", Some(3)).as_ref()
        )],
        "{:#?}",
        outcome.findings
    );
    assert_eq!(
        citations(&outcome),
        vec![&citation(
            &id(&history, &first),
            &base,
            in_message(&citing, Some(3))
        )]
    );
    assert_eq!(outcome.findings.len(), 2, "{:#?}", outcome.findings);
}

/// The claim: a commit whose tree stops at phase 2 is still scanned for citations of the range,
/// and its verdict names both causes with the count, per `design@check@branch-shas-are-refused`;
/// without the option, the same commit is not scanned.
#[test]
fn a_citation_in_a_commit_whose_tree_stops_at_phase_two_is_reported() {
    let history = History::new("commit-branch-sha-stopped-tree");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    history.write_bytes(
        "docs/latin1.md",
        b"# A note\n\nOne byte of Windows-1252: caf\xe9.\n",
    );
    let second = history.commit(&format!(
        "A second change\n\nIt follows {first}.\nIt names {first} again.\n"
    ));
    let outcome = judged(&history, &base);
    let (cited, citing) = (id(&history, &first), id(&history, &second));
    assert_eq!(
        citations(&outcome),
        vec![
            &citation(&cited, &base, in_message(&citing, Some(3))),
            &citation(&cited, &base, in_message(&citing, Some(4))),
        ]
    );
    assert_eq!(
        verdict(&outcome, &second),
        &failed([
            CommitCause::Stopped {
                phase: Phase::Tree,
                findings: 1
            },
            CommitCause::CitesShas { citations: 2 }
        ])
    );

    let plain = History::new("commit-branch-sha-stopped-tree-off");
    tiny_project(&plain, false);
    let base = plain.commit("The project is created\n");
    let first = plain.commit("A first change\n");
    plain.write_bytes(
        "docs/latin1.md",
        b"# A note\n\nOne byte of Windows-1252: caf\xe9.\n",
    );
    let second = plain.commit(&format!("A second change\n\nIt follows {first}.\n"));
    let outcome = judged(&plain, &base);
    assert_eq!(
        verdict(&outcome, &second),
        &failed([CommitCause::Stopped {
            phase: Phase::Tree,
            findings: 1
        }])
    );
    assert_eq!(citations(&outcome), Vec::<&Finding>::new());
}

/// The claim: a commit whose tree stops at phase 1 is not scanned for citations, since its
/// manifest did not resolve, per `design@check@branch-shas-are-refused`.
#[test]
fn a_commit_whose_tree_stops_at_phase_one_is_not_scanned_for_citations() {
    let history = History::new("commit-branch-sha-phase-one");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    let manifest =
        std::fs::read_to_string(history.dir.join("knowledge-architect.toml")).expect("manifest");
    history.write("knowledge-architect.toml", &format!("{manifest}\n[lint]\n"));
    let second = history.commit(&format!(
        "A table no extension claims\n\nIt follows {first}.\n"
    ));
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &second),
        &failed([CommitCause::Stopped {
            phase: Phase::Resolution,
            findings: 1
        }])
    );
    assert_eq!(citations(&outcome), Vec::<&Finding>::new());
    let message = in_message(&id(&history, &second), Some(3));
    assert!(
        outcome
            .findings
            .iter()
            .all(|f| f.source() != message.as_ref()),
        "{:#?}",
        outcome.findings
    );
}

/// The claim: a Rust document is read whole, its code included. Mutation: reading Markdown
/// documents alone misses it.
#[test]
fn a_rust_document_citing_a_commit_of_the_range_fails() {
    let history = History::new("commit-branch-sha-rust");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    history.write(
        "src/lib.rs",
        &format!("const FOLLOWS: &str = \"{first}\";\n"),
    );
    let second = history.commit("A source file names a change\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        outcome.findings,
        vec![citation(
            &id(&history, &first),
            &base,
            in_tree(&id(&history, &second), "src/lib.rs", Some(1))
        )]
    );
}

/// The claim: a document of a commit's tree citing a commit of the range fails too, named by
/// the commit and the file.
#[test]
fn a_document_citing_a_commit_of_the_range_by_sha_fails_under_refuse_branch_shas() {
    let history = History::new("commit-branch-sha-doc");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    history.write(
        "README.md",
        &format!("# tiny\n\nA project a test builds. It changed in {first}.\n"),
    );
    let second = history.commit("The readme names a change\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        outcome.findings,
        vec![citation(
            &id(&history, &first),
            &base,
            in_tree(&id(&history, &second), "README.md", Some(3))
        )]
    );
}

/// The claim: a SHA outside the range passes under the option, and a citation of the range
/// passes without it. Mutations: matching any hex run fails the first half, and ignoring the
/// manifest fails the second.
#[test]
fn a_sha_outside_the_range_or_a_project_without_the_option_passes() {
    let history = History::new("commit-main-sha");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    history.commit(&format!(
        "A change\n\nIt builds on {base}, already on the main branch.\n"
    ));
    let outcome = judged(&history, &base);
    assert!(!outcome.failed(), "{:#?}", outcome.findings);

    let plain = History::new("commit-branch-sha-off");
    tiny_project(&plain, false);
    let base = plain.commit("The project is created\n");
    let first = plain.commit("A first change\n");
    plain.commit(&format!("A second change\n\nIt follows {first}.\n"));
    let outcome = judged(&plain, &base);
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
}

/// The claim: a commit whose manifest does not load fails the run and is named, and the commit
/// after it is still judged; its finding names the commit, and its repair, a context renders for
/// a commit, is a history edit.
///
/// Its message cannot be judged, since no table exists to resolve it against, so the tree's
/// failure is the finding. A run that passed over it would take the message out of the regime.
#[test]
fn a_commit_whose_manifest_does_not_load_fails_the_run_and_the_next_one_is_judged() {
    let history = History::new("commit-premigration");
    tiny_project(&history, true);
    let base = history.commit("The project is created\n");
    let old = history.commit("A commit from before the manifest was migrated\n");
    tiny_project(&history, false);
    let new = history.commit("The manifest is migrated\n\nIt records `design@tiny@tiny-anchor`.\n");
    let outcome = judged(&history, &base);
    assert!(
        does_not_parse(verdict(&outcome, &old)),
        "{:?}",
        outcome.commits
    );
    assert_eq!(verdict(&outcome, &new), &CommitVerdict::Passed);
    let [finding] = outcome.findings.as_slice() else {
        panic!("one finding: {:#?}", outcome.findings);
    };
    assert!(
        matches!(
            finding,
            Finding::Commits(Found {
                kind: CommitsFinding::TreeDoesNotLoad {
                    cause: Unloadable::ManifestRefused { .. }
                },
                ..
            })
        ),
        "{finding:#?}"
    );
    assert_eq!(
        finding.source(),
        in_message(&id(&history, &old), None).as_ref()
    );
    assert!(
        repair(&outcome, finding)
            .contains("start it after that commit; otherwise put that change in the branch's"),
        "a manifest the tip checker refuses is a history edit: {finding:#?}"
    );
}

/// The claim: a commit of the range whose tree holds no manifest, as one from before the project
/// adopted it, is a finding naming its repair, which a context renders for a commit: the range
/// starts after the commit that adds the manifest, or the branch puts the manifest in its first
/// commit. A manifest the tip checker refuses names the other repair, which the test above holds.
/// Mutation checked: the two causes given one repair.
#[test]
fn a_commit_holding_no_manifest_names_the_range_or_the_first_commit_as_its_repair() {
    let history = History::new("commit-before-adoption");
    history.write("README.md", "# before\n");
    let base = history.commit("A file before the manifest\n");
    history.write("notes.txt", "still before\n");
    let before = history.commit("Another file before the manifest\n");
    tiny_project(&history, false);
    history.commit("The project adopts the manifest\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        outcome.findings,
        vec![of_commits(
            CommitsFinding::TreeDoesNotLoad {
                cause: Unloadable::ManifestAbsent
            },
            in_message(&id(&history, &before), None)
        )]
    );
    assert!(
        repair(&outcome, &outcome.findings[0]).starts_with(
            "where the range reaches back before the commit that adds the manifest, start it"
        ),
        "{:#?}",
        outcome.findings
    );
}

/// The claim: a commit whose tree carries a finding fails the run with that finding, named by the
/// commit and the file, and its message is still judged, its finding listed before the file's.
///
/// The tip checker judges every commit of the branch, so a tree that fails at any commit is a
/// finding of the branch. Its message is judged too, since the tree reached the last phase and
/// its table is complete: a dangling reference in it is reported beside the tree's own, the message
/// first inside one commit, per `design@check@findings-ordered-where-collected`.
#[test]
fn a_failing_tree_is_a_finding_and_its_message_is_still_judged() {
    let history = History::new("commit-middle-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    let mid = history.commit("A note is added\n\nIt names `design@tiny@no-such-message-ref`.\n");
    history.remove("docs/note.md");
    let fixed = history.commit("The note leaves\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &mid),
        &failed([
            CommitCause::TreeFails { findings: 1 },
            CommitCause::MessageFindings { findings: 1 },
        ])
    );
    assert_eq!(verdict(&outcome, &fixed), &CommitVerdict::Passed);
    let mid = id(&history, &mid);
    assert_eq!(
        unresolved(&outcome),
        vec![
            // The message's finding, on line three of the message.
            (
                "design@tiny@no-such-message-ref",
                in_message(&mid, Some(3)).as_ref()
            ),
            // The tree's finding, named by the commit and by the file inside it.
            (
                "design@tiny@no-such-decision",
                in_tree(&mid, "docs/note.md", Some(3)).as_ref()
            ),
        ],
        "{:#?}",
        outcome.findings
    );
    assert_eq!(outcome.findings.len(), 2, "{:#?}", outcome.findings);
}

/// The claim: a commit whose tree stops before the last phase fails the run, and its message is
/// judged against nothing, which its verdict says.
///
/// Its entity table is incomplete, so a finding against the message would be computed over
/// what the walk could not read. The tree's own findings are what is reported.
#[test]
fn a_tree_that_stops_early_fails_and_its_message_is_not_judged() {
    let history = History::new("commit-middle-stops");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write_bytes("docs/latin1.md", b"# A note\n\ncaf\xe9\n");
    let mid =
        history.commit("A note that is not text\n\nIt names `design@tiny@no-such-message-ref`.\n");
    history.remove("docs/latin1.md");
    history.commit("The note leaves\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &mid),
        &failed([CommitCause::Stopped {
            phase: Phase::Tree,
            findings: 1
        }])
    );
    assert_eq!(
        outcome.findings,
        vec![tree(
            TreeFinding::Unparsed {
                trouble: Trouble::NotUtf8
            },
            in_tree(&id(&history, &mid), "docs/latin1.md", Some(1))
        )],
        "no finding computed over the incomplete table"
    );
}

/// The claim: a tree entry the walk reads as a document and whose blob is not text is a
/// finding of that tree, so the commit fails for it rather than being judged clean over a
/// document nothing read.
#[test]
fn a_commit_holding_a_blob_that_is_not_text_fails_its_tree() {
    let history = History::new("commit-blob");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write_bytes(
        "docs/latin1.md",
        b"# A note\n\nOne byte of Windows-1252: caf\xe9.\n",
    );
    let sha = history.commit("A note that is not text is added\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &sha),
        &failed([CommitCause::Stopped {
            phase: Phase::Tree,
            findings: 1
        }])
    );
    assert_eq!(
        outcome.findings,
        vec![tree(
            TreeFinding::Unparsed {
                trouble: Trouble::NotUtf8
            },
            in_tree(&id(&history, &sha), "docs/latin1.md", Some(1))
        )]
    );
}

/// Remove the loose object of the blob at `path` in HEAD's tree, as a damaged object store lacks
/// it.
fn lose_the_blob(history: &History, path: &str) {
    let out = Command::new("git")
        .args(["rev-parse", &format!("HEAD:{path}")])
        .current_dir(history.repo.path())
        .output()
        .expect("git runs");
    let blob = String::from_utf8_lossy(&out.stdout).trim().to_string();
    std::fs::remove_file(
        history
            .repo
            .path()
            .join(".git/objects")
            .join(&blob[..2])
            .join(&blob[2..]),
    )
    .expect("the loose object of the note");
}

/// The claim: a walked tree entry whose blob git's object store does not hold is a finding of
/// its tree naming that cause, and not bytes that are not UTF-8; its repair is the shared constant
/// the next test reads. Mutation checked: every entry with no text read as bytes that are not UTF-8.
#[test]
fn a_commit_whose_walked_blob_is_missing_names_the_object_store() {
    let history = History::new("commit-blob-missing");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("docs/gone.md", "# Gone\n\nA note whose object is lost.\n");
    let sha = history.commit("A note is added\n");
    lose_the_blob(&history, "docs/gone.md");
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &sha),
        &failed([CommitCause::Stopped {
            phase: Phase::Tree,
            findings: 1
        }])
    );
    assert_eq!(
        outcome.findings,
        vec![tree(
            TreeFinding::Unparsed {
                trouble: Trouble::NoBlob
            },
            in_tree(&id(&history, &sha), "docs/gone.md", Some(1))
        )]
    );
}

/// The claim: a tree entry outside the walk whose blob git's object store does not hold is a
/// finding of its tree whose cause is that missing blob, and whose repair, which is the claim's
/// wording, names restoring the object beside the repair of a file the working tree refuses, and
/// not that one alone. Mutation checked: the outside arm's action in `tree` reduced to its first
/// case.
#[test]
fn a_commit_whose_unwalked_blob_is_missing_is_told_to_restore_it() {
    let history = History::new("commit-outside-blob-missing");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("notes/gone.txt", "A note whose object is lost.\n");
    let sha = history.commit("A note is added\n");
    lose_the_blob(&history, "notes/gone.txt");
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &sha),
        &failed([CommitCause::Stopped {
            phase: Phase::Tree,
            findings: 1
        }])
    );
    assert_eq!(
        outcome.findings,
        vec![tree(
            TreeFinding::OutsideUnreadable {
                reason: "git's object store holds no blob for this tree entry".to_string()
            },
            in_tree(&id(&history, &sha), "notes/gone.txt", None)
        )]
    );
    let repair = repair(&outcome, &outcome.findings[0]);
    assert!(
        repair.starts_with("where the working tree refuses the file")
            && repair.contains("restore the missing object, which `git fsck` names"),
        "{repair}"
    );
}

/// The claim: a last commit whose tree stops before the last phase fails the run like any other
/// commit, and has its message judged against nothing rather than against the incomplete entity
/// table.
#[test]
fn a_last_commit_whose_tree_stops_before_the_last_phase_fails_and_its_message_is_unjudged() {
    let history = History::new("commit-stopped-last");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // The new decision is defined in a file the walk cannot read, so against the table the
    // reference would dangle; the message is right, and the tree is what is wrong.
    history.write_bytes(
        "docs/new.md",
        b"# New\n\n## A new decision `subject:new-one`\n\ncaf\xe9\n",
    );
    let sha = history.commit("Adds `design@tiny@new-one`\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &sha),
        &failed([CommitCause::Stopped {
            phase: Phase::Tree,
            findings: 1
        }])
    );
    assert_eq!(
        outcome.findings,
        vec![tree(
            TreeFinding::Unparsed {
                trouble: Trouble::NotUtf8
            },
            in_tree(&id(&history, &sha), "docs/new.md", Some(1))
        )],
        "no finding computed over the incomplete table"
    );
}

/// The claim: the range's last commit is judged like every other: its failing tree is a finding
/// naming the commit, and the run fails.
#[test]
fn a_last_commit_whose_tree_fails_is_a_finding_of_the_run() {
    let history = History::new("commit-head-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // A live document naming a decision nothing defines: one `references` finding, in the
    // tree rather than in the message.
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    let sha = history.commit("A note is added\n");
    let outcome = judged(&history, &base);
    assert!(outcome.failed());
    assert_eq!(
        verdict(&outcome, &sha),
        &failed([CommitCause::TreeFails { findings: 1 }])
    );
    assert_eq!(
        unresolved(&outcome),
        vec![(
            "design@tiny@no-such-decision",
            in_tree(&id(&history, &sha), "docs/note.md", Some(3)).as_ref()
        )],
        "{:#?}",
        outcome.findings
    );
    assert_eq!(outcome.findings.len(), 1, "{:#?}", outcome.findings);
}

/// The claim: `commits` reads every checker directory it is given as data in each commit's
/// tree, per `design@check@checker-source-literals-are-data`, and not only the first.
///
/// Two tool directories inside the history each hold a Rust source whose unbound string literal
/// names a decision nothing defines, in a commit whose successor removes them, so only that
/// commit's tree can fail.
#[test]
fn commits_reads_every_checker_directory_as_data_in_each_commits_tree() {
    let history = History::new("commit-checker-dirs");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    for tool in ["tool-a", "tool-b"] {
        history.write(
            &format!("{tool}/src/lib.rs"),
            "pub fn f() {\n    println!(\"{}\", \"`design@tiny@no-such-decision`\");\n}\n",
        );
    }
    history.commit("Two tools are added\n");
    history.remove("tool-a/src/lib.rs");
    history.remove("tool-b/src/lib.rs");
    history.commit("The tools are removed\n");
    let manifest = runner::manifest(&history.dir);
    let range = format!("{base}..HEAD");
    let (a, b) = (history.dir.join("tool-a"), history.dir.join("tool-b"));
    let judge = |dirs: &[&Path]| {
        commands::commits(&manifest, Some(&range), None, dirs, &mut []).expect("the run completes")
    };
    // The literals are live where no directory covers them, so the fixture can fail.
    let outcome = judge(&[]);
    assert_eq!(unresolved(&outcome).len(), 2, "{:#?}", outcome.findings);
    let outcome = judge(&[&a]);
    assert_eq!(unresolved(&outcome).len(), 1, "{:#?}", outcome.findings);
    let outcome = judge(&[&a, &b]);
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
}

/// The claim: a commit whose manifest fails phase 1 is read no further and serves as no
/// parent, per `design@check@message-references-resolve-in-either-tree`. The next commit's
/// message then resolves against its own tree alone, so naming an entry that only the failed
/// tree held dangles.
#[test]
fn a_tree_whose_phase_one_fails_serves_as_no_parent() {
    let history = History::new("commit-phase-one-parent");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let manifest =
        std::fs::read_to_string(history.dir.join("knowledge-architect.toml")).expect("manifest");
    history.write("knowledge-architect.toml", &format!("{manifest}\n[lint]\n"));
    let failed_tree = history.commit("A table no extension claims\n");
    history.write("knowledge-architect.toml", &manifest);
    history.remove("docs/open-issues/a-closable-issue.md");
    // The escape names a path this tree holds, so a real parent refuses it as the next tree
    // does and the finding stands; an empty tree kept as a parent would accept it and drop it.
    let next =
        history.commit("Closes `issue@tiny@a-closable-issue`. See `path@elsewhere@README.md`.\n");
    history.commit("The last commit\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &failed_tree),
        &failed([CommitCause::Stopped {
            phase: Phase::Resolution,
            findings: 1
        }])
    );
    let message = in_message(&id(&history, &next), Some(1));
    assert_eq!(
        unresolved(&outcome),
        vec![
            ("issue@tiny@a-closable-issue", message.as_ref()),
            ("path@elsewhere@README.md", message.as_ref()),
        ],
        "{:#?}",
        outcome.findings
    );
}

/// The claim: where HEAD sits changes nothing. A HEAD checked out inside the range is judged
/// like any other commit: its failing tree is a finding naming it.
#[test]
fn a_head_inside_the_range_is_judged_like_any_other_commit() {
    let history = History::new("commit-head-inside");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    let planted = history.commit("A note is added\n");
    history.remove("docs/note.md");
    let last = history.commit("The note is removed\n");
    history.git(&["checkout", "-q", "--detach", &planted]);
    let outcome =
        runner::commits(&history.dir, &format!("{base}..{last}")).expect("the run completes");
    assert_eq!(
        unresolved(&outcome),
        vec![(
            "design@tiny@no-such-decision",
            in_tree(&id(&history, &planted), "docs/note.md", Some(3)).as_ref()
        )],
        "{:#?}",
        outcome.findings
    );
    assert_eq!(outcome.findings.len(), 1, "{:#?}", outcome.findings);
    assert_eq!(verdict(&outcome, &last), &CommitVerdict::Passed);
}

/// The claim: a last commit whose tree cannot be assembled at all is a finding of the run, like
/// any other commit's, and the commits before it are still judged.
#[test]
fn a_last_commit_whose_manifest_does_not_load_is_a_finding_of_the_run() {
    let history = History::new("commit-last-unloadable");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let good = history.commit("A subject line\n\nIt records `design@tiny@tiny-anchor`.\n");
    tiny_project(&history, true);
    let bad = history.commit("The manifest goes back to a shape this tool refuses\n");
    // The working tree gets a manifest again: the run locates its project by reading one,
    // so a tree whose manifest does not load refuses before any range is walked. What is under
    // test is the last commit's tree, which keeps it.
    tiny_project(&history, false);

    let outcome = judged(&history, &base);
    assert_eq!(verdict(&outcome, &good), &CommitVerdict::Passed);
    assert!(
        does_not_parse(verdict(&outcome, &bad)),
        "{:?}",
        outcome.commits
    );
    assert_eq!(outcome.findings.len(), 1, "{:#?}", outcome.findings);
}

/// The claim: a project vendored under its repository is judged from its own paths.
///
/// Every git question a per-commit read asks is answered relative to the working directory —
/// `ls-tree` is scoped to it and names entries relative to it, and a blob is asked for as
/// `<sha>:./<path>`. Asked repository-relative instead, the listing carries a prefix the
/// manifest never declares, so every document falls out of the walk and every reference in a
/// message dangles while the working tree's own `check` passes.
#[test]
fn a_project_vendored_under_its_repository_is_judged_from_its_own_paths() {
    let history = History::at("commit-nested", "vendored");
    tiny_project(&history, false);
    // A file at the repository root, outside the project: nothing about it may reach the walk.
    std::fs::write(history.repo.path().join("outside.md"), "# Outside\n").expect("a file outside");
    let base = history.commit("The project is created\n");
    let sha = history.commit("A subject line\n\nIt records `design@tiny@tiny-anchor`.\n");

    let clean = runner::check(&history.dir, CheckMode::Working).expect("the check runs");
    let judgement = clean.judgement().expect("a judgement");
    assert_eq!(
        judgement.report.findings,
        vec![],
        "the working tree is clean"
    );
    let outcome = judged(&history, &base);
    assert_eq!(
        outcome.findings,
        vec![],
        "and so is the commit's tree: the listing carried no repository prefix"
    );
    assert_eq!(verdict(&outcome, &sha), &CommitVerdict::Passed);
}

/// The claim: `commits` reports a commit's tree whose row keeps the root CLAUDE.md out under the
/// historical `claude` harness in phase 2. Mutation checked: removing the finding from
/// `tree::check` passes the range.
#[test]
fn commits_reports_a_tree_whose_row_keeps_the_root_claude_md_out() {
    let history = History::new("commit-row-claude");
    tiny_project_serving_claude(&history);
    let base = history.commit("The project is created\n");
    let manifest = std::fs::read_to_string(history.dir.join("knowledge-architect.toml"))
        .expect("the manifest");
    history.write(
        "knowledge-architect.toml",
        &manifest.replace("skip-files = []", "skip-files = [\"CLAUDE.md\"]"),
    );
    let sha = history.commit("A row keeps the root document out\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &sha),
        &failed([CommitCause::Stopped {
            phase: Phase::Tree,
            findings: 1
        }])
    );
    assert!(
        matches!(
            outcome.findings.as_slice(),
            [Finding::Model(ModelFinding::Tree(Found {
                kind: TreeFinding::RootInstructionsOutsideWalk { by_row: true, .. },
                ..
            }))]
        ),
        "{:#?}",
        outcome.findings
    );
}

/// The claim: `commits` judges a range whose earlier commit pins another version without
/// comparing that historical pin, so moving the pin fails no earlier commit.
#[test]
fn commits_compares_no_historical_pin() {
    let history = History::new("pin-history");
    tiny_project(&history, false);
    // The base is pinned to this binary, so `commit` regenerates its generated files; the next commit
    // changes the pin alone, which `commit` cannot regenerate over, and needs not.
    let base = history.commit("The project is created\n");
    let manifest = history.dir.join("knowledge-architect.toml");
    let pinned_text = std::fs::read_to_string(&manifest).expect("the manifest");
    let line = format!("checker-version = \"{}\"", env!("CARGO_PKG_VERSION"));
    std::fs::write(
        &manifest,
        pinned_text.replace(&line, "checker-version = \"0.0.1\""),
    )
    .expect("an older pin");
    let older = history.commit("A subject line\n\nThe project pins an older checker.\n");
    std::fs::write(&manifest, &pinned_text).expect("the pin moved");
    let moved = history.commit("The pin moves\n\nThe project now pins this checker.\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        outcome.commits,
        vec![
            (older, CommitVerdict::Passed),
            (moved, CommitVerdict::Passed)
        ]
    );
    assert_eq!(outcome.findings, vec![]);
}

/// The claim: historical definitions survive a walk row skipping their directory.
/// Mutation checked: `read_tree`
/// fetching no installed blob a walk row skips makes `commits` report the primer's section missing.
#[test]
fn a_skipped_installed_namespace_still_defines_in_history() {
    let history = History::new("skipped-installed");
    tiny_project_serving_claude(&history);
    history.write(
        "knowledge-architect.toml",
        "[project]\nname = \"tiny\"\ncomponents = []\n\n\
         [walk]\nskip-dirs = [\".claude/knowledge-architect\"]\nskip-files = []\nexclude = []\n\n\
         [agents]\nharness = [\"claude\"]\n",
    );
    let base = history.commit("The project is created\n");
    history.write("docs/notes.md", "# Notes\n\nSee `primer@room-to-judge`.\n");
    history.commit("Cite a section of the primer\n");
    let range = runner::commits(&history.dir, &format!("{base}..HEAD")).expect("commits runs");
    assert!(!range.failed(), "{:?}", range.findings);
}

/// The claim, per `design@model@installed-entities-from-the-tree`: commit 1 cites a
/// section of an installed skill; commit 2 renames the section in the installed copy and repairs
/// the citation. `commits` judges each commit against its own installed copies, so both pass.
/// Mutation checked: `commit_tree` not handing the commit's installed blobs to the model makes
/// both commits' citations dangle.
#[test]
fn a_branch_that_renames_an_installed_section_passes_commits_on_every_commit() {
    let history = History::new("commits-own-copies");
    tiny_project_serving_claude(&history);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/notes.md",
        "# Notes\n\n\
         See `skill@knowledge-architect-review@review-axes`.\n",
    );
    history.commit("Cite a section of an installed skill\n");
    let skill = ".claude/skills/knowledge-architect-review/SKILL.md";
    let text = std::fs::read_to_string(history.dir.join(skill)).expect("the installed skill");
    assert_eq!(text.matches("`##review-axes`").count(), 1, "{text}");
    history.write(skill, &text.replace("`##review-axes`", "`##the-axes`"));
    history.write(
        "docs/notes.md",
        "# Notes\n\n\
         See `skill@knowledge-architect-review@the-axes`.\n",
    );
    history.commit("Rename the section and repair its citation\n");
    let outcome = judged(&history, &base);
    assert_eq!(outcome.findings, vec![]);
}

/// The claim: under
/// `refuse-branch-shas`, the SHAs refused are the branch's, `merge-base(<base>, <tip>)..<tip>`, with
/// the base `[project] base` names, whatever the range judged. `commits` with no range judges HEAD
/// alone and refuses there a citation of an earlier commit of the branch, outside the range
/// `HEAD~1..HEAD` refuses it too, and the binary takes no range and `--base`, per
/// `design@check@branch-shas-are-refused` and
/// `design@check@one-command-judges-messages-after-the-commit`. Mutations checked, in
/// `path@check@src/commands/history.rs`: in `branch_of`,
/// `&format!("{}..{}", merge_base.as_str(), head.commit.as_str()),` made
/// `&format!("{}~1..{}", head.commit.as_str(), head.commit.as_str()),`, which refuses only the
/// last commit's SHA; caught. In `commits`, `None => vec![crate::git::rev_parse(root, "HEAD")`
/// made `None => vec![crate::git::rev_parse(root, "HEAD~1").unwrap_or_default(),
/// crate::git::rev_parse(root, "HEAD")`, which judges two commits; caught.
#[test]
fn the_branch_s_shas_are_refused_whatever_the_range_and_no_range_is_head_alone() {
    let history = History::new("commit-branch-sha-whole-branch");
    tiny_project_refusing_branch_shas(&history);
    history.commit("The project is created\n");
    history.git(&["tag", "base"]);
    let first = history.commit("A first change\n");
    history.commit("A second change\n");
    let third = history.commit(&format!("A third change\n\nIt follows {first}.\n"));
    let (cited, citing) = (id(&history, &first), id(&history, &third));
    let expected = vec![citation(&cited, "base", in_message(&citing, Some(3)))];

    let alone = runner::commits_over(&history.dir, None, None).expect("the run completes");
    assert_eq!(alone.range, "HEAD alone");
    assert_eq!(alone.commits.len(), 1, "{:#?}", alone.commits);
    assert_eq!(alone.findings, expected);
    let last = runner::commits(&history.dir, "HEAD~1..HEAD").expect("the run completes");
    assert_eq!(last.findings, expected);

    let (out, err, code) = history.run(&["commits"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("commits in HEAD alone: 1 commit, 0 passed, 1 failed"),
        "{out}"
    );
    // `--base` overrides the manifest: over `HEAD~1`, the cited commit is no longer the branch's.
    let (out, err, code) = history.run(&["commits", "--base", "HEAD~1"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: `commits` with no range judges a root commit alone, with no parent, where
/// `HEAD~1..HEAD` names no range. Mutation checked, in `commits` of
/// `path@check@src/commands/history.rs`: the run with no range made
/// `crate::git::rev_list(root, "HEAD~1..HEAD").map_err(|e| e.to_string())?`; caught.
#[test]
fn no_range_judges_a_root_commit() {
    let history = History::new("commit-root-alone");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    let outcome = runner::commits_over(&history.dir, None, None).expect("the run completes");
    assert_eq!(outcome.commits.len(), 1, "{:#?}", outcome.commits);
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
}

// Git gives the commits it holds and no error, and `commits` would pass over the others.
#[test]
fn a_shallow_clone_that_cuts_the_range_refuses_the_run() {
    let history = History::new("commits-shallow");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    history.git(&["tag", "base"]);
    for n in ["one", "two", "three"] {
        std::fs::write(history.dir.join("notes.txt"), n).expect("a file");
        history.commit(&format!("Write {n}\n"));
    }
    let into = tempfile::TempDir::with_prefix("klarch-commits-shallow-").expect("a directory");
    let url = format!("file://{}", history.dir.display());
    let clone = |depth: &str| {
        let to = into.path().join(depth);
        let made = Command::new("git")
            .args(["clone", "-q", "--depth", depth, &url])
            .arg(&to)
            .output()
            .expect("git runs");
        assert!(made.status.success(), "{made:?}");
        let fetched = Command::new("git")
            .args(["fetch", "-q", "--depth", "1", "origin", "tag", "base"])
            .current_dir(&to)
            .output()
            .expect("git runs");
        assert!(fetched.status.success(), "{fetched:?}");
        to
    };
    let err = runner::commits_over(&clone("2"), Some("base..HEAD"), None).expect_err("cut short");
    assert!(err.contains("git fetch --unshallow"), "{err}");
    // The base is the last commit here, so the range is whole.
    let whole = runner::commits_over(&clone("4"), Some("base..HEAD"), None).expect("it runs");
    assert_eq!(whole.commits.len(), 3, "{:#?}", whole.commits);
}

// An empty variable in a script gives the first. Git reads both as no commit, and that passed.
#[test]
fn a_range_without_a_start_is_refused() {
    let history = History::new("commits-no-start");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    for range in ["..HEAD", "^HEAD"] {
        let err = runner::commits_over(&history.dir, Some(range), None).expect_err(range);
        assert!(err.contains("give both ends"), "{err}");
    }
    let err = runner::commits_over(&history.dir, Some("--stdin"), None).expect_err("an option");
    assert!(err.contains("does not resolve"), "{err}");
}

/// The claim: under `refuse-branch-shas`, a base that names no commit, and a base that shares no
/// history with HEAD, refuse the run, exit 2, the second naming both causes, a shallow clone and an
/// unrelated base, per `design@history@range-and-base`, rather than
/// refusing nothing. Mutation checked, in `branch_of` of `path@check@src/commands/history.rs`:
/// `HEAD: {e}"))?` made `HEAD: {e}"))?.or(Some(head.commit.clone()))`, which reads no merge base
/// as HEAD, an empty branch; caught.
#[test]
fn a_base_that_names_nothing_or_shares_no_history_refuses_the_run() {
    let history = History::new("commit-branch-sha-no-merge-base");
    tiny_project_refusing_branch_shas(&history);
    history.commit("The project is created\n");
    let err = runner::commits_over(&history.dir, None, None).expect_err("no base ref");
    assert!(
        err.contains("`base`") && err.contains("names no commit"),
        "{err}"
    );

    let out = Command::new("git")
        .args([
            "commit-tree",
            "-m",
            "unrelated",
            "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
        ])
        .current_dir(history.repo.path())
        .output()
        .expect("git runs");
    assert!(out.status.success(), "an unrelated root commit");
    let unrelated = String::from_utf8(out.stdout).expect("utf-8");
    history.git(&["tag", "base", unrelated.trim()]);
    let err = runner::commits_over(&history.dir, None, None).expect_err("no merge base");
    assert!(
        err.contains("no merge base") && err.contains("shallow") && err.contains("does not share"),
        "{err}"
    );
    let (out, err, code) = history.run(&["commits"]);
    assert_eq!(code, 2, "{out}{err}");
}

/// The claim: under `refuse-branch-shas`, the branch whose SHAs are refused is the judged range's
/// tip's, not HEAD's: `commits base..feature` run with another branch checked out refuses a
/// citation of a commit of `feature`, per `design@check@branch-shas-are-refused`. Mutation
/// checked, in `commits` of `path@check@src/commands/history.rs`:
/// `Branches::over(&tip)` made
/// `Branches::over(&crate::git::rev_parse(root, "HEAD").unwrap_or_default())`; caught.
#[test]
fn the_refused_branch_is_the_range_tip_s_whatever_is_checked_out() {
    let history = History::new("commit-branch-sha-tip");
    tiny_project_refusing_branch_shas(&history);
    history.commit("The project is created\n");
    history.git(&["tag", "base"]);
    history.git(&["checkout", "-q", "-b", "feature"]);
    let first = history.commit("A first change\n");
    let second = history.commit(&format!("A second change\n\nIt follows {first}.\n"));
    history.git(&["checkout", "-q", "base"]);
    let outcome =
        runner::commits_over(&history.dir, Some("base..feature"), None).expect("the run completes");
    assert_eq!(
        outcome.findings,
        vec![citation(
            &id(&history, &first),
            "base",
            in_message(&id(&history, &second), Some(3))
        )]
    );
}

/// The claim: each judged commit's base is its own manifest's `[project] base`, not the working
/// tree's, and a range whose commits name two bases refuses each commit against its own: a commit
/// whose own base is the cited commit itself passes its citation, while the working tree names a
/// base that resolves to nothing. Mutations checked, in `path@check@src/commands/history.rs`: in
/// `commits`, `branches.of(root, base, &tree.manifest)?` made `branches.of(root, base, manifest)?`
/// at both sites, which reads the working tree's base; caught. In `Branches::of`,
/// `if !self.read.contains_key(&base)` made `if self.read.is_empty()` and
/// `Ok(&self.read[&base])` made `Ok(self.read.values().next().expect("one"))`, which serves every
/// commit the first base read; caught.
#[test]
fn each_commit_is_refused_against_its_own_manifest_s_base() {
    let history = History::new("commit-branch-sha-own-base");
    tiny_project_refusing_branch_shas(&history);
    history.commit("The project is created\n");
    history.git(&["tag", "base"]);
    let first = history.commit("A first change\n");
    history.git(&["tag", "later", first.as_str()]);
    let manifest = history.dir.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    let rebased = text.replacen("base = \"base\"", "base = \"later\"", 1);
    assert_ne!(rebased, text, "the fixture names its base");
    std::fs::write(&manifest, &rebased).expect("the manifest is rewritten");
    history.commit(&format!("The base moves\n\nIt follows {first}.\n"));
    // The working tree's base names nothing, so a run that read it would refuse to run.
    std::fs::write(
        &manifest,
        rebased.replacen("base = \"later\"", "base = \"nowhere\"", 1),
    )
    .expect("the working manifest is rewritten");
    let outcome =
        runner::commits_over(&history.dir, Some("base..HEAD"), None).expect("the run completes");
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
}

/// The claim: `commits` with no range, in a repository that holds no commit, refuses the run,
/// exit 2, naming HEAD. Mutation checked, in `commits` of `path@check@src/commands/history.rs`:
/// `})?],` closing the run with no range made `}).unwrap_or_default()],`, which judges an empty
/// name; caught.
#[test]
fn no_range_with_no_commit_refuses_the_run() {
    let history = History::new("commit-no-commit");
    tiny_project(&history, false);
    let err = runner::commits_over(&history.dir, None, None).expect_err("no commit");
    assert!(err.contains("HEAD names no commit"), "{err}");
    let (out, err, code) = history.run(&["commits"]);
    assert_eq!(code, 2, "{out}{err}");
}
