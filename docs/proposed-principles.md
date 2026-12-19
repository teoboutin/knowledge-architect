# How we make design choices in knowledge-architect

These principles guide choices that recur across the project. Each explains
what to examine and how it can change a decision. A particular case can
justify a departure. Explain which consideration carries more weight and
why. If the same objection keeps arising, reconsider the principle itself.

## Choosing a design

### P1. Judge alternatives on their merits and decide when to change separately

Ask which design would best serve the project's purposes if we were choosing
today. Examine the existing design's reasons, the experience of using it and
the consequences of each alternative under the same conditions. Count any commitments
created by an earlier approval. Prior approval alone adds no cost to reversal.

Then examine the transition. Identify actual losses, risks, effort and ways
to stage the change. Rewriting a large record can affect the schedule.
That effort alone gives no reason to abandon a better design. Preserve the
opportunity and what would make it worth pursuing.

### P2. Judge a failure under the conditions the design relies on

Describe how the failure arises and what someone stands to lose. Ask whether
it can happen in ordinary use, including interruptions, mistakes and unusual
but valid inputs. Check the actual dependency before dismissing a case as
outside the intended conditions.

For example, owners can leave a question unanswered. Keeping dependent work
pending protects their authority. Trying to make an unwilling owner answer
would add work to every discussion without improving that protection.

When a proposal also serves other conditions, weigh its benefit and cost.
A cheap safeguard can be worth keeping. A useful extension can justify
broadening the conditions we support. An unaddressed hypothetical alone
does not establish a defect.

### P3. Keep the scope of a decision clear

When an owner proposes a solution, identify what they want to achieve, what
they have chosen and what they expect to be true. Test technical premises.
A preference can settle a choice without proving any factual claim.

When new evidence challenges a decision, name the premise it changes and
trace the consequences. Bring a conflict with a goal or a reserved choice
to the owner. Reconsider delegated decisions on the strength of the reasons
now available. Silence about a proposed interpretation supplies no approval.

## Preserving knowledge

### P4. Preserve what helps a future contributor decide

Imagine the next change to this subject. What would a capable contributor
be likely to misunderstand, repeat or undo without the knowledge in question?
What unnecessary constraint might they infer if we keep it? Use both answers
when deciding what deserves a place in the record.

Keep an explanation together where readers need to see how its parts
interact. Split it when those parts are useful or likely to change
independently. Make enduring knowledge recoverable with the version it
describes. Preserve evidence of how a discussion unfolded separately when
it has continuing investigative value.

### P5. Preserve uncertainty when recording reasons

Distinguish what someone observed, what a source claims, what we inferred
and what someone chose. Preserve the limits that could change a later
reader's conclusion. If we cannot recover why an implementation took its
present shape, say what we know and leave the reason open.

A convincing justification devised today can support a new decision.
Attributing it to the original decision would give future readers false
confidence about what was examined then.

### P6. Give structure and citations a concrete use

Before requiring a field, classification or relationship, show what a
contributor or tool can do with it. Ask what could be missed if it were
absent and what a mistaken declaration would cause. Check whether a tool
can actually establish the property a reader might infer from its verdict.

Cite a source where it supports a particular inference, helps someone find
needed context or lets a tool follow a meaningful relationship. Test the
link by asking what the reader learns from following it. Preserve useful
relationships when repairing broken references. Remove empty ones.

### P7. Give each maintained claim a clear home

Identify where a change to the claim must be made. Prefer directing readers
there or deriving the other presentations from it. A reference beside a
handwritten restatement cannot keep the two in agreement.

Keep a local explanation when it gives a particular audience something
useful, such as the consequence for an adopter. Check what happens if the
underlying claim changes. If every reader must still look it up before using
the explanation, reconsider what the restatement saves.

## Shaping the methodology

### P8. Use tools for predictable work and agents for judgement

Break an activity down far enough to distinguish what a tool can establish
from what requires interpretation. Let tools collect changes, identify
references, run checks and make evidence accessible. Give agents the
questions that need exploration, comparison or judgement.

For example, a tool can list every changed decision. A reviewer can judge
whether its rationale still holds and look for a decision the author missed.
Requiring the author to declare that all decisions were considered adds
little evidence either way.

### P9. Distinguish a responsibility from a useful technique

Identify the failure a proposed requirement would prevent. Try a different
way of accomplishing the same purpose, including on a smaller task. If the
alternative works, teach when the technique helps and leave room to choose.

A session should consult the relevant method. Make clear which outcomes
matter, which steps are essential in their own right and why. Before making
a technique compulsory, consider the cost and exceptions it introduces for
work unlike the case in which it succeeded.

### P10. Give readers a way to reach the result

Describe an occasion the reader can recognize, a useful action and how to
interpret its result. For example, to judge whether a test distinguishes a
specific failure, introduce that failure and see whether the test detects it.

Try the instruction from the intended reader's position. Could an agent in
an adopting project recognize the occasion without our private context?
Can a project owner find out what the agent was told? If the answer depends
on a fact the reader lacks, supply the fact or a way to obtain it.

### P11. Economize the work over its lifetime

Trace where time and inference are spent. Look for repeated investigations,
paid launches to perform mechanical steps and administrative work transferred
to owners. Try removing a step, reusing an existing result whose premises
still hold or continuing the original investigation.

Check the consequences for independent scrutiny, quality and future recovery.
A second investigation can be worthwhile precisely because the first
investigator's assumptions should be challenged.

### P12. Economize knowledge and delivery before shortening expression

| Choice | Question | Example |
| --- | --- | --- |
| What to maintain | What would a future reader lose if we omitted it? | Preserve an easily checked environmental limit that a reader would never think to check. |
| What to deliver | Who needs it, and at what point can they use it? | Give a designer the relevant constraint and offer the full investigation on demand. |
| How to express it | After shortening, can readers still tell which action follows under each condition? | Keep a list when a single sentence would blur independent conditions. |

Consider all three in that order. Test discovery as well as retrieval.
A reference available on request helps only if the reader has reason to
look for it. A longer explanation delivered selectively can cost less and
teach more than compressed instructions delivered on every occasion.

### P13. Match the evidence to the claim about a method

Use controlled probes to establish harness behaviour. Observe whether an
agent takes a specific action under given instructions when the action itself
answers the question. Preserve the circumstances and avoid generalizing
from a single response.

To judge the quality of engineering work under a method, examine real project
work. A contrived assignment can make its own peculiarities determine what
looks like a success. Distinguish improvements in the resulting project
from improvements in how faithfully an agent follows a procedure.

## Engineering and verification

### P14. Verify important claims before relying on them

Identify what could establish the claim and check the relevant version,
conditions and scope. Inspect a primary source, follow a caller or run a
trial that distinguishes the competing explanations. Match the effort to
the consequence of being wrong.

Apply this to an owner's technical premise, an agent's finding and our own
record. A reviewer can identify a genuine defect while proposing a repair
that would break a more important use.

### P15. Make incomplete verification distinguishable from success

Work backwards from the conclusion a caller will draw. Identify the inputs
and observations needed to justify it. If a necessary observation fails,
make the missing coverage and its consequences visible to that caller.

A failed Git query cannot establish an empty change set. When several
causes need different repairs, give enough information to choose the right
one. Preserve partial findings that remain useful on their own.

### P16. Judge the work against the criteria that apply to it

For a review finding, identify the affected use and the evidence of a
failure. Distinguish a required correction, a challenge to the governing
criterion and an opportunity to improve the work. A reviewer can raise
all three without giving them the same authority.

Examine both what the supplied knowledge requires and what it might have
missed. Give the reviewer room to choose sources and experiments. Repeating
a routine gate is useful when there is a specific reason to doubt its result.

### P17. Protect project work when a tool changes state

Identify who owns the affected material and how it can be recovered.
Validate the intended destinations and inputs before writing. Recheck
mutable facts at the point where a stale observation could cause loss.

If the tool cannot establish what is safe, preserve what it found and
return the uncertainty for investigation. Keep irreversible decisions
with the owner. A released, verified disposable slot and an unrecognized
directory call for different treatment even when their contents look alike.

### P18. Separate execution permissions from decision authority

Ask two questions. Can the process perform the operation in the environment
the adopter provides? Who can decide whether it should happen? Permission
to run a command settles only the first.

Leave isolation policy to adopters. Account for the processes and resources
our tools control. A worker that outlives its lease can interfere with
another worker even on a machine where both are fully trusted.

### P19. Derive project-specific answers from declared inputs

Look for facts that vary between adopting projects. Establish where each
comes from. Share the computation across interfaces that answer the same
question. A check,
an investigation and a human-readable view should agree on what the project
declares even when their presentations differ.

For generated material, identify the inputs needed to reproduce it. Keep
handwritten content distinguishable so that regeneration can safely replace
what the generator owns. Test with an adopter whose layout or declarations
differ from ours.

### P20. Exercise the behaviour a consumer can observe

Choose an integration test that uses the interface a real consumer has and
exposes a failure that matters to them. Test internal distinctions directly
where the public result cannot reveal them. Before expanding an interface
for a test, identify who else needs that information and why.
