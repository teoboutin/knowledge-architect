# How did we discover what the project is for?

The owner wants to recover how we examined our own foundations while
we can still discuss that experience together. The early exchange
survives in [the first discussion archive](README.md#where-to-recover-the-discussion).
Use the L numbers on messages. Question numbering started more than once.

The branch foundations-and-audit starts with investigation. The handbook
and goals remain unchanged. Discuss what to teach other projects separately
from whether an actual commitment here needs reconsideration.

## What prompted the work

At L27209 the owner was responding to a proposed classification of
principles. The discussion turned to whether the goals constrained
choices nobody meant to reserve. Read the old collection in docs/goals/
before “Adopt the revised foundations and reconnect dependent decisions”.
Compare the resulting docs/goals.md and its later revisions.

The project already had goals and a method for writing them. The
possibility that applying that method again would reproduce the problem
mattered. Compare the retired plan's foundations-activity chapter with
the present reference and the opening of the Foundations reviewer brief.

## First cases to examine together

- **Can we explain a goal without binding its explanation?** At L27209
  the owner suggested a goal might be something one cannot defend.
  At Q39 (L27936) they distinguished having a reason from needing
  justification by a higher project goal. A test that removes everything
  one can argue for could remove the owner's purpose itself.
- **What could still disappoint the owner?** At Q101–102 (L32118),
  even equally good understanding through explanations afterwards
  would leave something missing. The owner wanted to participate.
  Asking how deeply they needed to understand the implementation then
  distinguished component interfaces and verification from every
  function body. Compare Q226 and the whole proposed goal home.
- **What would a change of wording allow someone to do?** At Q41,
  two different implementations could both be acceptable. A reviewer
  needs a case where readers disagree about what the project owes.
  Try the reverse too. Could two readers pick the same design for
  different reasons that come apart in the next redesign?

## The question the old procedure left open

In November an agent drafting goals for a new CLI skipped the request
for the owner's own account. The retrospective separated that lapse
from a harder problem. The owner reported that they could not have
stated the intent at the outset. They formed it on seeing what the
draft implied. A table applied the criterion to every crate and exposed
a reversed default. A list of exclusions invited correction.

Read W1 in the 6 November cli-on-top workflow analysis in
docs/retrospective-reports at the parent of 2295bd4d1. The resulting
issue considered showing consequences while asking about intent,
adding an earlier discussion, or letting review bring it out later.

The owner eventually agreed to omit the extra discussion. Component
goals had gone away, drafts would be thinner and the owner would
still see the reach of a draft. See the goals-at-the-root milestone
at the parent of 0701be4dd, especially arguments 61 and 64. In
v0.12.0 the goal-setting skill still showed what a draft required,
allowed and ruled out, after independent review.

By December the owner wanted to reconsider drawing out intent.
The issue opened in 1b8b51989 records how even a test for what to
keep in the record came to look like a binding purpose. The owner
now recalls several prompts coming from difficulties in other projects.
Treat these as leads. We have evidence for a recurring concern and
tentative responses, with little design of a separate discussion.

### What the participation case adds

At Q59 (L28697) the owner saw nothing missing for the time being.
At L32088 they came back with a possible success they would reject.
The owner could get every requested feature while knowing almost
nothing of how the software worked. They had already identified
participation as important before the agent proposed Q101.

Q101 then removed the other loss. Suppose an explanation afterwards
gave exactly the same understanding. Would the owner still want to
participate? Yes. Q102 explored what understanding should cover,
and Q226 separated participation from authority and visibility.

This gives us two different things to teach. Someone can develop
a purpose by imagining what success would feel like. Once a purpose
appears, a comparison can distinguish it from its usual benefits.
A list of known purposes alone gives little help with the first.
Neither case establishes that an extra mandatory round would help.

### How showing consequences can backfire

The Ventus shared-service analysis of 4 December at 471d7f334,
W1, reports six draft rounds where the suggested response to review
findings was to add a sentence to a goal. The owner later judged
the goals too precise. A team can reach a sensible answer to a case
without wanting to bind later designers to that answer.

When a case surprises someone, try asking what the surprise exposed.
Was it a purpose they now want protected, a technical premise to
investigate, or a promising way to address the case? A decision on
one of those questions can leave the others open.

## Recover purposes and reconcile existing commitments

At L27722 the agent had already read the existing register. The
proposal was to regroup the discussion by what the project should
enable and then compare it with the old goals. This changed the
organisation of the inquiry without claiming an independent reading.

The two directions protect against different mistakes.

- Starting from the owner's uses can reveal purposes with no entry
  to prompt a review, as in the participation case.
- Starting from the old text can recover an obligation hidden inside
  the solution. A linked website served exploration and independent
  publication. Q38 (L27860) confirmed publication still mattered.

See the Prior goals table in the project-foundations plan at b587c252d.
The old linked-site row gives one starting point and two destinations
in the candidate list. A mechanical substitution of one citation for
another would lose that distinction. Follow the actual use.

For a new project there may be no old commitments to reconcile.
Try the first choice the owner faces and ask what a different answer
would cost them. Whether that works with little experience of the
problem remains to be tested.

## Independent investigations

Claude investigators compared the archived conversation with the
handbook and goals as integrated in PR 175. They had access to the
same text archive, copied locally as target/foundations/discussion.md.
Treat proposals in their reports as leads. The branch has made no
decision on changing goals or the handbook.

- [Discovering purposes](material/foundations-investigation/elicitation.md)
  traces the questions and limits of each comparison. One correction
  to its Q20 account matters. At Q564 (L43690) the owner explicitly
  agreed that recovery remains a separate undertaking an adopter
  chooses. See `design@knowledge-architect@development-scope`.
- [Classification and authority](material/foundations-investigation/classification.md)
  traces what earlier readers caught when a change to the record
  silently changed who could decide. See also the
  [review at the time](material/foundations-review/foundations.md).
- [History of goal setting](material/foundations-investigation/history.md)
  compares earlier review practice and the instructions adopters get.
- [Current commitments](material/foundations-investigation/alignment.md)
  finds no clear reversal. Keep the two orchestration goals distinct
  when returning to the parked question in [Investigation](investigation.md).
  The introduction deserves a separate reading. Q61 explicitly
  settled priorities. Lack of a slug cannot turn those into suggestions.
  Could readers distinguish them from the explanation of how our two
  kinds of knowledge reinforce one another?

## Audit follows separately

The owner has further ideas to discuss before design. Earlier leads
include the roadmap immediately after Q102, the cost of starting a
large audit, pruning before deeper examination and iterating over small
batches. Compare the actual [migration method](migration-method.md)
and the existing audit reference. The migration can supply evidence
without prescribing a process for every audit.
