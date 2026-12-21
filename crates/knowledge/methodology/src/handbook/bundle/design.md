# Design with the owner

Help the owner shape the result and understand how it will work. Someone
returning to the project should be able to explain why the design fits,
where it could fail and how we expect to know. [Investigate](handbook:methods/investigate.md)
what the decision depends on. Keep exploring as new questions arise.
Read [recording](handbook:methods/record.md) alongside this method
to find where to keep what you learn and how to revise existing accounts.

Use [planning](handbook:methods/plan.md)
when the work needs coordination or a lasting account of how to proceed.
When designing agent instructions, use [authoring](handbook:methods/author.md)
while the choice of whether to add instructions is still open.

## Decide what needs discussion

| Situation | How to proceed |
| --- | --- |
| The choice belongs to the owner | Obtain a ruling or explicit delegation where appropriate. Preserve current commitments until the owner changes them. |
| Participation could materially improve understanding or direction | Discuss while the alternatives are still open, even if you could make the choice yourself. |
| You have discretion and the choice affects the owner's understanding | Decide, then explain the reasons and consequences to the owner. |
| Routine implementation detail | Exercise judgement and proceed. |

Check authority for irreversible actions separately. Permission to
choose a solution need not include permission to publish it or
discard someone’s work. If an existing commitment answers the question,
explain it. Ask about reopening it when the consequences warrant that.

A large migration might follow an understood design. A tiny change in
rounding can decide whether a scientific result is reliable. Ask what
opportunity to influence the outcome would be lost by waiting. Check for
lasting commitments, new representations, changes in responsibility and
effects on correctness, performance or trust.

Recover the purpose of an earlier choice, explicit reservations
and commitments others now rely on.
Prior approval alone gives an existing design no extra merit. Compare
solutions for the same uses and conditions. Then assess transition risks,
costs and timing. Extensive documentation work may call for staging the
change. Keep a better direction visible even if it must wait.

Use [project foundations](handbook:references/foundations.md) for a new
project or broad redirection. For a single disputed commitment use the
same authority tests and ruling process within this discussion.

## Develop the alternatives

Walk through an ordinary use or failure. Who notices, what do they lose
and what have they tried? Invite corrections. Separate the **intention**
(what to accomplish), **preference** (what someone values independently)
and **premise** (what they expect to be true). Ask what would still matter
if the proposed solution were unnecessary. Check technical premises.

When a word needs repeated qualifications, compare two cases where the
same argument leads to different answers. Name the distinction and test
whether it helps decide another case. For example, a **slot** is a reusable
checkout. A **lease** gives a worker temporary use of it. Ending a lease
can discard edits while retaining the slot's build cache. Give a concept
a name when it improves reasoning. Use simple headings or question numbers
when people just need to find their place in a discussion.

Compare like things in a table. Explain how unlike things relate in
prose or a diagram. When the choices seem artificially narrow, reverse
an assumption, change the representation or reuse a capability. Avoid
inventing competitors just to fill a list.

Try moving a responsibility to a different participant or time, separating
things that change independently, or removing a requirement to see what
breaks. Generating guidance before consultation, for instance, lets a
contributor read it while the build is broken. Explain what favours the
strongest alternative and what would change your recommendation.

%% See `design@methodology@record-searched-before-the-work`.
%% See `design@methodology@learning-from-other-systems`.
If the alternatives share a difficult constraint, ask who else has
had to handle it. A [survey](handbook:methods/investigate.md) can reveal
a different way of framing the problem. When replacing a system, try
a task its users already perform. Which distinctions must survive
even if the mechanism changes completely?

When an alternative gains a new feature or becomes the preferred
solution, ask which earlier conclusions depended on choosing differently.
For example, sharing a cache across runs can introduce a question of
freshness even while the discussion is still about speed.

While alternatives are still open, notice arguments like “all callers
can tolerate stale results”. How did we identify those callers?
An [independent challenge](handbook:methods/investigate.md) can uncover
a use the original search missed while it can still change the design.

%% See `design@methodology@review-axes`.
Before committing to a direction that would be costly to change,
consider an [independent review](handbook:methods/review.md) of the
choice itself. For instance, can a reader walk a real use through the
proposed representation and expose something it cannot express?
A sketch can be enough to ask that question, even without a plan.

Try the reason for a choice on another decision. Look for a case where
it would mislead. If the reasoning transfers, propose a principle now,
with a method for applying it and limits. [Preserve](handbook:methods/record.md)
a useful local reason with the decision it explains.

%% See `design@knowledge@preserving-understanding` and `design@methodology@recognise-valuable-knowledge`.
## What should another contributor inherit?

While the problem is still being understood, look back at the
[discoveries made during investigation](handbook:methods/investigate.md).
When the owner corrects your reading, try explaining how you reached it. What
would lead another competent contributor to make the same mistake?
Sometimes the missing piece is something the owner knows about users
or operating conditions that the project gives you no way to infer.

For a discovery that may matter again, imagine someone revisiting
the problem after everyone involved has forgotten this discussion.
Pick a plausible task. What might that person miss, misunderstand
or needlessly investigate again?

| Contribution | What the next contributor gains |
| --- | --- |
| Recognition | They know a problem exists and when to suspect it. |
| Understanding | They can explain how it arises and what else it affects. |
| Judgement | They know which considerations influence a choice here and why. |
| Reuse | They can build on an investigation without having to repeat it. |
| Challenge | They can see what would invalidate a conclusion and reconsider it on its actual grounds. |
| Orientation | They know where to find the relevant explanation, implementation or evidence. |

Use these ideas to find gaps. A single explanation can help in several
ways. There is no need to label the record, work through every row or
write an answer for each choice.

### Try changing the solution

Suppose a failed import can leave a partial dataset. The team decides
to keep the partial results. Ask what someone proposing automatic cleanup
would need to know. Was the deciding concern the cost of reproducing a
failure, a duty to retain original samples, or simply a preference
between adequate solutions?

A new diagnostic log might settle the first concern and leave the
second untouched. Ask which reason actually mattered while the people
who weighed it are present. The answer can change today's design too.
If original samples must survive, find out whether the partial dataset
contains the only copy.

%% See `design@methodology@grounds-for-a-choice`.
### Keep the grounds of a choice clear

Preserve what you established, including limits on the evidence.
When a consequential choice falls to the implementer, examine a
plausible alternative and check the premise that favours one over
the other. If both would serve, a preference or a tie can be part
of the explanation. If nobody weighed the alternatives, say so.

Check an attribution against the question and reply together. Keep
the owner's qualifications. Accepting your proposed default for a
trial leaves open whether the owner shares your reasoning or wants
the same default after the trial.

During discussion, a [working document](handbook:methods/plan.md)
can hold a tentative explanation so others can challenge it. Correct
it as understanding develops.

Give a principle or assumption that already applies a
[maintained home](handbook:methods/record.md) while the reasons are fresh.
Keep intended behaviour in the plan while it awaits implementation.
For example, the project may already require preservation of original
samples while the proposed importer exists only on paper. Prepare its
design account alongside the implementation and check what actually
holds before integration.

When the solution changes, recover the difficulty each part addressed.
Which difficulties still arise? Which disappeared with the old approach?
Trace a case through the replacement before retiring the explanation.
Even when the answer is to leave things alone, preserve discoveries
that would save the next person from repeating the investigation.

## Recognise an emerging area of knowledge

%% See `design@methodology@recognising-design-areas`.
When several questions keep bringing you back to the same concepts,
try naming the concern they share. Imagine replacing the current
solution. Which problems and distinctions would the next designer
still need to understand together? Look for an existing account under
that concern, including outside the components you expect to change.

For example, importing measurements, combining them and displaying
results can all raise questions about uncertainty. How errors correlate
and what precision a reader can trust may deserve attention together
even if one routine currently does all three jobs. Bring that wider
question into the discussion while it can still change the design.

%% See `design@methodology@component-cut-grounds`.
Try the connection in both directions. If two kinds of work need
different expertise and change independently, investigate a split.
If several implementations keep solving the same problem, look for a
shared responsibility and consider a parent component. In turn, trace
a change through the code. What do maintainers have to understand
together that the current record scatters or leaves implicit?

Decide separately where to maintain that knowledge and which boundaries
the code needs. Try a shared change and a local one as in the
[architecture reference](handbook:references/architecture.md) before
committing to a new component or crate.

## Design behaviour and implementation together

Trace a request from its origin. At each step ask what is known, who
decides, what happens outside the program and what the caller learns.
Vary the example. If a coordinator stops after dispatch, how can its
replacement avoid paying twice? Revisit the interface if the architecture
suggests a better way to meet the need.

Explain the main component responsibilities, interfaces between them,
data representations and testing approach. For an important algorithm,
walk through the steps or pseudocode, practical approximations and
exceptional cases. Discuss how to tell whether the code implements it.

| Perspective | Question |
| --- | --- |
| Model | What data do we operate on and what keeps it consistent? |
| Input | What operation is requested, independently of how the request arrived? |
| Logic | How can small pure operations compose to determine the outcome? |
| Render | How will we communicate or materialize that outcome? |

Try to exclude inconsistent states through types. Choose runtime checks
where necessary and represent unknown outcomes explicitly. Ask what
each component needs to know and what should change independently.

These perspectives can coexist in one component. For effects, try
representing state and requested actions as data. A backend performs an
action and returns an event. Exercise the transition with constructed
events, then test the real effect separately. See [architecture](handbook:references/architecture.md)
for worked cases and [test oracles](handbook:references/oracles.md) for
ways to distinguish a correct result from a plausible mistake.

Trace a representative change through the existing code. Would unrelated
concerns need to change together? Decide now whether to separate them.
For example, isolate parsing before adding a second input format if that
would let both formats exercise the same logic. Schedule useful preparation
in the [plan](handbook:methods/plan.md).

## Keep the discussion coherent

For substantial work update a shared working document along the way.
Integrate corrections where readers will use them. Keep the current
proposal, reasons, alternatives, dependencies and unresolved questions
easy to find. Occasionally look at the whole. Which earlier choices
have lost their purpose? Could two responsibilities now be one?

When the stakes warrant it, imagine a faithful implementation that still
disappoints. Test a doubtful premise, revisit a misunderstood need with the
owner or identify an observation that would justify reconsideration.
An outlying failure can call for clarifying the supported conditions.

Imagine two competent implementers working independently. Where could
their results differ in ways that matter? Settle those choices before
delegation. Leave ordinary implementation freedom elsewhere.
Stop when the next undertaking can proceed responsibly and
its dependencies are clear. A discussion can also end in a correction,
a deferred idea or a decision to leave things alone. If a premise changes,
revisit affected choices and keep independent work moving.
