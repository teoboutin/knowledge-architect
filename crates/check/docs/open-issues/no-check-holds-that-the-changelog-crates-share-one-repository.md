---
kind: todo
---
# No check holds that a project's changelog crates declare one `repository`

## Summary

`klarch changelog <package>` reads, in a consuming project, every package of the resolved graph
whose `repository` equals the named package's. A crate of the publishing project whose `repository`
is absent or spelled otherwise is never read, so a pin move misses its Migration entries, and no
check of the publishing project reports it.

## Details

### What

- The selection is `design@query@changelog-selects-by-repository`: without `--package`, every
  package of the graph `cargo metadata` resolves whose `repository` equals the named package's, and
  the named package alone where it sets none. The comparison is of the strings, in `select` of
  `path@query@src/changelog.rs`.
- The publishing project's checks of `[changelog]` read each changelog crate's `Cargo.toml` through
  `cargo-reader`, its `repository` among the inherited fields, in `inherited` of
  `path@model@src/changelogs/crates.rs`; a search of `path@check@src/` and
  `path@model@src/changelogs/` for `repository` finds no check that compares the values across the
  changelog crates.
- In this repository no crate is missed today: every crate under crates/ sets
  `repository.workspace = true`, which `path@knowledge-architect@Cargo.toml` sets once.
- The case was the acceptance criterion of the milestone on per-crate changelogs that the command
  prints every Migration entry of the range from every crate of the consumer's graph, which watched for a pin move that missed a Migration entry, such as one in a
  crate whose `repository` is spelled otherwise. At the milestone's leaving it was judged as a
  recurring cause: a script can compute the case in the publishing project, so it is a check to
  write, not a tripwire; in a consuming project the miss is silent to the session that misses it.

### Why it matters

A changelog crate missed by the selection hides every entry of it from each consumer's pin move,
against `design@query@changelog-selects-by-repository`, whose argument is that the rule reaches
every crate a project publishes from one repository. A consumer that misses a Migration entry of a
stricter check meets a failing check without its repair; one that misses another Migration entry
meets nothing at all.

### What would close it

A check of the `[changelog]` family that reports a changelog crate whose `repository` is absent or
differs from the others', designed under `skill@knowledge-architect-design` since it adds a finding;
or a design discussion that argues why none is needed, such as a project whose crates are published
from several repositories on purpose.
