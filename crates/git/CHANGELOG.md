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
  `tracked_differs_from_head`, `head_is_reached_by_a_ref`, `clean_untracked`, `git_path`,
  `lock_worktree`, `worktree_lock_holder`, `unlock_worktree`, `remove_worktree` and
  `prune_worktrees`; and `worktree_prefix`, a directory's path from its worktree's top.

## 0.11.0

- New features, minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.

## 0.10.0

- New features, minor: the published crate `knowledge-architect-git`, every question the checker
  asks git, as a library: the walk's listing, the ignore batch, the dates of a listing's last change,
  the trees, blobs and messages of a commit or of the index, the commit a revision names, and the
  paths a commit and the work tree differ by. The checker depends on it, so a
  project that names `knowledge-architect` gets it with no change.
