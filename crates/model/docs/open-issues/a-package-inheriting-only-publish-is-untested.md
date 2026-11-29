---
kind: todo
---
# No test builds a package that sets its own `version` and inherits only `publish`, so a mutation of that inheritance survives

## Summary

`inherited`, in `path@model@src/changelogs/crates.rs`, resolves a package's inherited fields from
its workspace only where at least one field is inherited. Its condition for `publish`,
`package.publish == Field::Workspace`, can be replaced by `false` and every test still passes: no
test builds a package with its own `version` and `publish.workspace = true`. Under that mutant, such
a package keeps an unresolved `publish`, and is dropped from the changelog crates with no finding.

## Details

### What

- The mutation, in fn `inherited` of crates/model/src/changelogs/crates.rs, inside the array
  `inherits`:

  ```
  -        package.publish == Field::Workspace,
  +        false,
  ```

- Recorded with `cargo x mutate run`, `--build "cargo test -p knowledge-architect-model --no-run"`:
  "mutation applied to crates/model/src/changelogs/crates.rs", then SURVIVED under
  `cargo test -p knowledge-architect-model`, in the repairer's worktree on the tip of slice 5 of
  the per-crate changelogs. The adversarial reviewer of that slice's review before the merge
  measured SURVIVED under `cargo test --workspace` too.
- The other fields are covered: the same reviewer's mutation of `package.version == Field::Workspace`
  into `!=` is caught by `a_component_is_a_changelog_crate_where_cargo_would_publish_it`.
- This repository is not affected: every crate under crates/ inherits `version`, so `inherited`
  resolves every field. Not established: how a package that inherits `publish` alone is read under
  the mutant past the claim above, which the reviewer reported and nobody has traced.

### Why it matters

`design@model@changelog-crates-are-listed-or-published` reads an inherited `publish` from the
workspace Cargo uses. A regression in that reading drops a published crate from the changelog
crates, so its changelog is never judged and its entries never reach the assembled file, and no
test reports it.

### What would close it

A test in crates/model/src/changelogs/crates.rs over a workspace whose `[workspace.package]` sets
`publish = false` and a member that sets its own `version` and `publish.workspace = true`,
asserting that the member is no changelog crate, with the mutation above recorded as caught.
