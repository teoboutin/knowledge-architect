---
kind: todo
---
# The order in which the release publishes the crates is spelled by hand in the release workflow

## Summary

The release workflow lists the published crates, in publish order, twice, and spells the order in
a comment. Each list is
written by hand, so a crate added, renamed or given a new dependency leaves them stale until
someone notices.

## Details

### What

The workflow repeats the order in these places.

- `path@knowledge-architect@.github/workflows/release.yml`, the `publish` job's step `publish`: a
  shell `for` loop over the package name of every published crate, each crate before
  the crates that depend on it and `knowledge-architect` last, which publishes each crate and,
  inside the same loop, skips a version crates.io already holds;
- the comment above that loop, which states which crates go first and which go before which;
- the same file, the `verify` job's step "the tag is the version of every published crate": a
  second `for` loop over the same package names in the same order.

The test `release_publishes_only_after_the_gates_on_the_three_systems` in
`path@xtask@tests/workflows.rs` repeats both loops in the expected workflow.
It detects an edit to either loop alone. Updating all copies together can still
leave them inconsistent with the workspace dependency graph.

`design@knowledge-architect@partial-publish-rerun` states the rule, each crate before the crates that
depend on it, and points to the loop for the order, so it is no site.

The drift of hand-written crate lists is recorded in retrospective files of four sessions of this
repository: the release of 0.9.0, 2026-11-01, where the release skill's package list missed
agent-skills' fragments directory and its dry-run step named two expected warnings where three
appeared; the slice that created the `git` Component, 2026-11-02, where the procedure counted the
crates; and the last two slices of the Component split, 2026-11-06 and 2026-11-07, where the list of
what a new crate owes missed the release skill's paragraph on a failed publish. The published set can be derived
as the changelog checks read it, per `design@model@changelog-crates-are-listed-or-published`.
The release workflow still needs a source of dependency order it can run.

A further instance: the standing answer on work done by script or by hand of the retrospective
workflow file 2026-12-01-knowledge-architect-release-0-11-0-klarch-workflow, whose session
compared the release workflow's hand-spelled list with `cargo metadata`, by script or by hand, at the release of
0.11.0.

Measured at the intake of 2026-11-07, with `cargo metadata --no-deps`: every normal dependency of
each crate of the loops comes before it in their order, and every workspace package but `xtask` is
in them. That measurement applies only to the workspace at intake.

Constraints on a fix: `design@knowledge-architect@partial-publish-rerun` publishes each crate before
the crates that depend on it and skips a version crates.io holds;
every published crate holds a changelog of its own, which the check named `changelog` requires of
each such Component, per `design@model@changelog-crates-are-listed-or-published`. Ruled out: a test comparing the
lists of the three sites, which keeps each of them written by hand.

A lead for the source of the order: `cargo-reader` runs `cargo metadata` and reads the packages it
lists and the resolved graph, in `path@cargo-reader@src/metadata.rs`, and reads a `Cargo.toml`'s
`publish` field, in `path@cargo-reader@src/manifest.rs`, so a command can read the published set and
the dependencies through it. The graph's edges are of every dependency kind, so a source of the publish order separates the
normal and build dependencies from the dev-dependencies, which a publish does not order by
(`not established`: which kinds Cargo's publish of a workspace member requires to be published
first).

### Why it matters

A list that drifted publishes a crate before one it depends on, and the release stops part-way,
against `goal@coherence-across-contributions`; four sessions met a hand-written
crate list that had drifted.

### What would close it

One source of the publish order that the release workflow runs, such as a `cargo x` command that
prints the crates under crates/ in dependency order, with a test over this workspace; the two loops
reading it.
