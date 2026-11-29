# Changelog of knowledge-architect-mutate

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

## 0.10.0

- New features, minor: the published crate `knowledge-architect-mutate`, the hand mutation: `run`
  applies one mutation the caller writes, runs a command against it and restores the file, over
  uncommitted work, and `restore` unwinds a run that was killed. A maintenance crate carries it as
  `cargo x mutate`.
