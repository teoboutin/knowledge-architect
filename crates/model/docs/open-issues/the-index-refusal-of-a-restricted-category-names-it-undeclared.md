---
kind: defect
---
# The writers' refusal of an entry whose category is restricted to another crate says the category is not declared

## Summary

`cargo klarch index` and every other writer of the assembled changelog refuse a crate's changelog
holding an entry of a category `[changelog.category-components]` restricts to another Component.
Their message, built for `Omitted::Entry` in `path@model@src/changelogs/refusal.rs`, says "the
entry's category is none the manifest declares for `<component>`", the same message as for a
category `[changelog] categories` does not declare at all. A reader takes it for a misspelled or
missing category, where the repair is to move the entry or widen the category's row.

## Details

### What

- Reproduced by the adversarial reviewer of the review before the merge of slice 5 of the
  per-crate changelogs: a `Workflow` entry written in crates/check/CHANGELOG.md, where
  knowledge-architect.toml has `Workflow = ["agent-skills"]` under `[changelog.category-components]`.
  `cargo klarch index` refuses with "the entry's category is none the manifest declares for
  `check`". `Workflow` is declared, in `[changelog] categories`.
- The `changelog` check reports the same entry with the right reason, in
  crates/check/src/check/changelog/mod.rs, fn `grammar`: "the category `Workflow` is restricted to
  `agent-skills` by [changelog.category-components], and this is the changelog of `check`", and a
  repair naming both moves.
- `Omitted::Entry` covers three cases with one message: an undeclared category, a category not
  admitted for the crate, and an entry with no tag in a classed version (per
  `design@model@assembled-file-not-overwritten`). Only the first reads true under it; for the
  second, "declares for" can be read as true only by taking the restriction for a declaration.
  The message for the third case was not reproduced: not established.
- The repair the refusal gives is `OMITTED_REPAIR`, the same as for a line the parse could not
  read.

### Why it matters

A refusal names its repair, per `design@model@assembled-file-not-overwritten`, so a session acts on
its message. A wrong reason sends it to `[changelog] categories`, where nothing is missing.

### What would close it

The refusal distinguishes the cases, as the `changelog` check does, naming for a restricted
category the Components its row admits, with a test in refusal.rs over a manifest that restricts a
category, asserting the message.
