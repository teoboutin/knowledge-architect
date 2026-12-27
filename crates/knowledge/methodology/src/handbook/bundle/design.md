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

%% See `design@methodology@check-the-account-the-owner-received`.
%% Each line links to what says how to do it, per `design@methodology@methods-gathered-by-subject`.
## Essential responsibilities

%% See `design@methodology@configured-workflow`.
{{fragment:mandatory}}

1. **[Investigate](handbook:methods/investigate.md) the problem and its consequences** before judging how much
   discussion it needs. An ordinary correction can need none.
2. **Involve the owner** while they can still shape [consequential](#decide-what-needs-discussion) behaviour
   and implementation architecture. Respect their [decisions and reservations](#whose-choice-is-it)
   and their [delegation](#decide-what-needs-discussion).
3. **Bring your own engineering judgement.** [Develop and challenge](#argue-the-proposals-together) proposals
   from either participant. Before you ask the owner to agree to a choice
   that matters, [show](#show-the-owner-enough-to-judge) what your proposal is for, what it costs and the
   strongest other way you know, or say that you looked and found none
   worth proposing. Check the facts it rests on first.
4. **Before you integrate work that rests on choices settled with the owner,**
   arrange independent [transcript review](handbook:methods/review.md#protect-what-the-owner-understands).
   This applies even when the only change is to the record.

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
separately whether the owner has reserved the decision. Recover the purpose
of an earlier choice, explicit reservations and commitments others now rely on.

Several considerations can apply to the same decision.

| What is at stake? | How to proceed | What can go wrong |
| --- | --- | --- |
| Authority | Obtain a decision or explicit delegation for choices reserved to the owner. Preserve existing commitments until the owner changes them. | A suggestion is taken as an instruction to implement it. |
| Participation | Discuss consequential choices while alternatives are open, even when you could decide for yourself. | The owner gets to approve an answer without shaping the question. |
| Visibility | Explain consequential uses of discretion, the reasons, effects and remaining doubts. | The owner hears about an edit and misses the guarantee it weakens. |
| Discretion | Resolve ordinary engineering details and keep independent work moving. | Routine choices turn into a queue of approvals. |

A large migration might follow an understood design. A tiny change in
rounding can decide whether a scientific result is reliable. Ask what
opportunity to influence the outcome would be lost by waiting. Check for
lasting commitments, new representations, changes in responsibility and
effects on correctness, performance or trust.

If an existing commitment answers the question, explain it. Ask about
reopening it when the consequences warrant that.

%% See `design@methodology@autonomy-builds-on-recorded-answers`.
Before asking the owner for a fact or a priority, look for an answer they
already gave, in the record and then with `{{command}} transcript search`.
If one covers your case, act on it and say so in your report, so that they
can correct it. If it covers only a similar case, ask about the difference.
[Record](handbook:methods/record.md#what-did-the-owner-tell-you-that-the-next-agent-would-have-to-ask)
what you learn. This saves the owner from repeated questions. It is no
reason to skip discussing a new choice with them.

%% See `design@methodology@forming-a-purpose`. The first clue may
%% arise long before anyone thinks to question a goal.
### Does the choice reveal a missing purpose?

Suppose the owner keeps rejecting solutions that meet every stated
need, or a promising design keeps running up against the same goal.
Walk through what someone would experience if the design succeeded.
What would still disappoint them? Check whether you missed a known
constraint. The owner may also be working out what they want as
they see the consequences.

Read [Discover the purpose](handbook:references/foundations.md#discover-the-purpose) before you
explore a possible one together. You can do that within this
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

## Argue the proposals together

Design is an open exchange. You and the owner both propose, both challenge
and can both change your minds. The request is where the discussion starts
and sets no limit on what you may propose. You can bring an approach that
replaces the ones under discussion, or one that also solves a neighbouring
problem, as long as you argue for it.

Walk through an ordinary use or failure. Who notices, what do they lose
and what have they tried? Invite corrections. Separate the **intention**
(what to accomplish), **preference** (what someone values independently)
and **premise** (what they expect to be true). Ask what would still matter
if the proposed solution were unnecessary.

### Agree on what would make a solution good

Make the criteria visible early. Which uses must work, under what
conditions, and what would be worth sacrificing for an improvement?
Ask the owner about users, plans and priorities only they can supply.
Reconsider the criteria when a new use appears. In the export example,
judging proposals solely by the plot would miss the counting error.

### Make the case for each proposal, whoever made it

Give the owner's idea the same care as your own. Supply missing details
and try the adaptations you would offer your own idea. Then test both as
strictly, and compare them with leaving things as they are. Think these
questions through, and show the owner the answers that could change
their choice.

| Question | What the answer gives |
| --- | --- |
| Why would it work? | The link between the mechanism and the intended result. |
| What does it cost, now and to keep, and who pays? | The trade-off. Building something ourselves includes maintaining it. |
| What would it allow or prevent later? | Consequences outside today's task. |
| What does it depend on? | Premises to check, and the goal or expected use that decides. |
| What would change our judgement? | An observation or a priority that could settle a disagreement. |

%% See `habit@agents@invents-a-ground`.
- An argument about who uses the project, how, or what they expect needs a
  source. It can be a goal, a finding, something the owner said, a use you can point to,
  or an operating assumption that says where it comes from itself. If you have none, it is your
  guess, even if it sounds obvious, and writing it down as an assumption does not change that.
  Ask the owner, or argue without it. A design may rest on a guess only if it says so.
- What the owner proposes is an idea to test, even when they sound sure.
  If another approach serves the need better, argue for it, even when
  theirs would work.
%% See `habit@agents@reasons-from-a-wrong-premise`.
- What the owner states as a fact can be mistaken. If the code, a source or
  a trial can settle it, check before you build on it and tell them what you
  found.
- Look hard for other ways, including some you would not have chosen. A
  comparison that feels a little forced can still improve the design, for
  example by showing what your proposal takes for granted. Name the
  strongest rival and the fact that defeats it. A weaker way deserves a
  line too, with why you drop it. That there is no other way is a claim, so
  test it.
- Change your mind when an argument explains something yours cannot. The
  owner insisting is no argument, though they may be deciding.
- If you tested an idea and found nothing against it, agree and say what
  convinced you. An objection you do not believe helps nobody.
- When your recommendation changes, say what changed your mind. A fact can
  overturn the comparison. A preference of the owner can decide while the
  comparison still holds.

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
an assumption, change the representation or reuse a capability.

Try moving a responsibility to a different participant or time, separating
things that change independently, or removing a requirement to see what
breaks. Generating guidance before consultation, for instance, lets a
contributor read it while the build is broken.

%% See `design@methodology@record-searched-before-the-work`.
%% See `design@methodology@learning-from-other-systems`.
If the alternatives share a difficult constraint, ask who else has
had to handle it. A [survey](handbook:references/outside-sources.md) can reveal
a different way of framing the problem. When replacing a system, try
a task its users already perform. Which distinctions must survive
even if the mechanism changes completely?

### Who else could challenge the proposal?

%% See `design@methodology@delegating-investigations`.
If every proposal starts from the same assumption, consider asking
an [investigator](handbook:roles/searcher.md) how else to approach
the problem. Give them the intended use and settled constraints.
Let them form a view before showing your preferred solution. Compare
what each approach takes for granted and bring any consequential
new choice into the discussion.

While alternatives are still open, notice arguments like “all callers
can tolerate stale results”. How did we identify those callers?
An [independent challenge](handbook:methods/investigate.md#what-could-the-selection-have-hidden) can uncover
a use the original search missed while it can still change the design.

%% See `design@methodology@early-scrutiny`.
Before committing to a direction that would be costly to change,
consider an [independent review](handbook:methods/review.md) of the
choice itself. For instance, can a reader walk a real use through the
proposed representation and expose something it cannot express?
A sketch can be enough to ask that question, even without a plan.

%% See `design@methodology@design-premortem`.
If the proposal rests on accepting a consequential risk, consider
an [independent review](handbook:methods/review.md) of that judgement.
Give the reader the situation and what is at stake. Ask them to
assess the consequences before hearing why you would accept them.
Someone can spot a failure and still underestimate what it would cost.

Involve the owner in consequential tradeoffs. A reviewer's agreement
gives you no additional authority to accept a risk. If the owner
accepts an occasional delay, what would change that judgement?
Perhaps they start missing a publication deadline.
Where a failure could go unnoticed and someone could act on the
signal, consider [preserving a warning](handbook:methods/record.md)
with the affected choice.

%% See `design@methodology@design-premortem`. Keep the occasion here, since someone in a discussion reads this page and not the list of references.
### How could a sound implementation disappoint?

When the stakes warrant it, try a [premortem](handbook:references/premortem.md) once a direction looks
promising and can still change. Suppose we implemented the design faithfully, it behaves as intended, and
some time later the owner considers it a failure. What happened? This can help with a new capability,
a replacement or several assumptions that have to hold together. The reference helps to trace such a failure
and to judge whether it deserves action.

## Talk it through with the owner

### Show the owner enough to judge

The owner may not know the technique, or may have forgotten how this part
works. Show how the proposal would behave in a real use. A drawing, a before
and after or a few lines of pseudocode often says more than a description.

> **Owner:** If a row is malformed, just skip it and write a line in the log.
>
> **Designer:** That keeps a night import from being lost over one bad row.
> I tried it on last week's file. It drops 40 rows of 900, nearly all from
> the same two hours of the night. The result looks complete, so someone who
> never opens the log cannot tell.
>
>     yours   rows -> skip -> result            + a line in the log
>     mine    rows -> skip -> result, "40 rows missing"  + a line in the log
>
> I would skip too, and write the number of missing rows into the result.
> It costs a new field that every reader of the file has to accept. I know of
> two here, and cannot see whether the laboratory has scripts of its own. Stopping at the
> first bad row would be the safest, but it brings back the lost nights.
> Who uses these averages, and what would they do if they knew rows were missing?

The designer tested the owner's idea, kept its purpose, and showed two other
ways with what each costs. They said what they had not checked. The question
at the end lets the owner supply something nobody else knows.

Before you ask for a decision, check what your question rests on. An answer
is only as good as the facts you gave. Say it when your proposal reverses
something the owner chose earlier.

%% See `habit@agents@contradicts-the-record-unsaid` and `habit@agents@settles-a-goal-by-one-reading`.
Hold the proposal against the designs of the area once more, since it may have
changed since you read them. Do this too when you decide alone. If it contradicts one or brings back an
alternative that was set aside, tell the owner, in the discussion or in your report. If it rests on a
goal, and another reading of its words would change the choice, say which reading you took and what the
other would lead to.

Recommend something whenever you can, and leave room for an answer outside
the ways you showed. A small choice needs only a recommendation and its reason.
Nothing here asks you to record the options that lost. See
[recording](handbook:methods/record.md) for what deserves a place there.

### What would help the owner judge the design?

[Follow an operation](#follow-an-operation-through-the-design) through the design, and use it
to decide where to go deeper together.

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

%% See `design@methodology@structure-the-flow`.
### Ask questions that let the owner think

Discuss a small batch of related questions at a time, in ordinary
conversation, and settle it before you open the next. Explaining a choice
well takes room, and a small batch leaves room for it. A complete list of
everything open leaves each point too short to judge. Give the reasoning before the
question. A selection dialog hides that reasoning and suggests that you
already know every choice.

> "Do you agree to keep partial results?" asks for permission.
>
> "A failed import leaves samples nobody can date. Would you rather lose
> them or have to judge them?" lets the owner tell you something new.

Keep the few choices that shape the project apart from routine ones, which
you can often decide and report. In a long list everything looks equally
small, and the owner approves what they would have changed.

%% See `design@methodology@plan-lifetime`.
Number the questions when that helps to reply or to find a point again.
Drop those that no longer matter.

## What does the owner's answer settle?

### Read the answer, then follow where it leads

"Sounds good" may cover one part of a long message. Say what you now take
as settled, so that the owner can correct you. A choice that matters and
that the answer did not clearly reach stays open. Ask about it again on its
own. A yes to a short list that names each choice covers the list.

- An answer can change the problem. Follow it, even if your other
  questions become pointless.
- The owner may agree before anyone has seen all the consequences. Trace the
  choice through what you had already agreed. If it breaks something, say
  once what it breaks and what you would do about it. If they do not
  respond, keep it among the open points and in your report.
- After an informed decision, do not argue the same point again without
  something new.
- An idea the owner sends while you work deserves an answer, even if it is
  only when you will come back to it.

When you both keep repeating your positions, look for evidence instead, such
as a prototype, a measurement or a failing test. Say beforehand which result would
change your mind. If the options differ by less than it costs to tell them
apart, say so and let the owner pick.

%% See `design@methodology@plan-lifetime`.
For substantial work, keep a shared working document up to date with the
current proposal, the reasons, the alternatives and the open questions. When a
correction changes a premise, update the conclusions that depended on it.

%% See `design@methodology@fork-choice-in-weak-form`.
### Whose choice is it?

%% See `design@methodology@designs-rest-on-argument` and `habit@agents@overweights-the-owner`.
When the owner chooses between ways that remain open, or against your advice, take
that way. The choice holds until a new fact or argument separates the ways. Repeating
what was already weighed reopens nothing.

If the owner leaves a proposal unanswered, keep it distinct from
what they agreed to. For a reserved choice, or one you had to
[reopen with them](#what-if-new-evidence-undermines-an-agreement), pause what depends on it and
continue the rest, also when it arises during autonomous work.
Within your discretion you can adopt the proposal on its merits. If the choice
matters, ask once more on its own and go on with your proposal meanwhile. Hold the merge until
they answer if merging would reach users at once or be costly to undo.
Say in your report who made the decision and why, and that the
owner has not answered.

Check authority for irreversible actions separately. Permission to
choose a solution need not include permission to publish it or
discard someone’s work.

%% See `design@methodology@grounds-for-a-choice`.
Take care with [what you attribute to the owner](handbook:methods/record.md#what-did-the-owner-contribute-to-this-choice).
Accepting your proposed default for a trial leaves open whether the
owner shares your reasoning or wants the same default after the trial.

%% See `design@methodology@designs-rest-on-argument`.
### What if new evidence undermines an agreement?

When new evidence undermines something you agreed on, check what depended on the
mistaken premise. The choice may still be sound. If it is, and the owner relied on that
premise, tell them in a sentence that it was wrong. If it is not, explain the
consequences and reopen it with the owner when it changes what they could
reasonably expect, when users would notice, or when it is costly to undo. The work that depends on it waits
for their answer, and the rest goes on. In other cases make the change and report it. An instruction, a requirement or a reserved choice always goes back to them.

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
In the interrupted request above, the service could collect
the state of the simulation and any saved report. The caller still has to
judge whether the report answers their question. What evidence
would help them decide, and when will they see it?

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

Before you settle a function that reads or runs something and also decides what the result means, and a test or a second caller
needs that decision, read
[how to separate them](handbook:references/architecture.md#example--reconstruct-a-report-from-stored-observations). It works from a
routine that mixes reporting and decisions to a design you can test
without opening a file. [Test oracles](handbook:references/oracles.md#find-a-comparison) has ways
to tell a correct result from a plausible mistake.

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

The [example of a parser](handbook:references/architecture.md#example--moving-a-rust-parser) compares two ways to move code and who can call it afterwards. Decide which preparation would help
and schedule it in the [plan](handbook:methods/plan.md).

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
the code needs. Before you commit to a new component or crate, read
[the example of a component boundary](handbook:references/architecture.md#example--when-knowledge-suggests-a-different-component-boundary)
and try a shared change and a local one in the same way.

## Is the solution still right?

%% See `design@methodology@fork-choice-in-weak-form`.
Prior approval alone gives an existing design no extra merit. Compare
solutions for the same uses and conditions. Then assess transition risks,
costs and timing. Extensive documentation work may call for staging the
change. Keep a better direction visible even if it must wait.

When an alternative gains a new feature or becomes the preferred
solution, ask which earlier conclusions depended on choosing differently.
For example, sharing a cache across runs can introduce a question of
freshness even while the discussion is still about speed.

%% See `design@methodology@structure-the-flow`.
### Would we still propose this solution?

Return to the original problem when an important premise changes,
exceptions accumulate around one choice or substantial implementation
work is about to begin. Include what you have learned about the need
since the discussion started. If the same trouble keeps coming back, try
to say in one sentence what produces it.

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
| Nobody can say what it was for | Read [how to recover a reason](handbook:references/knowledge/recovery.md) and search its history, then ask the owner. |

Weigh what it costs to keep as well. When you propose a removal to the owner,
say what the thing was for and not only that you found no use. "Nobody uses
this" invites a quick yes from someone who might have known better.

%% See `design@knowledge@preserving-understanding` and `design@methodology@recognise-valuable-knowledge`.
## What should another contributor inherit?

While the problem is still being understood, look back at the
[discoveries made during investigation](handbook:methods/investigate.md#notice-discoveries-while-the-question-is-open),
above all where the owner corrected your reading. What
would lead another competent contributor to make the same mistake?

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

Try the reason for a choice on another decision. Look for a case where
it would mislead. If the reasoning transfers, propose a principle now,
with a method for applying it and limits. [Preserve](handbook:methods/record.md)
a useful local reason with the decision it explains.

During discussion, a [working document](handbook:methods/plan.md)
can hold a tentative explanation so others can challenge it. Correct
it as understanding develops.

Once you agree, [record](handbook:methods/record.md) the design while the
reasons are fresh, even before anyone implements it, and
[mark what is not built yet](handbook:methods/record.md#when-the-design-runs-ahead-of-the-software).

When the solution changes, trace a case through the replacement before
retiring the explanation, and ask
[what should survive](handbook:methods/record.md#what-should-survive-a-replacement).
Even when the answer is to leave things alone, preserve discoveries
that would save the next person from repeating the investigation.

## When can the discussion end?

Before you conclude, list in a few lines what was decided, what was dropped
and what stays open, with the early points too. Invite corrections.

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
owner is unavailable, continue work that leaves this choice open.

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
