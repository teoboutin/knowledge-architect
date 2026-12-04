//! `worklist`: the work list of a search of the whole record, written as one directory per
//! agent, and the check of the reports the agents fill there.
//!
//! The clusters and the packing are `path@query@src/graph.rs`'s; this module writes them out and
//! reads them back. The files are for the searcher and for `--verify`, not a contract with any
//! other reader, per `issue@knowledge-architect@command-output-is-not-declared-a-contract`.
//!
//! **Three modules, one per part that changes apart.** `write` is the `--out` writer, `judge` the
//! `--verify` and `--check` judge, and `format` what both read. The writer and the judge change
//! apart, and the file that held both was past one read, its code alone; the formats are in a
//! module of their own because both halves read them, so a change of a format edits one file.

mod format;
mod judge;
mod write;

use self::judge::{check, verify};
use self::write::write;
use crate::Manifest;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// What `worklist` does. One value, so that writing a work list and checking the reports cannot be
/// asked together, and neither can a bound, a seed, a file of the work, a subject, a `since` or a
/// `seeds_from` be given to the check.
#[derive(Clone, Debug)]
pub enum WorklistMode {
    /// Write the work list into `dir`, a new or empty directory outside the project.
    Write {
        /// Where the work list goes.
        dir: std::path::PathBuf,
        /// The words one agent is given at most, the work's words included; a group above what
        /// the work leaves goes to an agent alone. A work longer than the bound leaves 0, and every
        /// group then goes to an agent alone.
        bound: usize,
        /// The references the work names.
        seeds: Vec<String>,
        /// The files of the work, which `work.txt` lists for the agents to read beside their
        /// entries; no agent's directory holds them. A relative path is read from the working
        /// directory. Each file is counted and listed once, by its real path, however many times
        /// and in whatever spellings it is given. One that cannot be read refuses the run.
        work: Vec<PathBuf>,
        /// The subjects of the work, which `work.txt` lists, each once, in the order given; none
        /// gives the one subject `whole-work`. Nothing here checks their form: the caller does,
        /// as `cli::run` refuses a subject that is no id in the grammar of an entry id. A subject
        /// that is no id is written into `work.txt` as given, and every `Verify` of the
        /// directory then refuses that `work.txt`, with exit 2.
        subjects: Vec<String>,
        /// A revision naming one commit: every entry whose file differs between that commit and
        /// the work tree, an untracked file included, is marked `changed-since` in `agents.txt`
        /// and in the entries files. A mark, never a filter. A revision git cannot resolve to
        /// one commit, and a failure of git asked what changed since it or that commit's
        /// message, refuses the run with git's reason, nothing written. The commit is asked for
        /// by its full object name once resolved, so a revision that is also the name of a path
        /// is read as the revision.
        since: Option<String>,
        /// A plan document, a spec, a live slice or a milestone, by the path of its directory or
        /// of its `README.md`, a relative one read from the working directory: the design entries
        /// and the entries of declared registers that its section "What is already decided" cites
        /// are added to the seeds, none where it holds no such section. It makes the run a design
        /// audit: `work.txt` names the plan document, and `Verify` writes `gaps.md` and
        /// `fit-lines.md` in place of `generated-lines.md`. A path that is no plan document of the
        /// project, a harvested slice, which landed and whose audit was done while it was live,
        /// or a path of the plan document or of a file of the work holding a line break, refuses
        /// the run, nothing written.
        seeds_from: Option<PathBuf>,
    },
    /// Check the reports the agents filled in `dir`, a directory `Write` wrote, against its
    /// `agents.txt`, `work.txt` and `shown.md`. It first removes every `verdicts-*.md`, the
    /// `generated-lines.md`, the `gaps.md`, the `fit-lines.md` and the `closing-sections.md` of
    /// `dir`; when every report passes, it writes `verdicts-<subject>.md` for each subject
    /// `work.txt` lists, and `generated-lines.md`, or, where `work.txt` names a plan document,
    /// which `Write` writes for `seeds_from`, `gaps.md` and `fit-lines.md`; and, in both cases,
    /// `closing-sections.md`.
    Verify {
        /// The directory the work list was written into.
        dir: std::path::PathBuf,
    },
    /// Check the report of one agent, `agent_dir`, a directory `agent-<n>` that `Write` wrote,
    /// against the `agents.txt`, `work.txt` and `shown.md` of the directory that holds it, by the
    /// rules `Verify` judges each report by, with the same findings. It writes and removes no
    /// file, and judges no other agent's report, so an agent runs it on its own report while the
    /// others still fill theirs. Exit 0 when the report passes, 1 with its findings when it fails;
    /// `worklist` lists the refusals, each an `Err`.
    Check {
        /// The agent's directory, `<dir>/agent-<n>`.
        agent_dir: std::path::PathBuf,
    },
}

/// Write the work list of a search of the whole record, or check the reports its agents filled, per
/// `design@query@worklist-writes-and-verifies-the-reports`.
///
/// Exit 1 is a finding on a report. Under `Write`, it checks neither the form of a subject nor
/// that a file of the work holds anything: a subject is listed as given, each once, and an empty
/// file of the work counts no word.
///
/// # Errors
///
/// `Err` is a refusal or a failure:
///
/// - under `WorklistMode::Write`, an incomplete model, a directory inside the project or not
///   empty, a seed naming no entry, a file of the work it cannot read, a `since` git cannot
///   resolve to one commit or a failure of git asked what changed since it or for its message, a
///   `seeds_from` that is no plan document or is a harvested slice, or a file of the work or a
///   plan document whose path holds a line break, nothing written, and a write that failed, the files before it left in
///   place;
/// - under `WorklistMode::Verify`, a file of the work list it cannot read or parse: `agents.txt`;
///   `work.txt`, with a line other than `work`, `subject`, `spec` and `since` lines, a subject that
///   is no id or one listed twice, a `spec` line that is not a citation then a path, or a `spec`
///   or `since` line given twice; `shown.md`, cut short, an entry lacking one of its two blocks,
///   or lacking an entry `agents.txt` lists; a report, or a report line it cannot parse; and a removal or a
///   write that failed. Nothing is judged where one of the first three stops it, and none of the
///   outputs, the verdict files, the generated lines, the gaps, the fit lines and the closing
///   sections, is left, unless a removal fails: removing the outputs of a
///   previous run stops at the first that cannot be removed, and after a failed write a file of
///   this run that cannot be removed is left with no report;
/// - under `WorklistMode::Check`, a path with no last component, an agent `agents.txt` does not
///   name, and what `Verify` refuses on reading the three files of the work list, the agent's own
///   report or a line of it; nothing is written in any case.
pub fn worklist(
    manifest: &Manifest,
    mode: &WorklistMode,
    checker: &[&Path],
) -> Result<ExitCode, String> {
    match mode {
        WorklistMode::Write {
            dir,
            bound,
            seeds,
            work,
            subjects,
            since,
            seeds_from,
        } => write(
            manifest,
            &Asked {
                dir,
                bound: *bound,
                named: seeds,
                work,
                subjects,
                since: since.as_deref(),
                seeds_from: seeds_from.as_deref(),
            },
            checker,
        ),
        WorklistMode::Verify { dir } => verify(dir),
        WorklistMode::Check { agent_dir } => check(agent_dir),
    }
}

/// What `WorklistMode::Write` asks, borrowed: one argument of `write`, whose nine would exceed
/// the seven clippy's `too_many_arguments` admits, which the clippy gate refuses.
struct Asked<'a> {
    dir: &'a Path,
    bound: usize,
    named: &'a [String],
    work: &'a [PathBuf],
    subjects: &'a [String],
    since: Option<&'a str>,
    seeds_from: Option<&'a Path>,
}

#[cfg(test)]
mod tests;
