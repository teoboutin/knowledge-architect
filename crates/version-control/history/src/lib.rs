//! The commands of `klarch history`. They list the large files a branch adds, replace messages,
//! move, fold and split commits, remove files from past commits, and list or drop the backups that
//! this leaves. [`run`] takes a
//! [`Command`] and parses no arguments.
//!
//! Internal: knowledge-architect's own crates use this library, and it is not intended for use
//! outside knowledge-architect. Its API, except an item a crate in the consumer interface
//! re-exports, may change in any release, with no entry in its changelog, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! | Command | What it does |
//! | --- | --- |
//! | [`Command::ListLargePaths`] | Lists the blobs of at least a given size that the branch adds, with every path and commit that did, and whether HEAD still has a file there |
//! | [`Command::Reword`] | Replaces or edits messages and keeps every tree. It works beside uncommitted changes. |
//! | [`Command::MoveCommits`] | Moves commits after another one, or the whole range onto a new base |
//! | [`Command::SquashScattered`] | Gathers commits into one, or folds each `fixup!`, `amend!` and `squash!` commit into its target |
//! | [`Command::SplitByPath`] | Divides each commit that changes files of several groups |
//! | [`Command::PruneDeadPaths`] | Removes from every commit the files that the branch adds and deletes again |
//! | [`Command::Backups`] | Lists the backup refs, and drops those selected by age or by name |
//!
//! All but `Backups` work on the commits `merge-base(<base>, HEAD)..HEAD`, per
//! `design@history@range-and-base`.
//!
//! # A plan first, then `apply`
//!
//! - Without `apply`, a command prints what it would do and moves no ref. All but `Reword`
//!   still write objects, which no ref reaches.
//! - With `apply`, a rewrite creates a backup ref at the old head and then moves the branch, but only
//!   if nobody else has moved it. It prints how to go back. See `design@history@old-head-kept`.
//!
//! # Rewrites that change trees
//!
//! `MoveCommits` and `SquashScattered` merge one commit at a time, without a checkout and without a
//! commit hook. They need git 2.43 or newer. Unless there is nothing to do, they refuse a working
//! tree with uncommitted changes or untracked files, and return an `Err` while `GIT_INDEX_FILE` is
//! set.
//!
//! The [`TreeFixer`] you pass writes the generated files of each new commit. A conflict in those
//! files alone is settled that way. Any other stops the run before a ref moves. Once the branch has
//! moved, the index and the files follow. See `design@history@when-a-rewrite-stops`.
//!
//! # Rewrites that keep the files at HEAD
//!
//! `Reword`, `SplitByPath` and `PruneDeadPaths` leave the index and the files on disk alone, so
//! uncommitted changes can stay. They merge nothing and call no [`TreeFixer`]. After the last two, a
//! commit in the middle can hold a generated file that does not match its sources.
//!
//! # Exit codes
//!
//! | Result | Meaning |
//! | --- | --- |
//! | 0 | Done, or `apply` would succeed, or there is nothing to fold, to move, to split or to prune |
//! | 1 | Refused, or `apply` would refuse. `ListLargePaths` found nothing. Or a step failed after the backup ref was created or a backup was dropped. |
//! | `Err` | The command could not run. No ref was created, moved or dropped. The caller prints the message and exits with 2. |
//!
//! [`run`] prints as it works, and **ends the process** with code 2 if nobody reads its output. It
//! should return data instead, per
//! `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`.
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

// Warns of a `pub` item that the re-exports below leave out.
#![warn(unreachable_pub)]

// Cargo builds this crate again when another checkout builds it, because of this line alone. See
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. The variable is unset in a build
// from crates.io.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod backup;
mod backups;
mod encoding;
mod large_paths;
mod lost_files;
mod mentions;
mod move_commits;
mod output;
mod prune_dead_paths;
mod range;
mod replay;
mod reword;
mod rewrite;
mod same_files;
mod split_by_path;
mod squash_scattered;
mod utc;

pub use backups::{parse_days, BackupsArgs};
pub use large_paths::{parse_size, ListLargePathsArgs, DEFAULT_MIN_BYTES};
pub use move_commits::{Destination, MoveCommitsArgs};
pub use prune_dead_paths::{KeptPaths, PruneDeadPathsArgs};
pub use replay::{FixError, Regenerated, TreeFixer};
pub use reword::{NewMessage, RewordArgs};
pub use split_by_path::{PathGroup, SplitByPathArgs};
pub use squash_scattered::{Anchor, GatherMessage, Selection, SquashScatteredArgs};

use std::path::Path;
use std::process::ExitCode;

/// One command with its arguments, for [`run`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// List the large blobs that the range adds.
    ListLargePaths(ListLargePathsArgs),
    /// Replace or edit the messages of commits, and keep every tree.
    Reword(RewordArgs),
    /// List the backup refs, and drop some of them.
    Backups(BackupsArgs),
    /// Move commits after another one, or the range onto a new base.
    MoveCommits(MoveCommitsArgs),
    /// Gather commits into one, or fold each fixup into its target.
    SquashScattered(SquashScatteredArgs),
    /// Divide each commit that changes files of several groups.
    SplitByPath(SplitByPathArgs),
    /// Remove the files that the range adds and deletes again.
    PruneDeadPaths(PruneDeadPathsArgs),
}

/// Run `command` and return its exit code. The crate documentation lists the codes.
///
/// - `top` must be the top of the worktree, since the printed paths start there and untracked files
///   are compared with the paths of the new commits.
/// - `configured_base` is the base that the project declares, used where the command gives none.
/// - `hook` writes the generated files of each new commit. Without one, any conflict stops a
///   rewrite.
///
/// # Errors
///
/// No ref was created, moved or dropped.
///
/// - The arguments do not fit together, name a commit twice or name none. A message file cannot be
///   read.
/// - A revision names no commit, or [`BackupsArgs::drop`] names a ref that is no backup.
/// - There is no base, or it has no merge base with HEAD, as in a shallow clone.
/// - Git is older than 2.43 and the command changes trees.
/// - The hook returned [`FixError::Failed`].
/// - Git fails, with its reason.
///
/// # Panics
///
/// When the system cannot create the thread that writes git's input. This can happen in every
/// command but `Backups`.
pub fn run(
    top: &Path,
    command: &Command,
    configured_base: Option<&str>,
    hook: Option<&dyn TreeFixer>,
) -> Result<ExitCode, String> {
    match command {
        Command::ListLargePaths(args) => large_paths::list_large_paths(top, args, configured_base),
        Command::Reword(args) => reword::reword(top, args, configured_base),
        Command::Backups(args) => backups::backups(top, args),
        Command::MoveCommits(args) => move_commits::move_commits(top, args, configured_base, hook),
        Command::SquashScattered(args) => {
            squash_scattered::squash_scattered(top, args, configured_base, hook)
        }
        Command::SplitByPath(args) => split_by_path::split_by_path(top, args, configured_base),
        Command::PruneDeadPaths(args) => {
            prune_dead_paths::prune_dead_paths(top, args, configured_base)
        }
    }
}

/// The directory of this crate's source, for a program that reads that source as text. The checker
/// reads the string literals below it as data, since a citation in one is an example.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// The same directory as text. A program compares it with the tree it runs over, to refuse a build
/// from another checkout, per `design@check@a-foreign-build-is-refused`.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// This crate's package name.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");
