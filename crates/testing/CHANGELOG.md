# Changelog of knowledge-architect-testing

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

## 0.11.0

- Migration, major: `generated::generated_paths` of `knowledge-architect-model` takes the tree's
  changelog crates as its second argument, what `Model::changelog_crates` returns, or
  `changelog::changelog_crates` before a model is built from a snapshot; and `CHECKS` of the module
  `run` gains `changelog`, its type `[&str; 5]`. A program that calls the first adds the argument,
  and one that names the second's type changes it.
- New features, minor: every published crate compiles for Windows, where `knowledge-architect-git`, and
  each crate that depends on it, did not.

## 0.10.0

- Migration, major: the module `knowledge_architect::testing` leaves. An extension's tests add the package
  `knowledge-architect-testing` to their dev-dependencies, at the exact version of `knowledge-architect`, and import
  `foundation`, `run_with`, `Phase`, `Report`, `Stop`, `Structure` and `CHECKS` from `knowledge_architect_testing`.
- Migration, major: `CHECKS` holds four names, so its array type changes, and `foundation` no longer stops on the
  installed files. A consumer's test over the installed set asserts it in the report of `run_with`.
- New features, minor: the package `knowledge-architect-testing` holds what an extension's tests need to run the checks over a
  mock project, and `Entities::definition_findings` of `knowledge-architect-model` reads phase 3's findings.
