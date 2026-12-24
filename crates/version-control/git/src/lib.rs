//! What the tools of knowledge-architect ask of git, and what they do through it. Every function
//! runs `git` as a child process.
//!
//! Internal: knowledge-architect's own crates use this library, and it is not intended for use
//! outside knowledge-architect. Its API, except an item a crate in the consumer interface
//! re-exports, may change in any release, with no entry in its changelog, per
//! `design@knowledge-architect@this-repository-s-consumer-interface`.
//!
//! | To | See |
//! | --- | --- |
//! | list what a project holds, or ask its ignore rules | [`entries`], [`ignored`] |
//! | read a commit's files, or the staged ones | [`snapshot_entries`], [`blobs`] |
//! | read a range of history | [`merge_base`], [`commits_with_parents`] |
//! | keep linked worktrees | [`registered_worktrees`], [`add_branch_worktree`], [`add_detached_worktree`] |
//! | read and write commits and trees, with no index | [`read_commit_object`], [`write_tree`] |
//! | move a ref only from the value it is expected to hold | [`move_ref`] |
//! | write a range again | [`reword`], [`replay`], [`fold`] |
//!
//! It needs git 2.43 or newer, per `design@version-control@git-floor`.
//!
//! **What every invocation shares.** It runs in the directory the function is given, which lies in
//! a git worktree for everything but [`inside_work_tree`] and [`init_repository`]. It ignores the
//! user's own ignore file and the variables that would point git at another repository. It keeps
//! `GIT_INDEX_FILE`, so that a pre-commit hook reads the index its commit records. The functions
//! that belong to no commit, such as those on worktrees and [`worktree_clean`], refuse to run while
//! it is set.
//!
//! **A failure of git is an `Err` with git's reason**, never an empty answer: a listing that came
//! back empty because git failed would read as a project with no documents. [`last_changed`] fills
//! a convenience column and answers nothing instead. [`rev_parse`] answers `None` for every failure,
//! against its contract, as `issue@git@rev-parse-answers-none-for-every-git-failure` records.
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
mod rewrite;
mod snapshot;
mod worktree;

pub use history::{
    added_blobs, branch_commits, changed_paths, commit_message, commits_with_parents, is_cut_short,
    last_changed, merge_base, rev_list, AddedBlob, AddedPath,
};
pub use invocation::{git, Invocation, REPOSITORY_VARIABLES};
pub use listing::{
    anchored_ignore_rule, entries, gitignore_files_cover, ignore_query, ignored, ignores,
    indexed_under, nested_negation, tracked_and_ignored, tracked_at, Entry, EntryKind,
};
pub use objects::{
    read_commit_object, read_tree_entries, write_blob, write_commit_object, write_tree,
    CommitObject, ObjectId, ObjectKind, TreeChange, TreeEntry,
};
pub use refs::{
    create_unique_ref, current_branch, delete_ref, full_ref_name, is_branch_name, list_refs,
    move_ref, noted_objects, ref_last_moved, ListedRef,
};
pub use repository::{
    commit_of, hidden_files, hidden_index_entries, init_repository, inside_work_tree, is_shallow,
    resolve_revision, rev_parse, top_level, untracked_entries, worktree_clean, worktree_prefix,
    GitVersion, Resolved,
};
pub use rewrite::{
    check_message, fold, replay, reword, reword_refusals, Fold, Merged, MessageError, Replay,
    ReplayError, RewordError, Rewritten, Step,
};
pub use snapshot::{
    blob_bytes, blobs, index_differs_from_head, object_name, snapshot_entries, stage_edition,
    unmerged, SnapshotEntry, Source,
};
pub use worktree::registry::{registered_worktrees, Registration, Worktrees};
pub use worktree::slot::{clean_slot, remove_slot, reset_detached_slot, slot_admin};
pub use worktree::{
    add_branch_worktree, add_detached_worktree, common_dir, git_path, lock_worktree,
    remove_worktree, tracked_differs_from_head, unlock_worktree, update_worktree,
    worktree_lock_holder,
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
