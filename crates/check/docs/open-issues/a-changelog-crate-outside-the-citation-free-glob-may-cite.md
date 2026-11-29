---
kind: question
---
# A changelog crate whose changelog no citation-free glob matches may hold a reference, and the assembled changelog copies it

## Summary

The changelog checks read the changelog of every changelog crate, while the citation-free level
`all` reaches a file only through a glob of `[walk.citation-free]`. Nothing ties the two sets
together. In this repository the glob matches the CHANGELOG.md of each directory of crates/, so a changelog crate whose
directory is outside crates/ would hold a reference, resolving, with no finding, and the assembled
root CHANGELOG.md would copy it. Should the checker read every changelog crate's changelog at the
level `all`, or report one that no glob of that level matches?

## Details

### What

- The row in knowledge-architect.toml: `all = ["crates/*/CRATES-IO.md", "crates/*/CHANGELOG.md"]`
  under `[walk.citation-free]`. It follows the directory layout. The changelog crates follow
  `[changelog]`: here every Component whose `Cargo.toml` Cargo would publish, per
  `design@model@changelog-crates-are-listed-or-published`.
- Reproduced by the adversarial reviewer of the review before the merge of slice 5 of the
  per-crate changelogs, and again in the repairer's worktree, on the slice's tip:
  1. remove the line `publish = false` from tools/xtask/Cargo.toml;
  2. write tools/xtask/CHANGELOG.md with the preamble of crates/mutate/CHANGELOG.md, the package
     name replaced by `xtask`, then `## Next release` and one entry whose text holds a backticked
     reference to an existing design entry of `check`;
  3. run `cargo klarch index`, then `cargo klarch check`.

  `check` exits 0, `PASSED: no findings`, and the regenerated root CHANGELOG.md holds a section
  `#### xtask` with the reference in it.
- Today the state needs a second decision to change: the only Component outside crates/ is
  xtask, and `design@knowledge-architect@xtask-crate` keeps it unpublished.
- The same gap holds in any project that declares `[changelog]`: a changelog crate's file is
  citation-free only where the project wrote a matching glob.
- Ruled out: the removed xtask test `every_published_crate_carries_the_root_changelog`, which
  looked only under crates/, never guarded this.

### Why it matters

`design@knowledge-architect@changelogs-hold-no-citation` states that each crate's changelog is
matched by a glob of the level `all`, since a changelog is read where no reference resolves. That
holds of this repository's crates by the layout alone. A changelog crate outside the glob ships a
reference that names nothing to a consumer, and no check reports it.

### What would close it

A ruling, through the design skill, between three shapes: the checker reads every changelog
crate's changelog at the level `all` whatever `[walk.citation-free]` says, with a test over a mock
project whose changelog crate sits outside the glob; a finding of the `changelog` check on a
changelog crate whose changelog no glob of the level `all` matches; or nothing, the glob being the
project's to keep, with the reason in the commit that deletes this entry. Each of the first two
shapes makes the checker stricter, so it is placed on its branch as `primer@branch-commits` says.
