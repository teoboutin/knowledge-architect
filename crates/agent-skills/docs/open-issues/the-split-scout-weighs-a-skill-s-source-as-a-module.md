---
kind: design
---
# The split scout weighs a skill's source as a module, though a skill is never the target of a split

## Summary

`agent@knowledge-architect-code-split-scout` reported the source of the planning skill,
`path@agent-skills@content/skills/planning/SKILL.md`, as a unit that holds the size signal of the
module guidelines, because a whole read of it was refused. A skill, its source or its installed
copy, is never the target of the scout's split: its boundary is one activity, per
`skill@knowledge-architect-agent-configuration@where-text-goes`, so splitting it is a design
question about the shipped set, never the relocation a module split is. The scout's text does not
limit the size signal to units of code.

## Details

### What

The instance: the scout dispatched at the design audit of slice 2 of the milestone on review
rounds, `spec@fewer-review-rounds@session-carries-the-work`, on 2026-12-06, at the commit "[plans]
The owner's report and argument on the cost of orchestration, added to slice 2's decided design".
Its "Entry 1" was the planning skill's source, which step 3 of the slice edits: "File content
(25631 tokens) exceeds maximum allowed tokens (25000)". The scout weighed the signal against a
split itself: the installed copy, `path@agent-config@skills/knowledge-architect-planning/SKILL.md`, reads
whole, the source being over the cap only by its `%%` comment lines, which the build strips; a
skill's boundary is one activity; and a fragment is for a text several installed texts apply whole,
per `design@agent-skills@shared-text-fragment`, so it is no way to cut one skill. The dispatching
session then had to weigh the signal again, and found it ruled already by the owner's ruling D4 at
slice 1's design audit, that the planning skill and the design skill work as they stand.

A skill, source or installed copy, is not a target the scout's split serves: splitting a skill
changes what activity each part covers, which is more than a relocation, and cutting it into
fragments, though possible, is not the use fragments are meant for, as the owner reported.

The texts involved:

- the scout's section "What to read" reads "each module and each Component it writes into, changes
  or adds to", and a brief's file list holds every file the work writes, skills included;
- the module guidelines, `path@agent-skills@fragments/module-split.md`, which the scout hosts,
  state "Size has one role: a file a session cannot read whole in one pass is a signal", in a list
  of signals about code;
- a skill's shape is decided under `skill@knowledge-architect-agent-configuration` and, in this
  repository, by the heads of `register@agent-skills@design` on the shipped set.

Suspected mechanism, in one sentence: the scout reads every file the work writes into as a module,
because nothing in its text limits the module guidelines to units of code; it is the mechanism of
`issue@agent-skills@the-split-scout-weighs-the-size-of-a-changelog`, met on a skill.

### Why it matters

Each such entry spends a weighing in the scout and again in the dispatching session on a file whose
split no move can make, at every design audit of work that edits a large skill: the planning skill's
source is over the cap, and the installed design skill is near it. It strains
`design@agent-skills@code-split-scout`, which has the scout read the code a planned piece of work
touches, and `design@agent-skills@module-split-guidelines`, whose signals are written for code.

### What would close it

A change to the scout's text, in its section "What to read" or beside the module guidelines it
hosts, under `skill@knowledge-architect-agent-configuration`, stating that the scout weighs the
units of code the work writes into and never an agent-facing text, a skill, an agent or a primer,
its source or its installed copy; one change can close this entry and
`issue@agent-skills@the-split-scout-weighs-the-size-of-a-changelog` together. Or the owner's word
that no text is needed.

### Re-entry point

The next change to `path@agent-skills@content/agents/code-split-scout.md` or to
`path@agent-skills@fragments/module-split.md`, or the owner's word.
