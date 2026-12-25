//! What `commits` reports by itself, and why a tree read from Git could not be loaded. See
//! `design@knowledge-architect@a-finding-is-an-enum-of-kinds`.
//!
//! These types are internal. A consumer reads a finding through the methods of
//! [`Finding`](crate::Finding), and an extension builds only `Custom`.

use std::path::PathBuf;

use crate::model::{escaped, slashed, CommitId, Judged, RenderContext, MANIFEST_NAME};

/// A finding of the family `commits`, one variant per kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CommitsFinding {
    /// The commit's tree does not load under the running checker.
    TreeDoesNotLoad {
        /// Why. The repair depends on it.
        cause: Unloadable,
    },
    /// Git refused to say whether the paths that the commit's message names are ignored.
    IgnoreRefused {
        /// Git's reason.
        reason: String,
    },
    /// A word of the commit's message, or of a document of its tree, cites a commit of the branch
    /// by its SHA.
    BranchShaCited {
        /// The word as written.
        word: String,
        /// The commit of the branch that the word begins.
        commit: CommitId,
        /// The base of the branch, from `--base` or `[project] base`.
        base: String,
    },
}

impl CommitsFinding {
    /// The statement and the repair, worded for the tree that `context` names.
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
                // With a base that is out of date, merged commits still count as the branch's. So
                // the repair mentions fetching, per `design@check@branch-shas-are-refused`.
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

/// Why a tree read from Git, a commit's or the one the index would commit, could not be loaded at
/// all.
///
/// A tree that loads and then fails its checks is something else, and has findings of its own. Use
/// a variant for each cause that needs a different repair, per
/// `design@check@finding-names-the-repair`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Unloadable {
    /// Git failed to read something.
    Git {
        /// What was read.
        read: GitRead,
        /// Git's reason.
        reason: String,
    },
    /// The index holds unmerged paths.
    Unmerged {
        /// The paths.
        paths: Vec<PathBuf>,
    },
    /// The tree holds the manifest as a link. This is no [`Unloadable::ManifestAbsent`], since the
    /// reader sees the file on disk, and staging it would not help.
    ManifestLinked {
        /// The kind of link.
        link: Link,
    },
    /// The tree holds no manifest, or the index only announces one with `git add -N`.
    ManifestAbsent,
    /// The running checker refuses the manifest.
    ManifestRefused {
        /// The parser's reason.
        reason: String,
    },
    /// Git refused to say which paths named in the documents are ignored.
    IgnoreUnasked {
        /// Git's reason.
        reason: String,
    },
    /// An extension cannot prepare over the tree.
    ExtensionUnprepared {
        /// The extension's reason.
        reason: String,
    },
}

/// What Git failed to read, in [`Unloadable::Git`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GitRead {
    /// The unmerged paths of the index.
    UnmergedPaths,
    /// The listing of the tree.
    Listing,
    /// The manifest's blob.
    Manifest,
    /// The contents of the files the walk reads.
    Blobs,
    /// The contents of the generated files.
    GeneratedFiles,
    /// Whether the ignore rules cover the private instruction file.
    LocalDocumentIgnored,
    /// Whether the ignore rule for worktrees is there and takes effect.
    WorktreesIgnored,
    /// The files Git both tracks and ignores.
    TrackedAndIgnored,
}

/// The kind of link, in [`Unloadable::ManifestLinked`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Link {
    /// A symbolic link.
    Symbolic,
    /// A gitlink, which is how Git records a submodule.
    Submodule,
}

/// A missing object, a lock, a corrupt index or an old Git. Nothing in the project is the cause.
const GIT_REPAIR: &str = "repair what git's reason names, and run again";

impl Unloadable {
    pub(super) fn git(read: GitRead, reason: impl std::fmt::Display) -> Self {
        Unloadable::Git {
            read,
            reason: reason.to_string(),
        }
    }

    /// What went wrong, as a clause about the tree.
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

    /// What to do, for the kind of tree in `judged`.
    ///
    /// The index is repaired by staging. A commit needs its history edited, unless the range starts
    /// before the manifest had its present form, and then the range is wrong. See
    /// `design@check@every-commit-judged-by-the-tip-checker`. A working tree never fails this way.
    /// For one, the answer would be that of the index.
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

/// The repair when Git refuses to say what is ignored, for the paths of a document or of a message.
///
/// Do not shorten this to advice about rewording. Git answers about the working tree alone. A path
/// can be right in the judged commit while the working tree holds a link or a submodule in its
/// place, and then nothing in the text is wrong. See
/// `issue@model@a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads`. The refusal still fails
/// the run, since nobody judged the path, per `design@git@failed-git-is-an-error`.
const IGNORE_REPAIR: &str = "where a tree the span is judged in holds the path git's reason \
     names, the span is correct, and git, which answers about the working tree alone, refuses it \
     because the working tree holds a symbolic link or a submodule in its place: run again from a \
     working tree that holds that path as that tree does, and where the branch's tip must hold the \
     link, report the case to the checker's maintainers, since nothing in the span is wrong; where \
     no tree the span is judged in holds that path, or git's reason names a pathspec magic, reword \
     the span so that git reads it as the path it is; otherwise repair what git's reason names, \
     and run again";
