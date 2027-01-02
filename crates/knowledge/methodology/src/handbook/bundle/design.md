# Design

%% See `design@methodology@designing-and-discussing-are-two-methods` for why designing and discussing are two methods.
This method helps you to find a good design, test it and argue for it, with the owner or alone. [Discuss a design](handbook:methods/discuss.md) says
how to hold the discussion with them. That is the usual way to make a consequential choice, unless they [left this one to you](#when-the-owner-leaves-a-design-to-you).

%% See `design@methodology@owner-changes-the-direction`.
Agents tend to improve the approach they were given, even when it is the source of the trouble. Question the approach itself.
What do all the alternatives take for granted, which difficulty keeps coming back, and what does a part cost to keep? A substantially different
design can be the better answer, and so can leaving things as they are.

%% See `design@methodology@check-the-account-the-owner-received`.
%% Each line links to what says how to do it, per `design@methodology@methods-gathered-by-subject`.
## Essential responsibilities

%% See `design@methodology@readers-are-told-what-binds`.
{{fragment:mandatory}}

1. **[Investigate](handbook:methods/investigate.md) the problem and its consequences** before judging how much
   discussion it needs. An ordinary correction can need none.
2. **Involve the owner** in [consequential](#decide-what-needs-discussion) behaviour and implementation
   architecture while they can still shape them. Open a [discussion](handbook:methods/discuss.md) for that, unless they left the design to you.
   Respect their [decisions and reservations](handbook:methods/discuss.md#whose-choice-is-it).
%% See `habit@agents@overweights-the-owner`. AGENTS.md and Discuss ask for the same with another step each.
3. **[Challenge every idea](#make-the-case-for-each-proposal-whoever-made-it), the owner's and your own.** Look for the case that breaks it. Where several could still win, work those out equally far first, or the one you spent most time on wins for that alone.
   If another design serves better, or the idea should not be built at all, say so and argue for it. An ordinary repair needs no rival.
4. **Before you integrate work that rests on choices settled with the owner,**
   arrange independent [transcript review](handbook:methods/review.md#protect-what-the-owner-understands).
   This applies even when the only change is to the record.

## Which other methods join in?

Read [Discuss a design](handbook:methods/discuss.md) before the first message of a discussion.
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
what would be costly to undo, such as stored data, an interface others use or behaviour users rely on, and for new representations, changes in responsibility and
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

%% See `design@methodology@designing-and-discussing-are-two-methods`. The owner delegates here, so nothing holds the work, and nobody else would question the approach.
### When the owner leaves a design to you

%% See `goal@owner-participation-in-design`. An owner who stays out keeps the right to understand, and the explanation has to exist to be read.
They can leave you a whole design, or only its code, for one piece of work or by a standing instruction of the project. No discussion opens then. Go through
[the behaviour](#start-with-the-behaviour) and [the code](#then-design-the-code) all the same, as far as each choice deserves. Have a fresh agent challenge a choice that would be costly to undo, before you build on it. Nobody else will question it in time.
Report the choices that mattered as [the close of a discussion](handbook:methods/discuss.md#close-the-discussion) would. What you were not left, such as a choice they reserved, still goes to them.

When they stay out of a whole design, tell them once what it costs. Agents seldom replace a whole approach by themselves, so a better direction can go unnoticed. Explain in your report how the result works, even if they may never read it. An owner who has not answered has left you nothing.

%% See `design@methodology@a-discussion-shows-how-ideas-were-tested`.
## Find and test the proposals

The request is where the design starts and sets no limit on what you may propose. You can bring an approach that
replaces the ones under discussion, or one that also solves a neighbouring
problem, as long as you argue for it.

Walk through an ordinary use or failure. Who notices, what do they lose
and what have they tried? Separate the **intention**
(what to accomplish), **preference** (what someone values independently)
and **premise** (what they expect to be true). Ask what would still matter
if the proposed solution were unnecessary.

### Agree on what would make a solution good

Which uses must work, under what
conditions, and what would be worth sacrificing for an improvement?
Ask the owner about users, plans and priorities only they can supply.
Reconsider the criteria when a new use appears. Judged only by
how a plot looks, rounding small readings to zero seems fine. It misleads whoever counts zeros as standstill.

### Make the case for each proposal, whoever made it

Give the owner's idea the same care as your own. Supply missing details
and try the adaptations you would offer your own idea. Then test both as
strictly, and compare them with leaving things as they are. In a discussion,
[show the case](handbook:methods/discuss.md#show-the-case-for-a-proposal) as well as thinking it through.

| Question | What the answer gives |
| --- | --- |
| Why would it work? | The link between the mechanism and the intended result. |
| What does it cost, now and to keep, and who pays? | The trade-off. Building something ourselves includes maintaining it. |
| Which case would break it? | A premise that fails. Look for it with the code, a source, a measurement or a real case. |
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
  line too, with why you drop it. That there is no other way is a claim
  too. If you found none worth naming, say where you looked.
- Change your mind when an argument explains something yours cannot. The
  owner insisting is no argument, though they may be deciding.
- If you tested an idea and found nothing against it, agree and say what
  convinced you. An objection you do not believe helps nobody.
- When your recommendation changes, say what changed your mind. A fact can
  overturn the comparison. How the owner weighs one cost against another can
  decide while the facts stay the same. That is an argument, so record it.

%% See `habit@agents@contradicts-the-record-unsaid` and `habit@agents@settles-a-goal-by-one-reading`.
Before you settle, hold the proposal against the designs of the area once more, since it may have
changed since you read them. In a discussion, do it again [when the owner has answered](handbook:methods/discuss.md#a-yes-is-where-you-look-again). If it contradicts one or brings back an
alternative that was set aside, say so, in the discussion or in your report. If it rests on a
goal, and another reading of its words would change the choice, say which reading you took and what the
other would lead to.

%% See `design@methodology@a-new-word-can-lose-a-distinction`.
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
breaks.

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
If the choice rests on that and no check reaches every user, have [someone independent look for them](handbook:methods/investigate.md#what-could-the-selection-have-hidden)
now, while what they find can still change the design.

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

%% See `design@methodology@behaviour-discussed-first-and-then-the-code`.
## Start with the behaviour

Settle first what the software should do for whoever uses it. A proposal can still promise what no
program can deliver, so keep an eye on how you would build it. Shapes of the code can be tried at any time, at least so that nobody settles on a behaviour that is very hard to build.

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
interruption. A stand-in written for a test can report things that the real one never will.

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

%% See `design@methodology@behaviour-discussed-first-and-then-the-code`. Without a step of its own, agents went from the behaviour to building, and the owner had to ask for the architecture.
## Then design the code

Once the behaviour is settled, design how the code is built, before you build it. A sketch can still show that the behaviour is hard to build, or suggest a better one.

1. **Ask whether it is still worth building.** You now know more about its cost than when the idea came up.
2. **Look at the code that is there.** Which parts does the change touch, and what do they take for granted? If it then leaves no choice that matters, of shape, algorithm, effects or tests, say so in a sentence and build it.
3. **Sketch the shape,** with what this choice needs of a map of the parts and what each is responsible for, the new types beside today's, the main signatures, and pseudocode for the algorithm that decides the result. Say where files, processes or the network are touched, and how each part will be tested.
4. **Compare two or three shapes** where the choice matters, with what each costs to change later.

Leave private helpers, names of fields and local signatures to whoever writes the code. A sketch is no contract. Say which parts of it are agreed, and depart from the rest when the code shows better.
If the code shows a problem in the behaviour, or a better idea for it, go back.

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
can play several. Try representing uncertainty explicitly. Use types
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

Before you plan a move of code to another module, read the [example of a parser](handbook:references/architecture.md#example--moving-a-rust-parser). It compares two ways to do it and who can call the code afterwards. Decide which preparation would help
and schedule it in the [plan](handbook:methods/plan.md).

### Recognise an emerging area of knowledge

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

%% See `design@methodology@earlier-approval-gives-a-design-no-weight`.
Prior approval alone gives an existing design no extra merit. Compare
solutions for the same uses and conditions. Then assess transition risks,
costs and timing. Extensive documentation work may call for staging the
change. Keep a better direction visible even if it must wait.

%% See `design@methodology@investigate-again-when-the-work-changes`.
When an alternative gains a new feature or becomes the preferred
solution, ask which earlier conclusions depended on choosing differently.
For example, sharing a cache across runs can introduce a question of
freshness even while the discussion is still about speed.

%% See `design@methodology@a-consistent-design-can-still-be-wrong`.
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

%% See `design@methodology@lack-of-use-does-not-justify-removal`.
### Nobody seems to use it. Should it go?

Suppose you search the code and the history for an option, and find no
use. That is an argument for removing it, and not enough to conclude. Past
use does not always tell you about future use. Ask why nobody used it.

| What you may find | What to do |
| --- | --- |
| It is recent, and the need for it remains | Give it time. |
| No document or instruction mentions it, or only its author knew | Tell the people it was meant for, then look again. |
| It is for a rare event, such as a recovery | Judge it by what would happen without it on that day. |
| Its need is gone, or something else meets it | Propose the removal and say what replaces it. |
| Nothing can reach it, such as a function without a caller inside a program | Remove it, since no user could ever have met it. A library function that others may call is different. |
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

### Try changing the solution

Suppose a failed import can leave a partial dataset. The team decides
to keep the partial results. Ask what someone proposing automatic cleanup
would need to know. Was the deciding concern the cost of reproducing a
failure, a duty to retain original samples, or simply a preference
between adequate solutions? Ask which reason actually mattered while the people
who weighed it are present. The answer can change today's design too.

%% See `design@methodology@grounds-for-a-choice`.
### Keep the grounds of a choice clear

Preserve what you established, including limits on the evidence.
When a consequential choice falls to the implementer, examine a
plausible alternative and check the premise that favours one over
the other. Two ways often look equal only because nobody has raised the argument that separates them, so look
for it once more. If both would still serve, say so. That is a full
explanation. If nobody weighed the alternatives, say so.

Try the reason for a choice on another decision. Look for a case where
it would mislead. If the reasoning already guides several choices, and contributors would go wrong without it, propose [a principle](handbook:references/knowledge/principles.md). [Preserve](handbook:methods/record.md)
a useful local reason with the decision it explains.

During discussion, a [working document](handbook:methods/plan.md)
can hold a tentative explanation so others can challenge it. Correct
it as understanding develops.

Once you agree, [record](handbook:methods/record.md) the design while the
reasons are fresh, even before anyone implements it, and
[mark what is not built yet](handbook:methods/record.md#when-the-design-runs-ahead-of-the-software).

When the solution changes, trace a case through the replacement before
retiring the explanation, and ask
[what should survive](#what-should-survive-a-replacement).
Even when the answer is to leave things alone, preserve discoveries
that would save the next person from repeating the investigation.

### What should survive a replacement?

Imagine removing the solution. What would return, and which difficulties would leave
with it? What would an alternative still have to accomplish?

Keep what you learned while solving them, including the version and conditions under
which it held, as [a lesson beside the choice](handbook:methods/record.md#keep-what-you-learned-on-the-way) or as grounding. If the reasoning would guide other choices, try it in a
second situation before proposing a principle. Retire instructions that only
served the old approach.
