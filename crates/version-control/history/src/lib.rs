//! The commands that rewrite a branch's git history and answer queries over it, as a library: the
//! logic of the command `klarch history`, behind a typed API with no argument parser in it.
//!
//! Internal: knowledge-architect's own crates use this library, and it is not intended for use
//! outside knowledge-architect. Its API, except an item a crate in the consumer interface
//! re-exports, may change in any release, with no entry in its changelog, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! - [`Command::ListLargePaths`] lists the blobs the range adds at or above a size, each with every
//!   path a commit of the range writes it at, the commits that do, and whether HEAD's tree holds a
//!   file at that path, alive, or not, dead. It writes nothing. It exits 0 where it lists at least
//!   one blob and 1 where it lists none.
//! - [`Command::Reword`] replaces the messages of named commits of the range, each read byte for
//!   byte from a file, every tree kept; it admits uncommitted changes in the index and the working
//!   tree, and touches neither.
//! - [`Command::Backups`] lists every backup ref, each marked where it holds a commit no other ref
//!   holds, and selects by age, `older_than_days`, or by name, `drop`, only those whose commits
//!   another ref holds; a name of one holding a commit no other ref holds refuses the run, exit 1,
//!   nothing dropped.
//!
//! - [`Command::MoveCommits`] moves named commits of the range right after a destination, or, with
//!   [`Destination::Onto`], every commit of the range onto a new base, the rebase onto a moved
//!   main branch.
//! - [`Command::SquashScattered`] gathers named commits of the range into one at an anchor, or,
//!   with [`Selection::Fixups`], folds each `fixup!`, `amend!` and `squash!` commit of the range into
//!   its target, by git's autosquash convention.
//!
//! **`move-commits` and `squash-scattered` change trees, by the merge replay**: one
//! `git merge-tree` per commit, no checkout, no hook of the project run, and no stopped rebase left.
//! They need git 2.40 or newer, below which they are refused, exit 2, nothing written; they refuse a
//! dirty tree, untracked files included, exit 1. A conflict stops the run with no ref moved, except
//! one confined to the files the [`TreeFixer`] given to [`run`] writes again for that commit, which
//! the regeneration resolves; the hook runs on each new commit's tree. A commit the rewrite would empty is refused.
//! Their plan run writes objects and no ref. With `apply`, once the branch has moved, the index and
//! the working tree are brought to the new tip, and the undo is two commands, the move of the branch
//! back and `git read-tree -u -m <new> <old>`.
//!
//! **A rewriting command, and `backups`, prints its plan and moves no ref without `apply`**: it
//! exits 1 where it finds a refusal, and 0 otherwise, where `apply` would succeed: it makes every
//! check `apply` makes before it verifies. `reword` and `backups` write nothing, `reword` making
//! git's object check over each new commit by hashing it without writing it; `move-commits` and
//! `squash-scattered` write the objects of the replay, which no ref reaches. With `apply`, a rewrite
//! verifies its result, keeps the old head in a backup ref,
//! `refs/klarch-history/<command>/<branch>/<UTC YYYYMMDDTHHMMSSZ>`, a name that exists taking the
//! suffix `-<n>`, n from 2, then moves the branch by compare-and-swap from the old head, and prints
//! the backup ref and the command that undoes the move. A failure after the backup ref is created
//! exits 1, the backup ref left and named; `backups` exits 1 where a drop fails after another was
//! made.
//!
//! The range is `merge-base(<base>, HEAD)..HEAD`. The base is the command's own argument, over the
//! base its caller read from the project's manifest, `[project] base`; with neither, the run is
//! refused. A run with no merge base of the base and HEAD is refused, naming two histories that
//! share no commit and a shallow clone, and for a shallow clone `git fetch --unshallow`.
//!
//! [`run`] is the entry every command shares: it refuses to run while `GIT_INDEX_FILE` is set,
//! before it runs git, since no history command belongs to the commit a pre-commit hook records;
//! [`refuse_index_file`] is that refusal, for a caller that asks git something before it calls
//! [`run`].
//! A command prints as it works and returns its exit code, which diverges from
//! `design@knowledge-architect@a-typed-command-returns-its-outcome`, per
//! `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`, so a
//! closed stdout ends the process with exit 2. An `Err` is a run that could not answer, the ladder's exit 2 with
//! nothing written, per `design@cli@exit-code-ladder`: a refused argument, a revision that names no
//! commit, and any failure of git, never read as an empty answer.
//!
//! Its caller gives it the top level of the git work tree the command runs in, which it never
//! reads from a manifest: the range, the refs and the paths are the repository's, and each path is
//! printed as git names it from that top level, with `/` between segments. Every question to git
//! goes through `knowledge-architect-git`, and the crate depends on nothing else of the workspace.
//!
//! **A project does not name this package**: it pins `knowledge-architect`, whose binary offers the
//! command, and `knowledge-architect`'s library depends on this one, as the example below calls it.
//!
//! ```no_run
//! use knowledge_architect_history::{run, Command, ListLargePathsArgs, DEFAULT_MIN_BYTES};
//!
//! let top = std::path::Path::new(".");
//! let command = Command::ListLargePaths(ListLargePathsArgs {
//!     base: Some("origin/main".to_string()),
//!     min_bytes: DEFAULT_MIN_BYTES,
//! });
//! let code = run(top, &command, None, None)?;
//! # let _ = code;
//! # Ok::<(), String>(())
//! ```

// A `pub` item no consumer can reach is refused, so an item is public only through the re-exports
// below, per `design@knowledge-architect@api-facade`.
#![warn(unreachable_pub)]

// Read so that cargo rebuilds this crate when the checkout building it changes, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. A build outside this repository's
// cargo configuration, such as one from crates.io, sees it unset, and nothing changes.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod backup;
mod backups;
mod encoding;
mod large_paths;
mod move_commits;
mod output;
mod range;
mod replay;
mod reword;
mod rewrite;
mod squash_scattered;
mod utc;

pub use backups::{parse_days, BackupsArgs};
pub use large_paths::{parse_size, ListLargePathsArgs, DEFAULT_MIN_BYTES};
pub use move_commits::{Destination, MoveCommitsArgs};
pub use replay::{FixError, Regenerated, TreeFixer};
pub use reword::RewordArgs;
pub use squash_scattered::{Anchor, GatherMessage, Selection, SquashScatteredArgs};

use std::path::Path;
use std::process::ExitCode;

/// One history command with its arguments, as [`run`] takes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// The blobs the range adds at or above a size, each path alive or dead at HEAD.
    ListLargePaths(ListLargePathsArgs),
    /// The messages of named commits of the range replaced, every tree kept.
    Reword(RewordArgs),
    /// The backup refs listed, and those another ref holds dropped.
    Backups(BackupsArgs),
    /// Named commits moved after a destination, or the range moved onto a new base.
    MoveCommits(MoveCommitsArgs),
    /// Named commits gathered into one, or each fixup folded into its target.
    SquashScattered(SquashScatteredArgs),
}

/// Run `command` in the git work tree whose top level is `top`, `configured_base` the base the
/// project's manifest declares in `[project] base`, or `None` where no manifest of the repository
/// is found or it declares none, and `hook` the [`TreeFixer`] a tree-changing rewrite runs on each
/// new commit's tree, `None` where no manifest is found. It prints as it works and returns the
/// command's exit code.
///
/// # Errors
///
/// A could-not-run message, which the caller prints before it exits 2, no ref created or moved:
/// `GIT_INDEX_FILE` set, refused before git runs; for every command but `backups`, no base given
/// by either and no merge base of the base and HEAD; a revision that names no commit; for
/// `reword`, no commit named, before git runs, a message file that cannot be read and a commit
/// named twice; for `move-commits`, no commit named with [`Destination::After`] or one with
/// [`Destination::Onto`], and a commit named twice; for `squash-scattered`, fewer than two commits
/// named, an [`Anchor::Commit`] that is none of them, a message file that cannot be read and a
/// commit named twice; for both, a git older than 2.40 and a [`FixError::Failed`] of the hook; for
/// `backups`, a
/// `--drop` that names no backup ref; any failure of git, with git's reason, before any ref is
/// created or moved, such as a failure to write a new commit, whose objects no ref reaches, or to
/// create the backup ref, or the first drop of `backups`.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, as
/// `knowledge_architect_git::Invocation::output` says: `list-large-paths`, `reword --apply`,
/// `backups`, and `move-commits` and `squash-scattered` in the plan run too, hand git input on its
/// stdin.
pub fn run(
    top: &Path,
    command: &Command,
    configured_base: Option<&str>,
    hook: Option<&dyn TreeFixer>,
) -> Result<ExitCode, String> {
    refuse_index_file()?;
    match command {
        Command::ListLargePaths(args) => large_paths::list_large_paths(top, args, configured_base),
        Command::Reword(args) => reword::reword(top, args, configured_base),
        Command::Backups(args) => backups::backups(top, args),
        Command::MoveCommits(args) => move_commits::move_commits(top, args, configured_base, hook),
        Command::SquashScattered(args) => {
            squash_scattered::squash_scattered(top, args, configured_base, hook)
        }
    }
}

/// Refuse to run any history command while `GIT_INDEX_FILE` is set, as [`run`] does before git
/// runs. A caller that asks git anything before it calls [`run`], such as the top level of the
/// work tree it hands [`run`], calls this first, so no git runs under the variable.
///
/// # Errors
///
/// The refusal, which names the variable, while it is set; the caller prints it before it exits
/// 2, nothing written.
pub fn refuse_index_file() -> Result<(), String> {
    // Every invocation of `git` keeps `GIT_INDEX_FILE`, since a pre-commit hook gets it for the
    // index its commit records, per `design@git@index-file-variable-kept`. No history command
    // belongs to that commit: under a hook, it would read or write the history of a branch whose
    // next commit is not written yet, so every command refuses the variable before git runs, as
    // `init` refuses it.
    if std::env::var_os("GIT_INDEX_FILE").is_some() {
        return Err(
            "GIT_INDEX_FILE is set, as under a commit hook, and no history command belongs to the \
             commit it records: run `history` without it. Nothing was written."
                .to_string(),
        );
    }
    Ok(())
}

/// The directory of the Component this library belongs to: its own crate directory, evaluated at
/// build time.
///
/// A binary that links this library hands it to the walk beside the directories of its other
/// libraries, so the string literals of this crate's source are read as data, as the checker's
/// own source is. Once the library is consumed as a published crate, the directory is outside
/// the tree being checked and exempts nothing.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// This crate's directory at build time, which a binary's refusal of a build from another
/// checkout compares with the tree it runs over.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// This crate's package name, as its `Cargo.toml` declares it.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");
