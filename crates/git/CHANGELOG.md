# Changelog of knowledge-architect-git

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- New features, minor: `gitignore_files_cover`, whether the `.gitignore` files of a repository
  cover a path, whatever the index holds, the clone's `.git/info/exclude` and the per-user
  excludes file say, and the case folding the clone declares.
- New features, minor: the operations on linked worktrees that a worktree pool needs, each refusing
  to run while `GIT_INDEX_FILE` is set: `common_dir`, `add_detached_worktree`, `detach_at`,
  `tracked_differs_from_head`, `unreached_commit_since`, `clean_untracked`, `git_path`,
  `lock_worktree`, `worktree_lock_holder`, `unlock_worktree`, `remove_worktree` and
  `prune_worktrees`; and `worktree_prefix`, a directory's path from its worktree's top.
- New features, minor: the write side, each write run with `gc.auto=0`: `ObjectId`; a commit
  object read raw with `--no-replace-objects` and written back, its signature headers dropped from a
  rewritten commit, `read_commit_object`, `CommitObject`, built from its bytes by `CommitObject::parse` too, and `write_commit_object`; a tree's own
  entries and trees written with no index, `read_tree_entries`, `TreeEntry`, `ObjectKind`,
  `make_tree`, `write_tree` and `TreeChange`; the compare-and-swap ref move, the create that never
  overwrites, with or without a free `-<n>` suffix, and the delete, `move_ref`, `create_ref`,
  `create_unique_ref` and `delete_ref`, each writing the ref it names and never a symbolic ref's
  target; and `reword`, the messages of a range replaced over its base, every tree
  kept, a merge refused, with `reword_refusals`, every check of the replay made over the commit objects alone, `reword_object_refusal`, git's own object check over each commit the replay would write, nothing written, `check_message`, `MessageError`, `RewordError` and `Rewritten`.
- New features, minor: reads of refs and history, each a failed git an error: `list_refs` with
  `ListedRef`, each ref with its object's type and the target of a symbolic ref, `full_ref_name`, the full name of the ref a revision names, `resolve_revision` with `Resolved`, a revision resolved in one run of git to its commit and the full name of the ref it names, `noted_objects`, the objects a notes
  ref annotates, `current_branch`, `ref_last_moved`, `merge_base`, `added_blobs` with `AddedBlob` and
  `AddedPath`, read from the stored objects whatever a replace ref says, `commits_with_parents`, `commits_only_reached_by`, `top_level`, the top of the
  work tree a directory lies in, and `is_shallow`, whether the clone is shallow.

## 0.11.0

- New features, minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.

## 0.10.0

- New features, minor: the published crate `knowledge-architect-git`, every question the checker
  asks git, as a library: the walk's listing, the ignore batch, the dates of a listing's last change,
  the trees, blobs and messages of a commit or of the index, the commit a revision names, and the
  paths a commit and the work tree differ by. The checker depends on it, so a
  project that names `knowledge-architect` gets it with no change.
