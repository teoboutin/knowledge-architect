# Working with a plan

When a plan helps, what its reader can trust, where it divides the work, and what has to survive when it goes.

## Maintain a working design until its knowledge has transferred `subject:plan-lifetime`

### Who decides that a plan comes first?

The owner does, when a discussion closes, on a recommendation with its reason. They find it "always difficult to determine a way by which an agent can choose between plan first, or direct implementation". The 0.12 skill had a test with three conditions and pages of definitions, which is the kind of decision tree that agents stretch.
A plan helps when someone who was not in the discussion builds it, when the work takes several branches or when a wrong direction would be costly to undo. The owner found that writing a plan the way 0.12 did "was quite good", only "excessively strict on structure over content" and nearly mandatory. Nobody has yet gone through a discussion, a reviewed plan and an autonomous implementation in this form.

### Keep a way back to the exchange

The working document lets participants check their understanding while
they can still change direction. Give a new reader a short path to what
is settled, why, what remains open and how to proceed. Long deliberations
once overwhelmed the readers assigned to inspect a plan. Keep detailed
surveys and supporting material reachable without making them the route
to the decision.

Question numbers let participants refer to one choice in a long
conversation. Putting the relevant numbers beside the subject in
the working document also helps someone find the exact exchange
when a qualification matters. A subject can emerge across several
rounds. Nearby answers can qualify or replace an earlier agreement.
Treat the numbers as search aids and keep the result understandable
when the transcript is unavailable. Checking a numbering scheme
could establish neither the scope of consent nor the meaning of the
answer. There is no prescribed syntax or separate audit of the numbers.

### When can we preserve the conversation?

A new session may have the plan and its own transcript but no access to
the exchange that shaped the plan. A final reply can omit an assurance
the owner received in a progress update. Keep intermediate messages in
the conversation selection. A transcript records what the harness
attributed to participants. It cannot certify what appeared on screen.
Tool activity can help verify a claim separately.

A design discussion has a message that opens it and one that closes it, per `design@methodology@nothing-is-built-while-a-discussion-is-open`. The archive holds what lies between them, and any message with a substantial proposal that the discussion took up,
so nobody has to judge which exchanges are useful. The owner proposed this, and finds a clear limit on what to archive and when "fairly important".

| Case | What happens | Why |
| --- | --- | --- |
| Someone brought a substantial proposal before the opening message | It is included, unless the subject was put off and the message is very old | The proposal is what prompted the choice. An owner often brings one, and the agent then opens the discussion. |
| The owner rules on the subject after the close | It is added | After the discussion of 30 December 2026 one more ruling settled what an agent does with a choice that it meets while working alone. |
| One message and a yes | No archive | The commit message holds the outcome. |
| Nothing is built | Archived with the branch that records why | The reasons against an idea are easily lost. |
| Conversation outside a discussion | No archive | What lasts goes into the record. A remark that nobody recorded is lost once the harness deletes the session. |

The other way is to archive everything since the last archive. It loses nothing. Two such archives here had 322 and 169 KB and mixed many subjects, while the
discussion on design discussions has 51 KB. Here the owner allows each before it becomes public, and a later reader looks for one subject.

The archive goes at the end of a branch that the discussion led to, and Contribute asks for it before the merge. A branch of its own needs a run of CI and a merge.
The owner finds that a waste of time for so little value. The two commits that add and remove the file say nothing about the present project, so the shape we ask of the other commits, `design@methodology@one-commit-for-the-records`, does not apply to them.
An archive that waits for the owner's permission holds up no merge. It leaves an issue, since the working document that names the session goes with the branch.
Archiving at the merge and not at the close has a cost. Claude Code deletes a session after 30 days by default, per `grounding@harnesses@session-files`. Discuss therefore asks for the file at the close if the merge is far away.

The history directory gives future investigators a place to search
across changes in plan layout, even for work without a plan. When the
exchange will be consulted alongside an active plan, keeping it with
that plan can spare readers a search through history. Preserve one
accessible copy and point subsequent reviewers to it.

### Why can different parts of a plan need different treatment?

A document that helps participants compare proposals can still leave
an implementer guessing which proposal won. Conversely, specifying
the result of a trial in advance can give an untested guess the force
of an agreement. Ask which uses the document must support now. Helping
participants communicate, recover earlier reasoning, coordinate work,
act independently and evaluate the result can require different detail.

A trial may settle one interaction while leaving another open.
Agreement on the desired behaviour can coexist with evidence that
the prototype violates a requirement. Someone taking over needs
to know both before deciding what can safely build on the trial. A failed
premise can reopen a choice even during autonomous implementation.
Revise the affected explanation when its use changes. A single status
for the whole plan would hide these differences. Copying decisions
into a second execution document would give readers two accounts to
reconcile whenever the investigation changes direction.

Which details of an example in a plan bind is in `design@methodology@an-example-says-what-it-commits-to`.

### How far can someone trust a living plan?

In the plan for the new handbook of December 2026, the proposed converter for a
directory of design areas remained easy to find after the owner
chose manual migration for recursive areas. The original trial still
explained what a move could lose. Deleting it would discard useful
evidence. Following it as a current instruction would keep a tool
the project had decided to retire. Compare the recording documents
across “Teach how to consolidate a living plan and reconcile the
record migration trials” in Git history.

Separate currency, authority and applicability. An accurate account
of a proposal can be current without conferring authority. A settled
choice can depend on a premise that no longer holds. Neither the file's
last edit nor a single status for the plan distinguishes these cases.

Try entering through the overview and through a passage found by
search. Repair both routes when they disagree. At handoff a short
statement identifying the comparison made and its limits can keep
unexamined material from inheriting confidence in a checked passage.
A date or a required status on every section could itself go stale.
Concentrate the comparison on what the next reader will depend on.

### How much to settle before implementation

While we redesigned the handbook in December 2026 the owner found that seeing changes as
we discussed them deepened their understanding and informed the next
choice. Requiring that rhythm for a long implementation could tie up
the owner for days even after the consequential questions were settled.
Design can instead end with a reviewed plan that gives an agent the
reasons, limits, verification approach and discretion to proceed
independently. A trial can help establish just enough to prepare that
handoff. Choose according to what can still be learned together.

An omitted choice can reflect deliberate room for an experiment or
a gap that forces an implementer to decide policy. Explain why a
consequential question can wait, who will decide it and what will
settle it before work relies on the answer. Explaining every ordinary implementation freedom
would bury those boundaries. A designer can judge readiness by describing
the next undertaking to the person who will carry it out. Planning makes the dependencies and occasions
for deciding visible to whoever will act.

An implementer can have enough information even while the owner lacks
the understanding needed to influence the result. Check that opportunity
separately, as in `design@methodology@which-choices-the-owner-takes-part-in`.

### When can others rely on the result?

A reviewed plan can coordinate several independently useful changes.
Explain how to integrate and check them as in
`design@methodology@where-to-divide-work-for-review-and-merging`. Leave room for
implementation to invalidate an example or even a premise.

Keep a readable version available through the review that needs it.
Earlier briefs pointed to the parent of a deletion commit and lost
their target in a history edit. A separate retirement after review
avoids that dependency. Check for unresolved commitments, reasons
and observations that would otherwise leave with the plan.

## What can a contributor trust at handoff? `subject:plan-handoff`

### A plan can be faithful and usable yet lead to a mistake

A cold reader exposes missing knowledge by trying to proceed without
the discussion. A transcript reader needs that discussion to detect
a changed commitment. Both can miss a mistaken technical premise
shared by everyone involved. Challenge that premise against the
project too. This distinction concerns the questions to answer.
A cold reader can also examine the technical case.

Technical feasibility leaves another question open. A sound change
can still violate a commitment that the participants overlooked.
Include that comparison in the plan reading. When the owner expects
autonomous work, a question returned while they can still settle it
can prevent an immediate stall at handoff. This favours early scrutiny
of consequential choices without making the owner wait for every
review to finish.

A commitment left in supplementary material is easily lost or misread. The porting
instructions for our history commands combined an agreement with the owner, to learn from
a particular implementation and its tests, with procedures of a workflow that was retired
before anyone took them up. Applying everything would have revived obsolete machinery, and
discarding everything would have lost the earlier investigation. So the plan itself
carries what governs and why, with the original exchange
available to resolve doubts.

### What must be settled before the owner leaves?

Someone who hands a plan over opens the section on handing over. What to settle before the owner leaves stands there, because the
contributor otherwise finds the gap when nobody can answer. Such a gap is a policy that the work depends on and that nobody chose, or the authority to integrate. An agreement on the design does not say whether the result may be integrated.

The other side has a check too. A session once carried out a commitment that its plan contained and nobody had shown the owner, `habit@agents@decides-for-the-owner`.
A plan reads as agreed, so whoever takes it over looks in the exchange whether the owner has seen the commitments that matter.
One within an agent's discretion does not hold up the work, per `design@methodology@an-unanswered-agent-asks-again-and-may-go-on`, unless a discussion about it is still open.

### A premise can fail before the next session

Earlier execution guidance (crates/methodology/src/guidance/execution.txt
at 0f0fe26db) called for an audit per slice. Audits caught both mistakes
in the proposal and later changes that invalidated it. See
`grounding@methodology@plan-audit-results`. The division
of work tells us little about when a consumer appears or a trial
disproves an assumption. Repeating an audit at each division risks
spending effort on settled questions while a new doubt waits.
Use the next action to identify what must hold and challenge doubtful
premises where an error would change the work.

The record changes too, through other people's work, and also while a step is under way. In December 2026 a branch
was rebased onto ten commits, and one of them had recorded the defect that a later step of its plan asked to record. The branch opened a
second issue on it, and its commit message said that none existed. So Plan asks about new designs and issues, when work is taken up and when other
commits come in. Contribute says it too, since someone who rebases midway reads that page. None of the ten commits changed an
existing decision, and a look at them would have shown the new issue. If one changes a design that the plan rests on, examine the plan again at that point. The report is
2026-12-12-knowledge-architect-operating-conditions-klarch-workflow (W1).

A trial can disprove a standing claim before it leads to an
implementation. If an archive omits missed readings, a claim that
every export includes every scheduled row already fails. A claim
limited to the live export can still hold. Leaving both corrections
and proposals in the plan until delivery risks other contributors
continuing to rely on a false premise even if the feature is abandoned.

Planning covers picking up surveys and other work as well as code.
Implementation points out where the actual interface can overturn
the plan. Keeping the execution strategy in the plan itself, as in
`design@methodology@where-to-divide-work-for-review-and-merging`, lets both use the same
reasoning without another general execution procedure.

## Where should work divide? `subject:where-to-divide-work-for-review-and-merging`

### A useful review can come before a useful installation

An independent reading of a parser can expose a wrong interpretation
before it spreads to a whole migration. Requiring a separately mergeable
change at that point can force the team to build an adapter whose only
consumer is the intermediate installation. Conversely, waiting for the
whole migration before examining the parser makes the same mistake
expensive to correct.

The owner identified this pressure when reviewing how we divided
milestones. Tying review to the merge made separate merges the way to
get feedback sooner, and the arguments for their order were often weak.
The executable methodology trial kept an old installation
available while developing its successor. A live search exposed report
formatting problems before integration. The trial shows that early scrutiny and a shared branch can coexist.
It also left over 7.5 million bytes of changes for integration,
with stale references still surfacing during the final reading.
Plan how to divide that reading and examine interactions while
the range is still manageable. The trial gives no general estimate
of the cost saved.

### A long branch for a whole refactor is an exception

Usually each step merges on its own. For some refactors a usable state at every merge costs more than the work itself. We used one long
branch three times.

| Branch | What it gained | What it cost |
| --- | --- | --- |
| The executable methodology, fourteen slices, approved by the owner as an experiment | The old installation guided the work until the new one had its callers. Nothing had to be shipped in between. | The difference to review at the end exceeded 7.5 million bytes. A last reading still found old counts and references to removed interfaces. Two defects would have shown earlier if someone had tried the result as a user. |
| The project foundations and the handbook | The checker and the record crossed the change together. The owner could go back to earlier answers. | Several reviewers could not reach evidence with the instructions they had. A combination of two features failed that each worked alone. |
| The migration of our record in December 2026 | Each part was read by someone else soon after it was written. | `check` failed until the end, and generated files conflicted between parts. We had agreed to merge one commit per part and merged about 40, so those in the middle still fail `check` on main. The comparison with the owner's words was left out for a day, since the work never seemed to conclude. |

We measured no saving against separate branches. The handbook gives no advice on when to choose one. The owner sees these as "exceptional cases that require
exceptional methods adapted per case", and three cases that went so differently support no rule. Whoever plans another can start from the table. Trying the result as a user at each step, and
deciding early how to divide the last review, might have avoided some of these costs. See also `issue@methodology@review-input-can-exceed-a-workers-context`
and `grounding@methodology@searches-overtaken-by-the-work`.

### Which history serves the reader?

A step in a plan need not become one commit. Work can call for a commit
nobody planned, such as a repair found on the way. Binding the two would
make the history contradict the plan or hide the repair.

A reviewer needs a stable object while the author keeps working.
A committed checkpoint gives a reviewer in another checkout that object and lets
another reader recover what was examined. Waiting for a polished
sequence before committing delays both recovery and early scrutiny.

The reviewer of a repair needs to see it beside what it corrects, and a later reader seldom does.
`design@methodology@one-commit-for-the-records` gives the branch another shape for them. Preserve the work documents that explain the path to
the result. A rewrite can leave the final tree unchanged and erase
every version of a retired plan. Retrieving the documents checks
preservation. Following the handoff separately checks whether the next
reader could still find them.

### Let the plan explain which results unlock further work

Learning, dependencies, coordination, review, comprehension and
integration can justify different divisions. Trace who needs which
result and when before choosing commits and branches. A working
interface can let another contributor start even if no user can
benefit from the change yet. A useful early release can justify
extra transition work in a different project.

A contributor following a plan needs the strategy where it affects
their choices. The document's size and directory structure cannot
tell them which intermediate states can stand alone. Keeping work
together also delays feedback from other development. Identify when
to exercise the combined result even if the parts received scrutiny
individually.

A deliberate discrepancy can look like a defect to a successor.
Someone might switch a writer too early to match a reader that
already accepts a new format. Explain who needs the interval and
what would make the switch safe. Otherwise even a contributor who
preserves the discrepancy can miss when it stops serving its purpose.

## What can disappear with a plan? `subject:retiring-plans`

### The proposal can outlive the evidence against it

Two ventus retrospectives (protocol slice 1, December 1, 2026, W4
and backend protocol slice 3, December 4, 2026, W3) reported that
contributors followed instructions prepared during planning and
recorded behaviour that
the work had yet to deliver. Review caught both cases before merge.
See the archived analyses under docs/retrospective-reports at 1c59b37d8^.
A list of entries to produce can make agreement on an intention
look like evidence of implementation.

Preserve useful knowledge as it emerges. At retirement compare what
was settled, what the work established and what remains open with
the accounts people will use afterwards. This also covers a survey
that rules out the proposed work. Losing its grounds could lead a
future contributor to repeat the investigation. The plan can
explain the change of direction without editing old proposals to
look as though everyone knew the answer from the start. The
maintained design needs the reasons that still justify the solution.
When the direction changes, the occasion for removing a temporary
mechanism may never come. Reassess its purpose while the people
retiring the plan can still explain why it exists.

### A repaired citation can conceal an invalid premise

Earlier execution instructions opened a question for each plan citing
one that retired. The owner had observed plans invalidating each
other when designed in advance. The risk extends to any explanation
or priority that assumes the promised result. A working link to a
narrower capability can even make that assumption more convincing.

Examine what the dependent work needs and compare it with the
outcome, including when another undertaking superseded the plan.
The old issue rule also protected the owner from having to redesign
one plan whenever another landed. Correcting a false premise can
leave the replacement decision open for the people responsible for
that work. Opening a separate issue helps
when a consequential question remains, while routine issue creation
would leave someone else to rediscover an answer already in hand.
