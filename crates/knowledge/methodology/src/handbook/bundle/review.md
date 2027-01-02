# Obtain independent scrutiny

Ask what a reader with a different starting point could catch. Give
reviewers the freedom to inspect files, history, tests and relevant
evidence, try examples and challenge the author's interpretation.
A reviewer can investigate a suspected weakness in a test without
repeating the routine gate run.

%% See `design@methodology@check-the-account-the-owner-received`.
%% Each line links to what says how to do it, per `design@methodology@methods-gathered-by-subject`.
## Essential responsibilities

%% See `design@methodology@readers-are-told-what-binds`.
{{fragment:mandatory}}

1. **Have each [question your work raises](#which-questions-does-the-work-raise) answered**
   by someone independent, before integration. Once is enough. Any work beyond a
   [trivial correction](#how-much-does-a-small-change-need) gets at least one reader.
2. **Give each question a reviewer of its own**, as [explained below](#who-should-answer-them).
   For a [very small change](#how-much-does-a-small-change-need), one can answer several.
3. **Have someone independent look at how the parts [fit together](#who-should-answer-them)** when different readers examined them.
4. **Have someone independent compare the result with your exchange with the owner** when you weighed a choice
   with them, settled what the project should do or [did substantial work without them](#protect-what-the-owner-understands).
5. **[Start every reviewer](#launch-a-reviewer) without the conversation** that produced the work. Never review from a fork of it. A reader who followed your reasoning fills in what the result leaves out, and reports nothing missing.
6. **Give every reviewer [a checkout of its own](#launch-a-reviewer)**, at the commit under review
   or, for a draft you have yet to commit, at the commit it builds on.
7. **[Examine the findings](#judge-findings)** on their merits and check your repairs.

A review of a plan does not count for the work that carries it out. Work added later raises its
own questions. Whether a [repair](#repair-what-you-accept) needs a reader is yours to judge.

%% See `design@methodology@each-review-question-gets-its-own-reader`.
## Which questions does the work raise?

| If the work changes | Someone independent has to ask | Reviewer |
| --- | --- | --- |
| How code, tests or automation behave | Does it work, and would the tests notice if it stopped? | [correctness](handbook:roles/correctness.md) |
| What users can do or were told to rely on | Does it serve the need without breaking an existing promise? | [fitness for purpose](handbook:roles/fitness.md) |
| A responsibility, interface or representation other parts rely on | Can someone change this later without having to understand everything around it? | [architecture](handbook:roles/architecture.md) |
| What a contributor needs to know, such as why something works as it does, even if the work edited no record. Closing an issue counts, and so does a principle or an operating assumption. | Can the next contributor find what this work established, does the record explain the present state and not the change, and which conclusions elsewhere no longer hold? | [project record](handbook:roles/knowledge.md) |
| A goal, or the foundations of the project as a whole | Do the commitments still fit together and say what the owner wants? | [foundations](handbook:roles/foundations.md) |
| Instructions an agent receives, other than a principle | Can the reader act on what actually reaches them? | [agent instructions](handbook:roles/instructions.md) |

| In these circumstances | Someone independent has to ask | Reviewer |
| --- | --- | --- |
| Someone will act on a guide, or on a plan that you [merge on its own](#when-should-you-ask), without having seen the discussion | Could they start with only this? | [cold reader](handbook:roles/cold.md) |
| You and the owner weighed a choice or settled what the project should do, or you carried out substantial work without them | Does the result, and what they were told, match what happened? | [transcript](handbook:roles/transcript.md) |
| The project claims to follow an external specification here | What does the source require, before seeing our reading of it? | [spec-first](handbook:roles/specification.md) |

**Nearly every piece of work calls for the project record and the
transcript reviewers.** Most work teaches something the next contributor
needs, and most of it follows an exchange with the owner or was done without
them. Expect to send both. If the work calls for neither or only one, tell
the owner why. That does not excuse a [mandatory transcript review](#protect-what-the-owner-understands).

You owe no written answer for each row.

### Who should answer them?

- **Send one reviewer for each question**, with the role in the table. The role holds the question and what to check, so
  [add none of your own](#give-readers-a-clear-starting-point). Launch them together. None of them sees what another
  found, since readers who share findings tend to agree on them.
- **Send the transcript reviewer last**, once you have handled the other
  findings. Only this reader can see whether you acted on them, and whether
  the owner heard what became of them.
- **Send a [general reviewer](handbook:roles/general.md) when the parts were
  read by different people**, as in a change across several components, to
  look at how they fit together. If each reviewer examined the whole change,
  nobody else needs to.
%% Nobody tried dividing. Leave it a choice until someone has.
- **Decide whether one reader is enough for a question.** Several pay when the change touches many areas of the record or the
  code, or when a mistake would be costly and one reader could share your assumption. To divide the record, give each reader one area of it, and let it look
  through the whole change for what touches the designs there. If you divide by changed file instead, nobody may
  notice a contradiction with a design elsewhere. This way of dividing is untested.
- **Look for expertise that none of the roles teaches** when the work needs it.

### How much does a small change need?

Judge how small a change is by what relies on it. Its length says little.

| Change | What it needs |
| --- | --- |
| Trivial, such as correcting a typo, or opening an issue that only records an observation | No reader |
| Very small, such as giving a private function a clearer name | One [general reviewer](handbook:roles/general.md) can answer the whole first table, the project record included. Name in the assignment the roles whose question the change raises, say whether someone else reads the project record, and tell the owner that you did this. The readings in the second table still need an agent each, since each has to start without something the others know. |
| One line that changes an exit code | The specialists, since someone's script may depend on it |
| Beyond trivial, and no question seems to fit | A general reviewer. You may believe that the change leaves behaviour alone, and that belief is what a reader can test. |

**If you hesitate, send the specialists.** A second look that finds nothing
costs less than a question nobody examined closely.

### Protect what the owner understands

**Transcript review is mandatory before integration in two cases.**

- **You and the owner weighed alternatives or settled what the project
  should do.** The work that rests on it waits for this review, even if the only result is
  an issue or a small fix. No other reader can see that the record says more or less than the owner did, and you remember what you meant. A decision to keep the current behaviour can settle a design question too.
- **You carried out substantial work without the owner.** Ask what someone
  inspecting the result alone could miss. For example, the owner might have
  heard that every reviewer examined the final revision. Only a comparison
  with the reports and messages can expose an overstatement like that.

A talk that only located something, such as a sample file, leaves transcript review
to your judgement. If it led to deciding which files the importer must accept, the reader needs that exchange.

One review can cover all the choices behind a contribution, so you need no
separate reading after each reply. A session that lasts for days never
seems to conclude, so go by the integration and not by the end of the talk.
Reuse earlier readings where their conclusions still hold, and have the last one look at the consequential findings and repairs
that followed them. A repair made after it is [judged like any other](#repair-what-you-accept). Telling the owner more afterwards
needs no new review by itself.

[What a transcript reader needs](#the-exchange-for-a-transcript-reader) is below.

## When should you ask?

Ask while the answer can still change what follows, once a reader has
enough to challenge. A review left until just before a merge finds the
expensive mistakes too late.

%% See `design@methodology@early-scrutiny`. The timing stays a choice, and the last sentence keeps it from asking for a separate contribution.
Before you build on something, decide whether to have it examined first. That pays when several parts will rest on it, such as one data
format for several importers, or when it would be costly to undo. It can happen on your branch and needs no contribution of its own.

For implementation review, run the applicable checks first. If asking
about an unfinished design or experiment, explain what can already be
judged and which conclusions must wait.

**A plan that the owner chose at the [close of a discussion](handbook:methods/discuss.md#close-the-discussion) is reviewed before anyone carries it out.** Reviewing
another plan first is your decision. We strongly
recommend it when the plan asks for substantial changes, also when another agent
carries it out on the same branch.

- A wrong direction costs least to correct while nothing is built on it.
- Whoever carries out the plan may not have seen the discussion. A [cold reader](handbook:roles/cold.md)
  in the same position finds what the plan forgot to say.
- The review of the finished work asks whether the result is right. By then
  a better approach that nobody considered is easily overlooked.

A short plan for a contained change can go ahead without one. The work is
reviewed either way. A plan that you merge on its own, for someone else to
carry out, is itself the work and gets its review.

%% See `design@methodology@independent-judgement`.
## Give readers a clear starting point

%% See `design@methodology@levels-in-a-reviewer-role`. The author who names a question names where they already look.
The role tells the reader what to check and to look further. Write in the assignment only what the role cannot know.

- **What to examine and what to compare it with.** For
  committed work, name the revisions. For a live proposal, give the
  relevant draft or sketch and the choice still open.
- **What the work is for**, in a sentence or two, what the owner required of it, and what will rest on it if the project does not show that. Otherwise the reader judges by another standard than you did.
  Leave this out for a cold reader. The document has to say it.
- **Evidence outside the checkout**, such as the log of an earlier run, and what [some readers need besides](#launch-a-reviewer).
- **For a second look at a repair**, the finding that it answers.

**Pass on no questions of your own, and do not say where to look.** You are likely to be wrong where you do not think to ask, and the reader would look where you already did. If you have a
doubt about the work, settle it yourself, send an investigator or tell the owner. Some questions are not yours, so do pass on

- one that the owner asks of the review,
- one that another reader raised and nobody had,
- a task that a method gives to this reader, such as to [look for users first](handbook:methods/investigate.md#what-could-the-selection-have-hidden) or one of the ways in which a plan could fail.

%% See `habit@agents@reasons-from-a-wrong-premise`. A reviewer builds on what the assignment asserts.
Leave out what you concluded yourself, for example that a change is safe or that nothing else calls a function, since the reader may reason from it. Keep out your case
for why the result meets its criteria too. A plan reviewer needs the reasoning in the plan. A separate explanation
could supply a missing argument that a future implementer will never see.

%% See `design@knowledge@explain-the-present-state`.
To the reader of the project record, say what the work is about and not what it changed in the texts. That reader begins with the result, before the diff.

For a substantial plan, give different readers the different
[ways it could fail](handbook:methods/plan.md#examine-the-plan-while-it-can-change).
For problems that accumulated beyond the change, see
[Assessment](handbook:methods/assessment.md).

### When would independent derivation help?

Seeing an answer can influence how someone reads the question. Decide whether a reader should derive one before
seeing yours. It pays when yours could hide an error that nobody would notice, and a small result is enough to compare.

| Question | What the reader could establish first |
| --- | --- |
| What might a replacement lose? | The problems that the old mechanism addressed |
| Can we trust the calculation? | Likely failures and ways to recognise them, before opening the tests |

%% A reviewer once reported this order, and its transcript did not show it. See `design@methodology@derive-the-answer-before-seeing-ours`.
Give the reader the problem, constraints and primary sources. Check
that the assignment and summary leave the answer open. Ask the reader to save what it derived in its scratch directory before it opens
the solution, and then to compare the two.

Use differences as leads. Two designs may both work, and a specification
may leave the choice open.

### Review a claim of conformance

When a project claims to implement a specification or technical
description, give a [specification-first reader](handbook:roles/specification.md)
the source, version and scope of the claim. Ask them to derive and save
expectations from the source before comparing them with the project's
interpretation and implementation. Where possible, withhold that
interpretation until they have formed their own.

A faithful implementation can reproduce an error in the source.
For the mathematical soundness of a method itself, seek a separate
scientific assessment from a qualified reader in the project.

%% See `design@methodology@independent-judgement` and `design@methodology@authoring-occasion`. A worker may receive only the assignment and a role.
### Reviewing instructions for agents

Send the [instructions reviewer](handbook:roles/instructions.md) when
a change could affect how someone discovers, understands or applies
instructions, and give it access to these materials.

- The [authoring method](handbook:methods/author.md) and any applicable
  project standards.
- The intended readers, the situations they face and the result the
  instructions should help them achieve.
- The text those readers receive, including local additions. If the
  intended reader is a worker, supply its prompt from the run when
  available. For a proposed change, identify the role, an example
  assignment and any known runtime directions. Distinguish that
  reconstruction from an observed delivery.

For a repair, share the observation and where to examine the evidence.
For example, show the instruction and what the worker actually received.
Let the reviewer investigate why the action was missed before comparing
their explanation with the author's.

%% See `design@methodology@check-the-account-the-owner-received`.
### The exchange for a transcript reader

Ask first whether what the owner heard matches what happened, and
then for missing valuable knowledge. Give the reader

- **The relevant conversation**, including progress, corrections
  and qualifications. If another session designed the change, point to
  the archived exchange, the plan's `material/` or the original session.
  Check which discussion the reader can actually access.
- **The session and the range.** The reader can follow it
  with `{{command}} transcript show SESSION --conversation` and open a tool call
  with `--tools --full` and a range of lines. Take the numbers from the output of that command. A harness can keep a second copy of the session, with
  other numbers, and a summary after a compaction may name that one. Name the last line to read as
  well, since your session keeps growing. Add `--subagents` for what the
  session's agents did. Codex encrypts the briefs it sends to agents, so save
  those beside their reports.
- **What came from whom.** Separate tool activity, worker reports and injected context from the
  conversation. Identify gaps and uncertain attribution.
- **The paths of the reports you received**, from reviewers and investigators, so that
  the reader can compare them with what you did.

For a long discussion split at meaningful points. Let readers follow
earlier and later exchanges. Reconcile across boundaries before treating
a local omission as confirmed.

%% See `design@methodology@agent-definitions` and `design@methodology@independent-judgement`.
## Launch a reviewer

In Claude Code and Codex the project defines an agent for each role,
with its whole text already in context. The main session launches them.
It needs no further permission for this.

1. **Commit the work** you want examined and note the revision that
   bounds it. A reviewer cannot see uncommitted edits. If you do not want to commit a draft yet, copy it into
   the scratch directory of each reader. Say in the assignment where it is and which file it replaces.
2. **Take a slot of the worktree pool for each reviewer**, for example
   `{{command}} worktree take --at HEAD --agent correctness --agent record`.
   It prints a take id, then a checkout, a build directory and a scratch
   directory for each. A slot stays at the commit under review while you
   keep working. Many first builds at once can exhaust the memory. If the project
   is heavy to build, run what the agents will run, such as
   `cargo test --no-run`, before you launch them, in one slot after the other.
   Leave out a slot whose agent will not build or that kept its build.
   `{{command}} worktree list` shows the size of each.
3. **Launch the agent of the role**, such as
   `knowledge-architect-correctness-reviewer`. In Codex, pass
   `fork_turns: "none"` on every launch. Without it the reviewer receives
   your whole conversation.
%% See `grounding@methodology@agent-reports-can-get-lost-on-the-way` for the report file in the next step.
   If your branch changes the role, or the harness does not offer or know it, read
   [what to do then](handbook:references/setup/harnesses.md#a-role-cannot-be-launched-or-is-out-of-date).
4. **Name in the assignment** its checkout, build and scratch directories,
   the revision, what to compare it with, such as `{{base}}`, and [what the role cannot know](#give-readers-a-clear-starting-point). Ask for the complete report in `report.md` of its scratch directory, by that path. Without it, some agents
   take a rule of their harness against writing reports as the stronger one. Copy the paths from what `worktree take` printed. Mistakes slip into paths
   retyped for each reader.
   Say that the checkout is a pool slot and that it writes only there and
   in its scratch directory. A cold reader needs the document
   alone, without the comparison. A transcript reader needs
   [the exchange](#the-exchange-for-a-transcript-reader), the range to examine
   and the reports you received. A reader of [instructions](#reviewing-instructions-for-agents) or of
   [a specification](#review-a-claim-of-conformance) needs more as well. A reader of goals needs the discussion with the owner. For a long assignment, ask for
   sections of the report to be saved as they are ready.

Note the take, the agents and their questions in the plan or where you
will look after a context compaction. `{{command}} worktree list` shows
which slots are still held. You can work on and answer the owner while
reviewers run. Launch readers together unless one needs another's report.
Either harness refuses a launch above its limit and keeps no queue. Codex
allows three at once by default. Launch the rest as the first ones finish,
and check at the end that nobody was dropped.

A review that you cannot launch stays mandatory. Wait with integration until someone has
answered the question or the owner has made an exception.

### Collect the report before releasing the checkout

A reviewer replies with a summary and leaves its full report in its
scratch directory. Read the report before judging a finding that matters. A summary gives the verdict. What could make you disagree with it is in the report.
Save it where the [work is documented](#keep-what-the-findings-taught). Without a plan,
keep the summary with the pull request or the discussion you archive.
If an agent stops without a report, look in its scratch directory and read [how to continue it](handbook:references/setup/harnesses.md#an-agent-stops-without-a-report)
before you launch another.

%% See `grounding@harnesses@commands-outliving-an-agent` and
%% `design@worktree-pool@release-names-what-still-runs`.
Neither a report nor its absence shows that the work has stopped. First ask the
harness whether the agent has ended. An agent is no process of its own, so
nothing below can show that it is still working. Then end the take with
`{{command}} worktree release <take id>`, which gives up everything in its
checkouts. The scratch directories stay.

A command can outlive the agent that started it. On Linux the release warns
about each program that still works in a slot, and frees the slot all the
same. Stop those your agents started right away, before someone takes the slot.
Ask about any other. The warning misses a program that uses the slot from another directory.

%% See `grounding@harnesses@failed-directory-changes`.
Before you commit again, look at `git status --short` and the latest commits
in your own worktree and in the principal checkout. An agent can write or
commit there by accident, whatever its instructions said. Ask it about
anything you did not write. Leave it alone if the agent did not either, since
another session may be working there.

## Judge findings

%% See `design@methodology@levels-in-a-reviewer-role`.
A report has a line for each check of its role. If a check that matters here was left out, ask the same reader for it. A line shows that they looked, and not that nothing was missed.

Distinguish execution, coverage and validity. A failed worker may supply
a decisive counterexample. A successful worker may examine the wrong
revision. Check what each reader covered and what supports the claim.

| Question | How to examine it |
| --- | --- |
| Observation | Establish what happened. Reproduce it when that would change confidence. |
| Interpretation | Could it happen in the intended environment? Could the stated boundary itself be mistaken? |
| Consequence | Who is affected, how seriously and how soon? |
| Response | Decide what warrants correction, investigation, communication or later work. Evaluate a suggested repair separately. |

Look at the findings together before you repair one. Several apparently independent failures can suggest a common mistaken assumption.
If readers disagree on the standard, try both readings on a concrete case and establish what governs before you change the work again.

%% See `design@methodology@a-finding-says-what-acting-on-it-costs`, on what made reviews costly.
You owe each finding a judgement and not a change. A repair can cost more than
the problem, for example a guard for a case nobody meets or an entry nobody
would look for. Then decline it and say why. If the finding is right,
look for a simpler repair than the one suggested.

%% See `design@methodology@safeguards-lost-when-the-instructions-were-relaxed`. Without "once is enough" each added reader can name another question.
A reviewer may name a question outside its assignment. Check whether another
reader already had it. If nobody did, and the answer matters here, send someone
for it. Once is enough.

A pre-existing defect elsewhere may deserve an issue. The same defect
on the new capability's critical path may defeat its purpose.

Reviewers advise. The main session can resolve a concern without their
agreement within its usual authority. Follow project integration requirements.

%% See `design@methodology@repair-decisions`.
### Repair what you accept

When a finding leads to an edit, distinguish the reported problem
from its proposed explanation and remedy. Check which methods and
project standards apply to the repair. Before you repair code, read
[What else could a repair change?](handbook:methods/implement.md#what-else-could-a-repair-change)
It shows how to follow the effects through other callers.

%% See `design@methodology@investigate-again-when-the-work-changes`.
Before adopting a repair, ask what new choice it introduces.
Moving a command to the right tool might require exporting a library
function. What has the project decided about widening that interface?
The original investigation may have had good reason to set that
question aside.

%% See `design@methodology@when-a-repair-needs-another-review`.
A repair looks finished because someone told you what to change, and it can bring a fault of its own. Check your repairs yourself, and decide whether someone should read them. That pays when a repair makes a
new consequential choice, adds or changes what the code does, or touches what the reviewer had tested. Correcting one broken link, or a line of code whose effect you can check directly, needs no reader. Changing
the generator that writes every link needs one. A fresh reader can question what the first one took for granted. The original reviewer often judges a
subtle repair best, and can explain why they considered something a
defect. If each round finds faults in the last repair, stop
and reconsider the design or the standard being applied.

To go back to a reviewer, continue the same agent, with `SendMessage` in
Claude Code or `followup_task` in Codex. It keeps what it learnt. Take a
new slot at the new revision and name its checkout and scratch directory.
The first report then stays where it is. Say that the earlier checkout is no
longer its own. Slots are reused, so the old path can now hold someone else's
work. Ask for what is new or has changed, and which earlier finding it
replaces.

%% See `design@methodology@investigation-and-review-reports-kept-with-the-plan`.
### Keep what the findings taught

Explain consequential findings and repairs, material disagreements, residual
risks and incomplete checks to the owner. Preserve important discoveries
through [recording](handbook:methods/record.md).

When there is a [plan](handbook:methods/plan.md), normally keep substantive
critiques and review reports in its `material/` directory. A finding
that reopened a choice can help a later reader understand why the plan
changed. Explain the outcome of consequential findings in the plan.
If someone reassessed a repair, link that report alongside the original.

When you hand work over, say in the plan or the pull request what was examined, up to which commit, and where the reports are. In a document or a message, name a commit of the branch by its subject, since a rewrite gives it a new hash. A repair folded into that commit does not change the subject, so say what changed after the reader saw it.
If you take over work and cannot tell what was examined, find out before you rely on it. What you cannot establish counts as unread. Have only that read.

%% See `design@methodology@each-review-question-gets-its-own-reader` and `design@methodology@when-a-repair-needs-another-review`.
## Has the work been examined enough?

Before integration, look back at all the [tables of questions](#which-questions-does-the-work-raise) with the finished work in
front of you. Has anything been added that only its author examined? Did
anyone look at how the pieces work together? You need no prediction of what
another reader would find. Draw on the work, discussions and reports you already have. The questions
below require no written answers or coverage ledger.

| Question | Where to look |
| --- | --- |
| What has an independent reader already examined, and how well? | Look at the material they actually saw and the challenges they tried. Which conclusions did that support? A reader who accepted the author's account without inspecting the material it describes leaves the question open. |
| What has changed since? | Follow a changed premise, a repair or a new caller to the conclusions it could invalidate. |
| How were concerns addressed? | Look for a dismissal that rests on an uncertain claim, or a repair that introduces a consequential choice. |
| What consequential uncertainty remains? | Identify the question that still needs attention, and what could settle it. |

Aim for independent examination proportionate to the importance of
each consequential aspect of the result. A reasoned rejection, an accepted
limitation or later work can be an appropriate answer to a finding within
your authority. When the scrutiny still covers the result, rely on it.
Follow [Contribute](handbook:methods/contribute.md) and any project
requirements for integration.

%% Choose by the question, per `design@methodology@when-a-repair-needs-another-review`.
Another reader is not always what a question needs. Try or measure what a trial can settle, such as how a tool behaves or whether
the result is fast enough. Watch real use to learn whether agents follow an instruction. Take a choice between priorities to the owner.
