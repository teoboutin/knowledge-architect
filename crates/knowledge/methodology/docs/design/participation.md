# Who decides and who verifies

An agent can investigate a choice without being entitled to settle it.
The same distinction applies within a team of agents. A worker can
supply evidence while the main session remains responsible for judging
it and bringing consequential choices to the owner.

## Working with owners and agents `group:working-with-owners-and-agents`

### Choose the main session for judgement `##main-session-model`

Choose the main agent for its ability to investigate an unfamiliar
problem and challenge a premise. Following a response format tells
us little about either ability. Delegate bounded work within the
worker's abilities and verify the conclusions that matter. See
`assumption@independent-engineering-judgement` for what the methods
entrust to the main agent.

### Routine operations can proceed without continuous approval `##routine-tool-permissions`

Requiring a person to stay through every edit and test defeats the
reduction in supervision sought by `goal@extensive-agent-assistance`.
Under `assumption@routine-agent-access`, a method can suggest an
unattended investigation. The environment can permit a publish
command even when the owner has reserved the decision to release.
Teach contributors to check the authority for the action separately.

### Reconcile a worker before releasing its checkout `##worker-lifetime-delivery`

Reusing a slot discards edits. A worker can return an answer while
another process is still using the slot. Keep process supervision and
lease reconciliation independent of report quality. The operator
provides isolation and accounts for processes outside the managed scope.
Recover the original operation before considering a new paid request.

**Relies on:**

- `design@methodology@routine-tool-permissions`
- `design@worktree-pool@release-relinquishes-the-slot`

### Verify claims in proportion to what depends on them `##at-least-one-independent-verification`

The owner reports recurring lapses in self-verification. Neither a
successful exit nor a report accepted by a parser proves accuracy or
coverage. Check source evidence before acting on a worker's consequential
claim.
The main session can do this. A wrong confirmation can cause a bad edit.
A wrong refutation can hide a defect. Examine doubtful dismissals as
well as accepted findings. An independent reading that adds no new claim
need not trigger another round of verification. Ask what remaining
uncertainty would change the decision.

## Design discussion with the owner `group:design-discussion-with-the-owner`

### Decide which choices to discuss `##fork-choice-in-weak-form`

#### How can approval leave the owner out?

While redesigning reviewer instructions here, the agent offered four
short choices. The owner accepted all four and immediately pointed out
that no discussion had taken place. The answers expressed preferences.
They gave the owner little chance to examine the assumptions, change
the comparison or discover what the design would mean in use.

Distinguish authority, participation, visibility and discretion. An
owner can delegate authority and still value understanding the design
through working on it. A later account makes a decision visible but
cannot restore that opportunity. Requiring a ruling on routine details
would consume the time that makes participation in consequential
choices possible. See `goal@owner-participation-in-design` and
`goal@extensive-agent-assistance`.

#### What does the discussion rely on?

A willing team may disagree about who can approve a release. Someone
with clear authority can also leave a question unanswered. The first
case calls for clarifying who decides. In the second, asking more
people for an answer could bypass the person who reserved the choice.

#### The project can identify who decides a reserved question `assumption:identifiable-authority`

We expect a project to have a person or group able to establish its
direction and settle the choices it reserves. Authority can vary with the
question. The person in a conversation may need to consult someone else.

Design, setup and decisions about irreversible actions rely on being able
to reach the appropriate owner when a decision is needed. An answer can
take time. A question may remain open indefinitely if the owner sets the
work aside. Work that depends on the answer can wait while independent
work continues.

If contributors repeatedly cannot identify who can decide, or owners give
incompatible directions, examine how the project assigns authority and
communicates decisions.

#### Owners and agents cooperate in pursuing the project's purposes `assumption:cooperative-participants`

We design for owners who engage in good faith. They can challenge an
agent's reasoning, reject its proposals, change priorities, forget a
constraint or end a discussion without warning. An owner can also decide
that a question is no longer worth pursuing.

We also expect agents to pursue the work in good faith. We can
give reviewers the instructions from the revision under review.
They can still misunderstand a brief or overlook a defect. We need
independent judgement and safeguards against accidental interference.

The owner recalls early methods accumulating instructions about
how to proceed if an owner refused or changed direction. Designing
for an adversarial owner drew attention away from understanding
what the owner wanted.

Good faith lets us rely on ordinary discussion to clarify intent and correct
misunderstandings. It leaves no basis for treating silence as agreement
or assuming that an owner catches every mistake.

The methods need a useful response when cooperation pauses. They need
not extract an answer or keep a process moving against the owner’s wishes.
If work repeatedly stalls even with willing participants, examine what
the method asks them to do and whether progress really depends on an
answer.

#### Which part of the choice belongs to the owner?

Distinguish a fact the agent can investigate, a choice the owner
reserved and an opportunity for participation. Reviewers in thaum
found a question that asked the owner to choose between a behaviour
the text required and one it forbade. Explain a conflict and ask about
reopening the commitment if there is reason to change it.

Delegation of a design choice does not by itself authorize an irreversible
act. An approval of an agent recommendation supplies neither additional
grounds nor a permanent reservation. Preserve the reason, the scope
and any express limits so a future session can challenge the choice
without casually reversing it on the next change of perspective.
A false premise discovered during implementation can undermine an
approval. Pause dependent work and reopen the affected choice. Obtain
a new ruling where the owner's intent or a reservation is at stake.
Timing alone changes neither discretion nor authority.

An unanswered proposal leaves the owner's position open. Attributing
it to the owner could turn an ordinary exercise of discretion into a
constraint on later work. Waiting for an answer on every proposal
would surrender the discretion the owner delegated. Teach the agent
to identify who can decide and to preserve the actual grounds.

#### What weight should an earlier decision carry?

The owner has seen agents count reversing a recorded choice as a cost
in itself, especially during implementation. A better alternative can
then disappear before anyone discusses it. An explicit promise to a
user or a reason discovered in use deserves weight even if the earlier
approval adds none.

Compare the designs under the same conditions first. Then ask what
a transition would disrupt and when it would be worth undertaking.
Even a large documentation rewrite can be staged. If the work must
wait, preserve the opportunity and the circumstances that would make
it worth pursuing. Otherwise the cost of updating the record can
keep the project committed to the solution it happened to record.

### What can a contributor repair along the way? `##incidental-repairs`

#### Small discoveries can disappear between tasks

The owner saw agents mention a small defect in passing, judge it too
minor for an issue and leave it unfixed. A future contributor had to
find it again. A false statement left in documentation can do more
harm still. Another session may accept it as a premise for a decision.

Make straightforward corrections when the evidence is readily
available. When the discrepancy merits attention but the right answer
is unclear, preserve the observation without demanding a diagnosis.
An inventory of everything encountered would spend attention even on
discoveries nobody needs to recover.

#### What can a reviewer establish from the diff?

The v0.12.0 primer, “Something met outside the task”, used a diff
that explained its own correctness as a test for incidental repairs.
It also excluded any change in behaviour, decisions or test outcomes.
A nearby authoritative source can make a correction just as easy to
check as a self-contained diff. A test can start passing precisely
because the correction restored the established behaviour. Conversely,
one word can change what a project promises while every test stays
green. Keep the question about evidence separate from the question
of authority.

#### What belongs in this contribution?

An error that undermines the requested result needs attention even
when it lies in another component. Explicit limits on the assignment
still hold. A separate repair can be well understood yet delay the
work or make its review harder. Weigh those consequences and preserve
a worthwhile discovery for later when handling it now would cost too
much. Use `design@methodology@fork-choice-in-weak-form` to decide
when a choice needs the owner.

Put this distinction alongside changing activities in the main
session's introduction. A direction to read a method before editing
code can otherwise sound like permission to undertake the edit.
A worker's assignment still determines what the worker may change.

### How can one task improve the next? `##improvement-opportunities`

#### A successful task can hide the cost of repeating it

A contributor moving documentation may work out how to update
citations without altering quoted material. The result can be correct
while the next contributor still has to discover the same traps.
Instructions about maintaining a tool in Implementation miss readers
who can complete the migration entirely as a documentation edit.

Success can also depend on a technique nobody else knows to try.
Waiting for someone to report a problem misses that opportunity.
Ask the main session to identify improvements across activities while
it can still explain what made a difference.

#### How far should the contributor take the idea?

Give the main session a way to recognise repeated work, missing
knowledge and useful techniques in the shared introduction. Leave
the comparison of maintenance costs and reuse to Implementation.
A retrospective can explore why a method helped or hindered the work.

The contributor can raise an opportunity without deciding its priority,
building a tool or writing a retrospective. Otherwise a responsibility
to learn from experience can expand every assignment or produce a
report even when the work revealed nothing worth pursuing.
See `design@methodology@incidental-repairs` when a discovery also
calls the current result into question.

### Let the investigation determine how many alternatives to consider `##structure-the-flow`

#### Give proposals the same opportunity to improve

The owner might bring an observation and a tentative solution while
the agent has already explored several refinements of its own proposal.
Comparing those versions directly rewards the attention given to one
side. Develop a workable version of each, including adaptations that
would answer objections. Treat an explicit ruling as a decision within
its scope. Agreement needs no invented disagreement.

Discuss the criteria as well as the solutions. For example, asking
which procedure ensures every review step happened would have hidden
a better question for this project. Which important aspects of the
work have independent readers actually examined? Changing the criterion
changed the design of the method.

A technical observation can change the comparison. A preference can
change what the owner wants even when the comparison still holds.
Explain which happened so a later reader knows what could reopen the
choice. The dialogue in Design shows how explaining a proposal can
also prompt the owner to supply knowledge neither participant realised
was relevant.

#### Keep the exchange open

A menu makes a practical selection easy. Used for substantive choices
it can suggest that the useful answers are already known. Prefer
ordinary conversation and bring a few related questions together
with their reasoning. Follow an answer that changes the problem even
when this makes the remaining questions obsolete.

Test even the claim that there is no plausible rival. An alternatives quota rewards
inventing weak options and makes the chosen shape look better without testing it.
A fixed round limit can close an unresolved question just as new evidence appears.
The owner can stop the discussion or redirect the effort.

#### Why can a consistent proposal still need reconsideration?

A working document helps participants recover earlier choices
(continuity). Following a changed premise to the conclusions that
depend on it helps keep the proposal consistent. Neither operation
asks whether the whole solution still earns its complexity.

For example, once contributors can choose their own chapter, a
command can accept a chapter name instead of selecting instructions
from the state of the work. Every local decision can make sense
while the team overlooks the possibility of reading a committed
handbook without a working build.

For convergence, return to the need with today's knowledge. A changed
premise, repeated exceptions or an approaching investment can make a
fresh comparison worth the attention. A fixed interval could interrupt
a productive exchange and still miss the moment an alternative becomes
viable. An inventory of every answer would have the same blind spot.
Keep the fuller account by subject and use short conversational
summaries where a misunderstanding would redirect the work.

#### What can a change of vocabulary lose?

The owner described a Ventus design discussion that replaced familiar
terms, including “artifact” for an output declared for checking. The
project's earlier tool already distinguished those artifacts from
everything a study produces. The analysis of W1 in
the Ventus setup-to-protocol-design workflow retrospective of 1 December 2026 under docs/retrospective-reports
at 1c59b37d8^ describes how
the generic language of the goals carried into the protocol. A good
word for a broad purpose can hide a distinction an interface needs.

Recover both the concept and the language people already use for it.
Preserving a distinction under an unfamiliar name still asks every
user to learn a translation. A designer may also rediscover a familiar
engineering concept without knowing its established name. Check usage
among the intended readers before naming a public operation or explaining
it in documentation. A familiar term that implies the wrong contract
can mislead them. Prefer a precise phrase in that case.

When two cases call for different treatment, naming the distinction
lets participants reason about further cases. Giving it a type can
prevent an invalid operation. These are separate benefits. A question
number can locate an exchange without naming a new concept, and a
useful concept can improve a discussion without becoming a type.
Naming every topic obscures the difference between open questions,
settled choices and different approaches to the same problem.

### What can a premortem reveal while the design can still change? `##design-premortem`

#### Give the design every chance to work

Asking what might fail can produce a list of coding mistakes and
leave the proposal itself unexamined. Assume faithful implementation
and follow an ordinary use through to the disappointment. In the
record search design here, examining the combined volume of individually
reasonable reports exposed how much one reader would have to handle.
The arrangement of the work was open to change even if every reader
did an excellent job. See the record-search-workflow deliberation,
argument 35, at the parent of 8c994ace2.

A proposal needs enough detail to trace a consequence. Waiting until
all choices are settled can make the insight expensive to use. Offer
the technique when a direction becomes plausible and let the question
determine whether to investigate a premise, revisit the need or change
the design. A plausible failure alone establishes neither its frequency
nor the value of preventing it. See `design@methodology@tripwire-admission-test`
for when a warning would help a future reader.

#### Recognition and acceptance are different judgements

A proposal to omit corrected mistakes from retrospective reports here
identified a risk of hiding recurring problems in instruction delivery.
Independent plan review prompted a change to preserve the recurrence.
See the slips-are-no-findings specification, premortem row 2, at the
parent of 9f2abcf47. The designer had already foreseen the failure.
Another reader could
still challenge how much the lost information mattered.

When accepting a risk carries the design, give an independent reader
room to assess its consequences. Asking only whether the designer
considered the risk would miss the very judgement worth questioning.
These cases show what the technique can uncover. They give no estimate
of how often it pays to repeat it.

### How far should a technical discussion reach? `##technical-understanding`

#### An interface can promise more than the implementation can know

A caller who lost an answer may ask to retry. Whether that means
retrieving a stored answer or paying for another operation depends on
what survives an interruption and what the caller can identify. An
owner choosing a retry command in isolation could miss that distinction.
An implementer discovering it later could silently decide who bears
the cost of uncertainty.

Follow an ordinary use and vary a consequential condition together.
Tracing who knows what at each step exposes both the missing evidence
and the point where a different interface could improve the design.
Use the same case to discuss how the implementation will be checked.
A test of a retry decision can supply a simulated observation that
the real system has no way to make.

The depth that serves `goal@owner-participation-in-design` varies.
For a scientific computation a practical approximation can change
the interpretation of the result. The owner may need to understand
the algorithm and the evidence of fidelity without reading each
function. A fixed inventory of implementation details would spend
discussion time regardless of what the owner needs to judge.

#### An example can be the only expression of a commitment

A command invocation can show an agreed public spelling alongside
an arbitrary identifier. Treating every detail as binding can make
an implementer distort the solution to fit a mistaken sketch. Treating
the whole example as illustrative can leave two implementers free
to produce incompatible commands.

For example, in the worktree pool planning retrospective of 5 December
2026 (W2, analysed under docs/retrospective-reports at 1c59b37d8^),
the session reported that a reader trying to implement the
plan identified eleven gaps. The command properties had been discussed
but the flags and output remained illustrations. The owner endorsed
stating agreed interfaces explicitly in the design.

State the consequential properties beside the example while participants
can clarify them. Carry that distinction into the plan. A reader can
then correct incidental details and recognise when a discovery instead
calls the agreement into question. An unmarked example alone cannot
settle the matter. Recover the agreement and check caller expectations.
Even a new command without callers may already have an agreed interface.
