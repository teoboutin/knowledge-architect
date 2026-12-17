---
name: klarch-development
description: MUST use, together with `skill@knowledge-architect-development`, which it adds to, before starting or iterating on any change to this repository's Rust source — the crates under crates/ and the maintenance tool under tools/. Covers what this repository adds to the installed procedure - the Component documents its grounding reads, the gate and the tests that must never run it, the branch placement of a change to the checker, the cargo-configuration trap, and a shipped tool improved here. Not for the installed text under crates/agent-skills/content/, the CI workflow, or the agent configuration.
---

# Development in this repository

Scope: writing this repository's Rust source, the crates under `path@knowledge-architect@crates/`
and the maintenance tool under `path@knowledge-architect@tools/`. It adds to
`skill@knowledge-architect-development`.

**Not the installed text, the CI workflow, or the agent configuration.** The gate compiles and
tests Rust. It passes over a workflow file without seeing it, so a session that follows this skill
for one of those gets a green gate on an unverified change.

- The installed text, at its source under `path@agent-skills@content/`, follows
  `path@agent-skills@CLAUDE.md`, section "Editing an installed skill or agent", read whole.
- A release is `skill@klarch-release`.

## Ground before editing `##ground-in-this-repository`

Beside what the installed skill's grounding reads, read the Component's own files: its
`CLAUDE.md`, for the invariants and traps that hold of the code as it stands; its issues and its
tripwires, for what is outstanding and what would reopen a decision. A behaviour that looks like a
new defect is checked with the three listings `instructions@verify-before-relying` adds.

## The gate here `##gate-in-this-repository`

**`cargo x gates` runs every gate in one command**, and the gate list's home is
`design@xtask@gates-list-primary-home`. How the gates are run, the checks owed before and after
each commit, and the repair of a failing one are `instructions@verify-mechanically` and
`primer@checker-model`.

**A change to the checker under which a tree that passed before can fail**, such as a stricter check
of a commit's tree, a change of the manifest format or a change of what a generated file holds,
**is placed on the branch as `primer@branch-commits` says**.

**No test may run the gates over this repository**, since the test gate would run the suite that is
running it: `path@gates@CLAUDE.md` and `path@xtask@CLAUDE.md`.

**A directory a test makes is a `tempfile::TempDir` whose name opens with `klarch-`, so one that a killed
run leaves is found by its name, and it is held as long as the directory is used, never in a
`static`, which is never dropped, under `CARGO_TARGET_TMPDIR` too**, per
`design@knowledge-architect@scratch-removed-by-a-guard`: the lint of
`path@knowledge-architect@clippy.toml` sees a call of `std::env::temp_dir` and none of these: the
name, what holds the guard, or a directory made from another path.

## A mutation in another checkout `##other-checkouts`

**A mutation of `path@knowledge-architect@.cargo/config.toml`, the session's own in its feature
worktree included, runs in a worktree outside the main tree**, as
`skill@knowledge-architect-review@review-invariants` says of a test whose result depends on the Cargo
configuration, read whole.

A mutation of `path@mutate@src/` with `cargo x mutate` rebuilds xtask at each run, since xtask links
the mutation library: `path@mutate@CLAUDE.md` says what that costs. So does a mutation of
`path@transcript@src/reader.rs`, `path@transcript@src/inventory.rs` or
`path@transcript@src/kinds.rs`, which xtask compiles with `#[path]`.

## A shipped tool found insufficient here `##shipped-tool-here`

The installed skill's section on a shipped tool found insufficient covers a tool the project does
not maintain. This repository maintains every shipped tool, so a shortfall of one is fixed at its
source, and a finding about it stays here, per
`design@knowledge-architect@workflow-findings-stay-here`.

## Comments in the checker's source `##checker-source-comments`

In the checker's own source, every string literal is data, bound or not, per
`design@check@checker-source-literals-are-data`, so a reference written in one is checked by nobody;
a comment is prose, and its reference is checked.

## Adding a published crate `##published-crate`

Trace a sibling with the same role first. `git grep -n -e knowledge-architect-history
-e crates/history` is a starting point for a library the binary links. Also search by
the sibling's purpose. Several inventories describe a crate without naming its package.

1. Run `cargo klarch new-component crates/<name>`. Check the generated register homes,
   the manifest, the Component table in the root instructions, the repository README and
   `path@knowledge-architect@docs/design/components.md`. Record the dependency direction
   and whether a consumer names this package. Check
   `design@knowledge-architect@this-repository-s-consumer-interface`.
2. Update the workspace header and members. Inherit version, repository, edition,
   keywords, license and lints. Pin workspace dependencies exactly. Include the license
   files, package README, repository README, changelog and explicit package file list.
   Inspect `cargo package --list -p <package> --allow-dirty` and the lockfile. Run
   `cargo test -p knowledge-architect-testing --test package_include`.
3. If linked into the binary, trace `linked` in `path@cli@src/main.rs`, including how
   each crate identifies its checkout. Find `cargo clean`, the checker directories,
   counts and foreign builds under `path@testing@tests/` and run the affected tests.
   Trace re-exports to consumer paths and back. Update the defining README's interface
   map, `path@cli@tests/public_paths.rs` and the downstream import test for new public paths.
4. Find both ordered lists with `git grep -n 'for c in' -- .github/workflows/release.yml
   tools/xtask/tests/workflows.rs`. Update verification, publishing, the explanatory
   comment and both fixtures. Compare the order with `cargo tree -p <package> --depth 1`.
   Exercise the packaged sources and the workflow tests. Review
   `design@knowledge-architect@placeholder-at-the-merge-of-its-crate` and
   `design@knowledge-architect@owner-confirms-the-trusted-publisher` before integration.
