# Rust development here

Scale verification to the behaviour at risk. Inspect the owning Component's
relevant design and issues. For a mechanical list addition, inspecting the
resulting output may suffice. Follow the diagnostic listings, Git procedure and
mechanical checks in `path@agent-config@guide.md`. A green Rust gate alone
cannot validate CI, instructions or agent configuration.

When a checker change could reject earlier commits, prepare the tree first.
Combine mutually dependent changes in a passing commit and check the whole
branch with the checker at its tip.

Never run the gates over this repository from a test. The test gate runs that
same suite recursively.

**A directory a test makes is a `tempfile::TempDir` whose name opens with `klarch-`, so one that a killed
run leaves is found by its name, and it is held as long as the directory is used, never in a
`static`, which is never dropped, under `CARGO_TARGET_TMPDIR` too**, per
`design@knowledge-architect@scratch-removed-by-a-guard`: the lint of
`path@knowledge-architect@clippy.toml` sees a call of `std::env::temp_dir` and none of these: the
name, what holds the guard, or a directory made from another path.

## A mutation in another checkout

**A mutation of `path@knowledge-architect@.cargo/config.toml`, the session's own in its feature
worktree included, runs in a worktree outside the main tree**, since Cargo also reads ancestor configuration.

A mutation of `path@mutate@src/` with `cargo x mutate` rebuilds xtask at each run, since xtask links
the mutation library. So does a mutation of
`path@transcript@src/reader.rs`, `path@transcript@src/inventory.rs` or
`path@transcript@src/kinds.rs`, which xtask compiles with `#[path]`.

## A shipped tool found insufficient here

An adopting project may discover a shortfall in a tool it does
not maintain. This repository maintains every shipped tool, so a shortfall of one is fixed at its
source, and a finding about it stays here, per
`design@knowledge-architect@workflow-findings-stay-here`.

## Comments in the checker's source

In the checker's own source, every string literal is data, bound or not, per
`design@check@checker-source-literals-are-data`, so a reference written in one is checked by nobody;
a comment is prose, and its reference is checked.

## Adding a published crate

Trace a sibling with the same role first. `git grep -n -e knowledge-architect-history
-e crates/history` is a starting point for a library the binary links. Also search by
the sibling's purpose. Several inventories describe a crate without naming its package.

1. Run `cargo klarch new-component crates/<name> --description "<purpose>"`.
   Check that the generated map in AGENTS.md distinguishes the new component
   from its neighbours. Check the register homes, manifest, repository README and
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
