# Planning for the next person who must act

Q1139–1142 settled the purposes of a plan and how the work can
change what the document needs to explain. Sections 2 onward contain
working proposals alongside earlier agreements identified by question
number. Q1143–1146 cover trust in the working document. Q1147–1150
distinguish reasons for dividing work. Q1151–1154 cover temporary
behaviour. Q1155–1158 cover handoff and resumption. Q1159–1162 cover retirement.

## 1. What could someone lose without a plan?

Q1135–1138 settled how [Design](design.md) judges readiness. Planning explains how to proceed from there.

### Q1139–1142 · What changes with the use of the document?

Keep communication, continuity, coordination, execution and evaluation
as reasons to plan. Teach both examples below in Planning. A trial can
settle one question while another remains open. Change the account
where a commitment emerges or a premise fails. See
`design@methodology@plan-lifetime`.

Q281–285 and Q414–431 identified communication, coordination,
continuity and evaluation. A directory can be unnecessary for a repair
one person will finish now. A single consequential choice can justify
one if the next person needs to know why it is still unsettled.

| What could go wrong? | What a useful plan supplies | When to test this |
| --- | --- | --- |
| The owner cannot see what an answer would change. | Current proposal, rival and deciding consideration. | During discussion, before seeking agreement. |
| Two contributors each assume the other will change a reader. | Dependency, common interface and who can proceed. | Before dividing work. |
| A later agent treats an illustration as a promise. | Intent, constraints, examples clearly distinguished and discretion left. | Before handoff or a long interruption. |
| A staged migration looks complete because the new format parses. | What each intermediate result establishes and what remains untested. | When choosing checkpoints and reporting progress. |

Use the same explanation while understanding the problem and arranging
work. Turning exploratory notes into an execution plan is editing for
the next reader. Do not copy every question into a second formal spec.
A reader should be able to tell what is true of the project, what is
decided for later, and what is merely being tried.

### Example A. Learn by changing the thing

A game designer wants movement that feels responsive without erasing
a deliberate sense of weight. An implementation schedule specifying the
final acceleration curve now would turn an untested guess into a
constraint. Decide what would let the owner judge the result. Try a short
route with a stop, reversal and landing, retain the previous behaviour
for comparison, and vary one mechanism while observing the others.
Ask the owner to play. A change that feels better can break deterministic
replay. Check that expectation independently before extending the trial.

The [independent review of the two examples](material/planning/purposes.md)
found that the first draft left readers guessing whether replay had
actually failed. The published example now separates the owner's
preference from the observed divergence and the suspected cause.
It identifies what can proceed on the original version. In the
migration example, a collection that must use one format lets the
implementer test copies while conversion waits for a decision.
The chapter also keeps the concrete occasions for starting a plan.

Our own method recovery follows a similar pattern. Work through one
problem, try actual prose in context when authorised, examine what
another reader receives, record what matters and revisit the next
problem. A foundations discussion may discover that a goal is an
assumption. An audit can expose a false premise requiring a design
decision. Plan the next discriminating observation and the opportunity
for scrutiny. Committing to the entire sequence in advance can obscure
the better question that emerges.

How cheaply can we try the real thing, and could seeing it change
what we want? If so, build in opportunities to stop and reconsider.
During a long trial, keep durable discoveries current, invite independent
scrutiny of coherent changes and occasionally compare the discussion
against both the live document and the work. Otherwise a succession
of promising results can quietly displace the owner's original concern.

### Example B. Finish design before unattended work

A project will change its record representation and the owner will be
absent during implementation. Two writers producing incompatible output
would be expensive. Establish how to identify each form, what readers
must support at each point, whether old records will be migrated by
hand, which losses require stopping and how a contributor can establish
that references still mean the same thing.

Give a cold implementer a real old record and ask them to trace the
first change. If they cannot tell whether a previously ambiguous link
should be rejected or interpreted, settle that before departure. A
sample routine in the plan does not settle it. If the routine cannot
compile, a contributor can change it. If it silently chooses a target
where the decision was to diagnose ambiguity, it must change.

| Moment | What someone can now rely on | What is still open |
| --- | --- | --- |
| Investigate the existing readers and examples | We know where the old form is consumed within the examined scope. | Whether outside users rely on it. |
| Build a reader and compare both representations on existing material | We can identify changed targets in that sample. | Acceptance policy and any remaining ambiguous cases. |
| Switch the writer after the chosen readers are ready | New output can be exercised end to end. | Whether the migration preserved the reasons and qualifications in the prose. |
| Reconcile and review | We have examined residual differences against the commitments. | Anything explicitly left to consumers or later work. |

If consumer compatibility is unpromised, an agreed single transition and
a clear diagnostic may eliminate dual readers entirely. A new discovery
about a published contract is a reason to return to the owner. Keep
unaffected work moving. Give implementers guidance on how to act without
the owner, including how to recognise the limit of their discretion.

Suppose the owner leaves and the trial finds 40 ambiguous records.
If the agreement was to diagnose ambiguity, exercise the diagnostic
on them. If the plan assumed every record had exactly one target,
stop conversion of those records. Keep examples and show how the
possible interpretations affect readers. Continue independent work
such as testing unambiguous cases. A cheap fallback that silently
chooses the first target would decide the missing policy by accident.

### What changes in the plan?

Planning introduces the examples before the file layout. Readers can
use them to decide what will help before organising the work. The
same document can carry a settled storage design and an experiment
with the display. Revise the part affected by a discovery.

A full plan before implementation is valuable where interfaces, delegation
or costly dependencies require it. As a standing demand it buys false
precision. A permanently provisional plan can strand the next contributor.
Change the standard of completeness with the use being made of the text.
A cold review for a trial asks whether we can learn the intended thing.
A handoff review asks whether a new person can finish responsibly.

## 2. How can an evolving plan stay useful?

### Q1143–1146 · What can a reader trust?

Agreed to distinguish currency, authority and applicability. Combine
ongoing edits with occasional consolidation. Identify the limits of
what has been checked when readers could mistake a proposal for a
decision. A date or formal status on every section would itself need
maintenance. See `design@methodology@plan-lifetime`.

We tried the method on [recording](recording.md). An independent
[inventory before consolidation](material/planning/inventory.md)
followed the proposed migration from the entry page and the old
notes into the later discussion and implementation. The converter
still exists for the intermediate layout, but the next migration
retires it. Current behaviour alone could confirm the wrong plan.
The report's suggestion to settle the first three declarations again
overlooks Q1015–1017. Check their delivery at the switch.

The earlier trials remain available by subject. Correct both the
route from the overview and the advice someone could reach through
search. This exercise checked migration conflicts and delivery of
recording guidance. It did not revalidate every earlier experiment
or complete the remaining editorial assessment.

The [fresh reading of the consolidation](material/planning/consolidation.md)
identified a lost warning about missing tag selection and stale guidance
on heading levels. We restored the warning, corrected the examples
and followed references across the new files. The reviewer saw two
drafts. The final mechanical checks cover the resulting tree. A split
can leave a phrase such as “above” pointing nowhere even if all the
file links resolve.

### Working proposals for handoff and execution

Keep the entry page short enough to regain orientation. Link explanatory
subjects and evidence. Put the current understanding at the place a
reader will consult. Revise earlier claims when superseded. Preserve
why an approach failed if someone is likely to repeat it. At a break in
the work, try explaining what a contributor can start, what is blocked,
what was learned and which assumption could invalidate the next effort.
Update the parts that would give a wrong answer. No log per edit.

A raw survey can live under the plan's material directory before a
careful grounding account exists. Explain the question, provenance and
limits in the checked prose. A transcript can preserve how a direction
emerged. Keep tool details separately when they establish an important
claim. Q860 favours keeping the discussion itself for substantial design.
Tool calls can be omitted from that archive. A claim that verification
ran needs other evidence. Follow the project's publication policy
before committing material. A plan must remain usable without reading
a transcript. Expensive established discoveries can warrant a durable
home before implementation. Future behaviour stays a proposal until true.

### Q1116 and follow-up · Participation and autonomous work

The owner found that implementing during this discussion helped us
develop a shared understanding. In a larger engineering effort the
work after design can take far longer than the discussion. Keep a
route to finish the design together and then implement autonomously.
The first trial can inform the plan for the rest. Revisit what a
handoff needs and how to recognise readiness during planning.

For topics discussed in several places, keep relevant question
numbers with the explanation so a reader can return to the transcript.
This is an informal navigation aid. See [design](design.md).

### Q1147–1150 · Separate the reasons for a boundary

Agreed to distinguish learning, dependency, coordination, review,
comprehension and integration. Establish the useful divisions first.
Then choose commits, branches and integration points. Put reasons
that affect execution in the plan itself. See
`design@methodology@execution-boundaries`. The cases below illustrate
the reasoning. See Q1151–1154 below for temporary behaviour.

An [independent reading of the first draft](material/planning/boundaries.md)
compared the published chapter with the previous instructions, then
examined the design and working notes. It caught the loss of guidance
on intermediate checks and deliberate discrepancies. The revised
example explains why a reader might have to ship first and when to
check the interaction with the writer. It also distinguishes examining
a refactor alone from judging how it prepares the following change.
Both tables remain because one identifies prerequisites and the other
helps decide where to divide work.

| Why pause here? | Example | What need not happen at this point |
| --- | --- | --- |
| A wrong premise could waste most later work. | Establish whether native continuation preserves a usable conversation. | Design every downstream task. |
| A later change depends on a shared representation. | Settle which states a reader can return. | Publish a standalone library. |
| Someone can judge a coherent result now. | Review the reader's interpretation before generating thousands of new links. | Merge a half-supported format. |
| A second contributor can start. | Provide a settled input and output with examples of failures. | Require each to read the entire design register again. |
| A coherent change can serve users. | Deliver an independently useful query before another consumer exists. | Hold it back until the whole programme finishes. |
| The next change makes the old one hard to assess. | Separate a behaviour-preserving refactor from the semantic change. | Insist on only file moves or a branch per step. |

A large refactor can keep one branch and still have early cold readings,
focused code reviews and periodic checks of the discussion against the
plan and work. Keep the identity of the examined revision or material
available. Tell a later reviewer which conclusions a change puts in
doubt. Give particular attention to joins across individually reviewed
pieces. A green check on each piece does not establish that the pieces
work together. The final candidate still needs verification and
independent coverage under Contribute.

A long branch postpones integration feedback and can make other work
harder. Use it when repeated integration would require substantial
temporary arrangements. Explain which intermediate discrepancies are
expected and how the combined result will be judged. Conversely, merging
a reviewed plan alone can establish a shared basis for several branches.
The plan author should explain which strategy fits. A general execution
method cannot infer it from the plan's size or directory shape.

## 3. Q1159–1162 · What must be true before retirement?

We agreed to compare settled commitments, actual results and open work
with what will remain, including when work stops without implementation.
Examine dependencies wherever they occur. Correct the account of the
outcome while preserving intelligible earlier explorations. See
`design@methodology@retiring-plans` and the [historical investigation](material/planning/history.md)
section 5.3. The archived ventus account groups the December 1 W4
and December 4 W3 reports. Both describe premature recording caught
before integration.

The [review of the retirement draft](material/planning/retirement.md)
tried an abandoned migration and a dependent plan. We clarified
where the historical account and current reasons belong, how to
notice remaining transition work and how to expose a failed premise
without redesigning the dependent plan. The earlier reason for
deferring that choice appears in the agent-skills plan-documents
design at v0.12.0, lines 879–881.

### Earlier examples and roadmap considerations

A live document can contain wrong proposals. A retired one can become
someone's best historical evidence. Before it goes, correct a misleading
account of what participants settled. If implementation departed from
that agreement, identify which later decision superseded it or leave
the discrepancy visible for resolution. Avoid rewriting the conversation
to make the final implementation look inevitable.

For example, “the owner agreed to automatic conversion” is wrong if the
owner only authorised investigating conversion. Correct that even if no
converter shipped. The record of why manual migration was ultimately
chosen belongs with the maintained solution. Someone asking how the
misunderstanding arose may still need the earlier conversation.

Transfer useful knowledge as it arises. A plan replacing an idea can
make an issue redundant. A plan promising a fix leaves the defect real.
When the direction stalls, preserve unresolved problems, leads and
re-entry conditions where others will find them. A roadmap can explain
why a release depends on them. Q426's example of a large external
specification justifies ordering work well before designing each item.
Keep roadmap advice distinct from a release commitment. A separate
roadmapping method can wait.

Before deletion, try a future lookup and a remaining review. Can the
reader get the settled direction, actual behaviour and unresolved work?
Could a rewrite invalidate the only evidence pointer? Retain the plan
while it is still needed. Preserve the useful discussion even when it
never led to implementation. See recording for the distinction between
temporary supporting material and a selection retained in Git history.

## Discussion anchors

Compare the earlier planning-execution chapter under
3cf8078f3^ in docs/plans/project-foundations, the owner's qualifications
at Q29–34, Q281–285, Q345–346, Q414–431 and especially Q859–863.
Q649–652 chose iteration for this branch. See the opening of this plan,
the combination and chaining section of authoring.md and [the recording trials on
iteration](recording-examples.md). The present plan method already
permits many shapes. The proposals add ways to choose, re-evaluate and
hand them over. They do not require new plan syntax.

## 4. What the old execution method protected

### Q1155–1158 · What remains trustworthy at handoff?

We adopted the three questions below. Put commitments in the active
plan, test consequential premises when relying on them and use evidence
that still applies. This includes discoveries within the same session.
See `design@methodology@plan-handoff`. The catalogue now directs
contributors continuing planned work to Planning. A survey can need
this just as much as code. Implementation shows how a change of
interface can invalidate a premise. The history commands trial below
examined the handoff. An [independent review](material/planning/handoff.md)
tried resuming that work with the revised methods. It identified a
missing cue for someone inheriting an incomplete handoff. We restored
the route through linked evidence, the cold reader's question about
judging success and the general scope of returning to design. We
brought the porting constraints into the history plan itself. The
reviewer saw working notes during the trial, so this gives us examples
of omissions rather than an independent test of cold discovery.

### Three different failures at handoff

| Question | Historical evidence | Proposed response |
| --- | --- | --- |
| Can another person act without guessing? | The cold-implementer brief at v0.12.0 and planning/SKILL.md under crates/agent-skills/content separate this from other readings. | Ask someone to try the next meaningful step with only material the implementer will have. |
| Does this reflect the discussion? | The same planning skill also sent a transcript reader. Compare db9c150ae and c72d42961 for repairs. | Let that reader see the conversation. Preserve the opposite starting condition for the cold reading. |
| Could the plan be both actionable and faithful but wrong? | dc08f98f9 records a difference between line-ending handling in a check and an installer that mattered to the proposed repair. | Have a reader challenge pivotal claims about the existing system. One cold reader can try this after the first reading. A risky technical premise can warrant separate expertise. |

At 0f0fe26db, crates/methodology/src/guidance/execution.txt required an
audit per slice, with an exception tied to the session and movements
of main for a standalone spec. The question this addressed survives the
retirement of Work. Compare 7c1002ab0 on actual Git revision handling
and blob paths with 13bbd7041 on a formerly complete table made incomplete
by additions. One problem can exist on the day of writing. The other
can arise between writing and use. Neither elapsed time nor a commit
count decides which facts need attention.

### Working draft after the first critique

> Start with the outcome, commitments and reasons in the current plan.
> Find project-specific instructions the plan still depends on, including
> decisions now buried in material it links. Compare the governing goals
> and designs in the affected component and its parents. What changed
> since the choice was made? Which decisions still bind?
>
> Which parts depend on facts about the project? Trace one consequential
> step through the actual interfaces and try a case on which a mistaken
> premise would change the result. Check changes since the relevant
> investigation, including after a rebase. Look for work already done,
> new consumers and assumptions that have expired.
>
> If a name moved, follow it. If two readers now disagree about the data
> format, revisit the affected design before building on either reading.
> Expand the investigation when the change crosses the boundary you
> relied on. Tell anyone working from the old premise what changed.

At the study revision we examined docs/plans/history-commands. The checked
README points to the remaining path rewrites. The preserved chapter
invokes rules 3, 5 and 6. The older README under material/previous
contains those rules alongside instructions for a retired workflow.
A reader can follow every link and still have trouble separating the
applicable porting constraints from obsolete mechanics. We lifted the commitments and reference revision
into the active explanation. Check them against the present project
when resuming. The historical source remains available. No general decoder for obsolete plans is
needed. The roadmap already suggests this work as a methods trial.

The independent reader found a specific trap. Rule 1 selects triocfd
at 40a08434ea9a5ebc1af93627f734e6ff3dce1d34. Rules 2–6 include reading
the original tests, accounting for adaptations, avoiding a copy of the
Python implementation and checking tool claims locally. Recover the
owner's scope before translating old procedural requirements. A retired
goal cited in the rationale does not by itself cancel an owner ruling.
Compare `design@history@a-rewrite-refuses-a-commit-it-empties` with the
older open question about where to record the refusal. The old
chapter already settled the behaviour in claim C6. The current record
and replay implementation distinguish a commit emptied by the rewrite
from one that was already empty.

In the preserved transcript, owner exchanges L993, L1014 and L1021
explain the value of the original tests, the limits of using one
project's history to judge another and the scope of the porting rules.
These are transcript labels. Before the repair the active README gave
the commands and behaviour but left these constraints in historical
material alongside retired execution instructions. We examined the handoff only. The
port itself and its assumptions about external tools remain unverified.

At handoff say which consequential parts were last checked against
which revision if otherwise unclear. A file's last modification might
only be a layout migration. Requiring dates on every section would
create another set of claims to maintain. Try a short statement at
the handoff first.

### Q1104 · Does an intermediate result have to stand alone?

The owner observed
that tying review to integration encouraged creating more mergeable
slices to get earlier feedback. This could dictate an order with little
engineering justification. Ask which problem a proposed boundary solves
and what temporary work it would create. Compare the table above.

### Q1151–1154 · What can someone rely on today?

The development skill at v0.12.0, under “Incompleteness is recorded,
never encoded”, argued that adding a refusal merely to signal unfinished
work could create the appearance of a permanent guarantee. Commit
7ec5d40b9 explicitly retained that teaching from thaum. We retained
the warning and dropped the general prohibition.

A useful contrast is thaum's stubs-over-deferral principle in
docs/principles.md at that project's revision 53656088. A named empty
stage makes required execution order observable to tests before its
behaviour exists. Exposing it as a player-visible event would suggest
something happened when nothing did. Ask what is already meaningful
to which reader, which state could reach a user, and how someone
finishing the work will know what can safely disappear. See
`design@methodology@unfinished-behaviour`.

We kept the distinction between an unimplemented intention,
established structure, transitional mechanism and protective behaviour.
Planning explains consequential intermediate states and when to revisit
them. Implementation checks what each observer can conclude and
explains restrictions near code when they could be mistaken for policy.
A temporary restriction can be explained without opening an issue
for it. No separate inventory of placeholders is needed.

An [independent review of the draft](material/planning/unfinished.md)
read the published methods before checking the rationale. We restored
the check on promises in documentation, gave the contributor inheriting
a refusal a way to investigate it and chose a log example that remains
valid after implementation. We also clarified the issue option and
kept the limits of the sequence example in the design record.

### When a plan depends on another

Before retiring a producer plan, follow references from other plans.
Ask what each assumed would be built and compare with what shipped.
For example, a consumer might expect a query to enumerate every use
while the delivered query covers only scanned files. Updating the link
to point at the new command would preserve the false premise. Repair
the consumer's reasoning or surface the open question. The older
plan-execution/SKILL.md at v0.12.0 lines 326–338 tied this concern to
retirement machinery. The useful question fits directly beside today's
instruction to repair incoming references.

### Give temporary discrepancies an end

Read `issue@knowledge-architect@when-should-a-refactor-share-one-branch`,
especially the consumer exercises and final coverage. On a long branch
a new reader may accept both forms while the writer still emits the old
one. Explain what remains intentionally inconsistent, what would make
it a defect and when to look again. Try a real consumer as soon as the
boundary exists. Before the range grows large, identify how to divide
later review and who will examine interactions. The earlier trials give
reasons to try this. They did not measure comparative savings.

### Earlier P3 question about extra work

The earlier question about how much evidence warrants additional
investigation at retirement remains a matter of judgement. A missing
reason someone still needs or a consequential disagreement between
plan and result gives a concrete question to pursue. The length of
the plan alone tells us little about the need for further work.

## Reports from this work

The [historical investigation](material/planning/history.md) compared handoff, iteration and retirement
across earlier methods and the study revision identified in the plan
README. A fresh reader then [challenged the working proposal](material/planning/critique.md).
The critique addresses an earlier draft. Use the discussion above to
see which objections changed the proposal.
