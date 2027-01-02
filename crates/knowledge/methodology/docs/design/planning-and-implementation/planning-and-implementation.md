# Planning and implementation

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

### Which parts of an example bind the implementer?

The owner saw implementers take untested code in a detailed plan as
settled. They forced it into the project, sometimes breaking something
else, and copied its comments along. The owner now thinks this account
overstates the harm for current models. They still see little sense in
writing a whole program in a document when it could be written in
the code, where a compiler can check it.

An example can also be the only place an agreed choice appears. An exact
flag that scripts will use is part of the design even when the sample
around it is disposable. Say in words what has to survive. The
implementer can then replace the rest without wondering which promise
went with it.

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
One within an agent's discretion does not hold up the work, per `design@methodology@which-choices-the-owner-takes-part-in`, unless a discussion about it is still open.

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

## What should a finished branch look like? `subject:one-commit-for-the-records`

On 25 December 2026 a branch of a project that uses these tools added a design subject, corrected it after a review and corrected it again after a
last one, within an hour. The first commit said that the owner had agreed to something, and the third that they had not spoken of it. Each
commit was sound work. Whoever follows the branch reads the wrong statement first.

### The owner reads commits, and agents search them

The owner looks at the difference of the whole branch when rounds of repairs make its commits impossible to follow. They
prefer focused commits that later ones do not touch much again. For documentation they usually want to see the final record at once,
"without going through incorrect texts in the meantime". Agents explore the history of these projects, and each uncorrected
version is one more text they can mistake for valid.

They want a strong preference for commits that build, with room for exceptions. In some projects they favour focused commits
even over that. So Contribute prefers commits that build and lets a clear division come first. A commit that does not build costs whoever
bisects through it, and nobody has measured how often that happens here.

In projects that use knowledge-architect they would still have liked `check` and `commits` to pass on each commit. That gave way when we saw that neither order of
code and records allows it, as shown below.

### Why one commit for all the records?

| Way | What decides |
| --- | --- |
| Fold each repair of a record into the commit it corrects | Someone has to match each repair with its commit, and a later change of the same lines makes the fold conflict. |
| Squash the whole branch | It loses the division of the code, which helps a reader follow independent changes. |
| Undo all commits and commit again by path | We tried it first. It merged a removal and a pure move into one commit, since both touched the same files, and it lost a plan retired on the branch unless someone restored it. |
| **Keep the commits of code and gather those of records** | It takes few decisions and leaves good commits alone. `squash-scattered` checks that the files do not change. |

Contribute describes the shape, the tools that help and what a rewrite can lose. It gives no sequence of commands. The owner asked for that, because we
cannot foresee every situation, and the session can work out the steps. A reviewer tried our own first sequence on three branches, and on two of them it made good commits of code worse.

`git blame` on a line of a design then leads to one large commit, so the design has to hold its reasons. We ask for that anyway.

Code and records are often committed together. On 25 December 2026, 24 of the 51 commits of one project held both. `history split-by-path`
separates them first, per `design@history@splitting-by-path`.

### Neither order keeps every commit sound

On 25 December 2026 we took the nine merges to main of one day in a project that uses 0.14.0, all that held both code and
documents, and split each into a commit of all Markdown files and one of the rest. `commits` passed on all nine as wholes. With
the code first, seven failed at the commit of code, and with the records first eight failed at the commit of records. A comment cited a design that
arrived later, or a design named a file that did not exist yet. So the order does not matter for the checker. We put the records last because they
are finished last.

`commits` therefore judges the files of the newest commit alone, `design@check@only-the-newest-files-are-judged`.

### Why a default that a project can replace

The owner wants no strict requirement, since the shape may not repay much effort, and wants projects to keep rules of their
own. It is therefore a replaceable part of Contribute, `design@methodology@procedure-replacement`, and no reviewer asks for it. We have not
tried yet whether agents do it well, or whether owners then find branches easier to follow.

## What can someone rely on while work is incomplete? `subject:unfinished-behaviour`

### A marker can acquire the authority of a decision

The old development skill (v0.12.0, crates/agent-skills/content/skills/development/SKILL.md,
“Incompleteness is recorded, never encoded”) advised recording incompleteness without
encoding it. A refusal introduced to signal work still to come can
look like a deliberate guarantee. Removing it then seems to require
justifying a change of policy, even to someone finishing the work
in the same session. This is a risk identified in the earlier
reasoning. We have no established incident here showing its frequency.

A blanket prohibition would also discourage protecting users from an
answer they could mistake for complete. Ask what the behaviour achieves
today. An intention alone can stay in a plan. An agreed design can state
what is missing, as in `design@knowledge@design-ahead-of-implementation`,
and leave the code free of placeholders. A check that stops a
caller acting on an incomplete inventory serves a present need.

### The same stage tells different observers different things

In a consumer's game engine, an empty stage can establish where a
rule belongs in the execution order. Omitting it leaves that part
of the order untested. An internal trace can already demonstrate
that the engine reached the stage. Reporting an effect to a player
on that evidence alone would be false. The structure can endure
after the missing effects arrive. A test of the order remains useful
where a test requiring the stage to stay empty could obstruct progress.

This example draws on thaum's stubs-over-deferral principle in
docs/principles.md at that project's revision 53656088. A step
whose position is already observable need not emit a second marker
for an internal read. Adding a category to an enumeration can even
change which rules apply. Look for the specific property the new
structure would establish.

### Give the next contributor a reason to reconsider

An adapter can remain necessary across releases while consumers
move independently. The point at which those consumers can switch
matters more than the chosen integration boundary. See
`design@methodology@where-to-divide-work-for-review-and-merging`. Planning explains
consequential transitions to people coordinating the work.
Implementation follows the behaviour to each observer and leaves
a local explanation where an editor could mistake a temporary
restriction for policy. Requiring a separate tracking entry for
every intermediate state would make ordinary unfinished work compete
for attention with the transitions someone actually needs to manage.

## When does a repair introduce a new decision? `subject:repair-decisions`

### A repair can change what nobody thought to examine

An earlier review method sent changes to recorded decisions back to
reviewers while allowing changes in executable behaviour to pass
without further code review. The November 27, 2026 changelog checks
retrospective (W1) reports that a fresh reading of repaired or moved
code caught a writer silently dropping a crate's entries. The changelog
command retrospective (W1) reports five failures on accepted inputs
after a repair. See the changelog checks intake analysis under
docs/retrospective-reports at 1c59b37d8^ in this repository. The
v0.12.0 issue a-review-repair-that-changes-code-is-read-by-no-code-axis-again.md
under crates/agent-skills/docs/open-issues identifies eleven findings
addressed by that repair.
In the first case the second reading happened only because the session
had lost its original reviewer. These reports establish
the possibility of consequential gaps. They give no failure rate.

A contributor trying to satisfy a reviewer can accept the suggested
repair without establishing the cause or noticing a new policy choice.
The reported observation, its explanation and the proposed remedy can
each be mistaken independently. Reproduce the effect where useful,
distinguish plausible causes and follow the proposed change through
other callers. A failed check or a conflict can present the same
problem. The scope of the change determines what needs examination.

The example in Implementation has two commands that disagree about a file, because a
discrepancy alone cannot establish a defect. A case of ours is behind it. A checkout can
convert line endings without invalidating generated text, while an
explicit write can aim for exact bytes. See
`design@check@generated-text-compared-without-line-endings`.
The method once told that case, with six outcomes. A survey of our examples found it confusing, so the
outcomes are stated without it now.

### Reach the contributor when the activity changes

The catalogue helps someone starting work. A contributor already
responding to a finding may still think of it as review after moving
from prose to a generator. See `design@knowledge@methods-together`.
Teach the transition at entry and point back to the applicable method
when acting on findings. A project can supply specialised methods we
cannot anticipate. Implementation teaches how to examine a repair.
Review judges how much earlier independent scrutiny still applies.

## What goes wrong when a brief replaces the design? `subject:whether-to-hand-implementation-to-an-agent`

An agent that receives a piece of work receives a brief, and the brief carries the design only in part.

### We advise on investigation, and not yet on implementation

The handbook says when to delegate an investigation. It says nothing of the kind about implementation. The primer of version 0.12 recommended
keeping that with the main session. Whether to bring the advice back is open in
`issue@methodology@cost-of-implementation-delegation`. Below is what we know for whoever decides.

### Dividing the work can cost more than it saves

For a while our methods handed much of the work to agents so that the
main session could keep its context for design. The owner reported
unexpected results under that arrangement. A piece of work that one
session carried itself went faster than most. They suspected three
costs. The brief came close to the work it described, the worker had to
investigate the subject again, and the main session then had to check
what came back. None of these was measured. See the owner reports in
`grounding@methodology@what-the-owner-reported-about-the-old-workflow`.

Implementation is particularly exposed. Whoever writes the code meets
choices the design never anticipated and needs its reasons to resolve
them.

### What seems to run well apart

A piece runs well apart when its result matters and the reading behind it does
not. A survey fits, as does a search through history. Independent pieces
of that kind can run together. See
`design@methodology@delegating-investigations`. A review runs apart for
another reason. Its value comes from a reader who did not make
the choices.

Implementation might fit when the design is settled, the plan carries its
reasons and the main session can check the result without reconstructing
the whole discussion. The boundary then has to follow the changes. In one
repair, agents each owned a separate set of files. Five items came back
because they needed a file that belonged to another agent. See
`issue@methodology@how-parallel-work-is-partitioned-among-agents`.

### What a session pays when it does the work itself

It fills its context sooner, pays more for each later turn and compacts more often. The owner reported in December 2026
that quality mostly survived a compaction by then. If compactions start to lose design decisions, that changes the balance.

## Which operations should share an abstraction? `subject:function-boundaries`

### Similar code can express independent knowledge

A display threshold and an instrument's detection limit can coincide.
Sharing one threshold then makes a presentation change capable of
altering the interpretation of archived measurements. The opposite
failure occurs when each renderer independently decides what counts
as missing. A change to one can leave two accounts of the same
measurement. Ask which answers must agree and try changing the
premise behind each one. Independent policies can still share a
mechanism such as converting units.

Our own exploration commands meet both situations. Whether the record is
sound enough to explore is one question with the same answer for all of them,
as `design@knowledge@validity-for-exploration` explains. Whether a
particular request makes sense stays with the command that receives it.

### What does the reader have to reconstruct?

Two requests can affect a function because it coordinates their
results. Ask what a maintainer changing one must understand about
the other. Hiding a measurement rule in a renderer can defeat a
change even when the caller reads simply. Separating every step
can also hide the invariant a reader needs to see together.

Teach extracting an operation and mentally inlining it as complementary
experiments. An informative name, a useful contract or an independent
way to exercise a decision can justify even a single use. A wrapper
that repeats a comparison can add a jump without explaining anything.
Give the architecture reviewer the same experiments. Requiring a
defence of every local boundary would invite arguments about style
without identifying a consequence for readers or callers.

## When should code be separated before a change? `subject:module-split-guidelines`

Group code judged together against a contract, invariant, specification
or effect. A second subject can obscure what a reviewer must read.
Failure to read the whole file even when explicitly requested is another
signal. Default read limits vary. A line count cannot tell which code
needs to be considered together. See
`grounding@methodology@thaum-gives-no-reason-for-its-module-line-limit`.

### Why decide on preparation early?

Investigate the boundary in design. The owner reports that when
contributors are only asked to consider a split, nobody ever makes one.
They discover the need in the middle of something else and judge it out
of scope, for good reasons. Postponement can make sense for each feature
separately while leaving the same obstacle in place for every subsequent
feature.

Code that is being added is another matter. Putting it in a module of its own moves nothing that exists, so it is in
the scope of whoever writes it, and often the need appears only then. So Implement asks where new code belongs, for
`habit@agents@extends-the-file-at-hand`, and a split of existing code stays a question for design.

Separate preparation from behaviour changes when that helps a reviewer
tell which step introduced a regression. A pure move makes that
comparison easy. Requiring one even when the new boundary needs a small
refactor would force an artificial intermediate layout. In that case
explain the equivalence to check.

### What can a successful move conceal?

In 0ebccb3d3 private decoders in the Git module moved to a sibling
module with crate-wide visibility. Compare the declarations of
`nul_strings` before and after the move. The assessment in bd99f2577 explains
why the widening was harmless in that case. Only `Invocation` was
to run the process. Calling a decoder directly could bypass no such
restriction. A blanket ban on widening would treat that move as a
defect. Requiring child modules would also exclude siblings sharing
only operations already available to both.

Existing tests can exercise unchanged behaviour and existing clients
can keep their import paths while a new caller gains access to an
unchecked operation. Distinguish behaviour, reach and interface in
Implementation, and let no more code reach the operation than the move needs. In December 2026 we first wrote to keep reach the same unless a new caller needs access. A reviewer compiled a move to a
sibling module and showed that Rust then forces wider access with the same callers. Keeping the same visibility
marker can change reach when the enclosing module changes. Conversely,
a private helper moved into a child can need parent visibility to
preserve access. A deliberate widening deserves examination on its
merits. Explain consequential changes where an editor could lose the
reason. Requiring a comment for every widened marker would also demand
explanations for ordinary moves that preserve exactly the same access.

## How can a designer find a useful separation of responsibilities? `subject:separating-responsibilities`

### Work backwards from a decision

A designer can recognise that a routine mixes decisions and effects
yet have no idea where to separate them. Try making one decision
on paper. Missing facts reveal what the representation must preserve.
A second caller reveals which parts of the answer belong to the
decision even when the presentation changes. For example, a comparison
tool and a person reading a log both need to distinguish a delivered
reply from a clean exit without one.

Model, Input, Logic, Outcome and Render name perspectives on an
operation. Treating the names as implementation boundaries would
encourage copying the same information into successive wrappers.
One delivery judgement can simultaneously represent knowledge about
an attempt, result from interpreting its events and supply a later
decision. A distinct type earns its cost when it protects a distinction
or invariant that a shared representation would lose.

### What do two callers need in common?

Two callers can present the same answer differently. They can also
make different decisions from the same observation. A status display
can report that delivery remains uncertain while a retry policy uses
that uncertainty to withhold another attempt. Giving each caller
its own way of inferring delivery risks contradictory answers. Sharing
the retry policy with the display would make presentation depend on
a choice it never needs to make.

### How much machinery does an effect need?

A direct read and write can leave the decision independently testable.
When another decision depends on an external response, describing an
action and the event observed by a backend lets tests vary the response
without incurring the effect. For a paid launch, a proposed action and
a confirmed launch differ in precisely the way that matters after an
interruption. An explicit interaction protocol adds concepts to follow
and cannot establish which events a real backend can supply. Teach
the choice through both cases and keep real boundary checks visible.
