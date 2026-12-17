//! What each of the checker's commands returns: what it found, what it wrote and what it refused,
//! as values, which [`super::render`] prints once and turns into the run's exit code.
//!
//! A command that returns one of these has printed nothing, so a test or a frontend that is no
//! command line reads what the run did from the value, per
//! `principle@integrated-test-through-public-api`. An `Err` of a command stays a could-not-run
//! with nothing done, which the binary prints before it exits 2; a failure after the command has
//! done something is part of its outcome, since what was done is part of what it reports.

use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::check::{Phase, Report};
use crate::commands::history::finding::Unloadable;
use crate::model::RenderContext;
use crate::Finding;

/// One run's judgement of a tree: the report, and what printing it needs beside it.
#[derive(Debug)]
pub struct Judgement {
    /// The phase, the findings, the counts and the checks of the run.
    pub report: Report,
    /// The files of the report's findings that git does not track, the manifest left out: the
    /// walk reads such a file like a committed one, so a note names them.
    pub untracked: BTreeSet<PathBuf>,
    /// The tree judged, where it is not the working tree, as the `tree:` line names it.
    pub tree: Option<&'static str>,
    /// What the findings' texts are rendered against: the project's declared command and the
    /// tree judged.
    pub context: RenderContext,
}

impl Judgement {
    /// Whether the run found anything, as its exit code says.
    pub fn failed(&self) -> bool {
        self.report.failed()
    }
}

/// A file `check --fix` wrote or removed, in the order it did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixedFile {
    /// A file of the installed set, written with the shipped bytes.
    Installed(PathBuf),
    /// A file of the installer's namespace that the shipped set no longer holds, removed.
    RemovedInstalled(PathBuf),
    /// A generated file, written with what the tree needs.
    Regenerated(PathBuf),
}

/// How a run of `check` ended.
#[derive(Debug)]
pub enum CheckEnd {
    /// The run judged a tree, which may have stopped at phases 1 to 3.
    Judged(Box<Judgement>),
    /// `--fix` refused before it reached the final check: the message names the cause and its
    /// repair.
    Refused(String),
    /// `--fix` wrote what it fixed, and the final check could not run.
    NotJudged(String),
}

/// What `check` did, in all three of its modes: the files `--fix` wrote, in order, and how the run
/// ended.
#[derive(Debug)]
pub struct CheckOutcome {
    /// Each file `--fix` wrote or removed; empty under the other modes.
    pub fixed: Vec<FixedFile>,
    /// The judgement, or why there is none.
    pub end: CheckEnd,
}

impl CheckOutcome {
    /// The outcome of a run that wrote nothing and judged a tree.
    pub(crate) fn judged(judgement: Judgement) -> Self {
        CheckOutcome {
            fixed: Vec::new(),
            end: CheckEnd::Judged(Box::new(judgement)),
        }
    }

    /// The judgement, where the run reached one.
    pub fn judgement(&self) -> Option<&Judgement> {
        match &self.end {
            CheckEnd::Judged(judgement) => Some(judgement),
            CheckEnd::Refused(_) | CheckEnd::NotJudged(_) => None,
        }
    }
}

/// How one commit of a `commits` range was judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommitVerdict {
    /// Nothing of the run's findings belongs to it: its tree, its message and its citations
    /// all passed.
    Passed,
    /// At least one finding of the run belongs to it, for each of its causes, in the order the
    /// commit was judged: its tree, then its message, then its citations.
    Failed {
        /// Every cause, at least one.
        causes: Vec<CommitCause>,
    },
}

/// Why a commit of a `commits` range failed: one source of findings it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommitCause {
    /// Its tree does not load under the tip checker, so nothing else of it was judged.
    DoesNotLoad(Unloadable),
    /// Its tree stopped before the last phase with this many findings, so its message was
    /// judged against nothing.
    Stopped {
        /// The phase that found something.
        phase: Phase,
        /// How many findings that phase made.
        findings: usize,
    },
    /// Its tree reached the last phase and carries this many findings.
    TreeFails {
        /// How many.
        findings: usize,
    },
    /// git refused to say whether the paths its message names are ignored.
    IgnoreRefused,
    /// Its message carries this many findings.
    MessageFindings {
        /// How many.
        findings: usize,
    },
    /// Its message or its tree cites a commit of the branch by SHA this many times.
    CitesShas {
        /// How many citations.
        citations: usize,
    },
}

impl CommitVerdict {
    /// Passed when nothing failed, and failed with every cause otherwise.
    pub(crate) fn of(causes: Vec<CommitCause>) -> Self {
        if causes.is_empty() {
            CommitVerdict::Passed
        } else {
            CommitVerdict::Failed { causes }
        }
    }
}

/// What `commits` judged over a range.
#[derive(Debug)]
pub struct CommitsOutcome {
    /// The range as the caller named it.
    pub range: String,
    /// Each commit of the range, oldest first, by its abbreviated name, with its verdict. Empty
    /// where no commit is in the range.
    pub commits: Vec<(String, CommitVerdict)>,
    /// Each generated file more than one commit fails on, with the number of those commits.
    pub shared_generated: Vec<(PathBuf, usize)>,
    /// Every finding of every commit, by family, in the order a run calls them, each extension's
    /// in registration order; inside a family, a finding with no source first, then by commit,
    /// oldest first, and inside one commit its message's before its files', files by path, then
    /// by line, per `design@knowledge-architect@findings-ordered-where-collected`.
    pub findings: Vec<Finding>,
    /// What the findings' texts are rendered against: the project's declared command and one
    /// commit's tree.
    pub context: RenderContext,
}

impl CommitsOutcome {
    /// Whether any commit failed, as the exit code says.
    pub fn failed(&self) -> bool {
        !self.findings.is_empty()
    }
}

/// What `index` did with one generated file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexState {
    /// The file already held what the tree needs, and was not written.
    Current,
    /// The file was written into the working tree.
    Rewritten,
    /// The file was written into git's index.
    Staged,
}

/// What `index` did, in either mode.
#[derive(Debug)]
pub struct IndexOutcome {
    /// Each generated file, in the order the run reached it, with what it did.
    pub files: Vec<(PathBuf, IndexState)>,
    /// Under `--staged`, each working copy of a generated file out of date for the working tree,
    /// which the run does not write.
    pub out_of_date: Vec<PathBuf>,
    /// The project's declared command, which the note on an out-of-date copy names.
    pub command: String,
    /// A write that failed after the run had started writing: the message, naming the path and
    /// git's or the system's reason.
    pub failure: Option<String>,
}

impl IndexOutcome {
    /// Whether the run wrote any file.
    pub fn wrote(&self) -> bool {
        self.files
            .iter()
            .any(|(_, state)| *state != IndexState::Current)
    }
}

/// What `install-agent-skills` did.
#[derive(Debug, PartialEq, Eq)]
pub enum InstallOutcome {
    /// The project disables Claude Code, and nothing was installed.
    NoHarness,
    /// The installed set is the shipped one afterwards, unless `failure` holds a write or a
    /// deletion that failed.
    Installed {
        /// Each file written, sorted by path.
        written: Vec<PathBuf>,
        /// Each file of the installer's namespace removed, sorted by path.
        deleted: Vec<PathBuf>,
        /// Whether the root CLAUDE.md, read as text, does not import the primer on its first line,
        /// which the install says and does not write.
        primer_not_imported: bool,
        /// A write or a deletion that failed after another one was made: the message, naming the
        /// path, or the directory of the skills for the removal of an empty directory, and the
        /// system's reason. What was written and deleted before it is listed above.
        failure: Option<String>,
    },
}

/// What `model` dumped.
#[derive(Debug)]
pub struct ModelDump {
    /// The canonical dump, one observation per line.
    pub dump: String,
    /// The number of documents the walk read.
    pub documents: usize,
}

impl ModelDump {
    /// The number of observations, one per line of the dump.
    pub fn observations(&self) -> usize {
        self.dump.lines().count()
    }
}

/// Any of the checker's outcomes, which [`super::render`] prints.
#[derive(Debug)]
pub enum Outcome {
    /// What `check` did.
    Check(CheckOutcome),
    /// What `commits` judged.
    Commits(CommitsOutcome),
    /// What `index` did.
    Index(IndexOutcome),
    /// What `install-agent-skills` did.
    Install(InstallOutcome),
    /// What `model` dumped.
    Model(ModelDump),
}

impl From<CheckOutcome> for Outcome {
    fn from(outcome: CheckOutcome) -> Self {
        Outcome::Check(outcome)
    }
}

impl From<CommitsOutcome> for Outcome {
    fn from(outcome: CommitsOutcome) -> Self {
        Outcome::Commits(outcome)
    }
}

impl From<IndexOutcome> for Outcome {
    fn from(outcome: IndexOutcome) -> Self {
        Outcome::Index(outcome)
    }
}

impl From<InstallOutcome> for Outcome {
    fn from(outcome: InstallOutcome) -> Self {
        Outcome::Install(outcome)
    }
}

impl From<ModelDump> for Outcome {
    fn from(outcome: ModelDump) -> Self {
        Outcome::Model(outcome)
    }
}
