---
kind: defect
---
# One changelog crate's unusable `Cargo.toml` also raises the findings of a project with fewer changelog crates

## Summary

In a project that declares two changelog crates, one whose `Cargo.toml` the changelog checks
cannot use, unreadable, kept out by a `[walk]` row, missing or with no `[package]`, is no changelog
crate for the run. The `changelog` check then reports, beside the correct finding on that
`Cargo.toml`, the root `CHANGELOG.md`'s preamble as stale and the assembled file as one to delete,
"since the project has fewer than two changelog crates"; and `index` writes no refusal and leaves the
assembled file as it was.

## Details

### What

Reproduced by the adversarial reviewer of the branch on the writers' refusal repairs, over the
two-crate project `current` in `path@testing@tests/changelog_checks.rs` builds, with
`lib/Cargo.toml` set to `[package]\nname = 3\n` and staged:

- `check` reported three findings: the `Cargo.toml` one with its reason; the root `CHANGELOG.md`
  preamble, asked to drop its sentence that names `ALL-CHANGES.md`; and `ALL-CHANGES.md`, asked to be
  deleted since the project has fewer than two changelog crates;
- `index` exited 0, wrote no refusal, and left `ALL-CHANGES.md` unchanged: `refusal` in
  `path@model@src/changelogs/refusal.rs` returns at `assembled(manifest)?` while one crate is read,
  before its arm on a `Cargo.toml` it cannot use;
- the same chain was reported for a `Cargo.toml` kept out by a `[walk]` row, missing, or holding
  `[lib]` alone.

A writer who follows the two extra findings and then repairs `lib/Cargo.toml` meets the opposite
preamble finding. Not reproduced on the main branch before that branch; that branch changes neither
the preamble check nor the stale-assembled check.

### Why it matters

Two of the three findings name a repair that is wrong for the project as declared, against
`design@check@finding-names-the-repair` and `goal@documentation-stays-consistent`; the writer is sent to
undo the assembled file the project declares.

### What would close it

The checks that count the changelog crates count those `[changelog] components` declares where a
`Cargo.toml` is unusable, or report nothing on the preamble and the assembled file while such a
trouble stands, as `design@model@assembled-file-not-overwritten` already has the writers refuse;
with a test over that project in `path@testing@tests/changelog_checks.rs`, shown to discriminate by
`cargo x mutate`.
