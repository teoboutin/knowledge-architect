---
kind: design
---
# No checked form cites a level-three subsection or a numbered point inside a section of a skill, an agent or the primer

## Summary

A skill, an agent, the primer and the root `CLAUDE.md` are citable down to a level-two section.
A citation of a point inside one, such as an entry test, a loop step or a numbered point, stays in
words, and nothing checks it. In one session, three such citations went stale or were wrong from the
start, and only a reviewer reading by hand found them.

## Details

### What

- `design@model@section-homes-carry-slugs` gives every level-two heading of a skill, an agent, the
  primer and the root `CLAUDE.md` a slug, and `design@model@harness-kinds-cited-without-anchor`
  cites them, as `skill@<name>@<slug>`. A level-three heading carries no slug, and a numbered point
  of a list carries none.
- Citations in words in the installed text, for example: "conditions 1, 3 and 4" of the tripwire
  standard in `skill@knowledge-architect-planning@acceptance-criteria`; "A load-bearing gap of point 2" in
  `skill@knowledge-architect-plan-execution@working-a-slice`; and "loop step" numbers across the design skill, citing the steps of `skill@knowledge-architect-design@discussion-loop`; and the goal standard's eight rules cited by number in the goal reviewer: "Rule 4", "rules 1 to 3 and 5 to 8" and "rules 1 to 3 or 5 to 8" in `agent@knowledge-architect-goal-reviewer@the-modes`, the rule column of the table of findings and "a citation rule 8 refuses" in `agent@knowledge-architect-goal-reviewer@what-to-report`, and "rule 1", "rule 2" and "rule 6" inside `agent@knowledge-architect-goal-reviewer@the-goal-standard` itself.
- Citations by a rule's opening words, in `path@agent-skills@fragments/head-writing.md`, which
  points to a rule of `path@agent-skills@fragments/head-shape.md` hosted in the same texts, in
  another section of each: "as the rule that opens "The slug and the title do not mislead" says" and
  "by the rule that opens "Give the decision a slug anchor""; and in the slice on the rules on heads
  of the milestone on review rounds, the term "the test of one decision of the partition step" and
  the rules "on what a head stands on and on what else a head holds", named by their words because
  the section that hosts each differs per host and a fragment holds no slug.
- The case, this repository's agent-configuration-entities milestone: three citations in words
  went stale or were wrong from the start; a fidelity reviewer reading by hand found them.
- A project's own skill, cited by number from inside itself: `skill@klarch-release` numbers its
  steps and cites them as "step 9", "steps 2 and 4 to 8" and "step 11", among others. In this
  repository's session on the dev profile and CI, 2026-12-02, P3 of its project file, a new check
  and a failure case could not be added as steps of their own, since each insertion renumbers the
  steps those citations name; the session opened an existing step with them instead. It proposes
  citing the steps by section or by the step's name.
- The one heading level a register's entries sit at, `design@model@an-entry-is-a-heading-at-the-register-level`,
  concerns defining entries, not citing sections.

The suspected mechanism, in one sentence: the citable unit is the level-two section, and the
installed text argues and cross-refers at the level of a point inside one.

Re-entry point: the next change to `design@model@harness-kinds-cited-without-anchor` or to
`design@model@section-homes-carry-slugs`, or earlier on the owner's word.

### Why it matters

A citation of a numbered point is a pointer `cargo klarch show` does not list and `check` does not
judge, so renumbering a list or moving a test silently falsifies every citation of it, against
`goal@design-is-recorded-with-its-arguments`. A new form changes
`design@model@harness-kinds-cited-without-anchor` or `design@model@section-homes-carry-slugs`.

### What would close it

A design discussion under `skill@knowledge-architect-design` that chooses among: a checked form for
a point inside a section; a convention that each such point is a heading with a slug, which
multiplies slugs in every skill; or keeping the citations in words, recorded with its reason.
