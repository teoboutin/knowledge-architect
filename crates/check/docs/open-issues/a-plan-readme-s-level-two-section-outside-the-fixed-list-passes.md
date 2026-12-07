---
kind: todo
---
# A level-two section of a plan's `README.md` that the fixed list does not name passes the check

## Summary

The planning skill fixes the level-two sections of a spec's and of a milestone's `README.md` by
title and order, and the five a slice's `README.md` owes, beside the plan sections it holds. The check reports an owed section that is missing or out of order,
and only "a section Threads or Arguments in any plan's `README.md`" among the others, per
`design@check@plan-document-sections-by-kind`. Any other extra section passes, though the skill's
list is "fixed".

## Details

### What

- The rule: `skill@knowledge-architect-planning@spec-contents`, "**The sections of a spec of specs/
  and of a milestone document are fixed: level-two headings with these titles, in this order**".
- The check: `in_order` in `path@check@src/check/registers.rs` walks the owed titles and searches
  each among the document's level-two headings after the last one found; a heading whose title is
  not owed is skipped without a finding.
- The instance: C1 of the retrospective workflow file
  2026-12-01-ventus-pin-move-0-11-klarch-workflow. A milestone's `README.md` held a section
  "## Deliberation" with only the link to its `deliberation.md`; `cargo klarch check` passed, and a
  reviewer found it against the fixed list.
- A constraint on a fix: the known titles include the sections owed under a condition no check
  reads, Fixtures, a slice's "What is already decided" and a slice's plan sections, which the head
  names; a slice's `README.md` holds its five sections and those plan sections, unordered against
  them.

### Why it matters

A plan document that breaks a clear rule of the planning skill passes the check, and only a
reviewer who reads the list against the document finds it. The check is how a session learns of a
breach before its review, per `goal@documentation-has-a-structure-and-a-model`.

### What would close it

The check reports each level-two heading of a plan's `README.md` whose title no list of its kind
names, its repair naming the list; with a test over a mock project whose milestone `README.md` holds
an extra section. The finding adds a member to `design@check@plan-document-sections-by-kind`, so it
goes through `skill@knowledge-architect-design` first, and makes the check stricter, which owes a
changelog entry of the `check` crate.
