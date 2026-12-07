---
kind: design
---
# Whether a step that a recorded decision adds to a procedure is an instruction about how an agent behaves, which two installed reviewers read two ways

## Summary

The admission standard admits "an instruction about how an agent behaves" only on evidence from
real use, per `design@agent-skills@behaviour-additions-need-real-use`. It does not say whether a new
step of a procedure, an act a recorded design decision adds for its result, is such an instruction.
Two installed reviewers gave divergent verdicts over one such step, and two heads argue exceptions
as if a new step were inside the rule. A confirmed reading of two acts is repaired, per
`design@agent-skills@confirmed-finding-never-left-to-judgement`; the repair sets the head's scope,
which waits here for a design discussion.

## Details

### What

**The instance.** W2 of the retrospective workflow file
2026-12-01-knowledge-architect-version-lockstep-kept-klarch-workflow. A branch added one step to a
project skill of this repository, at each release to list the crates with no changelog section for
the version, stated by a design decision the owner approved. The agent-facing-text reviewer judged
it no instruction about how an agent behaves, as a hard case, since "the rule guards against fixes
for lapses that are only predicted"; a searcher of the record search graded it the same way. The
design-conformance reviewer judged it inside the rule, since heads elsewhere argue exceptions for
steps that add an act, and reported the missing exception as a conflict. The session argued an
exception in the commit message.

**The texts.** `path@agent-skills@fragments/admission-evidence.md`, delivered in
`skill@knowledge-architect-agent-configuration@admission-standard` and in the intake's standard:
"**An instruction about how an agent behaves is added only on evidence from real use**". The
agent-text reviewer's definition, `path@agent-skills@content/agents/agent-text-reviewer.md`: "**For
an instruction about how an agent behaves**, find its evidence in the diff's commit messages".
Neither states the scope.

**The two readings.**

1. Outside the rule: the head says "The rule is scoped to an addition about how an agent behaves
   because its argument is that a predicted behaviour is unreliable evidence"; a step decided for
   its result stands on its decision's argument, not on a predicted behaviour.
2. Inside the rule: `design@agent-skills@staged-check-before-each-commit` and
   `design@agent-skills@installed-skill-takes-precedence` each argue an exception to the head for a
   step that adds an act, which reading 1 would make needless.

**Suspected mechanism**, in one sentence: the rule's scope is stated in its home only by its
argument, while the reading that a step adding an act is inside it lives only in the heads that
argue exceptions, so a reviewer who reads the rule alone and one who reads the heads diverge.

**Re-entry point:** the next change to `design@agent-skills@behaviour-additions-need-real-use`, or
the design discussion of
`issue@agent-skills@an-instruction-that-asks-for-a-code-change-may-owe-the-failures-it-can-cause`,
whichever comes first.

### Why it matters

It strains `design@agent-skills@behaviour-additions-need-real-use` and
`design@agent-skills@no-two-installed-instructions-contradict`: until the scope is stated, a review
of a branch that adds a step gives a verdict that depends on which reviewer reads it, and a session
either argues an exception no rule asks for or omits one a reviewer asks for.

### What would close it

A discussion under `skill@knowledge-architect-design` that states, in the admission standard's
fragment and in the head, whether a step a recorded decision adds is an instruction about how an
agent behaves, and rewrites or keeps the two exception heads to match.
