# Changelog of knowledge-architect-worktree-pool

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- New features, minor: the package `knowledge-architect-worktree-pool` keeps a pool of permanent detached worktrees per clone,
  under git's common directory, the logic of `worktree`: `take`, `release`, `list` and `prune`, each a typed function that
  takes the project's root, prints and returns its exit code, with `parse_agent`, the rule on an agent's entry, for a
  declaration to call while parsing.
