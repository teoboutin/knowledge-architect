# Changelog of knowledge-architect-testing

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

## 0.13.0

- New features, patch: the crate documentation says which four files a mock project needs, and its example
  compares the findings of your extension alone. The earlier example expected a report with no finding, so
  a release that changed a handbook page could fail your test with nothing wrong in your extension.

## 0.12.0

- Migration, major: `Report.findings` holds `knowledge_architect::Finding`, an enum, and
  `Stop.findings` holds `ModelFinding`; neither has the fields `file`, `line`, `what` and `action`.
  A test compares the set of findings, an extension's own read by `custom()` and told apart by its
  `check`, its `name` and its source, as the crate documentation says, and pins no finding's text,
  which is internal.
- Migration, major: `CHECKS`, re-exported from the module `run` of `knowledge-architect-check`,
  gains `lists`, its type `[&str; 6]`. A program that names its type changes it.
- New features, minor: `Report` implements `Debug`, so a test can print a run's report, or call
  `unwrap_err` on a result that holds one.

## 0.11.0

- Migration, major: `CHECKS`, re-exported from the module `run` of `knowledge-architect-check`,
  gains `changelog`, its type `[&str; 5]`. A program that names its type changes it.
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
