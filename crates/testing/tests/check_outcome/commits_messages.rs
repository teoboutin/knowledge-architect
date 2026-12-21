//! `commits` over a message: the references and the lints of a commit's message, each judged
//! against the commit's own tree and its first parent's, read on the findings the run returns and
//! on each commit's verdict. What the binary prints of a range, its count line, its verdict line
//! and its exit codes, stays tested in `path@testing@tests/binary.rs`.

use std::process::Command;

use knowledge_architect_check::commands::{CheckMode, CommitCause, CommitVerdict, CommitsOutcome};
use knowledge_architect_check::{
    CommitId, CommitsFinding, Finding, Found, IdForm, LevelRepair, ReferencesFinding, Region,
    Source,
};
use knowledge_architect_model::resolve::Cause;

use crate::links::link_dir;
use crate::runner;
use crate::support::fixtures::*;

/// `commits <base>..HEAD --base <base>` over the project of `history`, which must run.
fn commits_since(history: &History, base: &str) -> CommitsOutcome {
    runner::commits_over(&history.dir, Some(&format!("{base}..HEAD")), Some(base))
        .unwrap_or_else(|e| panic!("commits runs: {e}"))
}

/// The full object name of the commit `short` names in `history`'s repository, as a finding's
/// source holds it.
fn commit_id(history: &History, short: &str) -> CommitId {
    let out = Command::new("git")
        .args(["rev-parse", "--verify", &format!("{short}^{{commit}}")])
        .current_dir(history.repo.path())
        .output()
        .expect("git runs");
    assert!(out.status.success(), "{short} names a commit");
    CommitId(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Line `line` of the message of the commit `short`.
fn message_line(history: &History, short: &str, line: u32) -> Option<Source> {
    Some(Source::Message {
        commit: Some(commit_id(history, short)),
        region: Some(Region::line(line)),
    })
}

/// A finding of the family `references` at `source`, with no fix.
fn reference(kind: ReferencesFinding, source: Option<Source>) -> Finding {
    Finding::References(Found {
        kind,
        source,
        fix: None,
    })
}

/// A message's reference that resolves to nothing, for `cause`.
fn unresolved(span: &str, cause: Cause) -> ReferencesFinding {
    ReferencesFinding::Unresolved {
        span: span.to_string(),
        cause,
        // The name `commits` gives a message, read as a document.
        file: "commit-message.md".into(),
        goals_home: false,
        level: LevelRepair::default(),
    }
}

/// The cause of a table reference whose anchor carries the register and defines no such id.
fn undefined(anchor: &str, kind: &str, id: &str, home: &str) -> Cause {
    Cause::Undefined {
        anchor: anchor.to_string(),
        kind: kind.to_string(),
        id: id.to_string(),
        home: home.to_string(),
    }
}

/// A span shaped like a path and written with no anchor, outside any plan document.
fn unanchored(span: &str) -> ReferencesFinding {
    ReferencesFinding::UnanchoredPath {
        span: span.to_string(),
        planned: false,
        goals_home: false,
        level: LevelRepair::default(),
    }
}

/// An id written outside its reference form, `how`, naming the entities of `forms`.
fn outside_form(id: &str, how: IdForm, forms: &[&str]) -> ReferencesFinding {
    ReferencesFinding::IdOutsideForm {
        id: id.to_string(),
        how,
        forms: forms.iter().map(|f| f.to_string()).collect(),
        level: LevelRepair::default(),
    }
}

/// The verdict of a commit that failed for each of `causes`, in order.
fn failed<const N: usize>(causes: [CommitCause; N]) -> CommitVerdict {
    CommitVerdict::Failed {
        causes: causes.to_vec(),
    }
}

/// The commits of `outcome` with their verdicts, as `(abbreviated name, verdict)`.
fn verdicts(outcome: &CommitsOutcome) -> Vec<(&str, &CommitVerdict)> {
    outcome
        .commits
        .iter()
        .map(|(sha, verdict)| (sha.as_str(), verdict))
        .collect()
}

/// The one finding of `outcome` of the family `commits`, which must be an ignore refusal of the
/// message of the commit `short` whose reason is git's refusal beyond a symbolic link; its repair,
/// as the run renders it.
fn the_ignore_refusal(history: &History, outcome: &CommitsOutcome, short: &str) -> String {
    let own: Vec<&Finding> = outcome
        .findings
        .iter()
        .filter(|f| matches!(f, Finding::Commits(_)))
        .collect();
    let [finding] = own.as_slice() else {
        panic!("one finding of `commits`: {:#?}", outcome.findings);
    };
    let Finding::Commits(Found {
        kind: CommitsFinding::IgnoreRefused { reason },
        source,
        fix: None,
    }) = finding
    else {
        panic!("an ignore refusal: {finding:#?}");
    };
    assert!(reason.contains("beyond a symbolic link"), "{reason}");
    assert_eq!(
        source,
        &Some(Source::Message {
            commit: Some(commit_id(history, short)),
            region: None,
        }),
        "the commit, no line"
    );
    finding.texts(&outcome.context).1
}

/// The claim: a message naming nothing that exists fails its commit, its verdict naming the one
/// finding of its message, and the finding names the commit and the line inside the message: the
/// body sits on line three.
#[test]
fn a_message_naming_nothing_that_exists_fails_and_names_the_commit_and_the_line() {
    let history = History::new("commit-dangling");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let sha = history.commit(
        "A subject line\n\nA body naming `design@tiny@no-such-decision`, which is nowhere.\n",
    );
    let outcome = commits_since(&history, &base);
    assert_eq!(
        verdicts(&outcome),
        [(
            sha.as_str(),
            &failed([CommitCause::MessageFindings { findings: 1 }])
        )]
    );
    assert_eq!(
        outcome.findings,
        [reference(
            unresolved(
                "design@tiny@no-such-decision",
                undefined("tiny", "design", "no-such-decision", "design home"),
            ),
            message_line(&history, &sha, 3),
        )]
    );
}

/// The claim: a message naming the entry its commit deletes resolves against the parent tree,
/// which still defines it, so the commit passes.
#[test]
fn a_message_naming_the_entry_its_commit_deletes_resolves_against_the_parent() {
    let history = History::new("commit-parent");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.remove("docs/open-issues/a-closable-issue.md");
    let sha = history
        .commit("The closable issue is closed\n\nIt closed `issue@tiny@a-closable-issue`.\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(outcome.findings, [], "the parent tree still defines it");
    assert_eq!(verdicts(&outcome), [(sha.as_str(), &CommitVerdict::Passed)]);
}

/// The claim: in a message, an unanchored path whose first segment only the parent tree holds
/// is still a finding, since the message points at what its commit deletes; a path-shaped span
/// that names nothing in either tree is silent.
#[test]
fn a_message_naming_the_file_its_commit_deletes_by_a_bare_path_is_a_finding() {
    let history = History::new("commit-bare-path");
    tiny_project(&history, false);
    history.write(
        "scratch/notes.md",
        "# Notes\n\nA file a later commit deletes.\n",
    );
    let base = history.commit("The project is created\n");
    let silent = history.commit("A subject line\n\nIt answers in `application/json`.\n");
    history.remove("scratch/notes.md");
    let sha = history.commit("The notes leave\n\nIt deletes `scratch/notes.md`.\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(
        outcome.findings,
        [reference(
            unanchored("scratch/notes.md"),
            message_line(&history, &sha, 3)
        )]
    );
    assert_eq!(
        verdicts(&outcome)[0],
        (silent.as_str(), &CommitVerdict::Passed)
    );
}

/// The one design area of a `tiny_project`.
const RECORDED: &str = "docs/design/recorded.md";

/// The claim: a message's lints on ids read its first parent's tree too, so a message that names
/// in words the decision its commit deletes is reported, and one that names it in the commit
/// before is reported too, against its own tree. Mutation checked: judging the message's lints
/// against its own tree alone leaves the deleting commit's message silent.
#[test]
fn a_message_naming_in_words_the_entry_its_commit_deletes_is_a_finding() {
    let history = History::new("commit-plain-id");
    tiny_project(&history, false);
    let design = std::fs::read_to_string(history.dir.join(RECORDED)).expect("the design area");
    history.write(
        RECORDED,
        &format!(
            "{design}\n## A decision a later commit removes `subject:gone-anchor`\n\n\
             ### Why\n\nIt is there to leave.\n"
        ),
    );
    let base = history.commit("The project is created\n");
    let named = history.commit("A subject line\n\nIt keeps the gone-anchor decision.\n");
    history.write(RECORDED, &design);
    let sha = history.commit("The decision leaves\n\nIt removes the gone-anchor decision.\n");
    let outcome = commits_since(&history, &base);
    let plain = || outside_form("gone-anchor", IdForm::Plain, &["design@tiny@gone-anchor"]);
    assert_eq!(
        outcome.findings,
        [
            reference(plain(), message_line(&history, &named, 3)),
            reference(plain(), message_line(&history, &sha, 3)),
        ]
    );
}

/// The claim: an id that a commit's tree and its parent's define under different kinds is one
/// finding in its message, listing both references, not one finding per tree. Mutation checked:
/// judging the message's lints on ids once per tree gives two findings on the line.
#[test]
fn a_message_naming_an_id_two_trees_define_apart_lists_both() {
    let history = History::new("commit-id-two-trees");
    tiny_project(&history, false);
    let design = std::fs::read_to_string(history.dir.join(RECORDED)).expect("the design area");
    history.write(
        RECORDED,
        &format!(
            "{design}\n## A second decision `subject:second-way`\n\n### Why\n\n\
             It is there to be reversed.\n"
        ),
    );
    let base = history.commit("The project is created\n");
    history.write(
        RECORDED,
        &format!("{design}It rejected `rejected@tiny@second-way`.\n"),
    );
    history.write(
        "docs/rejected.md",
        "# tiny — rejected designs\n\n### A second decision `##second-way`\n\n`live`. It lost.\n",
    );
    let sha = history.commit("The decision is reversed\n\nThe second-way decision is rejected.\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(
        outcome.findings,
        [reference(
            outside_form(
                "second-way",
                IdForm::Plain,
                &["design@tiny@second-way", "rejected@tiny@second-way"],
            ),
            message_line(&history, &sha, 3),
        )]
    );
}

/// The claim: a commit whose message alone carries findings is failed, and its verdict says so,
/// while the commit before it passes; judged alone, it is still failed. Mutation checked: the
/// message's findings left out of the causes.
#[test]
fn a_commit_failing_on_its_message_alone_is_counted_failed() {
    let history = History::new("commit-message-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let clean = history.commit("A subject line\n\nIt argues from `design@tiny@tiny-anchor`.\n");
    let sha = history
        .commit("A subject line\n\nIt names `design@tiny@nothing` and `design@tiny@none`.\n");
    let carries_two = failed([CommitCause::MessageFindings { findings: 2 }]);
    let outcome = commits_since(&history, &base);
    assert_eq!(
        verdicts(&outcome),
        [
            (clean.as_str(), &CommitVerdict::Passed),
            (sha.as_str(), &carries_two)
        ]
    );
    let at = message_line(&history, &sha, 3);
    assert_eq!(
        outcome.findings,
        [
            reference(
                unresolved(
                    "design@tiny@nothing",
                    undefined("tiny", "design", "nothing", "design home"),
                ),
                at.clone(),
            ),
            reference(
                unresolved(
                    "design@tiny@none",
                    undefined("tiny", "design", "none", "design home"),
                ),
                at,
            ),
        ]
    );
    let alone = commits_since(&history, &clean);
    assert_eq!(verdicts(&alone), [(sha.as_str(), &carries_two)]);
}

/// The claim: a lint both trees raise on one line is reported once, and a lint on another line
/// is reported again. Mutation checked: the union of the two trees' lints made a plain extend.
#[test]
fn a_lint_both_trees_raise_is_reported_once() {
    let history = History::new("commit-lint-once");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let sha = history.commit("A subject line\n\nIt reads `docs/goals.md`.\nAnd `docs/goals.md`.\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(
        outcome.findings,
        [
            reference(unanchored("docs/goals.md"), message_line(&history, &sha, 3)),
            reference(unanchored("docs/goals.md"), message_line(&history, &sha, 4)),
        ]
    );
}

/// The claim: a message's `path` reference to a target an ignore rule covers is exempt, as the
/// same reference in a document is, though no document of either tree cites it. Mutation checked:
/// the message's own ignore answers left empty reports the target as missing.
#[test]
fn a_message_citing_an_ignored_target_no_document_cites_passes() {
    let history = History::new("commit-message-ignored");
    tiny_project(&history, false);
    // No file is written under `build/`: an ignored target is exempt whether or not it exists,
    // and a file on disk would not tell the two trees' listings from the ignore answer.
    history.write(".gitignore", "/.knowledge-architect/worktrees/\n/.knowledge-architect/state/\n/.knowledge-architect/local.md\nbuild/\n");
    let base = history.commit("The project is created\n");
    history.commit("A subject line\n\nIt reads `path@tiny@build/out.txt`.\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(outcome.findings, []);
    assert!(!outcome.failed());
}

/// The claim: each tree judges a message's span with the message's own ignore answers, asked
/// against its own anchors: in a commit that renames the project, a span to an ignored path at
/// the old root's name, which only the parent's anchors hold, and one at the new name, which only
/// the commit's own hold, both pass. Mutations checked: the commit's tree, or the parent's, judged
/// with its own answers alone, and the parent's anchors left out of the message's batch, each
/// reports a span.
#[test]
fn a_message_s_ignored_spans_are_judged_in_each_tree_with_its_own_anchors() {
    let history = History::new("commit-message-ignored-rename");
    tiny_project(&history, false);
    history.write(".gitignore", "/.knowledge-architect/worktrees/\n/.knowledge-architect/state/\n/.knowledge-architect/local.md\nbuild/\n");
    let base = history.commit("The project is created\n");
    let rename = || {
        for rel in [
            "knowledge-architect.toml",
            "docs/tripwires.md",
            "docs/design/README.md",
        ] {
            let text =
                std::fs::read_to_string(history.dir.join(rel)).expect("a file of the project");
            history.write(
                rel,
                &text
                    .replace("name = \"tiny\"", "name = \"small\"")
                    .replace("design@tiny@", "design@small@")
                    .replace("design-area@tiny@", "design-area@small@"),
            );
        }
    };
    rename();
    // The old name alone is the case where only the parent's anchors give the question: both
    // names are the root's, so a span at the new name asks git the same path.
    for message in [
        "The project is renamed\n\nIts old build output was `path@tiny@build/out.txt`.\n\
         Its new one is `path@small@build/out.txt`.\n",
        "The project is renamed\n\nIts old build output was `path@tiny@build/out.txt`.\n",
    ] {
        history.commit(message);
        let outcome = commits_since(&history, &base);
        assert_eq!(outcome.findings, [], "{message}");
        history.git(&["reset", "-q", "--hard", &base]);
        rename();
    }
}

/// The claim: a message's span that git refuses to be asked about, one beyond a symbolic link,
/// fails its commit alone, naming git's reason, and the run judges the range rather than stopping
/// with an error. Mutation checked: the refusal propagated with `?` again makes the run an `Err`,
/// with no commit judged.
#[test]
fn a_message_span_git_refuses_to_ask_about_fails_its_commit_alone() {
    let history = History::new("commit-message-beyond-link");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let sha = history.commit("A subject line\n\nIt is not `path@tiny@link/goals.md`.\n");
    link_dir("docs", history.dir.join("link"));
    let outcome = commits_since(&history, &base);
    // The span names nothing in either tree too, which is a finding of its own.
    assert_eq!(
        verdicts(&outcome),
        [(
            sha.as_str(),
            &failed([
                CommitCause::IgnoreRefused,
                CommitCause::MessageFindings { findings: 1 }
            ])
        )]
    );
    the_ignore_refusal(&history, &outcome, &sha);
}

/// The claim: a message's ignore batch that git refuses fails the run, though nothing else is
/// wrong with the commit: the refusal is the one finding, naming the commit and git's reason, and
/// its repair, as the run renders it, names the case of a correct span first, since the span is
/// correct here. The commit's tree holds the target as a file under a directory, so the span
/// resolves; the working tree then holds that directory as a symbolic link, which git refuses to
/// be asked through.
#[test]
fn a_refused_message_ignore_batch_fails_a_commit_that_has_nothing_else_wrong() {
    let history = History::new("commit-message-refused-alone");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("link/data.txt", "data\n");
    let sha = history.commit("A subject line\n\nIt adds `path@tiny@link/data.txt`.\n");
    std::fs::remove_dir_all(history.dir.join("link")).expect("the directory");
    link_dir("docs", history.dir.join("link"));
    let outcome = commits_since(&history, &base);
    assert!(outcome.failed());
    assert_eq!(
        verdicts(&outcome),
        [(sha.as_str(), &failed([CommitCause::IgnoreRefused]))]
    );
    let repair = the_ignore_refusal(&history, &outcome, &sha);
    assert!(repair.starts_with(CORRECT_SPAN_REPAIR), "{repair}");
}

/// The claim, per `issue@model@a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads`: a branch
/// whose later commit replaces a directory by a symbolic link fails `commits` on the earlier
/// commit whose message names a path under that directory, though the span is correct in its own
/// tree and the tip passes `check`; the finding's repair, as the run renders it, names that case
/// as a correct span, which no reword of the message repairs. Mutation checked: `IGNORE_REPAIR`
/// given its former text, which named a reword of the span for a path beyond a symbolic link,
/// fails the repair's assertion.
#[test]
fn a_span_correct_in_its_commit_and_refused_through_the_tip_s_link_names_no_reword() {
    let history = History::new("commit-message-tip-link");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("link/data.txt", "data\n");
    let added = history.commit("A file is added\n\nIt adds `path@tiny@link/data.txt`.\n");
    std::fs::remove_dir_all(history.dir.join("link")).expect("the directory");
    link_dir("docs", history.dir.join("link"));
    let manifest = history.dir.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace("skip-files = []", "skip-files = [\"link\"]"),
    )
    .expect("the manifest is rewritten");
    let linked = history.commit("The directory becomes a link\n");
    let tip = runner::check(&history.dir, CheckMode::Working).expect("check runs");
    let judgement = tip.judgement().expect("a judgement");
    assert_eq!(judgement.report.findings, [], "the tip passes");
    let outcome = commits_since(&history, &base);
    assert_eq!(
        verdicts(&outcome),
        [
            (added.as_str(), &failed([CommitCause::IgnoreRefused])),
            (linked.as_str(), &CommitVerdict::Passed),
        ]
    );
    let repair = the_ignore_refusal(&history, &outcome, &added);
    assert!(repair.starts_with(CORRECT_SPAN_REPAIR), "{repair}");
}

/// The claim: a span repeated on one line of a message is one finding per occurrence, whichever
/// tree holds what it names: the commit's own, both, or the parent's alone, as the commit that
/// deletes the file has it. Mutation checked: the union of the two trees' lints made a set again
/// collapses the parent's two occurrences into one.
#[test]
fn a_lint_repeated_on_a_line_is_one_finding_per_occurrence_in_either_tree() {
    let history = History::new("commit-lint-repeated");
    tiny_project(&history, false);
    history.write(
        "scratch/notes.md",
        "# Notes\n\nA file the next commit deletes.\n",
    );
    let base = history.commit("The project is created\n");
    history.remove("scratch/notes.md");
    let sha = history.commit(
        "The notes leave\n\nIt deletes `scratch/notes.md` and `scratch/notes.md`.\n\
         It keeps `docs/goals.md` and `docs/goals.md`.\n",
    );
    let outcome = commits_since(&history, &base);
    let deleted = reference(
        unanchored("scratch/notes.md"),
        message_line(&history, &sha, 3),
    );
    let kept = reference(unanchored("docs/goals.md"), message_line(&history, &sha, 4));
    assert_eq!(
        outcome.findings,
        [deleted.clone(), deleted, kept.clone(), kept]
    );
}

/// The claim: in a message, a backticked `#<id>` is read by no check, whether its id is an entry
/// of the project or names nothing here. Observed failing before the lint was removed: the
/// commit naming `#tiny-anchor` failed the range.
#[test]
fn a_message_holding_a_hash_slug_span_passes() {
    let history = History::new("commit-hash-slug");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let numbers = history.commit("A subject line\n\nIt closes `#123` and keeps `#include`.\n");
    let slug = history.commit("A subject line\n\nIt argues from `#tiny-anchor`.\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(outcome.findings, []);
    assert_eq!(
        verdicts(&outcome),
        [
            (numbers.as_str(), &CommitVerdict::Passed),
            (slug.as_str(), &CommitVerdict::Passed),
        ]
    );
}

/// The claim: in a message, an unanchored path whose first segment only the commit's own tree
/// holds is a finding, as one only the parent holds is.
#[test]
fn a_message_naming_the_file_its_commit_adds_by_a_bare_path_is_a_finding() {
    let history = History::new("commit-bare-added");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("scratch/notes.md", "# Notes\n\nA file this commit adds.\n");
    let sha = history.commit("The notes arrive\n\nIt adds `scratch/notes.md`.\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(
        outcome.findings,
        [reference(
            unanchored("scratch/notes.md"),
            message_line(&history, &sha, 3)
        )]
    );
}

/// The claim: in a message, a bare path is read from the parent's anchors in the parent's tree, so
/// a path relative to a Component the commit removes is still a finding.
#[test]
fn a_message_naming_a_path_of_a_component_its_commit_removes_is_a_finding() {
    let history = History::new("commit-bare-component");
    tiny_project(&history, false);
    let manifest = history.dir.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace(
            "components = []",
            "components = [{ path = \"part\", description = \"Test part records\" }]",
        ),
    )
    .expect("the manifest is rewritten");
    let part = [
        (
            "part/README.md",
            "# part\n\nA Component a later commit removes.\n",
        ),
        (
            "part/docs/design/README.md",
            "# part — design\n\nNo entry.\n",
        ),
        (
            "part/docs/tripwires.md",
            "# Tripwires — part\n\nNo entry.\n",
        ),
        ("part/docs/rejected.md", "# part — rejected\n\nNothing.\n"),
        (
            "part/docs/open-issues/README.md",
            "# Open issues — part\n\nOne file per entry.\n",
        ),
        ("part/src/lib.rs", "pub fn f() {}\n"),
    ];
    for (rel, body) in part {
        history.write(rel, body);
    }
    let base = history.commit("The project is created\n");
    std::fs::write(&manifest, text).expect("the manifest is restored");
    std::fs::remove_dir_all(history.dir.join("part")).expect("the Component is removed");
    let sha = history.commit("The part leaves\n\nIt drops `src/lib.rs`.\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(
        outcome.findings,
        [reference(
            unanchored("src/lib.rs"),
            message_line(&history, &sha, 3)
        )]
    );
}

/// The claim: an unanchored path through a tracked symlink is judged like any other, in a
/// document and in a message, and asks git nothing that a symlink makes it refuse: both runs
/// return their findings rather than an error.
#[test]
fn a_bare_path_through_a_tracked_symlink_is_a_finding_and_not_an_error() {
    let history = History::new("bare-symlink");
    tiny_project(&history, false);
    let manifest = history.dir.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace("skip-files = []", "skip-files = [\"lnk\"]"),
    )
    .expect("the manifest is rewritten");
    link_dir("docs", history.dir.join("lnk"));
    let base = history.commit("The project is created\n");
    let sha = history.commit("A subject line\n\nIt reads `lnk/goals.md`.\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(
        outcome.findings,
        [reference(
            unanchored("lnk/goals.md"),
            message_line(&history, &sha, 3)
        )]
    );
    history.write("notes.md", "# Notes\n\nSee `lnk/goals.md`.\n");
    let checked = runner::check(&history.dir, CheckMode::Working).expect("check runs");
    let judgement = checked.judgement().expect("a judgement");
    assert_eq!(
        judgement.report.findings,
        [reference(
            unanchored("lnk/goals.md"),
            Some(Source::file("notes.md".into(), Some(Region::line(3)))),
        )]
    );
}

/// A message can refer to each plan it removes through the first parent.
#[test]
fn a_message_naming_the_plan_its_commit_deletes_resolves_against_the_parent() {
    let history = History::new("commit-plan-parent");
    tiny_project(&history, false);
    history.write(
        "docs/plans/a-spec/README.md",
        &plan_document("A spec that lands", "It is the plan of one pull request."),
    );
    history.write(
        "docs/plans/a-milestone/README.md",
        &plan_document(
            "A milestone that lands",
            "Its steps: [the first](first-step/README.md), [the last](last-step/README.md).",
        ),
    );
    history.write(
        "docs/plans/a-milestone/first-step/README.md",
        &item_document("Its first step", "first-step"),
    );
    history.write(
        "docs/plans/a-milestone/last-step/README.md",
        &item_document("Its last step", "last-step"),
    );
    let base = history.commit("The plans are written\n");
    history.remove("docs/plans/a-spec/README.md");
    history.remove("docs/plans/a-milestone/first-step/README.md");
    history.write(
        "docs/plans/a-milestone/README.md",
        &plan_document(
            "A milestone that lands",
            "Its step: [the last](last-step/README.md).",
        ),
    );
    let spec = history.commit("The first plan lands: `plan@plans@a-spec`.\n");
    for rel in ["README.md", "last-step/README.md"] {
        history.remove(&format!("docs/plans/a-milestone/{rel}"));
    }
    let milestone = history.commit("The second plan lands: `plan@plans@a-milestone`.\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(outcome.findings, [], "the parent tree still defines each");
    assert_eq!(
        verdicts(&outcome),
        [
            (spec.as_str(), &CommitVerdict::Passed),
            (milestone.as_str(), &CommitVerdict::Passed),
        ]
    );
}

/// A message is outside the plan. It can name the plan as a whole.
#[test]
fn a_message_cites_a_plan_whole_and_never_an_item() {
    let history = History::new("commit-plan-item");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/plans/a-spec/README.md",
        &plan_document(
            "A spec with one thread",
            "It is the plan of one pull request.",
        ),
    );
    history.write(
        "docs/plans/a-spec/deliberation.md",
        "# Its deliberation\n\n## Threads\n\n### It holds one thread `##one-thread`\n\nApproved.\n",
    );
    let whole = history.commit("A spec is planned\n\nIt is `plan@plans@a-spec`.\n");
    let item = history.commit("Its thread is named\n\nIt is `item@a-spec@one-thread`.\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(
        verdicts(&outcome)[0],
        (whole.as_str(), &CommitVerdict::Passed)
    );
    assert_eq!(
        outcome.findings,
        [reference(
            unresolved(
                "item@a-spec@one-thread",
                Cause::OutsidePlan {
                    plan: "a-spec".to_string(),
                    form: "plan@plans@a-spec".to_string(),
                    id: "one-thread".to_string(),
                },
            ),
            message_line(&history, &item, 3),
        )]
    );
}

/// The claims of a plan's `material/` under `commits`: no change under it is a finding of
/// `commits`, since material adds no definitions and leaves the content walk; so moving a nested
/// document into it, a file added beside the moved one, an edit of a material file and its
/// deletion each pass, though the added file cites what nothing defines and the edit gives the
/// moved document the slug of a maintained item; the plan's README.md linking into material
/// resolves. And a transcript,
/// `material/transcripts/1.txt`, holding a dangling reference, a slug definition and the SHA of a
/// commit of the range yields no finding, under `refuse-branch-shas`. A regression guard: no code
/// under test remains to mutate for the first claim.
#[test]
fn no_change_under_material_is_a_finding_of_commits() {
    let history = History::new("commit-material");
    let m = "docs/plans/a-milestone";
    plan_with_documents(&history, &["first-step", "last-step"]);
    let base = history.commit("The plan is written\n");
    let early = history.commit("An early change of the range\n");
    history.write(
        &format!("{m}/material/transcripts/1.txt"),
        &format!(
            "A transcript quotes `design@tiny@no-such-entry`, a heading\n\n\
             ### A quoted heading `##a-quoted-slug`\n\nand the commit {early} of the range.\n"
        ),
    );
    let quoted = history.commit("The transcript is committed\n");
    history.write(
        &format!("{m}/README.md"),
        &plan_document(
            "A milestone",
            "Its steps: [the last](last-step/README.md), and \
             [the first, now material](material/first-step/README.md).",
        ),
    );
    history.mv(
        &format!("{m}/first-step"),
        &format!("{m}/material/first-step"),
    );
    let moved = history.commit("The first step becomes material\n");
    history.write(
        &format!("{m}/material/first-step/notes.md"),
        "# Notes added after the move\n\nThey cite `design@tiny@no-such-note`.\n",
    );
    let added = history.commit("A file is added under material\n");
    history.write(
        &format!("{m}/material/first-step/README.md"),
        &item_document("Its first step, edited once material", "last-step"),
    );
    let edited = history.commit("A material file is edited\n");
    history.remove(&format!("{m}/material/first-step/notes.md"));
    let deleted = history.commit("A file under material is deleted\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(outcome.findings, []);
    let passed: Vec<(&str, &CommitVerdict)> = [&early, &quoted, &moved, &added, &edited, &deleted]
        .into_iter()
        .map(|sha| (sha.as_str(), &CommitVerdict::Passed))
        .collect();
    assert_eq!(verdicts(&outcome), passed);
}

/// The claim: the anchors a message is judged against are its commit's, plan anchors included,
/// and not the working tree's. The plan's deletion is staged and not committed before the range
/// is judged, so git's listing of the working tree holds no anchor `a-milestone`, and a run that
/// read the anchors off it would find none in either tree.
#[test]
fn a_commit_s_plan_anchors_are_read_off_its_own_tree() {
    let history = History::new("commit-plan-anchor");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/plans/a-milestone/README.md",
        &plan_document("A milestone", "Its step: [the step](a-step/README.md)."),
    );
    history.write(
        "docs/plans/a-milestone/a-step/README.md",
        &item_document("Its step", "a-step"),
    );
    let sha = history.commit("A plan is written\n\nIts plan is `plan@plans@a-milestone`.\n");
    for rel in ["README.md", "a-step/README.md"] {
        history.remove(&format!("docs/plans/a-milestone/{rel}"));
    }
    history.git(&["add", "-A"]);
    let outcome = commits_since(&history, &base);
    assert_eq!(outcome.findings, [], "the commit's own tree defines it");
    assert_eq!(verdicts(&outcome), [(sha.as_str(), &CommitVerdict::Passed)]);
}

/// The claim: a reference that resolves in NEITHER tree is reported, however differently the
/// two trees phrase their refusal.
///
/// A commit that adds a component makes the two arms disagree about the cause: the parent has
/// no such anchor at all, the commit has the anchor and not the id. Intersecting the findings
/// whole then produces the empty set, and a reference nothing defines anywhere passes.
#[test]
fn a_reference_no_tree_defines_is_reported_though_the_two_refuse_it_differently() {
    let history = History::new("commit-both-refuse");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");

    // A second component, which the parent tree does not know as an anchor at all.
    for (rel, text) in [
        ("other/README.md", "# other\n\nA second component.\n"),
        (
            "other/docs/design/README.md",
            "# other — design\n\n- `design-area@other@recorded` — the one decision\n",
        ),
        (
            "other/docs/design/recorded.md",
            "# Recorded\n\n## It records one decision `subject:other-anchor`\n\n\
             ### Why\n\nIt exists.\n",
        ),
        (
            "other/docs/tripwires.md",
            "# Tripwires — other\n\nNothing yet.\n",
        ),
        (
            "other/docs/rejected.md",
            "# other — rejected designs\n\nNo design rejected yet.\n",
        ),
        (
            "other/docs/open-issues/README.md",
            "# Open issues — other\n\nOne file per entry.\n",
        ),
    ] {
        history.write(rel, text);
    }
    let manifest =
        std::fs::read_to_string(history.dir.join("knowledge-architect.toml")).expect("a manifest");
    history.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "components = []",
            "components = [{ path = \"other\", description = \"Test other records\" }]",
        ),
    );
    let sha = history.commit(
        "A second component arrives\n\nIt names `design@other@no-such-slug`, which nothing defines.\n",
    );

    let outcome = commits_since(&history, &base);
    let [finding] = outcome.findings.as_slice() else {
        panic!("neither tree defines it: {:#?}", outcome.findings);
    };
    let Finding::References(Found {
        kind: ReferencesFinding::Unresolved { span, .. },
        source,
        ..
    }) = finding
    else {
        panic!("an unresolved reference: {finding:#?}");
    };
    assert_eq!(span, "design@other@no-such-slug");
    assert_eq!(source, &message_line(&history, &sha, 3));
}

/// The claim: a `#` line a commit actually holds is judged like any other line.
///
/// Git's default cleanup for `-m` is whitespace-only, so such a line reaches the commit.
/// `commits` reads the message the commit holds and cleans nothing, or a `CR:` marker on such a
/// line would leave the regime in silence.
#[test]
fn a_hash_line_a_commit_holds_is_judged_and_not_cleaned_away() {
    let history = History::new("commit-hash-line");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let sha = history.commit("A subject line\n\n# A line naming `design@tiny@no-such-thing`.\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(
        outcome.findings,
        [reference(
            unresolved(
                "design@tiny@no-such-thing",
                undefined("tiny", "design", "no-such-thing", "design home"),
            ),
            message_line(&history, &sha, 3),
        )]
    );
}

/// The claim: a commit message naming a skill by its bare name is a finding, judged against the
/// commit's own tree and its parent's, so a project skill the commit adds is reported in its
/// message, and so is one it deletes, each naming the reference to write instead,
/// `skill@tiny-own`; the message citing the skill as a reference passes. Mutations checked: the
/// bare-name arm left out of the lints part makes the planted message pass; the parent tree's
/// lints dropped makes the deleting commit's message pass.
#[test]
fn a_message_naming_a_skill_its_commit_adds_by_its_bare_name_is_a_finding() {
    let history = History::new("commit-bare-skill");
    tiny_project_serving_claude(&history);
    let base = history.commit("The project is created\n");
    history.write(
        ".claude/skills/tiny-own/SKILL.md",
        "---\nname: tiny-own\ndescription: a project skill\n---\n# Own\n",
    );
    let sha = history.commit("A skill arrives\n\nIt adds `tiny-own`.\n");
    let cited = history.commit("A subject line\n\nIt cites `skill@tiny-own`.\n");
    history.remove(".claude/skills/tiny-own/SKILL.md");
    let gone = history.commit("A skill leaves\n\nIt deletes `tiny-own`.\n");
    let outcome = commits_since(&history, &base);
    let bare = || outside_form("tiny-own", IdForm::Bare, &["skill@tiny-own"]);
    assert_eq!(
        outcome.findings,
        [
            reference(bare(), message_line(&history, &sha, 3)),
            reference(bare(), message_line(&history, &gone, 3)),
        ]
    );
    assert_eq!(
        verdicts(&outcome)[1],
        (cited.as_str(), &CommitVerdict::Passed)
    );
}

/// The claim: `commits` judges a message against the subject registers of its own commit's tree, or
/// of its first parent's: a message naming an area and a subject the commit adds resolves, one
/// naming them from the commit that deletes them resolves against the parent, and one naming the
/// subject after resolves to nothing. The plan anchors of each commit's tree are
/// `a_commit_s_plan_anchors_are_read_off_its_own_tree`'s.
#[test]
fn commits_reads_the_subjects_of_each_commit_s_own_tree() {
    let history = History::new("subject-commits");
    tiny_project(&history, false);
    let manifest = GAME_MANIFEST.replace("name = \"core-mock\"", "name = \"tiny\"");
    history.write("knowledge-architect.toml", &manifest);
    for (rel, text) in &GAME_FILES[1..] {
        history.write(rel, text);
    }
    let base = history.commit("The project is created\n");
    history.write(
        "game-design/README.md",
        &format!("{GAME_MAP}- `game-design-area@gdd@high-magic` — spells\n"),
    );
    history.write(
        "game-design/high-magic.md",
        "# Magic\n\n## A fireball costs mana `subject:fireball-cost`\n\n### Cost\n\nMana.\n",
    );
    history.commit(
        "The area `game-design-area@gdd@high-magic` holds `game-design@gdd@fireball-cost`\n",
    );
    history.write("game-design/README.md", GAME_MAP);
    history.remove("game-design/high-magic.md");
    history.commit(
        "The area `game-design-area@gdd@high-magic` leaves, with `game-design@gdd@fireball-cost`\n",
    );
    let outcome = commits_since(&history, &base);
    assert_eq!(outcome.findings, []);
    let late = history.commit("Nothing names `game-design@gdd@fireball-cost` any more\n");
    let outcome = commits_since(&history, &base);
    let [finding] = outcome.findings.as_slice() else {
        panic!("one finding: {:#?}", outcome.findings);
    };
    let Finding::References(Found {
        kind: ReferencesFinding::Unresolved { span, .. },
        source,
        ..
    }) = finding
    else {
        panic!("an unresolved reference: {finding:#?}");
    };
    assert_eq!(span, "game-design@gdd@fireball-cost");
    assert_eq!(source, &message_line(&history, &late, 1));
}

/// The claim: a Markdown file under `.knowledge-architect/history/` quoting a citation nothing
/// defines passes `check`; a range that commits it and then removes it passes `commits`; git
/// recovers it, `log --diff-filter=A` naming the commit that added it and `show` giving its text
/// back; and the same text at a maintained path still fails `check`.
#[test]
fn a_history_record_quoting_a_missing_citation_passes_and_stays_recoverable() {
    let history = History::new("history-record");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let rel = ".knowledge-architect/history/2026-12-19-example/README.md";
    let text = "# An example\n\nIt quotes `design@tiny@no-such-decision`, which is nowhere.\n";
    history.write(rel, text);
    let checked = runner::check(&history.dir, CheckMode::Working).expect("check runs");
    let judgement = checked.judgement().expect("a judgement");
    assert_eq!(judgement.report.findings, [], "history is not maintained");
    let added = history.commit("A history record is kept\n");
    history.remove(rel);
    let removed = history.commit("The history record leaves the tree\n");
    let outcome = commits_since(&history, &base);
    assert_eq!(outcome.findings, []);
    assert_eq!(
        verdicts(&outcome),
        [
            (added.as_str(), &CommitVerdict::Passed),
            (removed.as_str(), &CommitVerdict::Passed),
        ]
    );
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .current_dir(history.repo.path())
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let log = git(&[
        "log",
        "--diff-filter=A",
        "--format=%H",
        "--",
        ".knowledge-architect/history/",
    ]);
    let [found] = log.lines().collect::<Vec<_>>()[..] else {
        panic!("one commit adds under history: {log}");
    };
    assert_eq!(found, commit_id(&history, &added).0);
    assert_eq!(git(&["show", &format!("{found}:{rel}")]), text);
    history.write("notes.md", text);
    let checked = runner::check(&history.dir, CheckMode::Working).expect("check runs");
    let judgement = checked.judgement().expect("a judgement");
    assert_eq!(
        judgement.report.findings,
        [reference(
            ReferencesFinding::Unresolved {
                span: "design@tiny@no-such-decision".to_string(),
                cause: undefined("tiny", "design", "no-such-decision", "design home"),
                file: "notes.md".into(),
                goals_home: false,
                level: LevelRepair::default(),
            },
            Some(Source::file("notes.md".into(), Some(Region::line(3)))),
        )]
    );
}
