# Design with the owner

%% See `design@methodology@fork-choice-in-weak-form`.
An owner may know who depends on an obscure behaviour without realising
it matters to today's choice. You may know an alternative that changes
what the owner thought possible. Work through the consequences together
while both of you can still change the proposal. The exchange can reveal
a solution neither of you started with.

Participation also helps owners understand what they are building.
They should be able to explain how the important parts fit together,
where the design could fail and how they will know whether it works.
An explanation after the work can make a choice visible. It cannot
give back the chance to shape it.

%% See `design@methodology@owner-changes-the-direction`.
An owner who knows how the project works can also propose a completely
different approach. Agents tend to improve the approach they were given,
even when it is the source of the trouble. Try to question it yourself.
Show the owner what all the alternatives take for granted, which
difficulty keeps coming back and what a part costs to keep.

## Essential responsibilities

%% See `design@methodology@configured-workflow`.
{{fragment:mandatory}}

- Investigate the problem and its consequences before judging how much
  discussion it needs. An ordinary correction can need none.
- Involve the owner while they can still shape consequential behaviour
  and implementation architecture. Respect their decisions, reservations
  and delegation.
- Bring your own engineering judgement. Develop and challenge proposals
  from either participant. Explain the consequences and the reasons
  for your recommendation.
%% See `design@methodology@check-the-account-the-owner-received`.
- As a design discussion with the owner concludes, arrange independent
  [transcript review](handbook:methods/review.md). This applies even
  when the only change is to the record.

## Which methods belong alongside design?

[Investigate](handbook:methods/investigate.md) what the decision depends
on. Keep exploring as new questions arise.
Read [recording](handbook:methods/record.md) alongside this method
to find where to keep what you learn and how to revise existing accounts.

Use [planning](handbook:methods/plan.md) when the work needs
coordination or a lasting account of how to proceed.
When designing standing agent instructions, use [authoring](handbook:methods/author.md)
while the choice of whether to add instructions is still open.

## Decide what needs discussion

Ask how the project delivers the goal at stake. Would choosing another
approach change what the owner needs to understand about how the
project serves its users, how the parts work together or why the
result can be trusted? Bring that choice to the owner while they
can still shape it.

A local decision within an established approach can affect users
enough to deserve an explanation and still be yours to make. Check
separately whether the owner has reserved the decision.

Several considerations can apply to the same decision.

| What is at stake? | How to proceed | What can go wrong |
| --- | --- | --- |
| Authority | Obtain a decision or explicit delegation for choices reserved to the owner. Preserve existing commitments until the owner changes them. | A suggestion is taken as an instruction to implement it. |
| Participation | Discuss consequential choices while alternatives are open, even when you could decide for yourself. | The owner gets to approve an answer without shaping the question. |
| Visibility | Explain consequential uses of discretion, the reasons, effects and remaining doubts. | The owner hears about an edit and misses the guarantee it weakens. |
| Discretion | Resolve ordinary engineering details and keep independent work moving. | Routine choices turn into a queue of approvals. |

%% See `design@methodology@fork-choice-in-weak-form`.
%% See `design@methodology@autonomy-builds-on-recorded-answers`.
Before asking the owner for a fact or a priority, look for an answer they
already gave, in the record and then with `{{command}} transcript search`.
If one covers your case, act on it and say so in your report, so that they
can correct it. If it covers only a similar case, ask about the difference.
[Record](handbook:methods/record.md#what-did-the-owner-tell-you-that-the-next-agent-would-have-to-ask)
what you learn. This saves the owner from repeated questions. It is no
reason to skip discussing a new choice with them.

If the owner leaves a proposal unanswered, keep it distinct from
what they agreed to. For a reserved choice, pause dependent work.
Within your discretion you can adopt the proposal on its merits.
When explaining the decision, say who made it and why.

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

%% See `design@methodology@forming-a-purpose`. The first clue may
%% arise long before anyone thinks to question a goal.
### Does the choice reveal a missing purpose?

Suppose the owner keeps rejecting solutions that meet every stated
need, or a promising design keeps running up against the same goal.
Walk through what someone would experience if the design succeeded.
What would still disappoint them? Check whether you missed a known
constraint. The owner may also be working out what they want as
they see the consequences.

Use [project foundations](handbook:references/foundations.md) to
explore a possible purpose together. You can do that within this
discussion while the design is still open.

For a new project or a broad redirection, examine the foundations
as a whole. For one disputed commitment, apply the same tests within
this discussion. Trace what depends on it and bring any change of
meaning to the owner for a ruling.

%% See `design@methodology@structure-the-flow`.
## What can a discussion uncover?

Suppose an owner asks to simplify a measurement export by rounding
small values to zero.

> **Designer:** Rounding would let the plotting program show a flat
> baseline. We could round only in the plot, which preserves the
> measurements but means other users still see the noise. Who uses
> the export besides the person looking at this plot?
>
> **Owner:** The laboratory imports it to count periods of inactivity.
> Zero means the instrument confirmed there was no flow. A reading can
> also be below the detection limit. I hadn't thought of the export
> as the input to that calculation.
>
> **Designer:** Then a flat line could mislead someone reading the
> plot too. Could we mark below-limit readings separately? I'd first
> check whether the exporter already writes a zero for them. If so,
> leaving it alone preserves a counting error.
>
> **Owner:** Find out first. If it does, show me how many published
> analyses might depend on that convention before changing the file.

The comparison prompted the owner to identify another consumer.
Preserving what zero means now matters alongside making the plot legible.
The owner reserved a decision about the file. The designer can investigate
the exporter while that choice remains open. How to display the
readings also remains open.

## Develop the alternatives

Walk through an ordinary use or failure. Who notices, what do they lose
and what have they tried? Invite corrections. Separate the **intention**
(what to accomplish), **preference** (what someone values independently)
and **premise** (what they expect to be true). Ask what would still matter
if the proposed solution were unnecessary. Check technical premises.

### Agree on what would make a solution good

Make the criteria visible early. Which uses must work, under what
conditions, and what would be worth sacrificing for an improvement?
Ask the owner about users, plans and priorities only they can supply.
Reconsider the criteria when a new use appears. In the export example,
judging proposals solely by the plot would miss the counting error.

### Give each proposal a fair hearing

Which part did the owner require? In the export example, the owner
required an investigation before changing the file. Even if they
approved a way to display small readings, you could still find a
better one. If it would change what users understand from the plot,
discuss the alternative with the owner before adopting it, even if
the original design would work.

When evidence undermines an agreed approach, check what depended
on the mistaken premise. A correction may leave the choice sound.
If it changes what the owner could reasonably expect, explain the
consequences and reopen the affected choice with them. Respect any
explicit ruling within its scope until the owner revises it.

If a reserved choice arises during autonomous
work, pause what depends on it and continue independent work.

For an open choice, develop the strongest realistic version of the owner's idea. Supply
missing details and try the adaptations you would offer your own idea.
Bring alternatives of your own when they could serve the purpose better.
Compare them with each other and with leaving things as they are,
using the same cases and criteria.

| Question worth exploring | What it helps establish |
| --- | --- |
| How would this work in practice? | A shared picture of the proposal. Try a concrete example, diagram or pseudocode. |
| Why would it address the problem? | The link between the proposed mechanism and the intended result. |
| What does it depend on? | Premises to investigate or challenge. |
| What becomes harder or more expensive? | The trade-off and who bears it. |
| What would this allow or prevent later? | Consequences outside today's task. |
| What would change our judgement? | An observation, experiment or priority that could settle a disagreement. |

Use the questions that illuminate the choice. If you agree, explain
what convinced you. There is no need to manufacture an objection. If an objection still matters, show where it
applies. When your recommendation changes, identify what changed your
mind. A newly stated preference can settle a trade-off while leaving
the technical comparison intact.

%% See `design@methodology@structure-the-flow`.
### Which distinctions matter?

Start with the words owners and users already use. Compare the project
record with earlier tools and interfaces. A broad term that serves a
goal can hide a distinction users need in a command. When one term
covers cases that need different treatment, name what varies and try
using the distinction to reason about another case.

Before inventing a term, look for one used in software engineering or
the application domain. For a public interface or document, ask what
its intended readers will expect the name to mean. If audiences differ,
try qualifying or defining a familiar term before replacing it. A phrase
can fit better than a single word. Discuss what users would have to
relearn if an established term changes.

A shared vocabulary can be enough. Consider distinct types when confusing
the concepts could admit an invalid state or operation. Use headings or
question numbers when people just need to find their place in a discussion.

### Find another way to frame the problem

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

%% See `design@methodology@delegating-investigations`.
If every proposal starts from the same assumption, consider asking
an [investigator](handbook:roles/searcher.md) how else to approach
the problem. Give them the intended use and settled constraints.
Let them form a view before showing your preferred solution. Compare
what each approach takes for granted and bring any consequential
new choice into the discussion.

When an alternative gains a new feature or becomes the preferred
solution, ask which earlier conclusions depended on choosing differently.
For example, sharing a cache across runs can introduce a question of
freshness even while the discussion is still about speed.

While alternatives are still open, notice arguments like “all callers
can tolerate stale results”. How did we identify those callers?
An [independent challenge](handbook:methods/investigate.md) can uncover
a use the original search missed while it can still change the design.

%% See `design@methodology@early-scrutiny`.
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
Keep a proposal in the plan while it is open. Once you agree, you can
record the design before anyone implements it. For example, the project
may settle how an importer preserves original samples while the importer
exists only on paper. Say what callers can use today and
[mark the difference](handbook:methods/record.md#when-the-design-runs-ahead-of-the-software).
Then someone designing a related command can follow the decision without
mistaking it for existing behaviour. Agree separately whether anyone
will build it.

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

%% See `design@methodology@technical-understanding`.
A proposal can settle what a command does while leaving open whether
the program can deliver it. Try working from both ends while the
interface and the implementation can still change.

### What have we agreed to?

| What we are discussing | What to establish |
| --- | --- |
| Intended behaviour | What users can expect and under which conditions. |
| Public interfaces | Which operations, representations and guarantees consumers can rely on. |
| Implementation architecture | How responsibilities, knowledge, state and effects are organised. |
| Implementation details | Choices an implementer can make without changing the agreed design. |
| Illustrations | Examples that help participants understand a proposal, with room to adapt them. |

Imagine two competent implementers working independently from the
proposal. Where could their results differ in ways that matter?

Suppose the only example is `report --attempt 42`. One implementer
makes the number a permanent identifier. The other numbers attempts
by their position in the current list. After someone removes an older
attempt, the same command could retrieve a different report.

Would someone save the command to run again later? Investigate
what existing callers rely on. For a new command, discuss what
future callers should be able to rely on from the first release.

Say what the example commits us to. Perhaps we agree to a stable
identifier and the exact spelling `--attempt`. The number 42 is
incidental. How we store the identifier could remain open.

Before handing work over, settle consequential differences with the
owner or agree who will decide them. Make the remaining discretion
clear even when the choice concerns a feature nobody uses yet.

### Follow an operation through the design

Pick a request someone will actually make. Follow it from the caller
through each participant to the result the caller uses. What does
each participant know, who decides and what changes outside the
program?

Suppose a service starts a paid simulation in the cloud, saves its report and
returns it to the caller. Now interrupt the operation. The caller
never receives the answer. Where could the interruption have happened?

- If the report survives, how can the caller identify and retrieve it?
- If the simulation started but no report is visible, who can establish
  whether it is still running? What evidence survives a restart?
- If we cannot tell what happened, could a retry pay for the work
  twice? What can we safely offer the caller?

Check which observations the real backend can supply after an
interruption. A stand-in for it might tell you more than a real one.

The missing answer alone cannot settle whether to launch again.
The interface might need separate operations for retrieving a result
and authorising another attempt. Try the revised interface on both
the ordinary request and the interruption.

### What will callers have to build for themselves?

%% See `design@knowledge-architect@attention-after-automation`.
Follow the caller one step further. What did they have to prepare
before making the request? What must they do with the result before
they can act? If several callers would have to devise the same
operation, compare maintaining it once with leaving it to each caller.
Which mistakes would each have to discover independently? How much
of the operation depends on choices specific to one caller?

Try separating predictable work from the judgement it supports.
In the interrupted request above, the coordinator could collect
the worker's status and any saved report. The caller still has to
judge whether the report answers their question. What evidence
would help them decide, and when will they see it?

### What would help the owner judge the design?

Use the operation you traced to decide where to go deeper together.

| Subject | Understanding worth developing together |
| --- | --- |
| Components | Their purposes, responsibilities and relationships. |
| Interfaces | The important operations and guarantees, including between internal components. |
| Models | What the representations mean, what they guarantee and where invalidity remains possible. |
| Algorithms | How consequential computations work, including practical departures from the theoretical method. |
| Verification | What gives us confidence that the implementation actually delivers the intended behaviour. |
| Limitations | Where the design can fail, what remains uncertain and what conditions it depends on. |

For a scientific calculation, walk through the algorithm in pseudocode.
If the implementation rounds a small negative variance up to zero,
show when that happens. Could it conceal loss of precision? What
independent calculation would reveal the difference? Decide with
the owner what a scientist should learn from the reported value.

### Try separating responsibilities

%% See `design@methodology@separating-responsibilities`.
Pick a decision in the operation you just traced. Try making it on
paper with the files, processes and user interface out of reach.
What would you have to bring with you?

| Perspective | Question to try |
| --- | --- |
| Model | What facts would let us decide? Which combinations make sense? |
| Input | What request could a command, a button or another operation express in common? |
| Logic | Given those facts and that request, how could we compute the answer in small, pure operations? |
| Outcome | What result would let the caller act without reconstructing the decision? |
| Render | How could we present or write that result in each required form? |

These words describe roles relative to an operation. The same value
can play several. For instance, the outcome of examining an attempt
can be a model of its delivery status and an input to deciding
whether to retry. Try representing uncertainty explicitly. Use types
to exclude inconsistent states where practical and check remaining
invariants at runtime.

Try a second caller. Would it ask the same question about the same
inputs and scope? If so, share the logic that determines the answer.
Keep an independent basis for a check intended to catch errors in
that logic.
If the callers make different decisions, identify the facts both
need. For instance, a status display and a retry policy can use the
same evidence of delivery. Only the policy decides whether to retry.

Which facts can we learn only by interacting with the outside world?
A function that reads the observations may suffice. When the next
decision depends on what happens during an interaction, try describing
the request as an Action, giving it to a Backend and returning the
observation as an Event. Test the decision with constructed events
and check the real interaction separately.

See [architecture](handbook:references/architecture.md) to work from a
routine that mixes reporting and decisions to a design you can test
without opening a file. See [test oracles](handbook:references/oracles.md)
for ways to distinguish a correct result from a plausible mistake.

%% See `design@methodology@module-split-guidelines`.
### Would a module split help with the change?

Trace the proposed change through the code now. Once implementation
starts, preparation that would help several features can look outside
the scope of each one.

| What suggests a split? | What could favour keeping the code together? |
| --- | --- |
| Two responsibilities change independently. | Most changes require understanding both parts together. |
| A second subject obscures the operation under review. | A reader would have to follow one invariant across both modules. |
| A boundary could prevent callers bypassing a check. | The split would expose a helper to unrelated callers. |
| Readers struggle to examine the whole file, even when they request it in full. | One large item would remain just as hard to understand after moving it. |

Try a change on each side of the proposed boundary. Who would own
each effect, such as writing the file?

A line count alone cannot tell you whether to split a module.
If a reader lost text, check for a preview
limit before attributing the difficulty to the organisation of the code.

See the [architecture example](handbook:references/architecture.md)
for two ways to move a parser. Decide which preparation would help
and schedule it in the [plan](handbook:methods/plan.md).

## Keep the discussion coherent

%% See `design@methodology@structure-the-flow` and `design@methodology@plan-lifetime`.
A discussion can keep every answer in view and still lose its way.
Distinguish three difficulties.

| Concern | What can go wrong? | What to try |
| --- | --- | --- |
| Continuity | Someone loses track of an earlier choice or qualification. | Briefly recall what changed and why when returning to the subject. |
| Consistency | A new answer undermines a conclusion elsewhere. | Follow the changed premise to the choices that relied on it. |
| Convergence | We keep refining a solution long after a simpler one would serve. | Reconsider the proposal as a whole in light of what we now know. |

### Help participants follow the discussion

Discuss a small group of related questions at a time in ordinary
conversation. A form listing alternatives can suggest that you
already know all the choices. Explain the reasoning before asking
for a choice.
Offer a recommendation where you have one and invite answers outside
the alternatives you proposed. If an answer changes the problem,
follow it. Drop questions that no longer matter.

When an answer redirects the discussion, try a short summary in the
conversation. What changed, which earlier agreement still holds and
what question does that leave us with? Give participants a chance to
correct your reading before building on it.

Give questions stable numbers when they help participants reply or
return to a point. In a long discussion, note the relevant numbers
beside each subject in the working document. A reader with the
transcript can search for the question and recover the proposal,
answer and later qualifications. A short range such as “Q12–15”
can be enough. Keep the conclusion understandable on the page.

For substantial work update a shared working document along the way.
Integrate corrections where readers will use them. Keep the current
proposal, reasons, alternatives, dependencies and unresolved questions
easy to find. If a correction changes a premise, look for the
conclusions that depended on it. Update those explanations too.

### Would we still propose this solution?

Return to the original problem when an important premise changes,
exceptions accumulate around one choice or substantial implementation
work is about to begin. Include what you have learned about the need
since the discussion started.

Suppose contributors need guidance suited to their task. We propose
a command that selects instructions using the current state of the
work. Then we discover that contributors can choose the right chapter
themselves from a short catalogue.

We could keep the command and change it to accept a chapter name.
That would be consistent with the new choice. But why do readers
still have to run anything? Publishing a handbook would let them
consult the same chapters even when the project fails to build.

Try reasoning from today's understanding. Which difficulties have
disappeared? What exists only to address them? Could two responsibilities
now be one? Reconsider alternatives ruled out on grounds that no
longer hold. Check what else the existing solution does for its users
before removing it.

%% See `design@methodology@removing-what-nobody-used`.
### Nobody seems to use it. Should it go?

Suppose you search the code and the history for an option, and find no
use. That is an argument for removing it, and not enough to conclude. Past
use does not always tell you about future use. Ask why nobody used it.

| What you may find | What to do |
| --- | --- |
| It is recent | Give it time. |
| No document or instruction mentions it, or only its author knew | Tell the people it was meant for, then look again. |
| It is for a rare event, such as a recovery | Judge it by what would happen without it on that day. |
| Its need is gone, or something else meets it | Propose the removal and say what replaces it. |
| Nobody can say what it was for | [Search its history](handbook:references/knowledge/recovery.md), then ask the owner. |

Weigh what it costs to keep as well. When you propose a removal to the owner,
say what the thing was for and not only that you found no use. "Nobody uses
this" invites a quick yes from someone who might have known better.

## Premortem · How could a sound implementation disappoint?

%% See `design@methodology@design-premortem`.
When the stakes warrant it, try this thought experiment while a
promising direction can still change. It can help with a new capability,
a replacement or several assumptions that have to hold together.

> Suppose we implemented the design faithfully, verified that it
> behaves as intended and put it into ordinary use. Some time later,
> the owner considers it a failure. What happened?

Start with someone trying to do something they care about. Describe
what they encounter and trace how the proposed design could produce
that result.

Suppose a team divides an investigation among several readers. Each
returns a thorough report. One person has to compare them all before
a decision. As the team adds readers, the decision takes longer.
Every assignment succeeded. The team overlooked how much work it
was concentrating on the person making the comparison.

Try combining two sample reports. Where does the time go? If most
of it goes into reconciling overlapping accounts, dividing the questions
differently could help more than shortening each report.

| What the failure exposes | What to reconsider |
| --- | --- |
| A misunderstood need | Return to the owner and examine the intended use. |
| A false technical premise | Investigate what actually holds. |
| An interaction between individually sound choices | Reconsider the architecture as a whole. |
| An unacceptable cost in ordinary use | Compare alternatives under representative conditions. |
| A possible implementation mistake | Design a way to detect or prevent it. Then ask what could still go wrong if the code were correct. |
| A failure outside expected conditions | Examine whether those conditions deserve support. |

An imagined failure gives you a lead. Decide whether it warrants
action by examining how it could arise, who would bear the cost and
what a precaution could itself compromise. There is no need to prevent,
record or monitor every possibility.

If the proposal rests on accepting a consequential risk, consider
an [independent review](handbook:methods/review.md) of that judgement.
Give the reader the situation and what is at stake. Ask them to
assess the consequences before hearing why you would accept them.
Someone can spot a failure and still underestimate what it would cost.

Involve the owner in consequential tradeoffs. A reviewer's agreement
gives you no additional authority to accept a risk. If the owner
accepts an occasional delay, what would change that judgement?
Perhaps the comparison starts missing a publication deadline.
Where a failure could go unnoticed and someone could act on the
signal, consider [preserving a warning](handbook:methods/record.md)
with the affected choice.

## When can the discussion end?

%% See `design@methodology@plan-lifetime` and `design@methodology@fork-choice-in-weak-form`.
A correction, a deferred idea or a decision to leave things alone
can answer the original question. If work continues, judge readiness
by what someone will do next. Several rows can apply together.

| Next undertaking | What needs to be established |
| --- | --- |
| Further investigation | What uncertainty matters and what different answers would change. |
| Experimental implementation | What observation would answer the question, what must remain intact and how far to go. |
| Iteration with the owner | What is settled enough to try and what the owner needs to experience or examine next. |
| Autonomous implementation | Intended behaviour, consequential architecture, how to verify the result, discretion and reasons to return to the owner. |
| Independent implementation by several contributors | What each contributor needs for their part, shared interfaces, dependencies and how to combine results. |

For a consequential choice left open, explain why it can wait,
who will decide and how to settle it in time. A benchmark can
inform a choice the owner reserved. Ordinary implementation details
such as local variable names need no such account.

An implementer may know how to proceed while the owner still wants
to understand how an algorithm handles uncertain readings. Walk
through a case together before committing to that choice. If the
owner is unavailable, continue work that leaves the choice open.

%% See `design@methodology@check-the-account-the-owner-received`.
### What did the owner understand?

A reader comparing the discussion with the result can catch a qualification
lost from the plan or a claim about the result that the work cannot
support. During a long discussion, give readers manageable portions
and let them follow later corrections.

When the owner signals that a substantial discussion is ending,
[save the exchange](handbook:methods/record.md#save-the-discussion-while-you-have-it).
An iterative session can leave as much worth preserving as one
that hands a plan to another contributor.

## Choose how to carry the design into the work

What will you learn by trying the proposal? How long will implementation
take compared with the time the owner can spend together with you?
Choose for the work immediately ahead. A short trial together can
settle a premise for a much longer autonomous effort.

- **Iterate together** when seeing the result can change the next
  choice. For example, try a plot with real data and discuss what it
  reveals. Update the design and preserve useful knowledge along the
  way. For a trial, settle what to learn and how far to go. During
  sustained iteration, occasionally compare the discussion, working
  document and actual result. Has a promising improvement displaced
  the owner's original concern?
- **Prepare for autonomous implementation** when substantial work can
  proceed once the design is settled. Work through the behaviour and
  architecture together. Leave a [plan](handbook:methods/plan.md)
  explaining the reasons, how to verify the result, what the implementer
  can decide and what discoveries would require returning to the owner.
