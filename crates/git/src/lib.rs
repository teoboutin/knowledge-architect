//! A library that wraps git for the tools of knowledge-architect: a command to run git with, and
//! the readings the checker of a project's documents asks for today, the listing a walk reads,
//! the ignore rules a path reference is asked against, whether the `.gitignore` files alone cover
//! a path, the dates of a listing's last change, the revisions of a range, the paths a commit and
//! the work tree differ by, and the trees, blobs and messages of a commit or of the tree git's
//! index would commit; and the operations the linked worktrees knowledge-architect's tools keep need:
//! the repository's common directory, its registered worktrees, a directory's path from its worktree's top, a detached worktree
//! added, a worktree added on a new branch, detached at a commit, brought from one commit's tree to
//! another's, asked whether its tracked files differ from HEAD, a commit its HEAD reaches past a given one that no ref reaches, cleaned of the untracked files no ignore rule
//! covers, a path named in its git directory, locked and unlocked by its `locked` file, removed,
//! and the worktree records pruned. Its write side reads and writes commit objects raw and trees
//! with no index, moves, creates and deletes refs by compare-and-swap, and rewords the messages of
//! a range, [`reword`], and replays or folds a range by one merge per commit, [`replay`] and
//! [`fold`], each step merged as [`merge_tree`] merges, the version checked once; beside it, the reads a rewrite needs: the refs under a prefix, the full name of the ref a
//! revision names, whether a name is a valid branch name, a revision resolved once to its commit and the full name of its ref, the objects a notes ref annotates, the branch HEAD is on, when a ref last moved, the merge base of two commits, the blobs a range adds, the
//! commits of a range with their parents, the commits only one tip reaches, the paths two trees
//! differ by and the patch-id of their difference, the top of a work
//! tree, whether the clone is shallow, the paths of a worktree that are not clean, and the version
//! of git. Every invocation of the write side that writes an object
//! or a ref, and [`update_worktree`], runs with `gc.auto=0`; `stage_generated` and the other
//! worktree operations are no part of it.
//!
//! Internal: knowledge-architect's own crates use this library, and it is not intended for use
//! outside knowledge-architect. Its API, except an item a crate in the consumer interface
//! re-exports, may change in any release, with no entry in its changelog, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! Every function that asks git runs it as a child process, with the directory it is given as its
//! working directory; [`ignore_query`] and [`object_name`] only build an argument. Every question
//! but [`inside_work_tree`] and [`init_repository`] needs that directory inside a git worktree,
//! whose `.git` sits at or above it; [`blobs`] and [`blob_bytes`] need `git` 2.38 or newer, and
//! [`commit_of`] and [`paths_changed_since`] 2.30 or newer, and [`common_dir`], [`git_path`] and
//! the lock functions 2.31 or newer, [`registered_worktrees`] 2.36 or newer, and [`merge_tree`], [`replay`] and [`fold`] 2.40 or newer,
//! which they check, per [`MERGE_TREE_FLOOR`].
//! Whatever the caller's environment names, every invocation runs with the per-user ignore file
//! pointed at the null device and without the variables that would point git at another
//! repository, and keeps `GIT_INDEX_FILE`, so a pre-commit hook reads the index its commit
//! records. The worktree operations, [`update_worktree`] and [`worktree_clean`] refuse to run while `GIT_INDEX_FILE` is
//! set, since they belong to no commit; [`lock_worktree`] creates the lock file itself, in the directory git names, rather
//! than running `git worktree lock`.
//!
//! A failure of an invocation whose answer a verdict depends on, such as a listing, is an `Err`
//! carrying what was run and git's own reason, never an empty answer: a listing that came back
//! empty because git failed would read as a project with no documents. Two functions answer
//! nothing where git cannot say, since no verdict depends on them: [`last_changed`], whose dates
//! fill a convenience column, and [`main_worktree_path`]. [`rev_parse`] answers `None` for every
//! failure, against its contract, as `issue@git@rev-parse-answers-none-for-every-git-failure`
//! records.
//!
//! ```no_run
//! use std::path::Path;
//!
//! let root = Path::new(".");
//! let (entries, untracked) = knowledge_architect_git::entries(root)?;
//! println!("{} entries, {} of them untracked", entries.len(), untracked.len());
//! # Ok::<(), std::io::Error>(())
//! ```

// A `pub` item no consumer can reach is warned of, and refused by the clippy gate's `-D warnings`,
// so an item is public only through the re-exports below.
#![warn(unreachable_pub)]

// Read so that cargo rebuilds this crate when the checkout building it changes, per
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. A build outside this repository's
// cargo configuration, such as one from crates.io, sees it unset, and nothing changes.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod history;
mod invocation;
mod listing;
mod objects;
mod refs;
mod repository;
mod review;
mod rewrite;
mod snapshot;
mod worktree;

pub use history::{
    added_blobs, branch_commits, changed_paths, commit_message, commits_only_reached_by,
    commits_with_parents, last_changed, merge_base, patch_id, paths_changed_since, rev_list,
    AddedBlob, AddedPath,
};
pub use invocation::{git, Invocation};
pub use listing::{
    anchored_ignore_rule, entries, gitignore_files_cover, ignore_query, ignored, ignores,
    indexed_paths, indexed_under, nested_negation, tracked_and_ignored, Entry, EntryKind,
};
pub use objects::{
    make_tree, read_commit_object, read_tree_entries, write_blob, write_commit_object, write_tree,
    CommitObject, ObjectId, ObjectKind, TreeChange, TreeEntry,
};
pub use refs::{
    create_ref, create_unique_ref, current_branch, delete_ref, full_ref_name, is_branch_name,
    list_refs, move_ref, noted_objects, ref_last_moved, ListedRef,
};
pub use repository::{
    commit_of, hidden_index_entries, init_repository, inside_work_tree, is_shallow,
    main_worktree_path, resolve_revision, rev_parse, top_level, untracked_entries, version,
    worktree_clean, worktree_prefix, GitVersion, Resolved,
};
pub use review::{binary_patch, merge_bases, tracked_files};
pub use rewrite::{
    check_message, fold, merge_tree, replay, reword, reword_object_refusal, reword_refusals, Fold,
    MergeTreeError, Merged, MessageError, Replay, ReplayError, RewordError, Rewritten, Step,
    MERGE_TREE_FLOOR,
};
pub use snapshot::{
    blob_bytes, blobs, index_differs_from_head, object_name, snapshot_entries, stage_edition,
    stage_generated, unmerged, SnapshotEntry, Source,
};
pub use worktree::registry::{registered_worktrees, Registration, Worktrees};
pub use worktree::slot::{clean_slot, remove_slot, reset_detached_slot, slot_admin};
pub use worktree::{
    add_branch_worktree, add_detached_worktree, clean_untracked, common_dir, detach_at, git_path,
    lock_worktree, prune_worktrees, remove_worktree, tracked_differs_from_head, unlock_worktree,
    unreached_commit_since, update_worktree, worktree_lock_holder,
};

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
