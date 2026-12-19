---
kind: todo
---
# The setup asks no question on the actions a project reserves to its owner, so a project states none until a session stops short

## Summary

Verify setup elicits project-specific owner reservations beyond the baseline authority rules.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

primer “question-authority” leaves to each project which further actions, such as a merge, it
reserves to its owner. No installed step asks the project to state it, and
skill “knowledge-architect-setup” asks nothing on it. Two projects stated nothing until their
sessions stopped short of an act the owner wanted done, and each owner then had a sentence
written into the root `CLAUDE.md`.

## Details

### What

The texts, on main at `v0.11.0-412`:

- file “content/PRIMER.md”: "Which further actions a project reserves to its owner,
  such as a merge, is the project's to state."
- file “content/skills/setup/SKILL.md”, section "The root CLAUDE.md": the file holds
  the primer's import line, the project's rows of the knowledge table and the skill prefix; no
  sentence of the skill names the reserved actions.

Instances:

- W3 of the workflow file 2026-12-04-ventus-shared-service-rescope-klarch-workflow, an adopting
  project pinning 0.11.0: the owner reported that earlier sessions stopped after a merge without
  pushing; the harness pushes only when asked, and no text of the project asked. The owner had a
  merge procedure added to the project's root `CLAUDE.md`: merge and push without asking when
  nothing waits for the owner's word.
- This repository, the commit "[knowledge-architect] The root CLAUDE.md authorizes the review and
  the merge of a finished branch once nothing waits on the owner's word": the owner reported that
  sessions paused before the review and the merge to ask; this repository had stated nothing for
  them.

The proposal of the first file: the setup asks the owner at adoption which actions after a review,
merge, push and release, the project reserves, and records the answer in the root `CLAUDE.md`. Two
points it leaves open:

- a project already set up meets a new setup step only through a Migration entry of the version
  that adds it; whether one is owed for a question that changes no rule recorded content meets is
  a decision of its own;
- which acts the question names: `goal@owner-direction-and-authority` excludes a push from the actions that
  cannot be undone the owner decides, and the harness asks before an act that reaches a shared
  branch unless the project authorizes it durably, so the question may be what the project
  authorizes rather than what it reserves.

### Why it matters

Each stop costs the owner an intervention in a session whose work was done, in two projects so far.
decision “questions-go-to-their-authority” gives the statement to the project and no
step of the workflow delivers the question, against `goal@usable-development-methods`, under which an
adopting project finds what to do in the documentation it already reads.

### What would close it

The setup skill asks the question at adoption and records the answer where the project's
instructions live, with the Migration entry the decision gives an already set-up project, decided
under skill “knowledge-architect-design”; or a ruling that a project keeps noticing for itself,
with the reason.
