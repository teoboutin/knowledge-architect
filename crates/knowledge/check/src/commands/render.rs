//! The one place the checker's commands print: [`render`] writes an [`Outcome`] to stdout and
//! stderr, and returns the run's exit code, in the meaning `design@cli@exit-code-ladder` gives each:
//! 0 ran-and-clean, 1 ran-and-negative, 2 could-not-run, which for a command that writes means it
//! wrote nothing. A closed stdout ends the process with exit 2, as `output::write` says.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use super::outcome::{
    CheckEnd, CheckOutcome, CommitCause, CommitVerdict, CommitsOutcome, FixedFile, IndexOutcome,
    IndexState, Judgement, ModelDump, Outcome,
};
use super::output::{out, outln};
use crate::check::{Phase, Report};
use crate::model::slashed;

/// Print `outcome` and return the run's exit code.
pub fn render(outcome: &Outcome) -> ExitCode {
    match outcome {
        Outcome::Check(outcome) => check(outcome),
        Outcome::Commits(outcome) => commits(outcome),
        Outcome::Index(outcome) => index(outcome),
        Outcome::Model(outcome) => model(outcome),
        Outcome::Migration(report) => migration(report),
        Outcome::Design(report) => {
            for (file, changes) in &report.changes {
                let action = if report.applied {
                    "updated"
                } else {
                    "would update"
                };
                outln!("{action}  {}", slashed(file));
                for change in changes {
                    outln!("  {change}");
                }
            }
            for (file, line, target) in &report.links {
                outln!(
                    "review incoming link  {}:{line}  new destination {}",
                    slashed(file),
                    slashed(target)
                );
            }
            for (file, reason) in &report.problems {
                outln!("inspect  {}  {reason}", slashed(file));
            }
            if report.problems.is_empty() {
                if report.changes.is_empty() {
                    outln!("No design layout changes needed.");
                } else if !report.applied {
                    outln!("Repeat with --apply to convert the design documents.");
                }
            }
            ExitCode::from(u8::from(!report.problems.is_empty()))
        }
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

/// A message to stderr, under the `error: ` the binary prints before a could-not-run, its error
/// ignored, per `design@knowledge-architect@stderr-written-with-its-error-ignored`.
fn error(message: &str) {
    let _ = writeln!(std::io::stderr(), "error: {message}");
}

/// Exit 1 where the run wrote something before it failed, and 2, which promises a caller the tree
/// as they left it, where it wrote nothing.
fn failed_after(wrote: bool) -> ExitCode {
    if wrote {
        ExitCode::FAILURE
    } else {
        ExitCode::from(2)
    }
}

fn check(outcome: &CheckOutcome) -> ExitCode {
    // Each file written is listed before the report, so a session sees what to commit.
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
        CheckEnd::Refused(message) => {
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

/// The summary first, the findings under it, then the note on untracked files when one is owed,
/// and the verdict on the last line.
///
/// The order is the whole point: a caller reading the tail of the output has to reach the
/// answer, and when the findings came first every `| tail` and every `| grep` for a count
/// printed a success-shaped report over a failing run.
fn report(judgement: &Judgement) {
    let report = &judgement.report;
    out!("{}", counts(report, judgement.tree));
    if !report.findings.is_empty() {
        outln!();
        // The findings are printed in the report's order, which the run sets where it collects
        // each family, per `design@knowledge-architect@findings-ordered-where-collected`: a sort
        // here would lose `agents` first.
        for finding in &report.findings {
            outln!("{}", finding.rendered(&judgement.context));
        }
        if let Some(note) = untracked_note(&judgement.untracked) {
            outln!("{note}");
        }
    }
    outln!("{}", verdict(report.findings.len()));
}

/// The untracked files of a run's findings, named in one note, or `None` where there are none.
///
/// The walk reads an untracked file like a committed one, so a scratch file left in the tree
/// fails the run with findings that say nothing of where the file came from. The note says it,
/// and what to do with a file that belongs to the project and with one that does not. It sits
/// above the verdict, which stays the last line.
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

/// The last line, and the only one that states the outcome.
///
/// **It is derived from the finding list rather than tracked beside it**, so it cannot
/// disagree with the exit code: `Report::failed` is the same predicate over the same vector.
/// A caller scripting against this reads the exit code; a person reads this line.
pub(crate) fn verdict(findings: usize) -> String {
    match findings {
        0 => "PASSED: no findings".to_string(),
        1 => "FAILED: 1 finding above".to_string(),
        n => format!("FAILED: {n} findings above"),
    }
}

/// The checker's directories as the summary line names them, comma-separated.
fn sources(dirs: &[PathBuf]) -> String {
    dirs.iter()
        .map(|d| {
            // One outside the project is named by its absolute path, as the system writes it.
            if d.is_absolute() {
                d.display().to_string()
            } else {
                slashed(d)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// What a run looked at, as the block printed above the findings.
///
/// **A check that did not run contributes nothing.** Its counts are not zero, they are
/// unasked, and a zero would read as "nothing found" for a check that never ran. The
/// `checked:` line is what makes that legible for a check that carries no count of its own,
/// such as `generated`: without it, a run of `generated` alone and a run that performed
/// nothing look the same.
///
/// `tree` names the tree walked, where it is not the working tree: plain `check` prints no
/// `tree:` line, so its output is what it was before `--staged` existed, and a `walk:` count
/// with no `tree:` line is of the working tree.
fn counts(report: &Report, tree: Option<&str>) -> String {
    use std::fmt::Write;

    let mut out = String::new();
    if report.phase != Phase::Content {
        // A stop names itself, and prints what every phase read: the walk. No family count
        // follows, because no family ran, and a zero would read as nothing found.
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
    // Every check the last phase performed, by name. The line is what makes a check that
    // carries no count of its own — `generated` — legible as having run.
    let checked: Vec<&str> = report
        .checks
        .iter()
        .copied()
        .filter(|name| !report.not_run.contains(name))
        .collect();
    let _ = write!(out, "\nchecked: {}", checked.join(", "));
    // Not a check: every check read this walk. Git supplies it, per
    // `design@model@git-supplies-the-walk`, so the count is what a reader compares between CI and
    // a local run, per `design@check@summary-prints-the-walked-file-count`. It prints on a
    // failing run as readily as a passing one.
    let _ = write!(out, "\nwalk: {} file(s)", report.structure.walked);
    if let Some(tree) = tree {
        let _ = write!(out, "\ntree: {tree}");
    }
    if !report.not_run.is_empty() {
        // Not performed. Without this line the two failures are the same output: a check
        // that ran and found nothing, and one that could not run at all.
        let _ = write!(
            out,
            "\nNOT RUN: {} — the input it reads is not there",
            report.not_run.join(", ")
        );
    }

    // Not a check: it describes the walk every check read, and a count of zero in a
    // checkout that holds the tool is the loud failure the decision promises.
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
    // Each extension's block, after `check`'s lines, per
    // `design@check@an-extension-plugs-in-through-phased-hooks`.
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
        outln!("{}", verdict(0));
        return ExitCode::SUCCESS;
    }
    let passed = outcome
        .commits
        .iter()
        .filter(|(_, v)| matches!(v, CommitVerdict::Passed))
        .count();
    let failed = outcome.commits.len() - passed;
    let total = match outcome.commits.len() {
        1 => "1 commit".to_string(),
        n => format!("{n} commits"),
    };
    outln!("\ncommits in {range}: {total}, {passed} passed, {failed} failed");
    out!("{}", commit_lines(outcome));
    if !outcome.findings.is_empty() {
        outln!();
        for finding in &outcome.findings {
            outln!("{}", finding.rendered(&outcome.context));
        }
    }
    outln!("{}", verdict(outcome.findings.len()));
    if outcome.failed() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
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
    ExitCode::SUCCESS
}

fn model(outcome: &ModelDump) -> ExitCode {
    // The count goes to stderr so that redirecting stdout gives a file that is only
    // observations, while a reader still learns how much was walked. A document with nothing
    // in it produces no line, so the two numbers together are what say whether the walk agrees
    // with another implementation of it.
    let _ = writeln!(
        std::io::stderr(),
        "{} documents, {} observations",
        outcome.documents,
        outcome.observations()
    );
    out!("{}", outcome.dump);
    ExitCode::SUCCESS
}

/// One line per commit of the range, with its verdict and every cause of a failure, then one line
/// per generated file several commits fail on.
fn commit_lines(outcome: &CommitsOutcome) -> String {
    let mut lines = String::new();
    for (short, verdict) in &outcome.commits {
        match verdict {
            CommitVerdict::Passed => lines.push_str(&format!("  {short} passed\n")),
            CommitVerdict::Failed { causes } => {
                let why: Vec<String> = causes.iter().map(cause).collect();
                lines.push_str(&format!("  {short} failed: {}\n", why.join("; ")));
            }
        }
    }
    // **A generated file several commits fail on is one repair**, which a finding per commit does
    // not show: `index` at the tip rewrites the last commit's file alone. The line names the repair
    // and no cause, per `design@check@finding-names-the-repair`: a branch that changes the
    // generator and an early commit that left the file stale need the same one.
    for (path, count) in &outcome.shared_generated {
        lines.push_str(&format!(
            "  {}: {count} commits fail on this generated file; regenerate it at each of them and \
             fold each regeneration into its commit\n",
            slashed(path)
        ));
    }
    lines
}

/// One cause of a failed commit, as its verdict line names it.
fn cause(cause: &CommitCause) -> String {
    match cause {
        CommitCause::DoesNotLoad(why) => format!("its tree does not load: {}", why.why()),
        CommitCause::Stopped { phase, findings } => format!(
            "its tree stops at phase {} with {findings} finding(s); its message was judged \
             against nothing",
            phase.number()
        ),
        CommitCause::TreeFails { findings } => format!("its tree fails {findings} finding(s)"),
        CommitCause::IgnoreRefused => "git refused the ignore question of its message".to_string(),
        CommitCause::MessageFindings { findings } => {
            format!("its message carries {findings} finding(s)")
        }
        CommitCause::CitesShas { citations } => {
            format!("it cites the branch's commits by SHA {citations} time(s)")
        }
    }
}

fn migration(report: &super::Migration) -> ExitCode {
    outln!(
        "Migration inventory ({})",
        if report.staged {
            "staged"
        } else {
            "working tree"
        }
    );
    for (name, sites) in &report.registers {
        outln!("\nOnly legacy-records supplies the {name} register. Reconsider callers before removing homes and declarations.");
        for (path, line, detail) in sites {
            let suffix = if *line == 0 {
                String::new()
            } else {
                format!(":{line}")
            };
            outln!("  {}{suffix}  {detail}", slashed(path));
        }
    }
    if !report.design.is_empty() {
        outln!("\nDesign — preview layout changes with migration design. Author internal headings separately.");
        for (path, line, detail) in &report.design {
            outln!("  {}:{line}  {detail}", slashed(path));
        }
    }
    if !report.indexes.is_empty() {
        outln!(
            "\nRetired register indexes — preview working tree changes with migration registers"
        );
        for path in &report.indexes {
            outln!("  {}", slashed(path));
        }
    }
    if !report.issues.is_empty() {
        outln!("\nOlder issues — replace Summary and Details with an introduction and reconsider the kind");
        for path in &report.issues {
            outln!("  {}", slashed(path));
        }
    }
    if !report.instructions.is_empty() {
        outln!("\nUnresolved instruction references — replace or remove each retired target");
        for (target, sites) in &report.instructions {
            outln!("  {target}");
            for (file, line) in sites {
                outln!("    {}:{line}", slashed(file));
            }
        }
    }
    if !report.leads.is_empty() {
        outln!("\nAlso inspect links and plain mentions before moving files. These can survive without compatibility.");
        for (path, line, text) in &report.leads {
            outln!("  {}:{line}  {text}", slashed(path));
        }
    }
    if !report.gaps.is_empty() {
        outln!("\nScan incomplete — repair these gaps and run again");
        for gap in &report.gaps {
            outln!("  {gap}");
        }
        return ExitCode::from(1);
    }
    outln!("\nVerify readiness by removing legacy-records and running check on the same tree.");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::{commit_lines, counts, index, verdict, Report};
    use crate::check::{Phase, CHECKS};
    use crate::commands::{CommitCause, CommitVerdict, CommitsOutcome, IndexOutcome, IndexState};

    fn report() -> Report {
        Report {
            phase: Phase::Content,
            findings: Vec::new(),
            structure: Default::default(),
            checks: CHECKS.to_vec(),
            not_run: Vec::new(),
            summaries: Vec::new(),
        }
    }

    /// A report whose every number is different from every other.
    ///
    /// Distinct values on purpose: with zeros everywhere, two counts printed in the wrong
    /// order render identically, so a line could read the reverse of what it means and no
    /// assertion would move.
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

    /// The claim: the checker's directories are named with `/` where they are the project's, and as the
    /// system writes an absolute path where they are outside it. Mutation checked: the absolute arm's
    /// `d.display().to_string()` made `String::new()`; caught.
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
        assert_eq!(verdict(0), "PASSED: no findings");
        assert_eq!(verdict(1), "FAILED: 1 finding above");
        assert_eq!(verdict(3), "FAILED: 3 findings above");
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
        // The failure this guards is a check gated on an input that is not there: its name in
        // `checked:` would say it ran.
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
        // Nothing is withheld when everything ran.
        assert!(!counts(&report(), None).contains("NOT RUN"));
    }

    #[test]
    fn a_full_run_names_every_check_it_performed() {
        // `generated` reports findings and counts nothing, so the `checked:` line is the
        // only thing separating "ran and found nothing" from "did not run".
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
        // A stop still names the checker's directories, so the exemption's state is visible
        // in every run, per `design@check@checker-directories-are-compiled-in`.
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

    /// The claim: a failed commit's line names every cause in order, joined by `; `, and a
    /// generated file several commits fail on gets a line of its own, naming the file, the count
    /// and the repair. Mutations checked: the loop over `shared_generated` made to iterate nothing;
    /// the causes joined by `, `.
    #[test]
    fn a_failed_commit_names_its_causes_and_a_shared_generated_file_its_repair() {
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
            ],
            shared_generated: vec![("CHANGELOG.md".into(), 3)],
            findings: Vec::new(),
            context: Default::default(),
        };
        assert_eq!(
            commit_lines(&outcome),
            "  aaaaaaa passed\n  bbbbbbb failed: its tree stops at phase 2 with 2 finding(s); its \
             message was judged against nothing; it cites the branch's commits by SHA 1 time(s)\n  \
             CHANGELOG.md: 3 commits fail on this generated file; regenerate it at \
             each of them and fold each regeneration into its commit\n"
        );
    }

    /// The claim: `index` that fails after it wrote a file exits 1, since 2 promises an untouched
    /// tree, and one that fails before any write exits 2. Mutation checked: in `index`,
    /// `return failed_after(outcome.wrote());` made `return ExitCode::from(2);`.
    #[test]
    fn an_index_failing_after_a_write_exits_one_and_before_any_exits_two() {
        let failed = |files: Vec<(std::path::PathBuf, IndexState)>| IndexOutcome {
            files,
            out_of_date: Vec::new(),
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
