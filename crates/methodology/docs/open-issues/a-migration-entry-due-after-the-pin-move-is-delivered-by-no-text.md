---
kind: design
---
# A Migration entry whose act is due at a moment after the pin move is delivered by no text at that moment

## Summary

Pin changes read Migration entries.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

skill “knowledge-architect-setup / moving-the-pin” commits "the pin, the installed files and the
repairs together", and says nothing of a Migration entry that gives its act a later moment. The
0.11.0 entry asking a plan under way for its list of touched heads "before its next design audit"
was such an entry: the design audit reads that list and writes none, so no text delivered the act
at its moment, and two adopting projects carried it in two different ways.

## Details

### What

The entry, in file “CHANGELOG.md”, section 0.11.0: "a plan document under way when the
pin moves, whose work is not yet harvested, adds to the section "What is already decided" of each
live slice's spec, or of the spec, the heads its harvest will touch without reversing or rewriting
them, each as a reference, before its next design audit, which dispatches the design-record auditor
over them".

The texts at the two moments: step 4 of skill “knowledge-architect-setup / moving-the-pin”, above; and
point 2 of skill “knowledge-architect-plan-execution / working-a-slice”, "Dispatch
agent “knowledge-architect-design-record-auditor” over the heads the slice's or the spec's work or
harvest touches, as skill “knowledge-architect-plan-execution / splits-and-heads” says", where the
list is drawn at planning.

Instances:

- W1 of the retrospective workflow file 2026-12-01-ventus-pin-move-0-11-klarch-workflow: the session
  left the list to each slice's audit; two reviewers flagged that the pin commit's message listed
  "the repairs the Migration entries ask for" without this one, and the message was amended to name
  the deferral.
- W1 of 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow: no slice was under way; the session wrote
  a reminder into each of the project's four open plan documents by hand, and a reviewer found one
  ambiguous against the document's other instructions.

The rivals:

1. Step 4 says that a Migration entry giving its own moment is no repair of the pin commit, and the
   commit message names each such entry. Nothing reads the message at the later moment.
2. Point 2 writes the list first where a plan has none. Every plan written under 0.11.0 or later has
   the list, so the sentence serves only older plans and stays after the last of them leaves.
3. A Migration entry states an act due at the pin move itself, such as a line written into each
   plan under way, so no later moment needs a delivery: a rule of how this repository writes its
   entries, `design@knowledge-architect@changelog-entries`, with no change to the installed skills.

**Suspected mechanism**, in one sentence: the pin move carries every Migration entry as a repair of
one commit, and an entry whose act belongs to a later piece of work has no text at that work.

**Re-entry point:** the next Migration entry whose act is due at a moment after the pin move, or the
next change to step 4 of skill “knowledge-architect-setup / moving-the-pin”, whichever comes first.

### Why it matters

An adopting project that crosses such an entry carries its act by hand or not at all, against
`design@knowledge-architect@adopter-upgrades`; both projects that crossed 0.11.0 did, one through a
repaired commit message, one through four hand-written reminders.

### What would close it

A discussion under skill “knowledge-architect-design” that keeps one of the three rivals, or
another, and writes it into the setup skill, the planning skill or
`design@knowledge-architect@changelog-entries`, or records why none is kept.
