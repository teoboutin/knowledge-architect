# Earlier proposals for discovering a project's purposes through discussion

## The short answer

Before 15 December the project had already identified the central
difficulty. An owner may be unable to state an intention on request
because it has yet to form. In November the owner reported that one had
formed as they saw what candidate goals would allow, require and forbid.
They proposed a discussion before any goal was drafted and left its
shape open.

The proposal was recorded on 7 November and ruled out on 10 November.
Nobody argued that its observation was wrong. It was dropped because
goals were expected to become thinner, and because both recorded cases
concerned goals of individual components, which the new design removed.
Discovery at the level of the whole project was still needed. That same
evening the owner reframed the whole goal list by explaining where the
project starts and what builds on it. In December the owner found that
participation in design was a purpose in its own right, a day after
finding nothing missing from a proposed inventory.

The present Foundations reference has good questions for testing a
candidate purpose. It says less about how a purpose comes into view.
Five techniques from this history could help there.

1. Put a tentative purpose beside concrete consequences and let the
   owner correct it.
2. Ask the owner to rebuild the project from an empty starting point,
   one purpose at a time.
3. When everybody agrees on a practice, ask whether the reason given
   for it is the reason the owner cares.
4. Separate whom the project is for from the state its present users
   happen to be in.
5. Treat “nothing is missing” as an answer for now and make it easy to
   return.

These are ways into a conversation. The history gives little support for
turning them into another sequence of steps.

## How to read the evidence

I searched all refs up to 15 December, including deleted issues, plans,
goal reviews, retrospective analyses, old skills and retained discussion
excerpts. I then read the December exchanges in context. I did not open
any private session store. Other investigators' reports existed beside
this one and I did not read them, so any agreement is independent.

**Facts** below are supported by a commit or a message. **Inferences** are
marked. Three limits matter throughout.

- The November discussion on goals at the root survives as attributed
  excerpts in a plan. Its complete transcript was not committed.
- The owner's account of how the command-line goals formed survives
  through an agent's retrospective analysis and an issue. I found no
  verbatim version.
- Nearly all of the evidence concerns one owner and this project, with
  short reports from two adopters. No episode compares two techniques on
  the same problem.

L numbers locate messages in the December archive. The question numbers
Q8 to Q26 and others were used several times before Q59, so use the L
number to resolve them. Other locators give a commit, a path and a line.
The appendix has the commands.

## What was proposed, tried and changed

| Date | Procedure | What happened to it |
| --- | --- | --- |
| 1 to 3 October | Record a first set of goals, then add to it | The first set held seven goals. What the owner called the main purpose was added two days later. |
| 2 October | The owner states intent, the agent drafts with a source on each goal, the owner rules on each | Installed. Its first question changed twice and the outline lasted until December. |
| 29 October | Treat a preference no goal explains as a possible missing goal, especially when it recurs | Used as an interim test while the standard for goals was unsettled. I found no goal credited to it. |
| 30 October | Show what each draft requires, admits and excludes, with an independent reader | Tried repeatedly. It exposed unintended consequences and also attracted detail. |
| 1 November | Redefine whom the project serves by its intended conditions | Succeeded where fitting the definition to existing users had not. |
| 3 November | Ask whether an unexpected consequence was intended, before narrowing the wording | Adopted. Unanswered findings kept the wording as it was. |
| 6 to 7 November | Discuss consequences before drafting | Proposed by the owner and recorded as an open issue. |
| 10 November | The same proposal, given a first shape | Ruled out, with the issue closed. |
| 10 November | Rebuild the goals from the project's starting point | Improvised by the owner. It reorganised the list and was never written up as a method. |
| 6 December | Ask whom the project serves, with what service and under which conditions | Added to the first question as guidance. |
| 13 December | Separate the owner's intention from the means argued to reach it | Recorded as an issue for a later discussion. The December session took it up. |

## Episodes worth learning from

### The first questions, and what they were protecting

The first goal-setting skill asked the owner what a component was for and
for whom, what would show that it failed, and what it was explicitly not
for (`afee0d80c`, `crates/agent-skills/content/skills/setting-goals/SKILL.md`,
section 3). Two alternatives were rejected. If the agent drafted nothing,
the owner lost help with writing. If the agent drafted and the owner only
corrected, silence could pass for agreement. The owner added that an
unruled goal should not silently disappear either
(`afee0d80c`, `docs/plans/v0-1-extraction.md:316`).

Those reasons still transfer. Help the owner express something, and keep
visible which parts came from them. Requiring a ruling on each goal by
its identifier was a local way to do that.

The question about failure disappeared on 10 November, in the revision
that adopted purpose, scope and ranking as the three kinds of goal
(`0701be4dd`). The present reference recovers its value by asking what
would disappoint the owner even if every feature worked.

**A purpose can arrive after the list looks complete.** On 1 October the
goal home opened with documentation quality and a workflow that made
agents more effective (`831519e8b`, `docs/goals.md`). On 3 October the owner
added that agents should work without drifting from the recorded design
and called it the main purpose that nearly every other goal served
(`d21b1d3f2`). The history does not say what prompted it, or whether the
owner had held it all along.

### A purpose that formed as its consequences became visible

This is the clearest precursor. A component for the command line needed
goals. The session took a plan's wording as permission to draft them and
skipped asking for the owner's intent. The first goal said that a refused
command must write nothing (`f83c8cae4`). After review, the owner explained
that this was secondary. The main purpose was to bring the project's
tools together in one program and keep its command parsing in one place.
Two new goals followed the same day (`12a961a85`).

The owner reported that the intention had not existed at the start in a
form they could state. It took shape through four things
(`2295bd4d1`, `crates/agent-skills/docs/open-issues/goal-setting-has-no-step-to-discover-an-intent-the-owner-does-not-hold-yet.md`).

| What the owner saw | What it made possible |
| --- | --- |
| One goal alone, under an introduction claiming to cover the whole purpose | They could see that the claim was too large. |
| A tentative rule applied to every crate in a table | The table showed that the draft had its default backwards. |
| A list of what the rule would also forbid | They corrected the list. A command that runs a test its caller names is different from one that chooses the tests itself. |
| A question they had left open while answering | It could be pursued as a question about which tools belong in the program. |

**Why it worked, as an inference.** Each item turned an abstract statement
into something the owner could recognise as wrong. They did not need to
produce the right rule first. Applying the rule to every existing case
also revealed a pattern that a single favourable example would have
hidden.

**What it cost.** The conversation happened after the component had been
designed, through four further rounds of drafting. The issue's concern was
timing. The owner was discovering the purpose after making choices it
should have informed.

**A nearby contrast.** For three other components, a plan again asked the
session to draft. Two of the three had no statement from the owner. The
session worked from existing design, and 42 of 61 review findings were
questions about intent. Reading what exists had supplied plausible goals
without showing which ones the owner wanted (same issue, and
`dd13763ab^`, `docs/retrospective-reports/2026-11-06-knowledge-architect-cli-on-top-klarch-workflow.md`,
section W1).

### Why the proposed discussion was dropped

On 10 November the session gave the proposal a shape. It would show what
a candidate outcome would have ruled in or out among recorded decisions,
the owner would form the intention, and drafting would follow
(`82b493a51`, `docs/plans/milestones/goals-at-the-root/README.md:1169`).

The owner doubted that it was worth keeping, saying that thinner goals
might make it less necessary (line 1479). The session agreed. Both
recorded cases concerned a component's goals, and components would no
longer have any. It said the remaining mechanism was covered by an
existing step that showed the reach of a draft (line 1499). The owner
agreed to rule it out (line 867).

The decision removed a particular cost, namely one discussion for every
component. It did not show that purposes of a whole project are ready to
be stated. The step said to cover the remainder came after the draft,
while the original complaint was that consequences came too late.

This looks like a useful rejection whose reason was narrower than the
conclusion later readers could draw from it. The later skill repeated
the conclusion in an internal source comment (`1b8b51989`,
`crates/agent-skills/content/skills/goal-setting/SKILL.md`, comment above
the first step). I found no mention of the issue or of this decision in
the December discussion, although that discussion did recover the related
issue from 13 December.

### Rebuilding the project from its purposes

In the same November discussion the owner tried a thought experiment.
Remove every goal and nothing in the project needs to exist. Add a goal
to provide a documentation model and a checker, and most of the present
shape follows. Add that they serve projects developed by agents whose
design documentation must stay current, and the particular kinds of
entry begin to make sense
(`82b493a51`, same plan, line 1235, with the two examples in `c35fe607c^`,
`docs/goal-reviews/2026-11-10-goals-at-the-root-analysis.md:287`).

That evening the session had analysed 54 goals sentence by sentence and
proposed what to keep, merge or move. When it asked whether the example
should itself be a goal, the owner went further. Their framing might
produce a better list altogether. The project starts with a documentation
structure and a model. Some capabilities add content to the model and
others work on it. Beside it is a workflow for agents, and each supports
the other (same analysis, line 122).

The outcome changed visibly. A goal for the documentation model appeared,
the themes were reorganised around that account and the owner's paragraph
became the introduction. The owner agreed to 21 goals in six groups
(lines 139 to 172). The collection went from 22,350 words, by the plan's
count, to 3,259 in the first rewrite at `1561d6125`, by mine. Several
other changes contributed to that reduction.

**What transfers.** Sorting an existing list can tell you which statements
belong in it. Asking how the project would grow from nothing can show what
connects them and what is missing. It also gives the owner a way to speak
in their own order.

**Where it misleads.** The test favours purposes that explain a part of
the product. The session noticed at once that it fails for boundaries and
priorities. Remove the choice to serve Rust projects and nothing loses its
reason to exist. More would be built (`82b493a51`, same plan, line 1309).
Participation shows a further limit. The product could have looked much
the same without it. An owner can also reconstruct the present design so
fluently that its accidental choices look inevitable.

### Finding whom the project is for

On 1 November the owner asked to narrow the project to the kind of work
they actually do, and supplied two real projects as context. The drafts
and suggested answers then began to limit the goals by what those
projects currently needed or did.

The owner then said that nothing should be limited by what current
projects need or do. A served project is written in Rust, has a linear
history, is developed by agents and chose the tool. Everything else is
something the tool asks for, which a project can come to follow over time.
The owner judged that the goals could now be consistent, and called
fitting the definition to every existing consumer an “absurd endeavor”
(`2a4402b94^`, `docs/goal-reviews/2026-11-01-narrowed-scope.md`, lines 454
to 466).

**What transfers.** Existing users are valuable examples. Ask which of
their characteristics define the intended use, which are temporary and
which the project hopes to change. In this case separating them dissolved
a set of apparent conflicts.

**A later refinement.** In December the owner imagined an outside
contributor extending the project beyond Git. They would welcome it if it
harmed nothing else (Q19, L27729). Git and linear history had been written
down so that designs relying on them would not be criticised. They were
conditions the project relied on and had been recorded as if they defined
whom it serves. The November definition was a real improvement and still
bound too much.

A smaller extension came on 6 December. While discussing public
interfaces, the owner noticed that agents could judge what is public only
if the goals said who is served, what they receive and under which
conditions. They proposed explaining this during setup. The agent argued
for asking it whenever goals are discussed, since setup happens once
(`32a3069c7^`, `docs/plans/milestones/consumer-interface/transcripts/1.txt`,
lines 187 to 230, delivered in `638670bee`). The question arose from a
practical failure. Agents were protecting interfaces no intended user
relied on. A concrete downstream mistake made an omission in the purposes
visible.

### Treating a surprise as information

Early reviews responded to an unexpected consequence by tightening the
wording. On 3 November the owner explained the harm. They could accept a
draft without noticing everything it excluded, after which the exclusion
became their word. Yet they saw something valuable in the same event. It
revealed that a goal reached further than they had intended. They asked
that the reader present those consequences and ask whether they suited
the owner, before proposing narrower text
(`208bf8dfa^`, `docs/goal-reviews/2026-11-03-goal-standard.md`, lines 69
to 90).

Three days later the technique changed real answers
(`a293f36d1^`, `docs/goal-reviews/2026-11-06-query-transcript-create.md`,
lines 38 to 52).

- A boundary on a query tool was “too strict”, and the owner described the
  wider use they wanted.
- Shown that setup could delete a file the project wrote, the owner called
  it a breach of the goal and preferred that setup refuse. They had
  accepted that behaviour earlier to limit the size of a change.
- A failed run turned out to matter less than the draft claimed, provided
  no file was overwritten.

The same method could make a commitment stronger, weaker or broader. That
is a good sign that it was finding out what the owner thought.

**How it went wrong.** Answers about cases became wording, and new wording
produced new cases. In one adopter's review, all 13 findings from rounds
four to six fell on text that earlier suggested answers had introduced
(`8d58ac30c`, commit message). On 13 December two goals here gathered a
whole test for deciding what to record. After three rounds the owner
judged that most of it was design and asked for the goals to keep only the
outcome and its argument (`1b8b51989`,
`crates/agent-skills/docs/open-issues/goal-setting-draws-design-into-the-goals.md`,
and `4eb69e1f1`, commit message).

So a consequence is useful for discovering intent even when the answer
should not enter the goal. The November discussion found the same thing
by trial. In an illustrative rewrite, a goal lost all eleven of its cases
and kept its direction, because each case only settled how to pursue it
(`82b493a51`, same plan, lines 1523 to 1555). The session also stated the
limit. It had tried this on purposes and had not tried it on a boundary.

### Noticing an unexplained preference

An interim idea from late October deserves recovery. Sometimes the owner
chose between two adequate designs and no goal explained the choice. Such
a choice was treated as a possible missing goal, especially when the same
preference returned (the issue deleted by `03d6ad224`,
`crates/agent-skills/docs/open-issues/what-a-proper-goal-is-has-no-design.md`).

This finds purposes in what people do. It suits a project that has a
history and no written purposes. I found no goal attributed to it, so its
usefulness is a hypothesis. It also needs care. A repeated preference can
be a habit, a principle or an answer the agent suggested. The project
itself observed that owners approve suggested defaults without examining
them closely (`cb12cfbac`,
`crates/agent-skills/docs/design/owner-and-intent.md`, under
`fork-choice-names-whose-ranking-it-was`).

## What December did differently

### How participation was found

The record already protected collaborative design. The goal before the
session explained that owners and agents should design together because
argument produces the design that best serves the goals (`cb12cfbac`,
`docs/goals/owner.md`). In the first December inventory the reason was
similar. Agents would contribute knowledge, alternatives and challenges
(B3, L28690). Asked whether anything was missing, the owner answered that
nothing was, with no higher-level insight to offer “for now at least”
(Q59, L28697).

About sixteen and a half hours later, with implementation under way, the
owner returned (L32088). They set out the reason already agreed and argued
against its sufficiency. With capable agents and clear goals, an owner
could supply missing facts through a form. That would satisfy the stated
reason and remove what they cared about. They want owners to understand
what is being built by taking part in it. They named scientific software
as a place where the alternative would be intolerable, and added that
participation helps reveal whether the goals lead in the right direction.

The agent then sharpened the point with a hypothetical. Suppose
explanations afterwards gave the owner equal understanding. Would that be
as good (Q101, L32111)? The owner said participation still mattered
(L32118). The next question, about depth, produced a concrete picture.
Component purposes, interfaces, data and tests matter to this owner, and
individual functions do not. For scientific work the algorithm and its
practical deviations matter too.

The effects were substantial. Participation became an independent goal
beside authority and visibility (Q226, L39249 and L39256). An independent
reader noticed that offering an “opportunity” to participate would permit
a workflow that leaves owners out unless they intervene, and the wording
became an active commitment (L39364). It survives in `docs/goals.md` and
opens the present Design method.

**What the evidence supports.** The owner made the discovery between
messages. The archive calls it a realisation during the day and does not
identify a cause. No questionnaire or prompt can claim it. The hypothetical
tested and clarified a purpose the owner had already expressed.

**A plausible contribution from the earlier discussion.** An explicit
reason had been written down, so the owner could find it inadequate. The
owner's own move is teachable. Imagine the agreed benefit delivered in
another way, then ask what has been lost.

### Comparison with the earlier proposals

| Question | November proposal | December experience |
| --- | --- | --- |
| Where does intent come from? | It forms when consequences are shown. | Sometimes. It can also form away from the conversation, or by finding an accepted reason too weak. |
| When should discovery happen? | Before drafting. | Throughout. A draft, a pause, a real implementation and a complete reading each revealed something. |
| What do we examine? | Recorded decisions the outcome would affect. | Also imagined projects, future contributors, other ways to deliver a benefit and the owner's wider work. |
| Who proposes the cases? | The agent. | Both. The outside contributor and the form filled in for an autonomous agent were the owner's. |
| What happens to the answers? | They inform a goal draft. | They can become a goal, a principle, an assumption, evidence or a design idea. |

December therefore supports the November observation and weakens its
proposed position in a sequence. The timing problem was real. A fixed
stage before drafting would still have missed participation.

### Other December episodes that add something

**Purpose behind a familiar feature.** The rendered documentation site had
been recorded since September as a goal tied to one tool (`c5d93817c`). In
November the owner confirmed that it was meant for every project and was
unsure how the wording had drifted (`c35fe607c^`, same analysis, line 224).
In December, when they pictured a quite different interactive viewer, they
could say that the purpose was helping people explore a project's
knowledge (L27238). Publishing it for independent readers became a
separate purpose. Imagining a replacement separated purposes that
three months of rewording had left joined.

**A correction to a tempting test.** At L27209 the owner suggested that a
goal cannot really be defended by argument. By L27936 they had moved. We
always have reasons for what we pursue, and explaining them is healthy.
What matters is whether the owner wants the outcome independently of a
particular argument for it. The earlier statement should not be taught by
itself. A similar November idea, that a goal is what the owner would hold
against an argument about cost, was also proposed and withdrawn.

**Reading the whole, twice.** The owner found the complete draft fairly
good and still saw that one goal emphasised Rust where small teams and
large projects mattered more (L39392). They also suspected that some
reasons had been forgotten. Two independent readers compared the draft
with the discussion. Both recovered the same missing motivation, that
agents make it practical for a very small team to maintain deep
documentation. One also found two agreed commitments that had faded in
drafting (L39520 and L39541).

**Discovery and design inform each other.** The agent warned against
waiting for goals before exploring design, since a goal may be understood
only through its consequences (L27929). The owner later preferred to
record goals early and reopen them, because all of it was circular and
work had to start somewhere (L39071).

**A question can fail through its form.** At Q48 the agent asked for a
classification of an expectation and the owner had a hard time seeing the
consequences (L28006). They reached an answer by reasoning about what
would follow in practice. Ask about the choice a reader would make before
asking which category it belongs to.

## What the present reference already teaches

| Technique | Present coverage | What a reader could still miss |
| --- | --- | --- |
| Describe successful use, a boundary, a conflict and a disappointment | Strong, at the start of Foundations | What to do when the owner cannot answer yet |
| Test whether a property is wanted independently | Strong | Testing the reason given for a purpose everybody already accepts |
| Distinguish exclusion from lack of support | Strong | Separating intended users from the present state of actual ones |
| Try a different implementation | Strong, with the website example | Little |
| Apply a tentative purpose across many real cases | Partial. Cases appear mainly when examining two readings | Using them early, so the owner can discover the purpose |
| Rebuild the project from its purposes | Absent | A way to find connections and gaps in an existing list |
| Notice repeated unexplained choices | Absent | A way in for a project with history and few written purposes |
| Return after a pause or an experience | Weak. Direction changes are named as occasions | A satisfied answer may be provisional |
| Independent comparison with original statements | Strong in the reference and the role | Little. December supports it well |
| Keep answers about means out of goals | Present as a review response | Expecting this while eliciting cases |

The Design method already teaches several relevant moves. It walks through
ordinary use, separates intention, preference and premise, asks what would
matter if the solution were unnecessary and removes requirements to see
what breaks. Foundations could point to that section where the owner
struggles to state a purpose. The agent's fuller December list, at L42081,
includes asking about previous attempts and changing one important
assumption.

The Foundations reviewer role asks for missing purposes. It could benefit
from one idea here. A reader can compare a draft with the discussion and
recover what was lost. They cannot be expected to find a purpose nobody
has expressed. Participation would have passed an honest comparison with
the discussion on 17 December.

## What transfers and what was local

| Probably transferable | Local to this project or period |
| --- | --- |
| An intention may form during the conversation | A separate step before every draft |
| Concrete consequences help an owner recognise and correct a purpose | Fixed blocks of required, admitted and excluded cases |
| A tentative statement can be useful because it is wrong | Rounds, severity counts and stopping rules |
| Sources should distinguish what an owner said from what an agent inferred | Ruling on every goal by its identifier |
| Existing design is evidence about purpose and can also mislead | The table of crates that happened to expose a rule |
| Intended use can differ from the condition of present users | Rust, agents, Git and linear history |
| A practice may serve a purpose nobody has named | Participation in design as a goal |

The last row needs emphasis. This owner values participation for reasons
connected to their work. A consumer's owner may want results from a
system they never study. The handbook should teach how to find out.

## Suggestions for our discussion

**Should Foundations admit that the owner may not know yet?** The November
case supports a short passage for that moment. An agent could offer a
provisional purpose, apply it to several real or imagined uses and ask
which result feels wrong. The danger is anchoring the owner on the
agent's idea. Offering two materially different directions, or starting
from a decision the owner disliked, may reduce it. We have not tested
either.

**Could participation become the worked example?** It can show an accepted
practice, a plausible reason, an alternative that satisfies the reason
and an owner who still objects. It should say that the insight arrived
after a satisfied review, and that no technique produced it on demand. A
neutral example might avoid suggesting that every project wants the same
purpose.

**Is rebuilding from nothing useful to a new project?** Here it helped with
54 existing goals. A new project could try it with imagined capabilities.
I would present it as a way to examine a list and pair it immediately with
its blind spots, which are boundaries, priorities and values that leave no
mark on the product.

**What should prompt a return?** The history offers several signals. A
design is accepted for a reason that no longer convinces anyone. Good
alternatives keep being rejected because of one goal. Agents protect a
use nobody intended. The owner repeatedly makes a choice the record
cannot explain. These seem more helpful than a scheduled review.

**Where should answers go while their kind is unclear?** Twice, useful
answers about cases were pulled into goals and made them worse. Working
notes could keep the owner's example without deciding whether it is a
commitment. Classification can wait until the distinction affects what
someone would do.

**How do we keep the reason for a rejection in proportion?** The discovery
step was dropped because two component cases disappeared. A later reader
could easily have inferred that the need had disappeared. When we retire
a method, we could ask which observation it answered and whether that
observation can still occur. This belongs in recording or design more
than in Foundations.

## Gaps and leads

- I could not establish what the owner was doing or thinking when the
  participation purpose became clear. They are the only source. It would
  be worth asking what made the earlier reason feel insufficient.
- The owner's verbatim account of the command-line episode was not found
  in committed material. They could confirm whether the four recorded
  triggers match their recollection.
- I found no committed trial of the proposed discussion before drafting.
  It was rejected on expected value, so its effectiveness is unknown.
- I found no case of a project with no record discovering its purposes
  through these methods. An adopter's goals were reportedly approved in a
  rush because the proposals read well (`6f75bc981^`,
  `docs/plans/specs/goal-standard-and-review.md:703`). That suggests a new
  project may be most exposed to persuasive drafts.
- Whether an agent can reliably recognise an inadequate reason before the
  owner does is open.

## Retrieving the evidence

Every commit named here is reachable from the investigated branch at
`cd7e4d68b`. A caret after a commit means
its parent, used where the commit deleted the file.

```sh
# The December archive, with L numbers in its message headings
git show 9f2fed3d1:.knowledge-architect/history/engineering-knowledge/README.md

# The proposal, then the decision against it
f=crates/agent-skills/docs/open-issues/goal-setting-has-no-step-to-discover-an-intent-the-owner-does-not-hold-yet.md
git show 2295bd4d1:$f
git show 82b493a51:docs/plans/milestones/goals-at-the-root/README.md

# Rebuilding the goals, with the owner's replies
git show c35fe607c^:docs/goal-reviews/2026-11-10-goals-at-the-root-analysis.md

# Redefining whom the project serves
git show 2a4402b94^:docs/goal-reviews/2026-11-01-narrowed-scope.md

# Other goal reviews, all deleted after use
git log --all --name-status -- docs/goal-reviews/

# Every version of the old method, across its two names
git log --all --oneline -- '*setting-goals/SKILL.md' '*goal-setting/SKILL.md'
```

Several commits from 11 to 14 December exist in many rewritten copies.
Check with `git merge-base --is-ancestor <commit> HEAD` before citing one.
Searching deleted file names was more productive than searching commit
messages. The proposal's title describes the idea well, while its commit
subject only mentions an intake of forty files.
