---
kind: question
---
# A `[changelog.category-components]` row naming no Component is accepted, so its category is admitted in no changelog

## Summary

`resolve` of the `[changelog]` table, in `path@model@src/changelogs/table.rs`, keeps a
`[changelog.category-components]` row that names no Component, `W = []`, and phase 1 raises no
complaint over it. Every entry of that category, in every crate's changelog, then has no place in
the assembled changelog: the `changelog` check reports each, and `index`, `index --staged` and
`check --fix` refuse over the first. Whether phase 1 should refuse such a row is not decided.

## Details

### What

- Reproduced with the debug `klarch` built from the commit that gives the changelog's causes of an
  omitted entry their texts in `model`, over a mock of two Components `a` and `b`, a manifest with
  `[changelog] categories = ["A", "W"]` and `[changelog.category-components] W = []`, and
  `- W, patch: a workflow change` under `## Next release` of `a/CHANGELOG.md`. `klarch index`
  exits 2 with:

  ```text
  error: a/CHANGELOG.md:9: the category `W` is admitted for no Component by [changelog.category-components], and this is the changelog of `a`, and the assembled changelog would omit it. Nothing was written.
         add this Component to the category's row
  ```

  and `klarch check` reports the same statement at `a/CHANGELOG.md:9`.
- The cause: `resolve` inserts the row's kept Components, `kept`, whatever their count, and
  `ChangelogTable::admits` reads an empty list as admitting no Component.
- The texts of the case are those of `NoPlace::texts`, in `path@model@src/changelogs/render.rs`,
  named in prose per `issue@model@a-rust-item-named-in-prose-has-no-checked-form`: they state the
  empty row in words and give the one repair that can be done, so the finding is no longer an empty
  list of Components with a repair whose first branch cannot be done. What stays open is whether
  the manifest should be refused before any changelog is read.
- Not established: whether any project wants a category declared and admitted nowhere, such as one
  reserved for later use. No project on the owner's machine is known to declare one; not searched.

### Why it matters

A row naming no Component makes its category unusable in every changelog, which a reader of the
manifest alone does not see, against `design@model@changelog-entry-categories`, under which a
category's row says which Components' changelogs may hold it. A refusal in phase 1 would name the
row where it is written; today the reader meets it at each entry, in each crate.

### What would close it

A ruling, under `skill@knowledge-architect-design`, between refusing an empty row in phase 1, with a
finding on the row and a test, a stricter manifest check placed on its branch as
`primer@branch-commits` says, and keeping it accepted, with the reason recorded where
`design@model@changelog-entry-categories` states the row.
