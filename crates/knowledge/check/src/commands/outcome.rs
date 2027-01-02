//! What each command found, wrote and refused, as values that [`super::render`] prints.
//!
//! Nothing has been printed when a command returns one of these. An `Err` means that nothing was
//! done. A failure after a write is part of the outcome, beside what was written. See
//! `design@knowledge-architect@a-typed-command-returns-its-outcome`.

use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::check::{Phase, Report};
use crate::commands::history::finding::Unloadable;
use crate::model::changelog::Refused;
use crate::model::{slashed, CommitId, RenderContext};
use crate::Finding;

/// The judgement of one tree, with what is needed to print it.
#[derive(Debug)]
pub struct Judgement {
    /// The phase, the findings, the counts and the checks of the run.
    pub report: Report,
    /// The files with findings that Git does not track. The walk reads them like any other, so a
    /// note names them. The manifest is never here.
    pub untracked: BTreeSet<PathBuf>,
    /// What the `tree:` line says. `None` for the working tree.
    pub tree: Option<&'static str>,
    /// What the texts of the findings depend on: the project's command and the kind of tree judged.
    pub context: RenderContext,
}

impl Judgement {
    /// Whether the run found anything.
    pub fn failed(&self) -> bool {
        self.report.failed()
    }
}

/// A file that a command changed in the working tree or the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixedFile {
    /// A page that belongs to no handbook any more, removed.
    Retired(PathBuf),
    /// A generated file, written.
    Regenerated(PathBuf),
}

/// How a run of `check` ended.
#[derive(Debug)]
pub enum CheckEnd {
    /// The run judged a tree, which may have stopped at phases 1 to 3.
    Judged(Box<Judgement>),
    /// `--fix` refused, and wrote nothing.
    Refused(FixRefusal),
    /// A write of `--fix` failed, and the final check did not run. [`CheckOutcome::fixed`] holds
    /// what was written before it. The message names the file and the reason.
    WriteFailed(String),
    /// `--fix` wrote files, and the final check could not run.
    NotJudged(String),
}

/// Why `--fix` refused to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixRefusal {
    /// The generated files of the working tree cannot be computed.
    NotGenerated(Refused),
    /// Git could not compare the index with HEAD, for this reason.
    IndexNotCompared(String),
    /// The generated files of the staged tree cannot be computed, for this reason, so nobody can
    /// tell whether the fix would spoil a partial commit.
    StagedNotGenerated(String),
    /// The fix would write files that the staged tree needs with other text, per
    /// `design@check@fix-refuses-to-spoil-a-partial-commit`.
    StagedDiffers {
        /// Those files, relative to the project's root.
        paths: Vec<PathBuf>,
        /// The project's command, for the two repairs.
        command: String,
    },
    /// A generated file has a destination that must not be written.
    Destination(RefusedDestination),
    /// A finding asks for a write or a removal that is not admitted, per `design@check@fix-scope`,
    /// or whose destination is unsafe.
    NotAdmitted {
        /// The file, as the finding names it.
        path: PathBuf,
        /// The whole message. It names a path too, which can be a directory above the file.
        why: String,
    },
}

/// Why a generated file cannot be written where it belongs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusedDestination {
    /// This directory, an absolute path, does not exist.
    NoDirectory(PathBuf),
    /// The file, an absolute path, is a symlink.
    Symlink(PathBuf),
    /// Git ignores the file, a path relative to the project's root.
    Ignored(PathBuf),
    /// Git could not say which files are ignored, for this reason.
    IgnoreUnasked(String),
}

impl RefusedDestination {
    /// The statement and the repair. The caller adds whether anything was written.
    pub(super) fn texts(&self) -> (String, &'static str) {
        match self {
            RefusedDestination::NoDirectory(directory) => (
                format!(
                    "{}: the directory this file is generated into is not there.",
                    directory.display()
                ),
                "create that directory, or give the file a path in a directory the tree holds: by \
                 the configuration of the extension that generates it, or by `[changelog] \
                 assembled` for the assembled changelog",
            ),
            RefusedDestination::Symlink(path) => (
                format!(
                    "{}: this generated file is a symlink, and writing would follow it.",
                    path.display()
                ),
                "remove the symlink, and run again: the run writes a regular file in its place",
            ),
            RefusedDestination::Ignored(path) => (
                format!(
                    "{}: Git ignores this generated file, so no check can read it.",
                    slashed(path)
                ),
                "change the ignore rule so that Git sees the file, stage it if you commit the \
                 generated files, and run again. Git cannot look inside an ignored directory: for \
                 one such as `.claude/`, write `.claude/*` followed by `!.claude/agents/`",
            ),
            RefusedDestination::IgnoreUnasked(why) => {
                (why.clone(), "repair what Git reports, and run again")
            }
        }
    }
}

/// What `check` did, in any of its modes.
#[derive(Debug)]
pub struct CheckOutcome {
    /// What `--fix` changed, in order. Empty in the other modes.
    pub fixed: Vec<FixedFile>,
    /// The judgement, or why there is none.
    pub end: CheckEnd,
}

impl CheckOutcome {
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
            CheckEnd::Refused(_) | CheckEnd::WriteFailed(_) | CheckEnd::NotJudged(_) => None,
        }
    }
}

/// How one commit of a `commits` range was judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommitVerdict {
    /// The run found nothing in its message, nor in the files of the newest commit.
    Passed,
    /// Its message was not judged, since the files of the newest commit could not be read in full.
    NotJudged,
    /// The run found something, for each of these causes: those of its tree first, then its
    /// message, then its citations.
    Failed {
        /// At least one.
        causes: Vec<CommitCause>,
    },
}

/// One reason why a commit of a `commits` range failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommitCause {
    /// Its tree does not load under the running checker, so nothing else was judged, except that
    /// [`CommitCause::CitesLostCommits`] can still be reported beside this. This and the next two
    /// concern the newest commit alone.
    DoesNotLoad(Unloadable),
    /// Its tree stopped before the last phase. Its message was not judged, except that
    /// [`CommitCause::CitesShas`] and [`CommitCause::CitesLostCommits`] can still be reported beside
    /// this.
    Stopped {
        /// The phase that stopped it.
        phase: Phase,
        /// How many findings that phase made.
        findings: usize,
    },
    /// Its tree reached the last phase and has findings.
    TreeFails {
        /// How many.
        findings: usize,
    },
    /// Its message has findings.
    MessageFindings {
        /// How many.
        findings: usize,
    },
    /// Its message was not judged, for the reason of [`CommitVerdict::NotJudged`]. Always beside
    /// another cause.
    MessageNotJudged,
    /// Its message may be right about a citation that does not resolve or a quotation that an
    /// extension refuses: the checker could not read all the files of this commit or of its first
    /// parent, which may hold it. Always beside [`CommitCause::MessageFindings`].
    TreeUnread {
        /// The commit whose files could not all be read.
        commit: CommitId,
        /// Why, as a clause about those files.
        reason: String,
    },
    /// Its message or its tree cites commits of the branch by SHA.
    CitesShas {
        /// How many citations.
        citations: usize,
    },
    /// Its message cites commits by SHA that no branch or tag holds.
    CitesLostCommits {
        /// How many citations.
        citations: usize,
    },
}

impl CommitVerdict {
    pub(crate) fn of(causes: Vec<CommitCause>) -> Self {
        if causes.is_empty() {
            CommitVerdict::Passed
        } else {
            CommitVerdict::Failed { causes }
        }
    }
}

/// Why `commits` did not look for citations of the branch's own commits by SHA. The run goes on, and
/// its output says so, per `design@check@branch-shas-are-refused`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShasUnchecked {
    /// The manifest declares no base, so nothing says which commits belong to the branch.
    NoBase,
    /// This clone has no commit that the declared base names.
    BaseNotFound {
        /// The base as declared.
        base: String,
    },
    /// The clone is shallow, and may lack commits of the branch.
    CutShort {
        /// The base as declared.
        base: String,
    },
    /// The declared base and the newest commit share no history.
    Unrelated {
        /// The base as declared.
        base: String,
    },
}

/// What `commits` judged over a range.
#[derive(Debug)]
pub struct CommitsOutcome {
    /// The range as the caller named it, or `HEAD alone`.
    pub range: String,
    /// Each commit by its short name, oldest first. Empty if the range is.
    pub commits: Vec<(String, CommitVerdict)>,
    /// Every finding, grouped by family across the commits and then in the order of the commits,
    /// per `design@check@findings-ordered-where-collected`.
    pub findings: Vec<Finding>,
    /// Why nothing was searched for SHAs of the branch. `None` if the search ran, if the range is
    /// empty, and if the manifest of the newest commit could not be read or is refused. The run
    /// fails in that last case.
    pub shas_unchecked: Option<ShasUnchecked>,
    /// What the texts of the findings depend on: the project's command and the kind of tree judged.
    pub context: RenderContext,
}

impl CommitsOutcome {
    /// Whether any commit failed.
    pub fn failed(&self) -> bool {
        !self.findings.is_empty()
    }
}

/// What `generate` did with one generated file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexState {
    /// Removed, since it belongs to no handbook page any more.
    Retired,
    /// Left alone, since it was up to date.
    Current,
    /// Written into the working tree.
    Rewritten,
    /// Written into Git's index.
    Staged,
}

/// What `generate` did, in either mode.
#[derive(Debug)]
pub struct IndexOutcome {
    /// Each file that the run reached, with what it did. The list is incomplete if a write failed.
    pub files: Vec<(PathBuf, IndexState)>,
    /// With `--staged`, the working copies that are out of date for the working tree. The run
    /// leaves them as they are.
    pub out_of_date: Vec<PathBuf>,
    /// As [`Report::long_instructions`], for the AGENTS.md it generated.
    pub long_instructions: Option<usize>,
    /// The project's command, for the note about those copies.
    pub command: String,
    /// Why the writing stopped, with the path or Git's reason. This can be the first write. Ask
    /// [`IndexOutcome::wrote`] whether anything was changed.
    pub failure: Option<String>,
}

impl IndexOutcome {
    /// Whether the run changed any file.
    pub fn wrote(&self) -> bool {
        self.files
            .iter()
            .any(|(_, state)| *state != IndexState::Current)
    }
}

/// What the `model` command shows.
#[derive(Debug)]
pub struct ModelDump {
    /// The observations, one on each line.
    pub dump: String,
    /// The number of documents the walk read.
    pub documents: usize,
}

impl ModelDump {
    /// The number of observations.
    pub fn observations(&self) -> usize {
        self.dump.lines().count()
    }
}

/// What any of the commands did, for [`super::render`].
#[derive(Debug)]
pub enum Outcome {
    /// What `check` did.
    Check(CheckOutcome),
    /// What `commits` judged.
    Commits(CommitsOutcome),
    /// What `generate` did.
    Index(IndexOutcome),
    /// What `model` shows.
    Model(ModelDump),
    /// What became of the old listings of registers.
    Registers(super::RegisterMigration),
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

impl From<ModelDump> for Outcome {
    fn from(outcome: ModelDump) -> Self {
        Outcome::Model(outcome)
    }
}
