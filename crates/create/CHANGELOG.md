# Changelog of knowledge-architect-create

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- New features, minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.

## 0.10.0

- New features, minor: the package `knowledge-architect-create` holds the logic of `init` and `new-component` as typed functions,
  and the rule on a project's name, `check_name`, which a declaration calls while parsing.
