//! `worklist`: the work list of a record search, the selection of the record computed from the
//! search's seeds, written as one directory per agent; the title listing the seed review reads
//! before it; the left-out list of a search; and the check of the reports the agents fill.
//!
//! Titles require a complete working tree. Checking a report reads the saved
//! assignment from --out without running any phase against today's checkout.
//!
//! The selection is `path@query@src/selection.rs`'s, the clusters and the packing are
//! `path@query@src/graph.rs`'s; this module writes them out and reads them back. The files, by their names and their lines,
//! are read by the searcher, the session that runs the search and `--verify`, and are
//! internal, per `design@knowledge-architect@printed-output-internal-unless-named`.
//!
//! The reports module preserves every checked row for programmatic use.
//! `write` is the `--out` writer, `judge` the `--verify` and `--check` judge, `format` what
//! both read, `inputs` the refusals of the paths a writing mode is given, and `scope` the seeds and
//! the selection they give, which `--out` and `--titles` share; `titles`
//! writes the title listing, and `left_out` reads the snapshot back. The writer and the judge change
//! apart, and the file that held both was past one read, its code alone; the formats are in a
//! module of their own because both halves read them, so a change of a format edits one file.

mod format;
mod inputs;
mod judge;
mod left_out;
mod reports;
mod scope;
pub use reports::{CheckedSearch, CheckedVerdict, SearchSnapshot};
mod titles;
mod write;

use self::judge::{check, verify};
use self::left_out::left_out;
use self::scope::ScopeAsked;
use self::titles::titles;
use self::write::write;
use crate::Manifest;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// What `worklist` does. One value, so that two modes cannot be asked together, and no mode can be
/// given an argument it takes none of: a check and the left-out list take no seed, no file of the
/// work, no subject, no `since` and no `seeds_from`, and the title listing no file of the work, no
/// subject, no pull-in and no `since`.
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
        /// The references the work names, each with or without its backticks and the whitespace
        /// around it: each seed is selected with every entry that cites it and every entry it
        /// cites, one hop, but a goal, principle or assumption, which a hop never selects, and the
        /// standing entries those attach; a goal, principle or assumption seed is selected alone. A seed
        /// that names no entry of the record refuses the run.
        seeds: Vec<String>,
        /// The entries the seed review pulled in, each selected alone, with no hop from it and no
        /// entry attached through it; a principle or assumption pulled in is graded by a foundations agent.
        /// A pull-in that names no entry of the record refuses the run.
        pull_ins: Vec<String>,
        /// The files the work will change or create, a relative path read from the working
        /// directory: each touches the deepest Component that holds it and every Component
        /// enclosing that one, the root included, which decide the principles and assumptions in scope and the
        /// declared registers whose `search-whole-for` rule selects them whole. A path outside the
        /// project, or holding a line break, refuses the run.
        planned: Vec<PathBuf>,
        /// The Components the work touches, by name, given at an intake, which plans no file: each
        /// touches that Component alone. A name that is no Component refuses the run.
        components: Vec<String>,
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
    /// Write the title listing the seed review reads into `dir`, a new or empty directory outside
    /// the project: `titles.md`, every entry of the record but the goals, each by its title, under
    /// the planned files and the Components they touch. It numbers the seeds; it lists the entries
    /// that `Write`, given the same seeds, planned files and Components, selects, each with the
    /// numbers of the seeds that select it; and it lists every other entry, an issue with its
    /// trigger, from a `### Trigger` subsection, and its re-entry point, from a `### Re-entry` or
    /// `### Re-entry point` subsection, or else from the first paragraph that opens with
    /// `Re-entry point:` or `The re-entry point:`, bold or not, in any case, the label dropped, or the
    /// paragraph after it where the label stands alone, or else from the first paragraph that names
    /// a re-entry point, in any case, and a tripwire with its firing clause, the text after
    /// `**Fires when:**` up to the entry's next bold label; both lists by search unit. A goal is
    /// listed as a seed alone. A planned file that is the project's root is listed as `.`.
    Titles {
        /// Where the listing goes.
        dir: std::path::PathBuf,
        /// The references the work names, as `Write` takes them, with the same refusal.
        seeds: Vec<String>,
        /// The files the work will change or create, as `Write` takes them.
        planned: Vec<PathBuf>,
        /// The Components named at an intake, as `Write` takes them.
        components: Vec<String>,
        /// The plan document of a design audit, whose section "What is already decided" adds to
        /// the seeds, as `Write` takes it, with the same refusals; the listing holds no other
        /// mark of the audit.
        seeds_from: Option<PathBuf>,
    },
    /// Print the left-out list of the search whose work list is in `dir`, a directory `Write`
    /// wrote: every entry of the record its snapshot holds that no agent of the search graded, one
    /// reference per line, in the snapshot's order, then the count. It reads the snapshot alone,
    /// and writes nothing. A pull-in was graded, whatever its verdict, so it is never left out. A
    /// snapshot that opens with no account of the search, which an earlier `Write` wrote, is
    /// refused, since its selection is unknown.
    LeftOut {
        /// The directory the work list was written into.
        dir: std::path::PathBuf,
    },
    /// Check the reports the agents filled in `dir`, a directory `Write` wrote, against its
    /// `agents.txt`, `work.txt` and `shown.md`. It first removes every `verdicts-*.md`, the
    /// `generated-lines.md`, the `gaps.md`, the `fit-lines.md` and the `closing-sections.md` of
    /// `dir`; when every report passes, it writes `verdicts-<subject>.md` for each subject
    /// `work.txt` lists, and `generated-lines.md`, or, where `work.txt` names a plan document,
    /// which `Write` writes for `seeds_from`, `gaps.md` and `fit-lines.md`; and, in both cases,
    /// `closing-sections.md`. A line of the generated lines or of the fit lines names a seed of the
    /// search `` - `<reference>` (seed): ``, and a pull-in that is no seed
    /// `` - `<reference>` (pull-in): ``, as the snapshot lists them.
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

/// Write the work list of a record search over the selection its seeds give, or the title listing
/// its seed review reads, print the left-out list of a search, or check the reports its agents
/// filled, per `design@query@worklist-writes-and-verifies-the-reports`.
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
///   empty, a seed or a pull-in naming no entry, a Component named that is none, a planned file
///   outside the project or whose path holds a line break, a file of the work it cannot read, a `since` git cannot
///   resolve to one commit or a failure of git asked what changed since it or for its message, a
///   `seeds_from` that is no plan document or is a harvested slice, or a file of the work or a
///   plan document whose path holds a line break, nothing written, and a write that failed, the files before it left in
///   place;
/// - under `WorklistMode::Titles`, an incomplete model, a directory inside the project or not
///   empty, a seed naming no entry, a Component named that is none, a planned file outside the
///   project or whose path holds a line break, and a `seeds_from` that is no plan document, is a
///   harvested slice or has a path holding a line break, nothing written; and a write that failed;
/// - under `WorklistMode::LeftOut`, a snapshot it cannot read, whose account of the search or
///   whose entries it cannot parse, or that opens with no account;
/// - under `WorklistMode::Verify`, a file of the work list it cannot read or parse: `agents.txt`;
///   `work.txt`, with a line other than `work`, `subject`, `spec` and `since` lines, a subject that
///   is no id or one listed twice, a `spec` line that is not a citation then a path, or a `spec`
///   or `since` line given twice; `shown.md`, cut short, an entry lacking one of its two blocks,
///   a line of its account of the search of another shape than `--out` writes, no account before
///   its first entry, or lacking an entry `agents.txt` lists; a report, or a report line it cannot parse; and a removal or a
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
            pull_ins,
            planned,
            components,
            work,
            subjects,
            since,
            seeds_from,
        } => write(
            manifest,
            dir,
            &SearchRequest {
                bound: *bound,
                seeds,
                pull_ins,
                planned,
                components,
                work,
                subjects,
                since: since.as_deref(),
                seeds_from: seeds_from.as_deref(),
            },
            checker,
        ),
        WorklistMode::Titles {
            dir,
            seeds,
            planned,
            components,
            seeds_from,
        } => titles(
            manifest,
            dir,
            &ScopeAsked {
                seeds,
                pull_ins: &[],
                planned,
                components,
                seeds_from: seeds_from.as_deref(),
            },
            checker,
        ),
        WorklistMode::LeftOut { dir } => left_out(dir),
        WorklistMode::Verify { dir } => verify(dir),
        WorklistMode::Check { agent_dir } => check(agent_dir),
    }
}

/// Inputs to selection and partitioning, independent of any output directory.
#[derive(Clone, Debug)]
pub struct SearchRequest<'a> {
    /// Word bound per assignment, including the files of the work.
    pub bound: usize,
    /// Explicit seeds, expanded by the same rules as the worklist command.
    pub seeds: &'a [String],
    /// Additional entries to read without their neighbours.
    pub pull_ins: &'a [String],
    /// Files to change or create.
    pub planned: &'a [PathBuf],
    /// Additional affected components.
    pub components: &'a [String],
    /// Original work and discussion evidence.
    pub work: &'a [PathBuf],
    /// Validated subject ids.
    pub subjects: &'a [String],
    /// Mark entries changed since this revision.
    pub since: Option<&'a str>,
    /// Plan document supplying audit seeds.
    pub seeds_from: Option<&'a Path>,
}

/// Materials from one selection, before writes or worker calls.
#[derive(Debug)]
pub struct PreparedSearch {
    /// Title listing against the exact selection being considered.
    pub titles: String,
    /// Text used to compute the word bound, with original absolute paths.
    pub work: Vec<(PathBuf, String)>,
    /// Original assignment, work and snapshot texts, entries and report templates.
    pub files: Vec<(PathBuf, String)>,
    /// Scope, loads and notices in command order.
    pub summary: Vec<String>,
    /// Number of assigned partitions.
    pub agents: usize,
}

impl SearchRequest<'_> {
    /// Prepare a configured project without printing or writing any files.
    ///
    /// # Errors
    ///
    /// Incomplete model, invalid inputs or missing source.
    pub fn prepare(
        &self,
        manifest: &Manifest,
        checker: &[&Path],
    ) -> Result<PreparedSearch, String> {
        let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
        crate::model::foundation::complete_working_tree(manifest, &model)?;
        let root = manifest.root().canonicalize().map_err(|e| e.to_string())?;
        write::assemble(manifest, &root, &model, self)
    }
}

#[cfg(test)]
mod foundations_tests;
#[cfg(test)]
mod tests;
