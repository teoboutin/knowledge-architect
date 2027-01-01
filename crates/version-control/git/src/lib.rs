//! What the tools of knowledge-architect ask of git, and what they do through it. Nearly every
//! function runs `git` as a child process.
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
//! # What every call shares
//!
//! - It runs in the directory you give it, which must lie in a git worktree. [`inside_work_tree`],
//!   [`top_level`] and [`init_repository`] also take one that does not.
//! - It ignores the user's own ignore file and the variables that would point git at another
//!   repository.
//! - It keeps `GIT_INDEX_FILE`, so that a pre-commit hook reads the index its commit records.
//!   Functions that belong to no commit, such as those on worktrees and [`worktree_clean`], refuse
//!   to run while it is set.
//! - A failure of git is an `Err` with git's reason, never an empty answer. A project whose listing
//!   failed would otherwise look like one with no documents.
//!
//! ```no_run
//! use std::path::Path;
//!
//! let root = Path::new(".");
//! let (entries, untracked) = knowledge_architect_git::entries(root)?;
//! println!("{} entries, {} of them untracked", entries.len(), untracked.len());
//! # Ok::<(), std::io::Error>(())
//! ```

// Warns of a `pub` item that the re-exports below leave out.
#![warn(unreachable_pub)]

// Cargo builds this crate again when another checkout builds it, because of this line alone. See
// `design@knowledge-architect@a-build-is-tied-to-its-checkout`. The variable is unset in a build
// from crates.io.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

mod changes;
mod history;
mod invocation;
mod listing;
mod objects;
mod refs;
mod repository;
mod rewrite;
mod snapshot;
mod worktree;

pub use changes::{changed_lines, ChangedFile, Hunk};
pub use history::{
    added_blobs, branch_commits, changed_paths, commit_message, commits_beginning_with,
    commits_with_parents, descends_from, has_other_tips, is_cut_short, merge_base, renames,
    rev_list, tree_changes, AddedBlob, AddedPath,
};
pub use invocation::{git, Invocation, REPOSITORY_VARIABLES};
pub use listing::{
    anchored_ignore_rule, covered_by_gitignore_files, entries, gitignore_files_cover, ignore_query,
    ignored, ignored_by_exact_case, ignores, indexed_under, nested_negation, tracked_and_ignored,
    tracked_at, Entry, EntryKind,
};
pub use objects::{
    read_commit_object, read_tree_entries, write_blob, write_commit_object, write_tree,
    CommitObject, ObjectId, ObjectKind, TreeChange, TreeEntry,
};
pub use refs::{
    create_unique_ref, current_branch, delete_ref, full_ref_name, is_branch_name, list_refs,
    move_ref, noted_objects, on_a_branch_or_tag, ref_last_moved, ListedRef,
};
pub use repository::{
    commit_of, hidden_files, hidden_index_entries, init_repository, inside_work_tree, is_shallow,
    resolve_revision, rev_parse, standing_at, top_level, untracked_entries, worktree_clean,
    worktree_prefix, GitVersion, Resolved,
};
pub use rewrite::{
    check_message, fold, replace_commits, replay, reword, reword_refusals, Fold, Merged,
    MessageError, NewCommit, Replaced, Replay, ReplayError, RewordError, Rewritten, Step,
};
pub use snapshot::{
    blob_bytes, blobs, files_with_words, index_differs_from_head, snapshot_entries, stage_edition,
    unmerged, SnapshotEntry, Source,
};
pub use worktree::registry::{registered_worktrees, Registration, Worktrees};
pub use worktree::slot::{clean_slot, remove_slot, reset_detached_slot, slot_admin};
pub use worktree::{
    add_branch_worktree, add_detached_worktree, common_dir, git_path, lock_worktree,
    remove_worktree, tracked_differs_from_head, unlock_worktree, update_worktree,
    worktree_lock_holder,
};

/// The directory this library was compiled from.
///
/// A program that links the library passes it to the checker, which reads string literals below it
/// as data, per `design@check@checker-directories-are-compiled-in`. In a project that uses the
/// published crate the directory lies outside the tree, and nothing changes.
pub fn component_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(CRATE_DIR)
}

/// The same directory as text. A program compares it with the tree it runs over, to refuse a build
/// from another checkout, per `design@check@a-foreign-build-is-refused`.
pub const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// This crate's package name.
pub const PACKAGE: &str = env!("CARGO_PKG_NAME");
