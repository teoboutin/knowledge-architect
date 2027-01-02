//! Print the [`Outcome`] of a command of the checker and choose the exit code, per
//! `design@cli@exit-code-ladder`. The commands themselves print nothing.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use super::outcome::{
    CheckEnd, CheckOutcome, CommitCause, CommitVerdict, CommitsOutcome, FixRefusal, FixedFile,
    IndexOutcome, IndexState, Judgement, ModelDump, Outcome, ShasUnchecked,
};
use super::output::{out, outln};
use super::refused_text;
use crate::check::{Phase, Report};
use crate::model::{slashed, MANIFEST_NAME};

/// Print `outcome` and return the exit code of the run.
///
/// If stdout cannot be written, as when nobody reads it any more, this ends the process with code
/// 2, even after a command that wrote files.
pub fn render(outcome: &Outcome) -> ExitCode {
    match outcome {
        Outcome::Check(outcome) => check(outcome),
        Outcome::Commits(outcome) => commits(outcome),
        Outcome::Index(outcome) => index(outcome),
        Outcome::Model(outcome) => model(outcome),
        Outcome::Registers(report) => {
            let action = if report.applied {
                "removed"
            } else {
                "would remove"
            };
            for path in &report.verified {
                outln!("{action}  {}", slashed(path));
            }
            for (path, reason) in &report.retained {
                outln!("inspect  {}  {reason}", slashed(path));
            }
            if report.verified.is_empty() && report.retained.is_empty() {
                outln!("No register indexes to migrate.");
            } else if !report.applied && !report.verified.is_empty() {
                outln!("Repeat with --apply to remove clean committed indexes.");
            }
            ExitCode::from(u8::from(!report.retained.is_empty()))
        }
    }
}

/// Print to stderr. If nobody reads it, go on, since the exit code still counts. See
/// `design@knowledge-architect@output-nobody-reads`.
fn error(message: &str) {
    let _ = writeln!(std::io::stderr(), "error: {message}");
}

/// The exit code of a failed command. 1 tells the caller to look at what was already changed. See
/// `design@check@fix-exit-code-after-a-write`.
fn failed_after(wrote: bool) -> ExitCode {
    if wrote {
        ExitCode::FAILURE
    } else {
        ExitCode::from(2)
    }
}

fn check(outcome: &CheckOutcome) -> ExitCode {
    for fixed in &outcome.fixed {
        match fixed {
            FixedFile::Retired(rel) => outln!("fixed: retired {}", slashed(rel)),
            FixedFile::Regenerated(rel) => outln!("fixed: wrote {} (regenerated)", slashed(rel)),
        }
    }
    let wrote = !outcome.fixed.is_empty();
    match &outcome.end {
        CheckEnd::Judged(judgement) => {
            if wrote {
                outln!();
            }
            report(judgement);
            if judgement.failed() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        CheckEnd::Refused(refusal) => {
            error(&fix_refusal(refusal));
            failed_after(wrote)
        }
        CheckEnd::WriteFailed(message) => {
            error(message);
            failed_after(wrote)
        }
        CheckEnd::NotJudged(message) => {
            if wrote {
                outln!();
            }
            error(message);
            failed_after(wrote)
        }
    }
}

fn fix_refusal(refusal: &FixRefusal) -> String {
    match refusal {
        FixRefusal::NotGenerated(refused) => refused_text(refused),
        FixRefusal::IndexNotCompared(why) => why.clone(),
        FixRefusal::StagedNotGenerated(why) => format!(
            "the generated files of the staged tree cannot be computed, so a partial commit \
             cannot be told apart, and no generated file was written: {why}\n  → where the \
             working tree already holds the repair: stage it, and run again"
        ),
        FixRefusal::StagedDiffers { paths, command } => {
            let names: Vec<String> = paths
                .iter()
                .map(|path| crate::model::escaped(&slashed(path)))
                .collect();
            format!(
                "these generated files would differ between the working tree and the staged tree: \
                 {}\n  → to commit the staged changes: {command} generate --staged, then \
                 {command} check --staged\n  → to fix the working tree as a whole: {command} \
                 generate",
                names.join(", ")
            )
        }
        FixRefusal::Destination(refused) => {
            let (what, repair) = refused.texts();
            format!("{what}\n       {repair}")
        }
        FixRefusal::NotAdmitted { why, .. } => why.clone(),
    }
}

/// Print the summary, the findings and the verdict, in this order. Keep the verdict on the last
/// line. Callers often read only the end, and a failed run then looked like a success when the
/// findings came first.
fn report(judgement: &Judgement) {
    let report = &judgement.report;
    out!("{}", counts(report, judgement.tree));
    if !report.findings.is_empty() {
        outln!();
        // Do not sort here. The run has ordered the findings, per
        // `design@check@findings-ordered-where-collected`.
        for finding in &report.findings {
            outln!("{}", finding.rendered(&judgement.context));
        }
        if let Some(note) = untracked_note(&judgement.untracked) {
            outln!("{note}");
        }
    }
    if let Some(bytes) = report.long_instructions {
        outln!("{}", long_instructions_note(bytes));
    }
    outln!("{}", verdict(report.findings.len(), RECORD));
}

/// The note on a long AGENTS.md, per `design@check@handbook-must-match-its-sources-and-the-running-tool`. The exit code ignores it.
fn long_instructions_note(bytes: usize) -> String {
    format!(
        "AGENTS.md has {bytes} bytes, and Codex reads the first {} by default. A longer file loses \
         its end, where the lists of methods and references are\n    → shorten the titles of goals, \
         the descriptions of components, or introduction.md and project.md in \
         .knowledge-architect/handbook-src/. Or raise `project_doc_max_bytes` in \
         .codex/config.toml, which Codex reads in a project it trusts",
        crate::check::CODEX_READS
    )
}

/// A note that names the untracked files among the findings.
///
/// A forgotten scratch file fails the run like any other, and its findings do not say where it came
/// from.
fn untracked_note(files: &std::collections::BTreeSet<PathBuf>) -> Option<String> {
    if files.is_empty() {
        return None;
    }
    let names: Vec<String> = files
        .iter()
        .map(|file| crate::model::escaped(&slashed(file)))
        .collect();
    let (count, verb) = match names.len() {
        1 => ("1 file".to_string(), "is"),
        n => (format!("{n} files"), "are"),
    };
    Some(format!(
        "{count} above {verb} untracked: {}\n    → the walk reads every file git does not ignore, \
         tracked or not, so committing one clears none of its findings: repair a file that \
         belongs to the project as its findings say, and move out of the tree or ignore one that \
         does not",
        names.join(", ")
    ))
}

/// What `check` judges, for its verdict.
const RECORD: &str = "in the structure of the project and its record";

/// What `commits` judges, for its verdict. The files of an older commit in the range are not judged.
const MESSAGES: &str = "in the form and citations of the messages and of the newest commit's files";

/// What follows [`MESSAGES`] in a pass that left out the search for SHAs of the branch. The verdict is
/// often read alone, so the note above it is not enough.
const SHAS_UNCHECKED: &str = ". Not checked: SHAs of the branch's own commits";

/// What `commits` says of a range without a commit.
const NOTHING: &str = "since no commit is in range";

/// The last line. Derive it from the findings, as the exit code is, so that the two cannot
/// disagree.
///
/// A pass says what was judged. A reader could otherwise take it for a judgement of what the texts
/// say, per `design@check@meaning-of-a-pass`.
fn verdict(findings: usize, judged: &str) -> String {
    match findings {
        0 => format!("PASSED: no findings {judged}"),
        1 => "FAILED: 1 finding above".to_string(),
        n => format!("FAILED: {n} findings above"),
    }
}

fn sources(dirs: &[PathBuf]) -> String {
    dirs.iter()
        .map(|d| {
            // An absolute path is a directory outside the project.
            if d.is_absolute() {
                d.display().to_string()
            } else {
                slashed(d)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The summary above the findings.
///
/// Give no count for a check that did not run, since a zero would read as nothing found. The
/// `checked:` line shows that a check without a count of its own, such as `generated`, did run. A
/// count added to `Structure` gets no line here by itself.
///
/// `tree` is `None` for the working tree, and then no `tree:` line is printed.
fn counts(report: &Report, tree: Option<&str>) -> String {
    use std::fmt::Write;

    let mut out = String::new();
    if report.phase != Phase::Content {
        // The last phase did not run, so there are no counts of its checks.
        let _ = write!(out, "\n{}", report.phase.stop_line(report.findings.len()));
        let _ = write!(out, "\nwalk: {} file(s)", report.structure.walked);
        if let Some(tree) = tree {
            let _ = write!(out, "\ntree: {tree}");
        }
        if !report.structure.checker_sources.is_empty() {
            let _ = write!(
                out,
                "\nchecker source: {}, {} file(s) with string literals read as data",
                sources(&report.structure.checker_sources),
                report.structure.checker_files
            );
        }
        return out;
    }
    let checked: Vec<&str> = report
        .checks
        .iter()
        .copied()
        .filter(|name| !report.not_run.contains(name))
        .collect();
    let _ = write!(out, "\nchecked: {}", checked.join(", "));
    // A reader compares this count between machines, per
    // `design@check@summary-prints-the-walked-file-count`.
    let _ = write!(out, "\nwalk: {} file(s)", report.structure.walked);
    if let Some(tree) = tree {
        let _ = write!(out, "\ntree: {tree}");
    }
    if !report.not_run.is_empty() {
        // Without this line, a check that could not run looks like one that found nothing.
        let _ = write!(
            out,
            "\nNOT RUN: {} — the input it reads is not there",
            report.not_run.join(", ")
        );
    }

    // If this says 0 files in a project that holds the checker, its test data is being read as
    // citations, per `design@check@checker-directories-are-compiled-in`.
    if !report.structure.checker_sources.is_empty() {
        let _ = write!(
            out,
            "\nchecker source: {}, {} file(s) with string literals read as data",
            sources(&report.structure.checker_sources),
            report.structure.checker_files
        );
    }

    let s = &report.structure;
    let _ = write!(
        out,
        "\n\nregisters: {} component(s), {} location(s), {} instance(s), {} file entry(ies)",
        s.components, s.locations, s.instances, s.entries
    );
    let _ = write!(
        out,
        "\nreferences: {} entities defined, {} reference(s), {} link(s)",
        s.entities, s.references, s.links
    );
    for summary in &report.summaries {
        out.push_str(summary);
    }
    out.push('\n');
    out
}

fn commits(outcome: &CommitsOutcome) -> ExitCode {
    let range = &outcome.range;
    if outcome.commits.is_empty() {
        outln!("\ncommits: no commit is in range {range}");
        outln!("{}", verdict(0, NOTHING));
        return ExitCode::SUCCESS;
    }
    let passed = outcome
        .commits
        .iter()
        .filter(|(_, v)| matches!(v, CommitVerdict::Passed))
        .count();
    let unjudged = outcome
        .commits
        .iter()
        .filter(|(_, v)| matches!(v, CommitVerdict::NotJudged))
        .count();
    let failed = outcome.commits.len() - passed - unjudged;
    let unjudged = match unjudged {
        0 => String::new(),
        n => format!(", {n} not judged"),
    };
    let total = match outcome.commits.len() {
        1 => "1 commit".to_string(),
        n => format!("{n} commits"),
    };
    outln!("\ncommits in {range}: {total}, {passed} passed, {failed} failed{unjudged}");
    out!("{}", commit_lines(outcome));
    if !outcome.findings.is_empty() {
        outln!();
        for finding in &outcome.findings {
            outln!("{}", finding.rendered(&outcome.context));
        }
    }
    let mut judged = MESSAGES.to_string();
    if let Some(why) = &outcome.shas_unchecked {
        outln!("{}", shas_note(why));
        judged.push_str(SHAS_UNCHECKED);
    }
    outln!("{}", verdict(outcome.findings.len(), &judged));
    if outcome.failed() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Why `commits` did not look for SHAs of the branch, and what would let it. The exit code ignores
/// it.
fn shas_note(why: &ShasUnchecked) -> String {
    let (why, repair) = match why {
        ShasUnchecked::NoBase => (
            format!("{MANIFEST_NAME} declares no base, so nothing says which commits these are"),
            "declare the branch that your work merges into, such as base = \"origin/main\" under \
             [project]",
        ),
        ShasUnchecked::BaseNotFound { base } => (
            format!(
                "this clone has no commit named `{base}`, the base that {MANIFEST_NAME} declares"
            ),
            "fetch it, or correct [project] base",
        ),
        ShasUnchecked::CutShort { base } => (
            format!("this clone is shallow, and may not hold the whole branch since `{base}`"),
            "run `git fetch --unshallow`",
        ),
        ShasUnchecked::Unrelated { base } => (
            format!(
                "the newest commit shares no history with `{base}`, the base that {MANIFEST_NAME} \
                 declares"
            ),
            "correct [project] base",
        ),
    };
    format!(
        "not checked: whether a message or a file cites a commit of the branch by its SHA, which a \
         rebase would replace; {why}\n    → {repair}"
    )
}

fn index(outcome: &IndexOutcome) -> ExitCode {
    for (rel, state) in &outcome.files {
        let word = match state {
            IndexState::Retired => "retired",
            IndexState::Current => "already current",
            IndexState::Rewritten => "rewritten",
            IndexState::Staged => "staged",
        };
        outln!("{:<40} {word}", slashed(rel));
    }
    if let Some(message) = &outcome.failure {
        error(message);
        return failed_after(outcome.wrote());
    }
    for rel in &outcome.out_of_date {
        outln!(
            "{:<40} the working copy is out of date for the working tree: `{} generate` rewrites it",
            slashed(rel),
            outcome.command
        );
    }
    if let Some(bytes) = outcome.long_instructions {
        outln!("{}", long_instructions_note(bytes));
    }
    ExitCode::SUCCESS
}

fn model(outcome: &ModelDump) -> ExitCode {
    // Print the counts to stderr, so that stdout can be saved as a file of observations.
    let _ = writeln!(
        std::io::stderr(),
        "{} documents, {} observations",
        outcome.documents,
        outcome.observations()
    );
    out!("{}", outcome.dump);
    ExitCode::SUCCESS
}

fn commit_lines(outcome: &CommitsOutcome) -> String {
    let mut lines = String::new();
    for (i, (short, verdict)) in outcome.commits.iter().enumerate() {
        match verdict {
            // Only the newest commit's files are judged, which a bare "passed" would hide.
            CommitVerdict::Passed if i + 1 == outcome.commits.len() => {
                lines.push_str(&format!("  {short} passed, and so did its files\n"));
            }
            CommitVerdict::Passed => lines.push_str(&format!("  {short} passed\n")),
            CommitVerdict::NotJudged => lines.push_str(&format!(
                "  {short} not judged, since the files of the newest commit could not be read\n"
            )),
            CommitVerdict::Failed { causes } => {
                let why: Vec<String> = causes.iter().map(cause).collect();
                lines.push_str(&format!("  {short} failed: {}\n", why.join("; ")));
            }
        }
    }
    lines
}

fn cause(cause: &CommitCause) -> String {
    match cause {
        CommitCause::DoesNotLoad(why) => format!("its tree does not load: {}", why.why()),
        CommitCause::Stopped { phase, findings } => format!(
            "its tree stops at phase {} with {findings} finding(s); its message was judged \
             against nothing",
            phase.number()
        ),
        CommitCause::TreeFails { findings } => format!("its tree fails {findings} finding(s)"),
        CommitCause::MessageFindings { findings } => {
            format!("its message carries {findings} finding(s)")
        }
        CommitCause::MessageNotJudged => {
            "its message was not judged, since the files of the newest commit could not be read"
                .to_string()
        }
        CommitCause::TreeUnread { commit, reason } => format!(
            "the files of {} could not all be read, so the message may be right about them: \
             {reason}",
            commit.short()
        ),
        CommitCause::CitesShas { citations } => {
            format!("it cites the branch's commits by SHA {citations} time(s)")
        }
        CommitCause::CitesLostCommits { citations } => {
            format!("it cites commits that no branch or tag holds {citations} time(s)")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{commit_lines, counts, index, shas_note, verdict, Report, MESSAGES, RECORD};
    use crate::check::{Phase, CHECKS};
    use crate::commands::{
        CommitCause, CommitVerdict, CommitsOutcome, FixRefusal, IndexOutcome, IndexState,
        RefusedDestination, ShasUnchecked,
    };
    use crate::model::CommitId;

    fn report() -> Report {
        Report {
            phase: Phase::Content,
            findings: Vec::new(),
            structure: Default::default(),
            checks: CHECKS.to_vec(),
            not_run: Vec::new(),
            summaries: Vec::new(),
            long_instructions: None,
        }
    }

    /// A report in which every number differs. With equal numbers, a test could not see two counts
    /// printed in each other's place.
    fn numbered() -> Report {
        let mut r = report();
        r.structure.components = 188;
        r.structure.locations = 199;
        r.structure.instances = 88;
        r.structure.entries = 99;
        r.structure.entities = 55;
        r.structure.references = 77;
        r.structure.links = 78;
        r.structure.checker_sources = vec!["tools/knowledge".into()];
        r.structure.checker_files = 200;
        r
    }

    /// An absolute path tells a contributor that the binary was built somewhere else.
    #[test]
    fn a_checker_s_directory_outside_the_project_is_named_by_its_absolute_path() {
        let outside = std::env::current_dir().expect("a working directory");
        let inside = std::path::Path::new("crates").join("check");
        assert_eq!(
            super::sources(&[outside.clone(), inside]),
            format!("{}, crates/check", outside.display())
        );
    }

    #[test]
    fn the_verdict_line_counts_what_was_found() {
        assert_eq!(
            verdict(0, RECORD),
            "PASSED: no findings in the structure of the project and its record"
        );
        assert_eq!(
            verdict(0, MESSAGES),
            "PASSED: no findings in the form and citations of the messages and of the newest commit's \
             files"
        );
        assert_eq!(verdict(1, RECORD), "FAILED: 1 finding above");
        assert_eq!(verdict(3, MESSAGES), "FAILED: 3 findings above");
    }

    #[test]
    fn every_count_is_rendered_in_the_position_its_label_promises() {
        let out = counts(&numbered(), None);
        for expected in [
            "registers: 188 component(s), 199 location(s), 88 instance(s), 99 file entry(ies)",
            "references: 55 entities defined, 77 reference(s), 78 link(s)",
            "checker source: tools/knowledge, 200 file(s) with string literals read as data",
        ] {
            assert!(out.contains(expected), "missing {expected:?} in {out}");
        }
    }

    #[test]
    fn each_extension_block_follows_the_lines_of_check_in_order() {
        let mut r = numbered();
        r.summaries = vec!["\nfirst: 1".to_string(), "\nsecond: 2".to_string()];
        let out = counts(&r, None);
        let references = out.find("references:").expect("`check` line");
        let first = out.find("first: 1").expect("the first block");
        let second = out.find("second: 2").expect("the second block");
        assert!(references < first && first < second, "{out}");
    }

    #[test]
    fn a_check_that_could_not_run_is_named_as_not_run_and_left_out_of_checked() {
        // A name under `checked:` would say that the check ran.
        let mut r = report();
        r.checks.extend(["history", "sources"]);
        r.not_run = vec!["history", "sources"];
        let out = counts(&r, None);
        assert!(out.contains("NOT RUN: history, sources"), "{out}");
        let checked = out
            .lines()
            .find(|l| l.starts_with("checked:"))
            .expect("the line");
        assert!(
            !checked.contains("sources") && !checked.contains("history"),
            "{checked}"
        );
        assert!(!counts(&report(), None).contains("NOT RUN"));
    }

    #[test]
    fn a_full_run_names_every_check_it_performed() {
        let mut r = report();
        r.checks.push("an-extension-check");
        let out = counts(&r, None);
        let checked = out
            .lines()
            .find(|l| l.starts_with("checked:"))
            .expect("the line");
        for name in CHECKS.iter().chain(&["an-extension-check"]) {
            assert!(
                checked.contains(name),
                "{name} should be named in {checked}"
            );
        }
    }

    #[test]
    fn a_stop_prints_its_line_and_no_check_count() {
        let mut r = report();
        r.phase = Phase::Tree;
        r.findings
            .push(crate::Custom::in_file("generated", "test", "a.md", "what", "action").into());
        r.structure.checker_sources = vec!["crates/check".into()];
        r.structure.checker_files = 27;
        let out = counts(&r, None);
        assert!(
            out.contains("phase 2: 1 finding(s); phases 3 and 4 were not judged"),
            "{out}"
        );
        // The line on the checker's source is printed here too, since an exemption that was lost
        // can be what stopped the run.
        assert!(
            out.contains(
                "\nchecker source: crates/check, 27 file(s) with string literals read as data"
            ),
            "{out}"
        );
        assert!(out.contains("walk: "), "{out}");
        assert!(
            !out.contains("checked:") && !out.contains("registers:"),
            "{out}"
        );
    }

    /// Each file is named once, and a line break in a name does not break the note.
    #[test]
    fn the_untracked_note_counts_the_files_and_escapes_their_names() {
        let note = |files: &[&str]| super::untracked_note(&files.iter().map(Into::into).collect());
        assert_eq!(note(&[]), None);
        let one = note(&["nl\nname.md"]).expect("a note");
        assert!(
            one.starts_with("1 file above is untracked: nl\\nname.md\n    → "),
            "{one}"
        );
        assert!(
            one.contains("repair a file that belongs to the project as its findings say"),
            "{one}"
        );
        let two = note(&["other.md", "scratch.md"]).expect("a note");
        assert!(
            two.starts_with("2 files above are untracked: other.md, scratch.md\n"),
            "{two}"
        );
    }

    #[test]
    fn a_refused_destination_of_a_fix_is_printed_with_its_repair() {
        let refused = FixRefusal::Destination(RefusedDestination::Symlink("listing.md".into()));
        let text = super::fix_refusal(&refused);
        assert!(text.starts_with("listing.md: "), "{text}");
        assert!(text.contains("\n       remove the symlink"), "{text}");
    }

    /// Someone repairing a branch needs every cause at once.
    #[test]
    fn a_failed_commit_names_its_causes_and_an_unjudged_one_the_reason() {
        let outcome = CommitsOutcome {
            range: "main..HEAD".to_string(),
            commits: vec![
                ("aaaaaaa".to_string(), CommitVerdict::Passed),
                (
                    "bbbbbbb".to_string(),
                    CommitVerdict::Failed {
                        causes: vec![
                            CommitCause::Stopped {
                                phase: Phase::Tree,
                                findings: 2,
                            },
                            CommitCause::CitesShas { citations: 1 },
                        ],
                    },
                ),
                (
                    "ccccccc".to_string(),
                    CommitVerdict::Failed {
                        causes: vec![
                            CommitCause::MessageFindings { findings: 1 },
                            CommitCause::TreeUnread {
                                commit: CommitId("d".repeat(40)),
                                reason: "the reason".to_string(),
                            },
                        ],
                    },
                ),
                ("eeeeeee".to_string(), CommitVerdict::NotJudged),
                (
                    "fffffff".to_string(),
                    CommitVerdict::Failed {
                        causes: vec![
                            CommitCause::TreeFails { findings: 1 },
                            CommitCause::MessageNotJudged,
                        ],
                    },
                ),
                ("0000000".to_string(), CommitVerdict::Passed),
            ],
            findings: Vec::new(),
            shas_unchecked: None,
            context: Default::default(),
        };
        assert_eq!(
            commit_lines(&outcome),
            "  aaaaaaa passed\n  bbbbbbb failed: its tree stops at phase 2 with 2 finding(s); its \
             message was judged against nothing; it cites the branch's commits by SHA 1 time(s)\n  \
             ccccccc failed: its message carries 1 finding(s); the files of ddddddd could not all \
             be read, so the message may be right about them: the reason\n  \
             eeeeeee not judged, since the files of the newest commit could not be read\n  \
             fffffff failed: its tree fails 1 finding(s); its message was not judged, since the \
             files of the newest commit could not be read\n  \
             0000000 passed, and so did its files\n"
        );
    }

    /// Each reason needs another repair, and a wrong one sends someone to edit a manifest that is
    /// right.
    #[test]
    fn the_note_on_unchecked_shas_gives_the_repair_of_its_reason() {
        let base = || "trunk".to_string();
        for (why, reason, repair) in [
            (ShasUnchecked::NoBase, "declares no base", "under [project]"),
            (
                ShasUnchecked::BaseNotFound { base: base() },
                "no commit named `trunk`",
                "fetch it, or correct [project] base",
            ),
            (
                ShasUnchecked::CutShort { base: base() },
                "not hold the whole branch since `trunk`",
                "run `git fetch --unshallow`",
            ),
            (
                ShasUnchecked::Unrelated { base: base() },
                "no history with `trunk`",
                "correct [project] base",
            ),
        ] {
            let note = shas_note(&why);
            let (what, action) = note.split_once("\n    → ").expect("a repair");
            assert!(what.starts_with("not checked: "), "{note}");
            assert!(what.contains(reason), "{note}");
            assert!(action.ends_with(repair), "{note}");
        }
    }

    /// A caller may run the command again after a 2 without looking at the tree.
    #[test]
    fn an_index_failing_after_a_write_exits_one_and_before_any_exits_two() {
        let failed = |files: Vec<(std::path::PathBuf, IndexState)>| IndexOutcome {
            files,
            out_of_date: Vec::new(),
            long_instructions: None,
            command: "klarch".to_string(),
            failure: Some("docs/b/index.md: Permission denied".to_string()),
        };
        assert_eq!(
            index(&failed(vec![(
                "docs/a/index.md".into(),
                IndexState::Rewritten
            )])),
            std::process::ExitCode::FAILURE
        );
        assert_eq!(index(&failed(Vec::new())), std::process::ExitCode::from(2));
    }
}
