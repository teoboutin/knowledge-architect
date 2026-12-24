# Obtain independent scrutiny

Ask what a reader with a different starting point could catch. Give
reviewers the freedom to inspect files, history, tests and relevant
evidence, try examples and challenge the author's interpretation.
A reviewer can investigate a suspected weakness in a test without
repeating the routine gate run.

%% See `design@methodology@check-the-account-the-owner-received`.
## Essential responsibilities

%% See `design@methodology@configured-workflow`.
{{fragment:mandatory}}

- Before integration, have someone independent answer each question your
  work raises in the [tables below](#which-questions-does-the-work-raise).
  Give each question a reviewer of its own, as [explained below](#who-should-answer-them).
  Once is enough. Any work beyond a trivial correction gets at least one
  reader. A review of a plan does not count for the work that
  carries it out. Work added later raises its own questions.
- Have someone independent look at how the parts fit together when
  different readers examined them.
- Give every reviewer a checkout of its own, at the commit under review
  or, for a draft you have yet to commit, at the commit it builds on.
- Start every reviewer without the conversation that produced the work.
  Never review from a fork of it.
- Examine the findings on their merits and check your repairs.

%% See `design@methodology@review-axes`.
## Which questions does the work raise?

| If the work changes | Someone independent has to ask | Reviewer |
| --- | --- | --- |
| How code, tests or automation behave | Does it work, and would the tests notice if it stopped? | [correctness](handbook:roles/correctness.md) |
| What users can do or were told to rely on | Does it serve the need without breaking an existing promise? | [fitness for purpose](handbook:roles/fitness.md) |
| A responsibility, interface or representation other parts rely on | Can someone change this later without having to understand everything around it? | [architecture](handbook:roles/architecture.md) |
| What a contributor needs to know, such as why something works as it does, even if the work edited no record. Closing an issue counts. | Can the next contributor find what this work established, and which conclusions elsewhere no longer hold? | [project record](handbook:roles/knowledge.md) |
| A goal, principle or operating assumption | Do the commitments still fit together and say what the owner wants? | [foundations](handbook:roles/foundations.md) |
| Instructions an agent receives | Can the reader act on what actually reaches them? | [agent instructions](handbook:roles/instructions.md) |

| In these circumstances | Someone independent has to ask | Reviewer |
| --- | --- | --- |
| Someone will act on a plan or guide without having seen the discussion | Could they start with only this? | [cold reader](handbook:roles/cold.md) |
| You and the owner weighed a choice or settled what the project should do, or you carried out substantial work without them | Does the result, and what they were told, match what happened? | [transcript](handbook:roles/transcript.md) |
| The project claims to follow an external specification here | What does the source require, before seeing our reading of it? | [spec-first](handbook:roles/specification.md) |

**Nearly every piece of work calls for the project record and the
transcript reviewers.** Most work teaches something the next contributor
needs, and most of it follows an exchange with the owner or was done without
them. Expect to send both. If the work calls for neither or only one, tell
the owner why. That does not excuse a [mandatory transcript review](#protect-what-the-owner-understands).

Any work beyond a trivial correction gets at least one reader, even if
no question seems to fit. You may believe that a change leaves behaviour
alone, and that belief is what a reader can test. Send a general
reviewer then.

Correcting a typo is trivial. Opening an issue that only records an
observation needs no reader either. You owe no written answer for
each row.

### Who should answer them?

- **Send one reviewer for each question**, with the role in the table and
  that question alone. Launch them together. None of them sees what another
  found, since readers who share findings tend to agree on them.
- **Send the transcript reviewer last**, once you have handled the other
  findings. Only this reader can see whether you acted on them, and whether
  the owner heard what became of them.
- **Send a [general reviewer](handbook:roles/general.md) when the parts were
  read by different people**, as in a change across several components, to
  look at how they fit together. If each reviewer examined the whole change,
  nobody else needs to. Send one too when the work raises none of the questions.
- **One general reviewer can answer the first table for a very small change**,
  the project record included. Name the questions in the assignment, and tell
  the owner that you did this. The readings in the second table still need an
  agent each, since each has to start without something the others know.

For example, a fix changes how a command behaves, corrects its guide and closes
an issue. Correctness, fitness and the project record each get a reviewer, and
the transcript reviewer follows.

Judge how small a change is by what relies on it. Its length says little.
Giving a private function a clearer name is very small. One line that changes an
exit code is not, since someone's script may depend on it. **If you
hesitate, send the specialists.** A second look that finds nothing
costs less than a question nobody examined closely.

### When should you ask?

Ask while the answer can still change what follows. A review left until
just before a merge finds the expensive mistakes too late.

**Reviewing a plan before you carry it out is your decision.** We strongly
recommend it when the plan asks for substantial changes.

- A wrong direction costs least to correct while nothing is built on it.
- Whoever carries out the plan may not have seen the discussion. A reader
  in the same position finds what the plan forgot to say.
- The review of the finished work asks whether the result is right. By then
  a better approach that nobody considered is easily overlooked.

A short plan for a contained change can go ahead without one. The work is
reviewed either way. A plan that you merge on its own, for someone else to
carry out, is itself the work and gets its review.

%% See `design@methodology@review-axes` and `design@methodology@review-repair-appended-or-folded`.
## What deserves a closer look?

The tables say which questions to ask. These help you decide where a
reader should dig. Use the same judgement as work begins, evolves and
approaches integration. Draw on the work, discussions and reports you already
have. These questions require no written answers or coverage ledger.

| Question | Where to look |
| --- | --- |
| What matters enough to challenge? | Find a choice others will rely on, a failure costly to discover late or a connection between parts developed separately. |
| What has an independent reader already examined? | Look at the material they actually saw and the challenges they tried. Which conclusions did that support? |
| What has changed since? | Follow a changed premise, a repair or a new caller to the conclusions it could invalidate. |
| What consequential uncertainty remains? | Identify the question that still needs attention and what kind of examination could settle it. |

### When could an independent reading change the work?

Ask which choice would be expensive to reconsider later. Seek scrutiny
when a reader has enough to challenge it and the answer can still
shape what follows.

For example, before building several importers on one representation,
ask a reader to try describing the measurements users need to preserve.
After the first importer works, another reader can test whether that
representation actually makes verification easier. Both examinations
can happen on the same branch. Neither requires a separately mergeable
contribution.

For implementation review, run the applicable checks first. If asking
about an unfinished design or experiment, explain what can already be
judged and which conclusions must wait.

Before integration, look back at the tables with the finished work in
front of you. Has anything been added that nobody examined? Did anyone
look at how the pieces work together? See [Contribute](handbook:methods/contribute.md).

## Choose useful perspectives

Look inward at what the work was meant to satisfy and outward for what
the original investigation could have missed. For example, check whether
tests exercise the promised behaviour, then seek consequential mistakes
those tests could miss. One person can do both.

Consider several readers for the same question when another route could
challenge a shared assumption. Independent work can need expertise that
none of the roles teaches.

%% See `design@methodology@review-axes`.
### How could you divide the questions?

These examples show how responsibilities can be shared. Start with
the questions your work raises.

- For a substantial plan, let a [cold reader](handbook:roles/cold.md)
  try to act on it without the discussion while a transcript reader
  checks what the plan preserved. Ask a [fitness reader](handbook:roles/fitness.md) to compare
  the proposed work with the goals, operating assumptions and designs
  it depends on. A plan can faithfully convey a choice that conflicts
  with an existing commitment.
- For a large refactor, split difficult technical questions, examine
  interactions across boundaries and give the knowledge and the owner
  conversation independent attention. For accumulated problems beyond
  the change, see [Assessment](handbook:methods/assessment.md).

%% See `design@methodology@independent-judgement`.
Reviewers look for relevant methods and references in their own
subjects. For a broader question, such as which established techniques
could change the design, consider an independent investigation.
A transcript reader can check a commitment to consult a source.
Ask someone who understands the subject to assess what the source
changes about the work.

## Give readers a clear starting point

Identify the material to examine and what to compare it with. For
committed work, name the revisions. For a live proposal, give the
reader the relevant draft or sketch and the choice still open.
Explain why it matters. Identify the important scope,
such as each changed design subject, and give routes to evidence.

Give reviewers the same criteria the author used to judge the result.
Let them choose how to investigate and form an initial assessment before
hearing the author's case for why the change satisfies those criteria.

Keep explanations that belong to the result itself. A plan reviewer
needs the reasoning in the plan. A separate explanation from the author
could supply a missing argument that a future implementer will never see.

### When would independent derivation help?

Seeing an answer can influence how someone reads the question.
Consider asking a reader to derive an answer independently when
the difference could matter, seeing the proposed answer first could
hide it, and a bounded comparison is possible.

Choose the smallest intermediate result worth comparing.

| Question | What the reader could establish first |
| --- | --- |
| What might a replacement lose? | Recover the problems the old mechanism addressed before examining the replacement. |
| Can we trust the calculation? | Derive likely failures and ways to recognise them before examining the tests. |
| Did the investigation miss a dependency? | Identify likely consumers from the premise that changed before consulting the author's selection. |
| Will an investigation report serve the caller? | Work out what the caller needs to decide before reading the proposed reporting instructions. |

Give the reader the problem, constraints and primary sources. Check
that the assignment and summary leave the answer open. Tell the reader
when to consult the proposed solution. For instance, ask them to jot
down a few decisive cases first, then compare them with the change.

Use differences as leads. Two designs may both work, and a specification
may leave the choice open. A comparison earns its cost when it can
reveal a consequential gap without repeating the whole undertaking.

### Review a claim of conformance

When a project claims to implement a specification or technical
description, give a [specification-first reader](handbook:roles/specification.md)
the source, version and scope of the claim. Ask them to derive
expectations from the source before comparing them with the project's
interpretation and implementation. Where possible, withhold that
interpretation until they have formed their own.

A faithful implementation can reproduce an error in the source.
For the mathematical soundness of a method itself, seek a separate
scientific assessment from a qualified reader in the project.

%% See `design@methodology@agent-definitions` and `design@methodology@independent-judgement`.
### Launch a reviewer

In Claude Code and Codex the project defines an agent for each role,
with its whole text already in context. The main session launches them.
It needs no further permission for this.

1. **Commit the work** you want examined and note the revision that
   bounds it. A reviewer cannot see uncommitted edits.
2. **Take a slot of the worktree pool for each reviewer**, for example
   `{{command}} worktree take --at HEAD --agent correctness --agent transcript`.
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
4. **Name in the assignment** its checkout, build and scratch directories,
   the revision, what to compare it with, such as `{{base}}`, and the
   questions to answer.
   Say that the checkout is a pool slot and that it writes only there and
   in its scratch directory. A cold reader needs the document
   alone, without the comparison. A transcript reader needs the exchange
   and the range to examine.

Copy the paths from what `worktree take` printed. Mistakes slip into paths
retyped for each reader. Ask about the state of the project instead of
asserting it. “Does anything else call this function?” leaves the reader free
to find what “nothing else calls this function” would hide. Mention evidence
that lies outside the checkout, such as the log of an earlier run.

Note the take, the agents and their questions in the plan or where you
will look after a context compaction. `{{command}} worktree list` shows
which slots are still held. You can work on and answer the owner while
reviewers run. Launch readers together unless one needs another's report.
Either harness refuses a launch above its limit and keeps no queue. Codex
allows three at once by default. Launch the rest as the first ones finish,
and check at the end that nobody was dropped.

### What if the role cannot be launched, or is out of date?

| What you see | Likely cause | What to do |
| --- | --- | --- |
| Codex reports an unknown agent type | The project is untrusted, or `[agents] harness` leaves Codex out | Ask the owner to trust the project, or add `codex` and run `{{command}} generate`. |
| Claude Code offers no such agent | The directory where the session started has no definitions, or `[agents] harness` leaves Claude out | Add `claude` if it is missing and run `{{command}} generate` there. The running session should notice them. Otherwise ask for a session started in a checkout that has them. |
| Your branch changes the role | The harness uses the edition of the directory where the session started, with no warning | Ask for a session started in the feature worktree. |

Until then, a general agent can read its role. Name the definition in its
slot, such as .claude/agents/knowledge-architect/knowledge-architect-correctness-reviewer.md,
and tell it to use the file reader and check that the end arrived.
Delivery is less certain this way, so say so when you report the review.
The review itself stays mandatory. Wait with integration until someone has
answered the question or the owner has made an exception.

### Collect the report before releasing the checkout

A reviewer replies with a summary and leaves its full report in its
scratch directory. Read the report before judging a finding that matters.
Save it where the [work is documented](#judge-findings). Without a plan,
keep the summary with the pull request or the discussion you archive.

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
Ask about any other. The warning misses a program that uses the slot from
another directory. If it says that it cannot see everything, as in the Codex
sandbox, look outside the sandbox or in your system's process list.

%% See `grounding@harnesses@failed-directory-changes`.
Before you commit again, look at `git status --short` and the latest commits
in your own worktree and in the principal checkout. An agent can write or
commit there by accident, whatever its instructions said. Ask it about
anything you did not write. Leave it alone if the agent did not either, since
another session may be working there.

%% See `grounding@harnesses@headless-resumption`.
### What if an agent stops without a report?

Look in its scratch directory first. Then continue the same agent and ask
for the report. It still knows what it has read, and starting again would
repeat that work. If it cannot continue, launch a fresh one and give it what
the scratch directory holds. For a long assignment, ask for sections to be saved as
they are ready.

%% See `design@methodology@independent-judgement` and `design@methodology@authoring-occasion`. A worker may receive only the assignment and a role.
## Reviewing instructions for agents

**Preparing the assignment.** Give the reviewer access to these materials.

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

Consider the [instructions reviewer](handbook:roles/instructions.md) when
a change could affect how someone discovers, understands or applies
instructions. The role also gives a direct reader techniques for
examining ambiguous responsibilities and conflicting requirements.

## Protect what the owner understands

Did you and the owner weigh alternatives or settle what the project
should do? Transcript review is then mandatory before you integrate the
work that rests on it, even if the only result is an issue or a small fix.
A decision to keep the current behaviour can settle a design question too.
One review can cover all the choices behind a contribution, so you need no
separate reading after each reply. A session that lasts for days never
seems to conclude, so go by the integration and not by the end of the talk.

It is mandatory after substantial work carried out without the owner too.
Ask what someone inspecting the result alone could miss. For example,
the owner might have heard that every reviewer examined the final revision.
Only a comparison with the reports and messages can expose an
overstatement like that.

Clarifying where to find a sample file alone leaves transcript review
to your judgement. If discussing the sample led to deciding which
files the importer must accept, the reader needs that exchange.

Start with whether what the owner heard matches what happened.
Then look for missing valuable knowledge.

Give the reader the relevant conversation, including progress, corrections
and qualifications. If another session designed the change, point to
the archived exchange, the plan's `material/` or the original session.
Check which discussion the reader can actually access.

Name the session and the range in the assignment. The reader can follow it
with `{{command}} transcript show SESSION --conversation` and open a tool call
with `--tools --full` and a range of lines. Name the last line to read as
well, since your session keeps growing. Add `--subagents` for what the
session's agents did. Codex encrypts the briefs it sends to agents, so save
those beside their reports. Separate tool activity, worker reports and injected context from the
conversation. Identify gaps and uncertain attribution.

For a long discussion split at meaningful points. Let readers follow
earlier and later exchanges. Reconcile across boundaries before treating
a local omission as confirmed. Prefer a closing examination after consequential
findings and repairs. Reuse earlier readings where their conclusions still
hold. Additional reporting alone need not trigger another review.

## Judge findings

Distinguish execution, coverage and validity. A failed worker may supply
a decisive counterexample. A successful worker may examine the wrong
revision. Check what each reader covered and what supports the claim.

| Question | How to examine it |
| --- | --- |
| Observation | Establish what happened. Reproduce it when that would change confidence. |
| Interpretation | Could it happen in the intended environment? Could the stated boundary itself be mistaken? |
| Consequence | Who is affected, how seriously and how soon? |
| Response | Decide what warrants correction, investigation, communication or later work. Evaluate a suggested repair separately. |

%% See `design@methodology@search-record-kept-per-occasion`.
You owe each finding a judgement and not a change. A repair can cost more than
the problem, for example a guard for a case nobody meets or an entry nobody
would look for. Then decline it and say why. If the finding is right,
look for a simpler repair than the one suggested.

When there is a [plan](handbook:methods/plan.md), normally keep substantive
critiques and review reports in its `material/` directory. A finding
that reopened a choice can help a later reader understand why the plan
changed. Explain the outcome of consequential findings in the plan.
If someone reassessed a repair, link that report alongside the original.

When handing work over, a pointer to an existing report or exchange
can help the next contributor see which conclusions still apply.
If the earlier examination is unclear, check what you can establish
before relying on it. Focus any further reading on the remaining gaps.

A pre-existing defect elsewhere may deserve an issue. The same defect
on the new capability's critical path may defeat its purpose. Explain
consequential findings and repairs, material disagreements, residual
risks and incomplete checks to the owner. Reviewers advise. The main
session can resolve a concern without their agreement within its usual
authority. Follow project integration requirements.

%% See `design@methodology@repair-decisions`.
When a finding leads to an edit, distinguish the reported problem
from its proposed explanation and remedy. Check which methods and
project standards apply to the repair. For code changes,
[Implementation](handbook:methods/implement.md) shows how to follow
the effects through other callers.

%% See `design@methodology@record-searched-before-the-work`.
Before adopting a repair, ask what new choice it introduces.
Moving a command to the right tool might require exporting a library
function. What has the project decided about widening that interface?
The original investigation may have had good reason to set that
question aside.

Preserve important discoveries through [recording](handbook:methods/record.md).

## What should happen after the findings?

Check your repairs yourself. Nothing obliges you to have them reviewed.
Consider it when a repair makes a new consequential choice or touches
what the reviewer had tested. The original reviewer often judges a
subtle repair best. If each round finds faults in the last repair, stop
and reconsider the design or the standard being applied.

To go back to a reviewer, continue the same agent, with `SendMessage` in
Claude Code or `followup_task` in Codex. It keeps what it learnt. Take a
new slot at the new revision and name its checkout and scratch directory.
The first report then stays where it is. Say that the earlier checkout is no
longer its own. Slots are reused, so the old path can now hold someone else's
work. Ask for what is new or has changed, and which earlier finding it
replaces.

## What would resolve the remaining uncertainty?

Choose according to what you need to establish. Several approaches
can help at different points in the same investigation.

| Remaining question | A useful approach |
| --- | --- |
| Could we have overlooked a consequence of this design? | Seek an independent reading. A fresh reader can challenge an assumption the author and an earlier reviewer share. |
| Why did the reviewer consider this a defect? | Ask the original reader to clarify. Their understanding can also help them reassess a subtle repair. See [going back to a reviewer](#what-should-happen-after-the-findings). |
| Did a correction implement an already examined solution? | Verify that directly. Consider another reading if the repair introduces consequential new behaviour. |
| Do readers disagree on the standard? | Try both readings on a concrete case. Establish what governs before changing the work again. Seek a fresh perspective if the interpretation remains in doubt. |
| What does an external tool do under these conditions? | [Investigate](handbook:methods/investigate.md) or try an experiment. |
| Will the implementation handle the anticipated workload? | Measure it under representative conditions. |
| Which competing outcome matters more to the project? | Take a consequential choice of priorities to the owner. |
| Will agents reliably discover these instructions? | Observe real use. One successful reading tells you what was possible on that occasion. |

For example, correcting a broken link can be as simple as opening it
from the published page. Changing the generator to rewrite every link
raises a wider question. Can readers still reach the right destination
from pages at different depths? Someone who understands the original
failure can check the repair while a fresh reader looks for other
paths the change affects.

## Has the work received enough scrutiny?

Aim for independent examination proportionate to the importance of
each consequential aspect of the result. Check that the findings
have been considered and addressed, and that the examination still
applies to the work as it stands. A reasoned rejection, an accepted
limitation or later work can be appropriate within your authority.

Use the following questions to recognise gaps. You need no prediction
of what another reader would find.

| Look back at the examination | What might warrant more attention? |
| --- | --- |
| Which important aspects received independent examination? | Only the author examined a consequential choice, or nobody examined how two parts interact. |
| How well did the reader challenge the result? | They accepted the author's account without inspecting the material it describes. |
| Which conclusions still hold? | Later work changed a premise, behaviour or interaction on which the earlier judgement depended. |
| How were concerns addressed? | A dismissal rests on an uncertain claim, or a repair introduces a consequential choice. |
| What did the findings reveal together? | Several apparently independent failures suggest a common mistaken assumption. |

When the scrutiny still covers the result, rely on it.
Follow [Contribute](handbook:methods/contribute.md) and any project
requirements for integration.
