---
kind: design
---
# A gap met after a slice's design audit has two routes, the audit's sorts or the session's judgement

## Summary

The design skill sends a decision met inside work a plan document plans to the plan-execution skill's
section on working a slice, and that section sorts a gap only at the design audit. A gap met at a
later step that defeats a premise of an `approved` thread is load-bearing under the audit's sorts,
which stop the slice for a full design session, while the primer's rules let the session apply a
source at once and rewrite the thread with the work going on. One session took the second route.

## Details

### What

The texts:

- `path@agent-skills@content/skills/design/SKILL.md`, section "A decision met during work":
  "**Inside work a plan document plans**, it lands in that work, as
  `skill@knowledge-architect-plan-execution@working-a-slice` says";
- `skill@knowledge-architect-plan-execution@working-a-slice`, point 2, "The design audit", which ends with
  "Sort each gap:", and whose load-bearing sort says "A gap that defeats a reason, a premise or a
  criterion a thread closed `approved` or `argued` rests on needs the full session." No later point
  of the section sorts a gap;
- `primer@owner-word-premise`: "An answer of the owner on a reading or a fact gives way to its
  source", which "applies at once".

The instance, in a project that uses the workflow, checker 0.10.0 (W3 of
2026-11-27-thaum-cost-parts-klarch-workflow): at step 1 of a slice, after the audit's commit and the
owner's rulings, the agent recording a reading found that the external specification's text
defeats the premise of a thread the owner had approved, an approval of the session's default. The
session applied the text at once, citing the primer, had the thread and two claims rewritten, kept
an independent step running, and offered the owner a full design session, which the owner did not
answer. The file calls the route defensible and says that neither text states which applies once
the audit is past. At that version the design skill held no pointer to the planning skill for a
decision met inside planned work; the pointer was added later, with the design skill's bounded
path.

The suspected mechanism, in one sentence: the pointer sends the case to a section whose sorts are
worded for the audit, so a session reads them as applying, or as silent, and the two readings
differ in whether the slice stops and whether the owner is offered a full session.

The shapes:

- the file's proposal: point 2's "Sort each gap" covers a gap found at any later point of the
  slice, the part of the work that rests on it waiting as the sort says; one instruction added;
- the design skill's pointer narrowed, so that a decision met after the audit takes the primer's
  routing, `primer@question-authority` and `primer@owner-word-premise`, with no sort; it leaves an
  approved thread's defeated premise without the full session the audit would give it;
- no change, the two readings left to judgement.

What decides between the first two: whether a premise defeated after the audit owes the same full
session as one defeated at it, on which `design@agent-skills@design-audit-checks-fit` and
`design@agent-skills@bounded-work-found-unbounded-moves-to-the-full-path` bear. Not established:
what a record search on the fix returns; the intake did not run one.

Re-entry point: the next slice that meets, after its audit, a gap that defeats a premise of a
closed thread, or the owner's word, for a design discussion under
`skill@knowledge-architect-design`.

### Why it matters

The same gap stops the slice for a full design session when the audit meets it, and is rewritten
by the session with the work going on when a later step meets it, so what the owner is offered
depends on when the gap is found, against `goal@the-owner-decides` where the full session is the
owner's to hold.

### What would close it

A discussion under `skill@knowledge-architect-design` that picks a shape above, recorded in the
head that carries it, and the plan-execution skill's section on working a slice and the design skill's
section "A decision met during work" worded so that a gap met after the audit has one route.
