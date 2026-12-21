//! The findings of the family `commits`: one variant per kind, its bricks as fields, and the texts
//! each renders, per `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! Internal, as the text a variant renders is: a consumer reads a finding through
//! [`Finding`](crate::Finding)'s methods, and an extension builds only its `Custom`.

use std::path::PathBuf;

use crate::model::{escaped, slashed, CommitId, Judged, RenderContext, MANIFEST_NAME};

/// A finding of the family `commits`, one variant per kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CommitsFinding {
    /// The commit's tree does not load under the tip checker.
    TreeDoesNotLoad {
        /// Why, which chooses the repair.
        cause: Unloadable,
    },
    /// git refused to say whether the paths the commit's message names are ignored.
    IgnoreRefused {
        /// git's reason.
        reason: String,
    },
    /// A word of the commit's message, or of a document of its tree, cites a commit of the branch,
    /// `merge-base(<base>, HEAD)..HEAD`, by its SHA.
    BranchShaCited {
        /// The word as written.
        word: String,
        /// The commit of the branch it is a prefix of.
        commit: CommitId,
        /// The base of the branch, as `--base` or `[project] base` names it.
        base: String,
    },
}

impl CommitsFinding {
    /// What is wrong, and what to do about it, as the run that judged `context`'s tree prints
    /// them.
    pub fn texts(&self, context: &RenderContext) -> (String, String) {
        match self {
            CommitsFinding::TreeDoesNotLoad { cause } => (
                format!(
                    "this commit's tree does not load under the tip checker: {}",
                    cause.why()
                ),
                cause.repair(context.judged).to_string(),
            ),
            CommitsFinding::IgnoreRefused { reason } => (
                format!(
                    "git refused to say whether the paths this commit's message names are \
                     ignored, so its message was judged with no ignore answer: {reason}"
                ),
                IGNORE_REPAIR.to_string(),
            ),
            CommitsFinding::BranchShaCited { word, commit, base } => (
                format!(
                    "`{word}` cites commit {}, a commit of the branch over {base}, by its SHA; a \
                     rebase merge gives that commit a new SHA, and the citation then names nothing",
                    commit.short()
                ),
                // A stale remote-tracking base counts commits already merged as the branch's,
                // so the repair names that cause, per `design@check@branch-shas-are-refused`.
                format!(
                    "name that commit by its subject; where it is already on the branch {base} \
                     names, {base} is stale: fetch it and run again; where the word cites a commit \
                     outside the branch whose first digits are the same, write enough of its \
                     digits that no commit of the branch starts with them"
                ),
            ),
        }
    }
}

/// Why a snapshot, a commit's tree or the one git's index would commit, could not be assembled at
/// all; its statement and its repair are [`Unloadable::why`] and [`Unloadable::repair`].
///
/// Distinct from a tree that assembled and failed its checks: the first is reported as
/// `its tree does not load`, which is what a commit whose manifest the tip checker refuses
/// produces, and the second names its finding count. **The repair is chosen by the cause**, since
/// the causes need different ones, per `design@check@finding-names-the-repair`: a manifest the index
/// lacks is staged, one a commit lacks is a history edit, and a git read that fails is repaired as
/// git's reason says.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Unloadable {
    /// A read of git failed: what was read, and git's reason.
    Git {
        /// What was read.
        read: GitRead,
        /// git's reason.
        reason: String,
    },
    /// The index holds unmerged paths, each as git listed it.
    Unmerged {
        /// The paths.
        paths: Vec<PathBuf>,
    },
    /// The snapshot holds the manifest as a link, which is read as no document: the file is there
    /// on disk, so staging it is no repair.
    ManifestLinked {
        /// The kind of link.
        link: Link,
    },
    /// The snapshot holds no entry at the manifest's path, or only an intent-to-add one.
    ManifestAbsent,
    /// The manifest is there and the tip checker refuses it.
    ManifestRefused {
        /// The parser's reason.
        reason: String,
    },
    /// git refused the ignore batch of the snapshot's documents.
    IgnoreUnasked {
        /// git's reason.
        reason: String,
    },
    /// An extension cannot prepare over the snapshot.
    ExtensionUnprepared {
        /// The extension's reason.
        reason: String,
    },
}

/// What a read of git that failed was reading, in [`Unloadable::Git`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GitRead {
    /// The unmerged paths of the index.
    UnmergedPaths,
    /// The listing of the tree.
    Listing,
    /// The manifest's blob.
    Manifest,
    /// The blobs the walk reads.
    Blobs,
    /// The blobs of the generated files.
    GeneratedFiles,
    /// Whether the ignore rules cover the machine-local instruction file.
    LocalDocumentIgnored,
    /// Whether the anchored worktree rule is present and effective.
    WorktreesIgnored,
    /// The files git both tracks and ignores.
    TrackedAndIgnored,
}

/// The kind of link a snapshot holds the manifest as, in [`Unloadable::ManifestLinked`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Link {
    /// A symbolic link.
    Symbolic,
    /// A gitlink, a submodule.
    Submodule,
}

/// The repair of a git read that fails: git's reason names what failed, a missing object, a
/// lock, a corrupt index or a git too old, and nothing in the project is the cause.
const GIT_REPAIR: &str = "repair what git's reason names, and run again";

impl Unloadable {
    /// A read of git that failed, with git's reason.
    pub(super) fn git(read: GitRead, reason: impl std::fmt::Display) -> Self {
        Unloadable::Git {
            read,
            reason: reason.to_string(),
        }
    }

    /// What stands in the way.
    pub fn why(&self) -> String {
        match self {
            Unloadable::Git { read, reason } => {
                let what = match read {
                    GitRead::UnmergedPaths => "its unmerged paths could not be listed".to_string(),
                    GitRead::Listing => "its tree could not be listed".to_string(),
                    GitRead::Manifest => format!("its {MANIFEST_NAME} could not be read"),
                    GitRead::Blobs => "its blobs could not be read".to_string(),
                    GitRead::GeneratedFiles => "its generated files could not be read".to_string(),
                    GitRead::WorktreesIgnored => {
                        "the worktree ignore rule could not be checked".to_string()
                    }
                    GitRead::LocalDocumentIgnored => "whether its ignore rules cover the local \
                                                      instruction file could not be asked"
                        .to_string(),
                    GitRead::TrackedAndIgnored => {
                        "its tracked and ignored files could not be listed".to_string()
                    }
                };
                format!("{what}: {reason}")
            }
            Unloadable::Unmerged { paths } => {
                let names: Vec<String> = paths.iter().map(|p| escaped(&slashed(p))).collect();
                format!("the index holds unmerged paths: {}", names.join(", "))
            }
            Unloadable::ManifestLinked { link } => {
                let what = match link {
                    Link::Submodule => "a submodule",
                    Link::Symbolic => "a symbolic link",
                };
                format!("its tree holds {MANIFEST_NAME} as {what}")
            }
            Unloadable::ManifestAbsent => format!("its tree holds no {MANIFEST_NAME}"),
            Unloadable::ManifestRefused { reason } => {
                format!("its {MANIFEST_NAME} does not parse: {reason}")
            }
            Unloadable::IgnoreUnasked { reason } => {
                format!("its ignore rules could not be asked: {reason}")
            }
            Unloadable::ExtensionUnprepared { reason } => reason.clone(),
        }
    }

    /// The repair, for a snapshot of the tree `judged`.
    ///
    /// The manifest's of the index is staged, replaced by the file itself, or corrected. A
    /// commit's is a history edit, per `design@check@every-commit-judged-by-the-tip-checker`,
    /// unless the range reaches back before the commit that gave the manifest its present form,
    /// where the range is what is wrong. No working tree is assembled from git objects, so the
    /// working tree takes the index's repair, which it never prints.
    pub fn repair(&self, judged: Judged) -> &'static str {
        let commit = judged == Judged::Commit;
        match self {
            Unloadable::Git { .. } => GIT_REPAIR,
            Unloadable::Unmerged { .. } => {
                "resolve each conflict and stage the result, or abort the merge or the rebase \
                 that left them"
            }
            Unloadable::ManifestAbsent if commit => {
                "where the range reaches back before the commit that adds the manifest, start it \
                 after that commit; otherwise put the manifest in the branch's first commit, or \
                 squash the branch"
            }
            Unloadable::ManifestAbsent => "stage knowledge-architect.toml",
            Unloadable::ManifestLinked { .. } if commit => {
                "where the range reaches back before the commit that replaces the link with the \
                 manifest file itself, start it after that commit; otherwise put that replacement in \
                 the branch's first commit, or squash the branch"
            }
            Unloadable::ManifestLinked { .. } => {
                "replace the link with the manifest file itself, and stage it"
            }
            Unloadable::ManifestRefused { .. } if commit => {
                "where the range reaches back before the commit that gives the manifest a form the \
                 tip checker reads, start it after that commit; otherwise put that change in the \
                 branch's first commit, or squash the branch"
            }
            Unloadable::ManifestRefused { .. } => {
                "correct knowledge-architect.toml as the reason says, and stage it"
            }
            Unloadable::IgnoreUnasked { .. } => IGNORE_REPAIR,
            Unloadable::ExtensionUnprepared { .. } => crate::commands::EXTENSION_REPAIR,
        }
    }
}

/// The repair of an ignore batch git refuses, for a span of a document or of a message alike.
///
/// git reads each question as a pathspec against the working tree, and refuses the whole batch
/// over one path that goes through a symbolic link or into a submodule of the working tree, or
/// that opens with pathspec magic, per
/// `issue@model@a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads`. Two cases need
/// different repairs. Where no tree the span is judged in holds the path, or the span opens with
/// magic, the span is wrong in its own tree and is reworded. Where a tree the span is judged in
/// holds the path, the span is correct: the working tree holds a symbolic link or a submodule in
/// its place, as a later commit of the branch or an uncommitted change can leave it, and git has
/// no form that asks a commit's tree. A reword of a correct span would work around the checker's
/// limit, so it is not named; the refusal still fails the run, per
/// `design@git@failed-git-is-an-error`, since a span nobody judged does not pass. Any other
/// refusal is git's own, and its reason names it.
const IGNORE_REPAIR: &str = "where a tree the span is judged in holds the path git's reason \
     names, the span is correct, and git, which answers about the working tree alone, refuses it \
     because the working tree holds a symbolic link or a submodule in its place: run again from a \
     working tree that holds that path as that tree does, and where the branch's tip must hold the \
     link, report the case to the checker's maintainers, since nothing in the span is wrong; where \
     no tree the span is judged in holds that path, or git's reason names a pathspec magic, reword \
     the span so that git reads it as the path it is; otherwise repair what git's reason names, \
     and run again";
