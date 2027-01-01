# Changelog of knowledge-architect-gates

This file holds the entries of this crate only. The changelog of the whole project is CHANGELOG.md in its repository.

Categories, in order: Migration, New features, Workflow.

Versions with no category and no class: 0.1.0.

## Next release

- Migration, minor: the gate `commits` of `rust_project` passes the base that you give to `rust_project` as `--base` too. So it refuses the hash of a commit of the branch also if knowledge-architect.toml declares no base. Name such a commit by its subject. If you compare the arguments of
  that gate in a test, add `--base` and the base after the range.
  In CI, check out the head of a pull request and not the merge that GitHub prepares by default, since the message of that merge names your commit by its hash. The workflow that `klarch init` writes does so.

## 0.15.0

- New features, minor: what a failed gate printed stays in target/gates/failed/ after the next run, for the last five failures of each gate, and the report names the file. A run
  removes the logs of the one before, so running the gates again after a surprising failure used to delete its only trace.

## 0.13.0

- Migration, major: the option `--ci`, the field `ci` of `GatesArgs` and the constant `CI_VAR` are removed. Remove `--ci`
  from a CI workflow that passes it, as the one in our setup example did, or the run exits 2. If a test of yours reads
  `KNOWLEDGE_ARCHITECT_CI`, set that variable in the workflow. A later version is meant to offer an option for
  what only CI needs again, in a more useful form.
- Migration, patch: the lines of the report changed. A gate's line also gives its duration and, for a failed
  command, how it ended. The report ends with a new line that starts with `gates ok` or `gates FAILED`. A script that
  compares whole lines has to follow. One that reads the exit code does not.
- Migration, major: the gates remove `GIT_DIR`, `GIT_WORK_TREE`, `GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY`,
  `GIT_ALTERNATE_OBJECT_DIRECTORIES` and `GIT_INDEX_FILE` from the environment of what they run, and so does `run_captured`.
  Git sets some of them for a hook and below `git rebase -x`. In a linked worktree, a test of yours that creates a repository
  then wrote into the index and the configuration of your own. If a command needs one of them, set it in its `envs`. A
  gate that runs `check --staged` in a pre-commit hook needs `GIT_INDEX_FILE`, and the README shows such a gate.
- New features, minor: the last line of the report names the gates that failed and those that did not run. A report without
  it comes from a run that was stopped.
- New features, minor: a run accepts a pipe as its output. It used to exit 2 there, which also refused every
  run started by Codex. A shell without `pipefail` reports the exit code of the last program of a pipeline, so read the
  last line of the report or run the gates alone before a push.
- New features, minor: before a merge, the gate `clean` names the ignored files in the places where Cargo looks for
  sources and tests. It still passes. The commit lacks such a file, and a build elsewhere fails if it needs it.
- New features, patch: the report of failed tests no longer names the wrong test binary, and it shows causes
  it used to drop, such as a stack overflow, or any failure under `CARGO_TERM_COLOR=always`.
- New features, patch: the logs of an earlier run are removed at the start, so a gate that did not run has no log.

## 0.12.0

- Migration, major: the flag `--require-rebased` of `GatesArgs` is removed; `--merge-ready` takes
  its place, the run before a merge, and the field `GatesArgs::require_rebased` is renamed
  `merge_ready`: a value built with its fields named renames it. A command that passed
  `--require-rebased`, such as a CI workflow's, passes `--merge-ready` instead, and is run as
  `cargo --locked x gates --merge-ready`. Under it the run passes `--locked` to every gate that
  resolves dependencies, and the recommended list `rust_project` also requires a clean tree, so a
  CI step that writes a file no ignore rule covers into the checkout before the gates fails the gate
  `clean`; a project whose ignore files, and the clone's `.git/info/exclude`, do not cover `target/`
  adds the rule `/target/`, since the run writes its logs there before `clean` reads the tree.
- Migration, patch: the example of a maintenance binary in the crate documentation writes its
  message with `writeln!` on `std::io::stderr()`, its error ignored, where `eprintln!` panicked
  with exit 101 on a stderr whose reader has closed: a binary whose main copied the example's
  `eprintln!` changes that line likewise, with `use std::io::Write as _;`.
- Migration, major: a `Gate`'s command moves into its new field `check`: a value built with its
  fields named wraps `program`, `args`, `envs` and `resolves` in `Check::Command { .. }`, and renames
  `rebased_only` to `merge_ready_only`.
- New features, minor: the gate `clean` of the recommended list `rust_project`, behind
  `--merge-ready`, which fails on any path `git status` lists and on any index entry marked
  assume-unchanged or skip-worktree, over the whole worktree the project lies in, and while
  `GIT_INDEX_FILE` is set; its output names the rule to add for the run's own logs, and the commands
  that clear a mark. Its check, `Check::CleanTree`, a project can also give a gate of its own list.

## 0.11.0

- Migration, minor: the recommended list `rust_project` gains a gate `doc`, after `clippy` and before
  `test`, which runs `cargo doc --workspace --no-deps` with `CARGO_ENCODED_RUSTDOCFLAGS` set to `-D`
  and `warnings` joined by the byte 0x1f, so every rustdoc warning in the documentation it builds fails
  it, a link that names nothing among them: a library's public items, and a binary's private items,
  which cargo documents by default. A project whose documentation gives a rustdoc warning there fails the gate once its pin moves, and fixes the warning or drops the gate from
  its own list. Cargo reads that variable first of its sources of rustdoc flags and, while it is
  set, ignores a `RUSTDOCFLAGS` the caller exported and a `build.rustdocflags` the project
  configured, so neither reaches rustdoc in that gate: a project whose documentation needs a rustdoc
  flag of its own, such as `--cfg docsrs`, adds it to that variable in the doc gate's `envs` in its
  own list, after `warnings`, each argument separated from the next by the byte 0x1f, as
  `"-D\u{1f}warnings\u{1f}--cfg\u{1f}docsrs"`.
- New features, minor: `cross_clippy` in `knowledge-architect-gates`, a gate a project adds to its list, which
  runs clippy for another target, such as `x86_64-pc-windows-gnu`, with no cross compiler.

## 0.10.0

- Migration, major: the struct `GatesArgs` of `knowledge-architect-gates` gains the field `ci`, the
  flag `--ci`, so a value built with every field named adds it, or takes `..Default::default()`.
- Migration, patch: a gates run that could not start, refused before any gate ran, such as by a pipe
  on stdout, exits 2 rather than 1; a gate that ran and failed still exits 1. The setup's
  maintenance crate main, in the setup skill's section "In a Rust project", exits 2 too when the
  gates are run outside the project. A script that reads 1 as the gates' refusal reads 2, and a
  project's main copied from the setup changes its `Gates` arm's `ExitCode::FAILURE` to
  `ExitCode::from(2)` to match.
- New features, minor: the gates' flag `--ci` sets `KNOWLEDGE_ARCHITECT_CI=1`, `CI_VAR`, in every gate's
  environment, so a project's test that needs a tool a machine may lack skips without it locally and
  fails without it on CI, which passes the flag.

## 0.1.0

- the package knowledge-architect-gates, the library that runs a project's merge gates,
  with the recommended list of a Rust project that uses the checker.
