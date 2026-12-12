---
kind: design
---
# A plan item named as a plain `#<id>`, inside its plan or outside it, is read by no check

## Summary

The planning skill prescribes a plain `#<id>` to name a plan item from outside its plan, and the
design skill's discussion uses the same form. No check reads that form, plain or in backticks.
So a `#<id>` is never checked: inside a plan document, where the checked item form exists, it
leaves the item "referenced by nothing"; outside, a wrong slug passes every gate, and a name that
should follow a thread to the head its harvest writes goes stale silently.

## Details

### What

Instances seen, in four retrospectives of two projects:

- This repository, the agent-configuration-entities milestone: a wrong slug written as an
  acceptance criterion's name in a harvest message passed every gate, and a reviewer caught it.
  Inside the milestone's documents, about 35 plain `#<id>` citations of a thread let
  `cargo klarch show` report the thread as referenced by nothing.
- This repository, the session that wrote the spec of the path quick fixes: the assembly carried
  the discussion's plain form into the spec, 68 plain pointers to the spec's own items. The routing
  reviewer found them unchecked, and they were rewritten as checked item references. The spec left
  unbuilt; the parent of the commit "[plans, knowledge-architect, agent-skills, check] The spec of
  the path quick fixes leaves unbuilt, on the owner's word, with the issues on it", on main,
  holds its last tree, in which two plain names of the spec's own items remain inside quotations,
  and `cargo klarch check` passed with them.
- The thaum project, on knowledge-architect 0.5.0: a doc comment in source and a sibling plan
  document cited a milestone's thread as a plain `#<thread>`. When the harvest gave the decision its
  design head, nothing reported that those citations should now name the head. The routing reviewer
  found three such sites by reading.
- This repository, the spec on head titles that must not mislead, 2026-11-22: heads still to be
  created were named inside the spec as a plain `#<slug>` equal to their threads' ids, so the
  plain form named the thread and was read by no check; the spec has left, and the parent of the
  commit "[plans] The spec on head titles that must not mislead leaves, its work landed and its
  review before the merge read", on main, holds its last tree. C2 of
  2026-11-22-knowledge-architect-owner-rulings-and-title-rules-klarch-workflow.

The forms and checks as they stand:

- `skill@knowledge-architect-planning@plans-layout`: "From anywhere else, a commit message and a
  design head included, the plan is cited whole, and an item is named in plain text with a hash
  sign". `principle@plain-text-is-no-repair` admits it.
- Inside its plan, an item is cited by its checked form, `<kind>@<plan>@<id>`, per
  `design@model@plan-item-scope`, which refuses that form from outside the plan.
- A backticked `#<id>` is read by no lint, whatever it names, per
  `design@check@hash-slug-span-read-by-no-lint`. A plain one is not read either: the lints on ids
  read no word with a hash sign before it, per `design@check@plain-word-lint`.
- The design skill now says the plan document cites its own items by their checked form. One
  plain `#<thread>` inside a plan document is prescribed: `skill@knowledge-architect-decision-recording@head-shape` states the pair
  `#<thread> → <entry slug>` in the plan document's harvest row, so a check of the inside case
  admits that pair.

The suspected mechanism, in one sentence: the one form the workflow prescribes for an item outside
its plan is the one form the checker never reads, so its correctness rests on reviewers reading.

Two rivals already lost, and a decision bears on the question; a design must answer each:

- "Citing an item of another plan", `rejected@model@cross-plan-item-citation`, not kept by
  `design@model@plan-item-scope`: item citations across
  plans "would force a design revisit of every citing plan, item by item, at the moment a plan is
  retired".
- "The retired slug reference reported whatever it names",
  `rejected@check@retired-slug-reference-always-reported`: a backticked `#<id>` is often another
  project's notation, such as an issue number. A check limited to a plan document's own item ids,
  inside that document, does not meet that argument: its set of ids is the plan's own.
- `design@check@hash-slug-span-read-by-no-lint`, by which no lint reads a backticked `#<id>`: no
  lint over a lint that reports the form, which no goal ranks, is the owner's ranking, on a premise
  the owner reported, that a slip such as a thread's name written as a backticked `#<slug>` in a
  plan document is very likely caught by review. A design must say whether that premise also
  covers the inside case of this entry, or why it does not.

Re-entry point: the next change to `design@check@hash-slug-span-read-by-no-lint`, or the owner's
word. The re-entry point before it, the next change to the head that reported a backticked `#<id>`
naming an entry, was met by the change that stopped reading that form, which left this entry open
for the owner's ruling on the inside case.

The earlier re-entry point, a change to `design@model@plan-item-scope`, was met by the change that gave the finding on an item cited from outside its
plan a repair giving the name, "and name the item beside it in plain text as #<id>", after a thaum
session met that finding three times on one branch and named the item in words the third time, as
its retrospective reports, analysed at the intake of 2026-10-24. The repair now advises the one form
the checker never reads; the discussion this entry asks for weighs that.

A candidate shape the owner raised, while the lint on a backticked `#<id>` was removed: changing
the notation a design discussion names a thread with, to one that a check reads or that no writer
takes for a reference. The discussion this entry asks for weighs it beside the forms above.

### Why it matters

A wrong or stale item name in a commit message or a design head is a pointer nobody revisits,
against `goal@design-is-recorded-with-its-arguments`. No tripwire watches it:
`tripwire@model@candidate-rule-silence` watches the silence of a backticked span meant as a
reference, and leaves out the backticked `#<id>`, whose silence
`design@check@hash-slug-span-read-by-no-lint` decides. A finding on a plain `#<id>` changes that
head.

### What would close it

A design discussion under `skill@knowledge-architect-design` that decides at least the inside case:
whether a plain `#<id>` in a plan document that names one of that plan's own items is reported, with
its checked reference as the repair. And that decides, or records as left, the outside case: a plain
`#<id>` matching a live plan item in a file outside the plan. A test plants each decided case.
