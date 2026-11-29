# Changelog of knowledge-architect-transcript

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- New features, minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.

## 0.10.0

- New features, minor: the package `knowledge-architect-transcript` holds the reader of Claude Code's session transcripts and the
  logic of `transcript`, as a typed function that takes the project's root, and the rules on its date and its pattern,
  `check_since` and `check_pattern`, which a declaration calls while parsing.
