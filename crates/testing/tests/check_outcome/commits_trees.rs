//! What `commits` says about each commit of a range, and which identifiers of the branch it
//! refuses. Most tests compare the outcome that the library returns. A few run `klarch` for its
//! exit code.

use std::path::{Path, PathBuf};
use std::process::Command;

use knowledge_architect_check::commands::{
    self, CheckMode, CommitCause, CommitVerdict, CommitsOutcome, ShasUnchecked,
};
use knowledge_architect_check::run::Phase;
use knowledge_architect_check::{
    AgentsFinding, CommitId, CommitsFinding, Finding, Found, ModelFinding, ReferencesFinding,
    Region, Source, Unloadable,
};
use knowledge_architect_model::document::Trouble;
use knowledge_architect_model::TreeFinding;

use crate::links::link_file;
use crate::runner;
use crate::support::fixtures::*;

/// The outcome of `commits <base>..HEAD --base <base>`, so the range judged is also the branch
/// whose identifiers are refused.
fn judged(history: &History, base: &str) -> CommitsOutcome {
    runner::commits_over(&history.dir, Some(&format!("{base}..HEAD")), Some(base))
        .expect("the run completes")
}

/// The verdict of the commit `short` of the range.
fn verdict<'a>(outcome: &'a CommitsOutcome, short: &str) -> &'a CommitVerdict {
    outcome
        .commits
        .iter()
        .find(|(name, _)| name == short)
        .map(|(_, verdict)| verdict)
        .unwrap_or_else(|| panic!("{short} is in the range: {:?}", outcome.commits))
}

/// The verdict of a commit that failed for these causes, in this order.
fn failed<const N: usize>(causes: [CommitCause; N]) -> CommitVerdict {
    CommitVerdict::Failed {
        causes: causes.to_vec(),
    }
}

/// Whether the commit failed because its manifest is refused, and for nothing else. The parser's
/// reason is not compared.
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

/// A place in the tree of `commit`. No line means the whole file.
fn in_tree(commit: &CommitId, path: &str, line: Option<u32>) -> Option<Source> {
    Some(Source::File {
        commit: Some(commit.clone()),
        path: PathBuf::from(path),
        region: line.map(Region::line),
    })
}

/// A place in the message of `commit`. No line means the whole message.
fn in_message(commit: &CommitId, line: Option<u32>) -> Option<Source> {
    Some(Source::Message {
        commit: Some(commit.clone()),
        region: line.map(Region::line),
    })
}

/// A finding of phase 2, with no fix.
fn tree(kind: TreeFinding, source: Option<Source>) -> Finding {
    Finding::Model(ModelFinding::Tree(Found {
        kind,
        source,
        fix: None,
    }))
}

/// A finding that `commits` raises itself, with no fix.
fn of_commits(kind: CommitsFinding, source: Option<Source>) -> Finding {
    Finding::Commits(Found {
        kind,
        source,
        fix: None,
    })
}

/// The finding on a citation of `cited` by its short identifier, a commit of the branch over
/// `base`.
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

/// Each citation that does not resolve, with its place. These tests are not about its cause or its
/// repair.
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

/// The findings on citations of the branch's commits.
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

/// The repair of a finding as the run prints it, for the tests that are about its wording.
fn repair(outcome: &CommitsOutcome, finding: &Finding) -> String {
    finding.texts(&outcome.context).1
}

/// A symbolic link in a commit is reported once, and the file behind it is not read as a document.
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

/// Each citation in a message is a finding at its own line, and the verdict counts them. The repair has to help in three cases: an ordinary citation, a base that
/// nobody fetched lately, and a commit outside the branch that shares the first digits.
#[test]
fn a_message_citing_a_commit_of_the_branch_by_sha_fails() {
    let history = History::new("commit-branch-sha");
    tiny_project_with_base(&history);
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

/// The merge rewrites the whole branch, so the newest manifest decides for all its messages. Here
/// the base is declared after the citation.
#[test]
fn a_base_declared_last_counts_for_the_earlier_messages() {
    let history = History::new("commit-branch-sha-newest-manifest");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    history.git(&["tag", "base"]);
    let first = history.commit("A first change\n");
    let second = history.commit(&format!("A second change\n\nIt follows {first}.\n"));
    tiny_project_with_base(&history);
    let third = history.commit("The base is declared\n");
    let outcome = runner::commits(&history.dir, "base..HEAD").expect("the run completes");
    assert_eq!(
        verdict(&outcome, &second),
        &failed([CommitCause::CitesShas { citations: 1 }])
    );
    assert_eq!(verdict(&outcome, &third), &CommitVerdict::Passed);
}

/// A problem in the tree must not hide a citation in the message.
#[test]
fn a_citation_in_a_commit_whose_tree_fails_is_reported_beside_the_tree_finding() {
    let history = History::new("commit-branch-sha-failing-tree");
    tiny_project_with_base(&history);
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

/// The search for citations needs only the manifest and the text, so it still runs for a tree that
/// stops in phase 2, per `design@check@branch-shas-are-refused`.
#[test]
fn a_citation_in_a_commit_whose_tree_stops_at_phase_two_is_reported() {
    let history = History::new("commit-branch-sha-stopped-tree");
    tiny_project_with_base(&history);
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
}

/// A manifest that fails phase 1 is not trusted for the base either, so nothing is searched. The run
/// fails, so it does not say that the search was left out.
#[test]
fn a_commit_whose_tree_stops_at_phase_one_is_not_scanned_for_citations() {
    let history = History::new("commit-branch-sha-phase-one");
    tiny_project_with_base(&history);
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
    assert_eq!(outcome.shas_unchecked, None);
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

/// In a Rust file the code is searched too, and not the comments alone.
#[test]
fn a_rust_document_citing_a_commit_of_the_range_fails() {
    let history = History::new("commit-branch-sha-rust");
    tiny_project_with_base(&history);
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

/// The documents of a commit are searched as well as its message.
#[test]
fn a_document_citing_a_commit_of_the_branch_by_sha_fails() {
    let history = History::new("commit-branch-sha-doc");
    tiny_project_with_base(&history);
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

/// A commit outside the branch keeps its identifier when the branch is rebased, so citing it is
/// fine.
#[test]
fn a_sha_outside_the_branch_passes() {
    let history = History::new("commit-main-sha");
    tiny_project_with_base(&history);
    let base = history.commit("The project is created\n");
    history.commit(&format!(
        "A change\n\nIt builds on {base}, already on the main branch.\n"
    ));
    let outcome = judged(&history, &base);
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
    assert_eq!(outcome.shas_unchecked, None);
}

/// An amend leaves the old commit in the clone, where nothing but the reflog holds it. The next
/// message names it. No base is declared, and this is found all the same. Once a tag holds the
/// commit, every clone that fetches the tag has it. The file that names it has no finding, per
/// `design@check@lost-commits-in-messages`.
#[test]
fn a_message_citing_an_amended_commit_fails_until_a_tag_holds_it() {
    let history = History::new("commit-lost-sha");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    let lost = history.commit("A first change\n");
    let gone = id(&history, &lost);
    history.git(&[
        "commit",
        "-q",
        "--amend",
        "--allow-empty",
        "-m",
        "The change",
    ]);
    history.write(
        "README.md",
        &format!("# tiny\n\nA project a test builds. It names {lost}.\n"),
    );
    let citing = history.commit(&format!("A second change\n\nAfter the review of {lost}.\n"));
    let outcome = runner::commits(&history.dir, "HEAD~1..HEAD").expect("the run completes");
    assert_eq!(
        outcome.findings,
        vec![of_commits(
            CommitsFinding::LostCommitCited {
                word: lost,
                commit: gone.clone(),
            },
            in_message(&id(&history, &citing), Some(3))
        )]
    );
    assert_eq!(
        verdict(&outcome, &citing),
        &failed([CommitCause::CitesLostCommits { citations: 1 }])
    );
    history.git(&["tag", "kept", &gone.0]);
    let outcome = runner::commits(&history.dir, "HEAD~1..HEAD").expect("the run completes");
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
}

/// A clone of depth 1 that fetches again keeps the commit it had and no longer sees that the main
/// branch holds it. To call it lost would be wrong.
#[test]
fn a_shallow_clone_calls_no_commit_lost() {
    let history = History::new("commit-lost-shallow");
    tiny_project(&history, false);
    let old = history.commit("The project is created\n");
    let into = tempfile::TempDir::with_prefix("klarch-commit-lost-shallow-").expect("a directory");
    let to = into.path().join("clone");
    let git = |args: &[&str], at: &Path| {
        let out = Command::new("git")
            .args(args)
            .current_dir(at)
            .output()
            .expect("git runs");
        assert!(out.status.success(), "{out:?}");
    };
    let url = format!("file://{}", history.dir.display());
    let target = to.to_string_lossy();
    git(&["clone", "-q", "--depth", "1", &url, &target], into.path());
    history.commit("A change between\n");
    history.commit(&format!("A change\n\nAfter {old}.\n"));
    git(&["fetch", "-q", "--depth", "1", "origin"], &to);
    git(&["reset", "-q", "--hard", "FETCH_HEAD"], &to);
    git(&["cat-file", "-e", &old], &to);
    let outcome = runner::commits_over(&to, None, None).expect("it runs");
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
}

/// Each commit here is one that the message may name, although it is not on the branch: on another
/// branch, before the newest commit of a detached HEAD, and in no clone at all.
#[test]
fn a_message_may_cite_a_commit_that_something_holds_or_that_nobody_knows() {
    let history = History::new("commit-held-sha");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    history.git(&["checkout", "-q", "-b", "side"]);
    let side = history.commit("A change beside\n");
    history.git(&["checkout", "-q", "--detach", "HEAD~1"]);
    let detached = history.commit("A change that no branch holds\n");
    history.commit(&format!(
        "A second change\n\nAfter {side} and {detached}, and 1234567 elsewhere.\n"
    ));
    let outcome = runner::commits(&history.dir, "HEAD~1..HEAD").expect("the run completes");
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
}

/// Without a base nothing says which commits are temporary. The run goes on, since a project may
/// have no such branch, and says so on its last line too, which is often read or copied alone. See
/// `design@check@meaning-of-a-pass`.
#[test]
fn a_project_without_a_base_passes_and_says_what_was_not_checked() {
    let history = History::new("commit-branch-sha-no-base");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    history.commit(&format!("A second change\n\nIt follows {first}.\n"));
    let range = format!("{base}..HEAD");
    let outcome = runner::commits(&history.dir, &range).expect("the run completes");
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
    assert_eq!(outcome.shas_unchecked, Some(ShasUnchecked::NoBase));
    let (out, err, code) = history.run(&["commits", &range]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains("knowledge-architect.toml declares no base")
            && out.contains("base = \"origin/main\" under [project]"),
        "{out}"
    );
    let last = out.lines().last().expect("a line");
    assert!(
        last.starts_with("PASSED: no findings in the form and citations of the messages")
            && last.ends_with(". Not checked: SHAs of the branch's own commits"),
        "{last}"
    );
    // A base given by hand is enough.
    assert_eq!(citations(&judged(&history, &base)).len(), 1);
}

/// Material of a plan and archived discussions quote identifiers as they were. Nobody follows them
/// from there.
#[test]
fn saved_material_may_name_a_commit_of_the_branch() {
    let history = History::new("commit-branch-sha-archive");
    plan_with_documents(&history, &[]);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    let quoted = format!("# A report\n\nIt read {first}.\n");
    history.write("docs/work/a-milestone/material/report.md", &quoted);
    history.write(".knowledge-architect/history/talk/README.md", &quoted);
    history.commit("Two texts are kept as they were\n");
    let outcome = judged(&history, &base);
    assert_eq!(outcome.findings, []);
    // The same text is refused where people read it as current.
    history.write("docs/work/a-milestone/report.md", &quoted);
    history.commit("The report is a document of the plan\n");
    assert_eq!(citations(&judged(&history, &base)).len(), 1);
}

/// A branch that upgrades the checker holds commits that the running one cannot read. They fail
/// nothing by themselves, and their messages are judged against the newest files. A citation that
/// does not resolve there may have been right, so the verdict says what could not be read.
#[test]
fn a_message_whose_own_manifest_does_not_load_is_judged_against_the_newest_files() {
    let history = History::new("commit-premigration");
    tiny_project(&history, true);
    let base = history.commit("The project is created\n");
    let right = history.commit("It records `design@tiny@tiny-anchor`\n");
    let wrong = history.commit("It records `design@tiny@no-such-decision`\n");
    tiny_project(&history, false);
    let new = history.commit("The manifest is migrated\n");
    let outcome = judged(&history, &base);
    assert_eq!(verdict(&outcome, &right), &CommitVerdict::Passed);
    assert_eq!(verdict(&outcome, &new), &CommitVerdict::Passed);
    let CommitVerdict::Failed { causes } = verdict(&outcome, &wrong) else {
        panic!("{:?}", outcome.commits);
    };
    let [CommitCause::MessageFindings { findings: 1 }, CommitCause::TreeUnread { commit, reason }, CommitCause::TreeUnread { commit: parent, .. }] =
        causes.as_slice()
    else {
        panic!("{causes:?}");
    };
    assert_eq!(*commit, id(&history, &wrong));
    assert_eq!(*parent, id(&history, &right));
    assert!(reason.contains("no-such-key"), "{reason}");
    assert_eq!(outcome.findings.len(), 1, "{:#?}", outcome.findings);
}

/// A commit without a manifest needs another repair than one whose manifest is refused.
#[test]
fn a_newest_commit_holding_no_manifest_is_told_to_add_it() {
    let history = History::new("commit-before-adoption");
    history.write("README.md", "# before\n");
    let base = history.commit("A file before the manifest\n");
    history.write("notes.txt", "still before\n");
    let before = history.commit("Another file before the manifest\n");
    tiny_project(&history, false);
    history.commit("The project adopts the manifest\n");
    let outcome =
        runner::commits(&history.dir, &format!("{base}..{before}")).expect("the run completes");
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
        repair(&outcome, &outcome.findings[0]).contains("add it in a new commit"),
        "{:#?}",
        outcome.findings
    );
}

/// A broken citation in a document does not keep the message from being judged, since the tree was
/// read completely. The message's finding comes first, per
/// `design@check@findings-ordered-where-collected`.
#[test]
fn a_failing_tree_is_a_finding_and_its_message_is_still_judged() {
    let history = History::new("commit-tree-and-message-fail");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    let sha = history.commit("A note is added\n\nIt names `design@tiny@no-such-message-ref`.\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &sha),
        &failed([
            CommitCause::TreeFails { findings: 1 },
            CommitCause::MessageFindings { findings: 1 },
        ])
    );
    let sha = id(&history, &sha);
    assert_eq!(
        unresolved(&outcome),
        vec![
            (
                "design@tiny@no-such-message-ref",
                in_message(&sha, Some(3)).as_ref()
            ),
            (
                "design@tiny@no-such-decision",
                in_tree(&sha, "docs/note.md", Some(3)).as_ref()
            ),
        ],
        "{:#?}",
        outcome.findings
    );
    assert_eq!(outcome.findings.len(), 2, "{:#?}", outcome.findings);
}

/// A branch can bring its code first and its records last, per
/// `design@check@only-the-newest-files-are-judged`. A comment and a message of the first commit then
/// cite a design that only the last one adds. A design that never arrives is still reported.
#[test]
fn an_earlier_commit_can_cite_what_the_branch_brings_later() {
    let history = History::new("commit-records-last");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "src/lib.rs",
        "// See `design@tiny@comes-later`.\npub fn f() {}\n",
    );
    let code = history.commit("Add f, per `design@tiny@comes-later`\n");
    let wrong = history.commit("Follow `design@tiny@never-comes`\n");
    history.write(
        "docs/design/later.md",
        "# Later\n\n## A decision `subject:comes-later`\n\n### Why\n\nIt is one.\n",
    );
    let map = std::fs::read_to_string(history.dir.join("docs/design/README.md")).expect("the map");
    history.write(
        "docs/design/README.md",
        &format!("{}\n- `design-area@tiny@later` — Later.\n", map.trim_end()),
    );
    let records = history.commit("Record why f is there\n");
    let outcome = judged(&history, &base);
    assert_eq!(verdict(&outcome, &code), &CommitVerdict::Passed);
    assert_eq!(
        verdict(&outcome, &wrong),
        &failed([CommitCause::MessageFindings { findings: 1 }])
    );
    assert_eq!(verdict(&outcome, &records), &CommitVerdict::Passed);

    // Without the records the code commit is the newest one, and its files are judged.
    let alone = runner::commits(&history.dir, &format!("{base}..{code}")).expect("it runs");
    assert_eq!(unresolved(&alone).len(), 2, "{:#?}", alone.findings);
}

/// If a tree stops early, we do not know everything it defines and could refuse a correct citation.
/// The newest files stand in for it, and the verdict says that it was not read.
#[test]
fn an_earlier_tree_that_stops_early_fails_nothing_and_is_named_beside_an_open_citation() {
    let history = History::new("commit-middle-stops");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write_bytes("docs/latin1.md", b"# A note\n\ncaf\xe9\n");
    let mid = history.commit("Records `design@tiny@no-such-message-ref`\n");
    history.remove("docs/latin1.md");
    let last = history.commit("The note leaves\n");
    let outcome = judged(&history, &base);
    let CommitVerdict::Failed { causes } = verdict(&outcome, &mid) else {
        panic!("{:?}", outcome.commits);
    };
    assert!(
        matches!(
            causes.as_slice(),
            [CommitCause::MessageFindings { findings: 1 }, CommitCause::TreeUnread { commit, .. }]
                if *commit == id(&history, &mid)
        ),
        "{causes:?}"
    );
    assert_eq!(verdict(&outcome, &last), &CommitVerdict::Passed);
    assert_eq!(outcome.findings.len(), 1, "{:#?}", outcome.findings);
}

/// A tree with a file that is not text still tells what most of its records define. The next message
/// can close an issue that it held. A run on that commit alone accepts it, and so must the range.
#[test]
fn a_parent_that_stops_after_its_manifest_still_resolves_citations() {
    let history = History::new("commit-partial-parent");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write_bytes("docs/latin1.md", b"# A note\n\ncaf\xe9\n");
    history.commit("Adds a note, see `issue@tiny@a-closable-issue`\n");
    history.remove("docs/latin1.md");
    history.remove("docs/open-issues/a-closable-issue.md");
    history.commit("Closes `issue@tiny@a-closable-issue`\n");
    let outcome = judged(&history, &base);
    assert_eq!(outcome.commits.len(), 2);
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
}

/// Someone forces a private file into one commit and removes it in the next. The newest files are
/// clean, and every clone still receives it, per `design@check@files-of-one-machine-stay-out-of-commits`.
#[test]
fn a_private_file_in_an_earlier_commit_is_a_finding() {
    let history = History::new("commit-private-file");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let private = ".knowledge-architect/local.md";
    history.write(private, "Where my checkouts are.\n");
    history.git(&["add", "-f", private]);
    history.git(&["commit", "-q", "-m", "A private file is added"]);
    let CommitId(added) = id(&history, "HEAD");
    history.git(&["rm", "-q", "--cached", private]);
    let removed = history.commit("It is removed\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &added[..7]),
        &failed([CommitCause::TreeFails { findings: 1 }])
    );
    assert_eq!(verdict(&outcome, &removed), &CommitVerdict::Passed);
    assert_eq!(
        outcome.findings[0].source(),
        in_tree(&CommitId(added), private, None).as_ref()
    );
}

/// A document that is not text fails the commit. Otherwise the commit would pass although nobody
/// read that document.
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

/// Deletes the loose object that `name` resolves to, as a damaged repository would lack it.
fn lose_the_object(history: &History, name: &str) {
    let out = Command::new("git")
        .args(["rev-parse", name])
        .current_dir(history.repo.path())
        .output()
        .expect("git runs");
    let id = String::from_utf8_lossy(&out.stdout).trim().to_string();
    std::fs::remove_file(
        history
            .repo
            .path()
            .join(".git/objects")
            .join(&id[..2])
            .join(&id[2..]),
    )
    .expect("a loose object");
}

/// When Git has lost the contents of a document, the finding has to say so, and not that the
/// document is not UTF-8.
#[test]
fn a_commit_whose_walked_blob_is_missing_names_the_object_store() {
    let history = History::new("commit-blob-missing");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("docs/gone.md", "# Gone\n\nA note whose object is lost.\n");
    let sha = history.commit("A note is added\n");
    lose_the_object(&history, "HEAD:docs/gone.md");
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

/// The same for a file that is not read as a document. Its repair has to mention restoring the
/// object. The other half of the advice, for a file that the working tree refuses, does not help
/// here.
#[test]
fn a_commit_whose_unwalked_blob_is_missing_is_told_to_restore_it() {
    let history = History::new("commit-outside-blob-missing");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("notes/gone.txt", "A note whose object is lost.\n");
    let sha = history.commit("A note is added\n");
    lose_the_object(&history, "HEAD:notes/gone.txt");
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

/// The last commit gets no special treatment. Its message is not judged against an incomplete tree.
#[test]
fn a_last_commit_whose_tree_stops_before_the_last_phase_fails_and_its_message_is_unjudged() {
    let history = History::new("commit-stopped-last");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // The subject is defined, in the file that cannot be read. The citation in the message is
    // right, and judging it against this tree would report it.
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

/// The last commit is judged like the others.
#[test]
fn a_last_commit_whose_tree_fails_is_a_finding_of_the_run() {
    let history = History::new("commit-head-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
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

/// Every directory of checker source is read as data in a commit, and not only the first one given.
/// See `design@check@checker-source-literals-are-data`.
#[test]
fn commits_reads_every_checker_directory_as_data() {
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
    let manifest = runner::manifest(&history.dir);
    let range = format!("{base}..HEAD");
    let (a, b) = (history.dir.join("tool-a"), history.dir.join("tool-b"));
    let judge = |dirs: &[&Path]| {
        commands::commits(&manifest, Some(&range), None, dirs, &mut []).expect("the run completes")
    };
    // Without the directories both strings are reported, which shows that the test can fail.
    let outcome = judge(&[]);
    assert_eq!(unresolved(&outcome).len(), 2, "{:#?}", outcome.findings);
    let outcome = judge(&[&a]);
    assert_eq!(unresolved(&outcome).len(), 1, "{:#?}", outcome.findings);
    let outcome = judge(&[&a, &b]);
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
}

/// A commit whose manifest fails phase 1 was not read, so it serves as no parent, per
/// `design@check@a-message-may-cite-what-its-commit-removes-or-a-later-one-adds`. The next message can then not cite the
/// issue that only the failed tree still held.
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
    // An empty tree kept as the parent would accept this `path@elsewhere`, and the finding would be
    // lost. The real one holds README.md and refuses it, as the tree of this commit does.
    let next =
        history.commit("Closes `issue@tiny@a-closable-issue`. See `path@elsewhere@README.md`.\n");
    history.commit("The last commit\n");
    let outcome = judged(&history, &base);
    assert_eq!(verdict(&outcome, &failed_tree), &CommitVerdict::Passed);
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
    let reason = unread_parent(&outcome, &next, &id(&history, &failed_tree));
    assert!(reason.contains("[lint]"), "{reason}");
}

/// The reason given for not reading `parent`, beside the two findings on the message of the commit
/// `short`. Panics if the commit failed for anything else.
fn unread_parent<'a>(outcome: &'a CommitsOutcome, short: &str, parent: &CommitId) -> &'a str {
    match verdict(outcome, short) {
        CommitVerdict::Failed { causes } => match causes.as_slice() {
            [CommitCause::MessageFindings { .. }, CommitCause::TreeUnread {
                commit: named,
                reason,
            }] if named == parent => reason,
            other => panic!("{other:?}"),
        },
        other => panic!("{short}: {other:?}"),
    }
}

/// The first commit of a branch upgrades the checker, so the running one cannot read its parent. A
/// message that rightly closes an issue is then reported, and only the note about the parent tells
/// the author that it may be right. A message without such a citation passes, or every upgrade
/// would fail.
#[test]
fn a_parent_the_checker_cannot_read_is_named_where_a_citation_does_not_resolve() {
    let history = History::new("commit-unread-parent");
    tiny_project(&history, true);
    let base = history.commit("The old form\n");
    tiny_project(&history, false);
    history.remove("docs/open-issues/a-closable-issue.md");
    let closing = history.commit("Closes `issue@tiny@a-closable-issue`\n");
    let outcome = judged(&history, &base);
    assert_eq!(unresolved(&outcome).len(), 1, "{:#?}", outcome.findings);
    let reason = unread_parent(&outcome, &closing, &id(&history, &base));
    assert!(reason.contains("no-such-key"), "{reason}");

    history.git(&["commit", "-q", "--amend", "-m", "Closes the issue"]);
    let outcome = judged(&history, &base);
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
}

/// A parent from before the project was adopted holds no entry. A citation that does not resolve is
/// then simply wrong, and a note about the parent would suggest otherwise.
#[test]
fn a_parent_without_a_manifest_is_not_named() {
    let history = History::new("commit-parent-no-project");
    history.write("notes.txt", "Before the project.\n");
    let base = history.commit("A note\n");
    tiny_project(&history, false);
    let sha = history.commit("Follows `design@tiny@no-such-decision`\n");
    let outcome = judged(&history, &base);
    assert_eq!(
        verdict(&outcome, &sha),
        &failed([CommitCause::MessageFindings { findings: 1 }])
    );
}

/// If Git fails to read the parent, we do not know whether the message is right, so the run stops
/// with Git's reason, per `design@git@failed-git-is-an-error`.
#[test]
fn a_parent_that_git_fails_to_read_stops_the_run() {
    let history = History::new("commit-parent-git-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("notes.txt", "A note.\n");
    history.commit("A note is added\n");
    lose_the_object(&history, &format!("{base}^{{tree}}"));
    let refused = runner::commits_over(&history.dir, Some(&format!("{base}..HEAD")), Some(&base))
        .expect_err("the parent cannot be read");
    assert!(
        refused.starts_with(&format!("commit {base} cannot be read: ")),
        "{refused}"
    );
}

/// What is checked out does not matter. HEAD here is a commit inside the range, whose files have a
/// finding that the last one repairs.
#[test]
fn a_head_inside_the_range_is_judged_like_any_other_commit() {
    let history = History::new("commit-head-inside");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    let planted = history.commit("Follows `design@tiny@no-such-message-ref`\n");
    history.remove("docs/note.md");
    let last = history.commit("The note is removed\n");
    history.git(&["checkout", "-q", "--detach", &planted]);
    let outcome =
        runner::commits(&history.dir, &format!("{base}..{last}")).expect("the run completes");
    assert_eq!(
        unresolved(&outcome),
        vec![(
            "design@tiny@no-such-message-ref",
            in_message(&id(&history, &planted), Some(1)).as_ref()
        )],
        "{:#?}",
        outcome.findings
    );
    assert_eq!(verdict(&outcome, &last), &CommitVerdict::Passed);
}

/// If the newest manifest does not load, nobody can tell what the branch brings. The messages before
/// it are then left unjudged, and the run says so.
#[test]
fn a_last_commit_whose_manifest_does_not_load_is_a_finding_of_the_run() {
    let history = History::new("commit-last-unloadable");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let good = history.commit("A subject line\n\nIt records `design@tiny@tiny-anchor`.\n");
    tiny_project(&history, true);
    let bad = history.commit("The manifest goes back to a shape this tool refuses\n");
    // The command finds its project through the manifest of the working tree, so that one has to
    // load. The last commit keeps the refused one.
    tiny_project(&history, false);

    let outcome = judged(&history, &base);
    assert_eq!(verdict(&outcome, &good), &CommitVerdict::NotJudged);
    assert!(
        does_not_parse(verdict(&outcome, &bad)),
        "{:?}",
        outcome.commits
    );
    assert_eq!(outcome.findings.len(), 1, "{:#?}", outcome.findings);
}

/// A project can lie in a subdirectory of its repository. Git has to be asked for paths relative to
/// that directory. With paths from the top of the repository no document would be found, and every
/// citation in a message would be reported while `check` passes.
#[test]
fn a_project_vendored_under_its_repository_is_judged_from_its_own_paths() {
    let history = History::at("commit-nested", "vendored");
    tiny_project(&history, false);
    // Outside the project, so it must not be read.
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

/// Git reads the ignore files from the disk, so every commit of a range is judged with those of the
/// working tree. Repairing the rules there lets an old commit pass unchanged. See
/// `design@check@files-of-one-machine-stay-out-of-commits`.
#[test]
fn commits_asks_the_working_tree_s_rules() {
    let history = History::new("local-commits");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("notes/more.md", "# More\n");
    history.commit("A note\n");
    let rules = std::fs::read_to_string(history.dir.join(".gitignore")).expect("the rules");
    history.write(
        ".gitignore",
        &format!("{rules}!/.knowledge-architect/local.md\n"),
    );
    let findings = judged(&history, &base).findings;
    assert!(
        matches!(
            findings.as_slice(),
            [Finding::Agents(Found {
                kind: AgentsFinding::PrivateRules,
                ..
            })]
        ),
        "{findings:#?}"
    );
    history.write(".gitignore", &rules);
    assert_eq!(judged(&history, &base).findings, []);
}

/// The version that an old commit pins is not compared. Otherwise moving the pin would fail every
/// commit before the move.
#[test]
fn commits_compares_no_historical_pin() {
    let history = History::new("pin-history");
    tiny_project(&history, false);
    // `commit` runs `generate`, which refuses the older pin that the next commit has. That does no
    // harm, since the pin is all that changes there and no generated file has to follow it. The
    // manifest is written with `std::fs::write`, because `History::write` would set today's pin.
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

/// The author usually checks only the newest commit. A citation of an earlier commit of the branch
/// has to be found then too, so the comparison covers the whole branch, whatever the range. See
/// `design@check@branch-shas-are-refused`. Without a range, HEAD alone is judged, per
/// `design@check@one-command-judges-messages-after-the-commit`.
#[test]
fn the_branch_s_shas_are_refused_whatever_the_range_and_no_range_is_head_alone() {
    let history = History::new("commit-branch-sha-whole-branch");
    tiny_project_with_base(&history);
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
    // `--base` replaces the base of the manifest. Over `HEAD~1`, the cited commit is outside the
    // branch.
    let (out, err, code) = history.run(&["commits", "--base", "HEAD~1"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// A root commit has no parent, so `HEAD~1..HEAD` could not stand in for the missing range.
#[test]
fn no_range_judges_a_root_commit() {
    let history = History::new("commit-root-alone");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    let outcome = runner::commits_over(&history.dir, None, None).expect("the run completes");
    assert_eq!(outcome.commits.len(), 1, "{:#?}", outcome.commits);
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
}

// Git lists the commits it holds and gives no error, so `commits` would pass over the others.
#[test]
fn a_shallow_clone_that_cuts_the_range_refuses_the_run() {
    let history = History::new("commits-shallow");
    tiny_project_with_base(&history);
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
    // This clone holds the base, so the range is whole.
    let whole = runner::commits_over(&clone("4"), Some("base..HEAD"), None).expect("it runs");
    assert_eq!(whole.commits.len(), 3, "{:#?}", whole.commits);
    // The newest commit alone can be judged in the first clone, but not which commits are the
    // branch's.
    let alone = runner::commits_over(&into.path().join("2"), None, None).expect("it runs");
    assert!(!alone.failed(), "{:#?}", alone.findings);
    assert_eq!(
        alone.shas_unchecked,
        Some(ShasUnchecked::CutShort {
            base: "base".to_string()
        })
    );
    let err = runner::commits_over(&into.path().join("2"), None, Some("base"))
        .expect_err("a base given by hand");
    assert!(err.contains("git fetch --unshallow"), "{err}");
}

/// Here the clone holds the merge base, which is the commit of the base that the branch merged. The
/// commits of the branch before the merge are cut off, and a list without them would let their
/// citation pass.
#[test]
fn a_shallow_clone_that_cuts_a_branch_before_a_merge_says_so() {
    let history = History::new("commits-shallow-merge");
    tiny_project_with_base(&history);
    history.commit("The project is created\n");
    history.git(&["checkout", "-q", "-b", "feature"]);
    history.write("notes.txt", "One.\n");
    let first = history.commit("A first change\n");
    for n in ["Two.\n", "Three.\n"] {
        history.write("notes.txt", n);
        history.commit("Another change\n");
    }
    history.git(&["checkout", "-q", "-b", "base", "feature~3"]);
    history.write("other.txt", "Trunk.\n");
    history.commit("The base moves\n");
    history.git(&["checkout", "-q", "feature"]);
    let message = format!("Merge the base\n\nIt follows {first}.\n");
    history.git(&["merge", "-q", "--no-ff", "-m", &message, "base"]);
    let whole = runner::commits_over(&history.dir, None, None).expect("it runs");
    assert_eq!(citations(&whole).len(), 1, "{:#?}", whole.findings);

    let into = tempfile::TempDir::with_prefix("klarch-commits-merge-").expect("a directory");
    let url = format!("file://{}", history.dir.display());
    let made = Command::new("git")
        .args(["clone", "-q", "--depth", "2", "--no-single-branch", &url])
        .arg(into.path().join("cut"))
        .output()
        .expect("git runs");
    assert!(made.status.success(), "{made:?}");
    let cut = into.path().join("cut");
    let fetched = Command::new("git")
        .args(["branch", "base", "origin/base"])
        .current_dir(&cut)
        .output()
        .expect("git runs");
    assert!(fetched.status.success(), "{fetched:?}");
    let outcome = runner::commits_over(&cut, None, None).expect("it runs");
    assert_eq!(citations(&outcome), Vec::<&Finding>::new());
    assert_eq!(
        outcome.shas_unchecked,
        Some(ShasUnchecked::CutShort {
            base: "base".to_string()
        })
    );
}

// An empty variable in a script gives the first. Git reads both as no commits at all, and the run
// would pass with nothing judged.
#[test]
fn a_range_without_a_start_is_refused() {
    let history = History::new("commits-no-start");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    for range in ["..HEAD", "^HEAD"] {
        let err = runner::commits_over(&history.dir, Some(range), None).expect_err(range);
        assert!(err.contains("give both ends"), "{err}");
    }
    for range in ["--stdin", "origin/nowhere..HEAD"] {
        let err = runner::commits_over(&history.dir, Some(range), None).expect_err(range);
        assert!(
            err.contains("does not resolve")
                && err.contains("fetch each revision the range names, or correct the name"),
            "{err}"
        );
    }
}

/// Someone copies the three dots of `git diff main...HEAD`. Once main has moved, the range lists its
/// commits too, and the last one can be main's. The branch's files would then pass unread.
#[test]
fn a_range_with_several_ends_is_refused() {
    let history = History::new("commits-three-dots");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    history.git(&["branch", "trunk"]);
    history.write("notes.txt", "One.\n");
    history.commit("The branch adds a note\n");
    let run = || runner::commits_over(&history.dir, Some("trunk...HEAD"), None);
    assert_eq!(run().expect("trunk has not moved").commits.len(), 1);
    history.git(&["checkout", "-q", "trunk"]);
    history.write("other.txt", "Two.\n");
    history.commit("Trunk moves\n");
    history.git(&["checkout", "-q", "-"]);
    let refused = run().expect_err("two ends");
    assert!(refused.contains("ends at several commits"), "{refused}");
}

/// If the base names nothing or shares no commit with HEAD, we cannot tell which commits are the
/// branch's. An empty list would let every citation pass in silence. Someone who gives a base by
/// hand gets a refusal. The declared one can be out of reach through no fault of the commit, as in a
/// CI checkout, so the run goes on and says so. See `design@check@branch-shas-are-refused`.
#[test]
fn a_base_that_leads_to_no_branch_refuses_the_run_only_if_given_by_hand() {
    let history = History::new("commit-branch-sha-no-merge-base");
    tiny_project_with_base(&history);
    history.commit("The project is created\n");
    let alone = |base| runner::commits_over(&history.dir, None, base);
    let unchecked = || {
        let outcome = alone(None).expect("the run completes");
        assert!(!outcome.failed(), "{:#?}", outcome.findings);
        outcome.shas_unchecked
    };
    let base = || "base".to_string();
    assert_eq!(
        unchecked(),
        Some(ShasUnchecked::BaseNotFound { base: base() })
    );
    let err = alone(Some("base")).expect_err("no base ref");
    assert!(
        err.contains("`base`") && err.contains("names no commit"),
        "{err}"
    );

    let out = Command::new("git")
        .args([
            "commit-tree",
            "-m",
            "unrelated",
            // The empty tree, which Git knows without holding it.
            "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
        ])
        .current_dir(history.repo.path())
        .output()
        .expect("git runs");
    assert!(out.status.success(), "an unrelated root commit");
    let unrelated = String::from_utf8(out.stdout).expect("utf-8");
    history.git(&["tag", "base", unrelated.trim()]);
    assert_eq!(unchecked(), Some(ShasUnchecked::Unrelated { base: base() }));
    let err = alone(Some("base")).expect_err("no merge base");
    assert!(
        err.contains("no merge base") && err.contains("correct `--base`"),
        "{err}"
    );
    let (out, err, code) = history.run(&["commits", "--base", "base"]);
    assert_eq!(code, 2, "{out}{err}");
}

/// The branch is that of the newest commit in the range, and not of HEAD. So a branch can be judged
/// while another one is checked out.
#[test]
fn the_refused_branch_is_the_range_tip_s_whatever_is_checked_out() {
    let history = History::new("commit-branch-sha-tip");
    tiny_project_with_base(&history);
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

/// The base is the one that the newest manifest judged names, and not that of the working tree. Here
/// it is the cited commit itself, which makes the citation legitimate.
#[test]
fn the_base_is_read_from_the_newest_manifest_judged() {
    let history = History::new("commit-branch-sha-own-base");
    tiny_project_with_base(&history);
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
    // This base names nothing, so a run that read the manifest of the working tree would be
    // refused.
    std::fs::write(
        &manifest,
        rebased.replacen("base = \"later\"", "base = \"nowhere\"", 1),
    )
    .expect("the working manifest is rewritten");
    let outcome =
        runner::commits_over(&history.dir, Some("base..HEAD"), None).expect("the run completes");
    assert!(!outcome.failed(), "{:#?}", outcome.findings);
}

/// An empty repository has nothing to judge, and the message has to say so.
#[test]
fn no_range_with_no_commit_refuses_the_run() {
    let history = History::new("commit-no-commit");
    tiny_project(&history, false);
    let err = runner::commits_over(&history.dir, None, None).expect_err("no commit");
    assert!(err.contains("HEAD names no commit"), "{err}");
    let (out, err, code) = history.run(&["commits"]);
    assert_eq!(code, 2, "{out}{err}");
}
