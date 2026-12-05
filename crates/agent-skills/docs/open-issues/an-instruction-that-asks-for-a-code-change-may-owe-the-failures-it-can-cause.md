---
kind: design
---
# Whether an instruction that asks for a code change owes the failures it can cause, as a class of admission of its own

## Summary

The admission standard admits an instruction about how an agent behaves only on evidence from real
use, or on a defect provable by reading, per `design@agent-skills@behaviour-additions-need-real-use`.
The owner argued that an instruction the workflow ships which asks a project to change its code owes
the agents the failures of carrying it out without thought, even with no evidence of a defect. As a
general rule this is a new class of admission. The owner judged it could be useful but needs a
scope, since one instruction can cause many failures, and asked to keep it here for a later design
discussion, so that the change where it arose stayed bounded.

## Details

### What

**The instance.** A design discussion on finding W1 of the retrospective workflow file
`2026-12-02-thaum-split-shape-klarch-workflow`, received from the project thaum at
knowledge-architect 0.11.0, on how a module split keeps visibility. W1 reports that the development
skill says when a module is split, and not how a split keeps visibility. The discussion added to the
fragment `path@agent-skills@fragments/module-split.md` a rule that a split keeps each item's reach,
the code that can name it, and the path of each item named outside the module. That rule was
admitted on a defect provable by reading: "A move lands in commits that hold the move alone", in
`skill@knowledge-architect-planning@cutting-steps-and-slices`, allows two acts: a move that changes
no visibility marker, which may not build, and one that changes any marker it needs to build, a
widening of an item's reach included. An instruction whose words allow two acts is a
class `design@agent-skills@behaviour-additions-need-real-use` admits.

**The general rule.** During that discussion, the owner argued that an instruction the workflow
ships which asks a project to change its code owes the agents the pitfalls of carrying it out
without thought, and that this is defensible even without evidence of a defect. Taken as a general
rule, it admits an instruction that `design@agent-skills@behaviour-additions-need-real-use` refuses
today wherever no reading defect exists: a statement of a failure an instruction can cause, with no
real session that met it, predicts how an agent would behave.

**The owner's judgement on scope.** The owner judged that the rule could be useful, but that it
needs a proper scope, since one instruction can cause many failures, and asked to keep it as an
issue for a later design discussion, to keep the change on W1 bounded.

**Suspected mechanism**, in one sentence: an instruction that causes a code change carries a cost
in the project's code when an agent applies it without the conditions its author had in mind, and
the admission standard, built to stop instructions growing one predicted behaviour at a time, has
no class that weighs that cost against the growth.

**Open questions for the discussion:**

1. Which instructions it covers: those that ask for a code change, such as a module split or the
   default shape of code of `skill@knowledge-architect-development`, and whether any other.
2. Which failures count, and how they are bounded: those the instruction's own signals or reasons
   name, those met in real use, or another bound.
3. How the class relates to `design@agent-skills@behaviour-additions-need-real-use`, whether as an
   exception argued in a head of its own, as two exceptions already are, or as a change of that
   head, and to `goal@only-needed-instructions`, which gives no instruction to a case judgement
   handles well enough.

### Why it matters

It strains `design@agent-skills@behaviour-additions-need-real-use`: a session that meets an
instruction asking for a code change, and a failure it can cause that no real use has shown, has
no rule but that head, which refuses the addition, while the owner argued that such an addition is
defensible. Admitted without a scope, the class could admit every failure a session can predict for
every instruction that changes code, which `goal@only-needed-instructions` stands against.

### What would close it

A design discussion under `skill@knowledge-architect-design` that answers the three open questions
and either records the class, in a head of its own or in a rewrite of
`design@agent-skills@behaviour-additions-need-real-use`, with the admission standard of
`skill@knowledge-architect-agent-configuration@admission-standard` changed to match, or records why
it is not kept.

**Re-entry point:** a design discussion the owner opens on it, or the next change to
`design@agent-skills@behaviour-additions-need-real-use`, whichever comes first.
