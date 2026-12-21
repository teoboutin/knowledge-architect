# Review: "How will this method work alongside others?" (author.md, working tree vs HEAD)

Reviewer stance: an adopting project's author who wants to add a project
method that must be combined with the bundled ones. Independent of the
author's plan notes and other reviewers. The plan files were not read.

## Subject

- `crates/methodology/src/handbook/bundle/author.md`: new H2 section
  (59 lines, the source includes a `%%` comment) inserted between "How
  will readers know when to use the guidance?" and "What must the reader do?".
- `.knowledge-architect/handbook/methods/author.md`: the generated copy.
  Apart from the stripped `%%` line, it matches the source. Expected
  differences such as fragments and link rewriting also appear.
- While I worked, the working tree gained changes to
  `crates/knowledge/docs/design/methodological-knowledge.md` and
  `crates/methodology/docs/grounding/workflow-experience.md`. I did not
  review those. I only checked that `design@knowledge@methods-together`, the
  target of the new `%%` comment, now exists (line 334). At the start of the
  review it was missing. It is no longer a finding.

## Verdict in brief

The section teaches a genuine gap. Earlier text in the chapter covers
pointers and routes for a single method. Nothing covered how several methods
contribute to one choice or how a result from one activity gates another. The
section handles dependencies without adding procedure. "Until that choice is
settled, the developer can still prepare examples" and "Requiring all design
to finish ... would delay the very discovery" teach partial ordering and
reopening rather than strict stages. That is the right lesson, and it agrees
with design.md's "Keep exploring as new questions arise".

It has one consequential gap for adopting projects (F1), one moderate
proportionality risk (F2) and some redundancy and wording issues.

## Findings

### F1 — Consequential: the lead it asks for usually cannot go "where the difficulty arises" in an adopting project. The channel that can carry it goes unmentioned.

Passage (source lines ~191-195): "Someone starting from design might never
think to look for a method called 'interpretation'. Give them a lead where
the difficulty arises. For example, 'When two readings would change which
inputs we accept, use the interpretation method ...'"

Generation facts:
- `crates/methodology/src/handbook.rs` `assemble()` appends every addition
  to the end of the target page under `## Project addition · <id>`. A
  project cannot insert text into the body of bundled `design.md`.
  `references/handbook.md` confirms this: "An addition follows the existing
  text. It cannot remove a shared passage."
- The generator owns everything in the handbook directory. An edit to the
  generated `methods/design.md` disappears at the next `generate`.
- `assembly.catalog()` puts every method's one-line `description`, project
  methods included, into the root AGENTS.md list. Every session sees that
  list when it starts. The bundle already relies on it for combination.
  `record`'s description reads "Use before any change, alongside design
  and ...". That description is a combination lead.

Consequence: in the section's own example, the interpretation method is a
project method and design is bundled. An adopting author who follows "give
them a lead where the difficulty arises" has three options:
1. Edit the generated design.md, which is silently lost.
2. Put the lead in an addition at the end of design.md, which the
   designer may read only after deciding.
3. Not recognise that the AGENTS index description is the main place where
   a designer meets the project method before the difficulty arises.

The earlier section (lines 167-169) says that an addition comes at the end
and suggests the project introduction. It is about an addition changing an
earlier choice, not about cross-method leads. A reader is unlikely to
connect the two sections. Neither author.md nor references/handbook.md says
that `description` is delivered in the index or explains how to write it as
an occasion.

Suggested direction (not prescriptive): state where an adopting project can
place such a lead: the project method's index description written as an
occasion, an addition to the method where the difficulty arises with a
reason to read it early, or the project introduction. Also say what each
reaches. Example: the interpretation method's description could read "Use
when two readings of an external specification would change behaviour,
including during design." Check also whether worker roles see the index.
See uncertainty U1.

### F2 — Moderate: the section reads as a walkthrough to perform for every method or addition, with no proportionality cue

The section opens with imperatives: "Follow one real example through the
work. At each choice, ask who makes it ... Try entering the example from
another task." The third subsection adds "Read the chapter straight through
... Then try the passage from the point of view of someone who receives
only a worker brief or returns to the work much later." The table adds
"Read each assembled role".

Elsewhere the chapter scopes its questions explicitly. Lines 36-38 say:
"Use them where the choice is difficult. They require no written assessment
of each passage". The cost section (133-152) warns that a procedure can
waste effort even when every step has a purpose. The new section has no
equivalent cue. Recent commits on this branch (745094b77, f12f5e998) deal
precisely with advice that comes to read as orders.

Concrete case: this repository's `additions/rust.md` is two sentences
attached to implement. Its author should not need to trace one example
through every activity, enter it from review repair and reread every
assembled role. Yet nothing in the section says when this depth pays off.
Examples include a new project method, a moved responsibility, a
result that gates another activity or a lead that crosses a method
boundary.

Consequence: a conscientious author of a small addition, or a reviewer
using this chapter as criteria (review.md tells reviewers to judge with the
authoring method), may treat the walkthrough as owed. The section would
then add procedure, the opposite of what it teaches. This is a risk, not an
observed failure.

### F3 — Minor: the combination example leaves out the combination the handbook itself prescribes

"Design helps the owner judge the consequences and identify what a future
contributor will need to understand." In this handbook, identifying what a
future contributor needs belongs to record. design.md says "Read recording
alongside this method so you can recognise valuable knowledge". The record
description says "alongside design". The example shows three methods
contributing but gives design a role that record plays. A reader learning
how to state "what each contributes" sees a slightly blurred division in
the model example. Naming record, or limiting design to the owner's
judgement, would make the example demonstrate its own advice.

### F4 — Minor: redundancy with adjacent sections increases reading cost

- "Give a cue when it matters" in table row 4 restates "How will readers
  know when to use the guidance?" (lines 156-160).
- "Someone who receives only a worker brief" now appears three times
  (56-57, 163-165, 215-216). "Read the assembled method/role" appears twice
  (167, 220).
- The table's plan-retirement example duplicates plan.md line 99 ("Before
  retiring a plan, ask what would become hard to recover tomorrow"). That
  is consistent but adds no new information.

The chapter grows from about 340 to 399 lines. The third subsection, "How
will the explanation reach each reader?", is mainly a delivery checklist
that overlaps the existing delivery section. Merging it, or pointing back to
that section, would shorten the chapter without losing anything. This is
partly an editorial preference. The duplication itself is factual.

### F5 — Editorial: the bold defined terms are not used again

"**Combination**" and "**Chaining**" are defined and then never used
again, either in the chapter or in the handbook (grep finds no other uses;
architecture.md's "combinations" means something else). The question
headings already carry the distinction. Bold definitions suggest
vocabulary the reader must hold. Keep them only if other methods or the
record will use the terms.

### F6 — Editorial: "fragment" appears without a route

Table row 1 says "Share a fragment ...". This is generator vocabulary,
explained only in references/handbook.md (linked at the top of the chapter,
not here). I checked feasibility. Project fragments resolve in project
roles and in project additions, including additions to bundled roles
(`project.rs` Expander, separate catalogs per `handbook.rs` header). The
advice is therefore achievable for an adopting project. A short link would
help someone who enters at this table.

## What holds up (checked against sources)

- Row 2 ("Direct the reviewer to the governing method in the checkout
  under review") matches review.md: "The reviewed commit supplies the role,
  including project additions", and the instruction-review assignment
  points the reviewer to the authoring method.
- Row 4's cue matches an existing plan.md passage. The partial-summary
  paragraph matches the chapter's "What survives an edit?".
- The bundled design.md opening is itself a good instance of the advice: it
  says when to use investigate, record, plan and author from within design.
  The new section's advice is consistent with how the bundle already works.
- The anti-procedure stance in "What depends on the answer?" is sound.
  It names the result, what depends on it, what can proceed
  meanwhile and what sends you back, without prescribing stages.

## Coverage and uncertainties

- Read the whole generated chapter. Diffed source against generated output.
  Read the generator's assembly code (additions, catalog, fragments), the
  handbook reference, review.md, design.md's opening, plan.md's retirement
  passage and the bundle and project methodology.toml files.
- I did not run generate, the checker or any gates (per brief). I did not
  read the branch plans or the newly modified design subject's reasoning.
- U1: I did not verify whether managed workers see the root AGENTS.md index
  in their checkout, which depends on the harness. If they do not, F1's
  index channel reaches sessions but not brief-only workers. The section
  should then say so.
- F2 is a judgement about likely reading under the project's conditions.
  There is no observed case.
