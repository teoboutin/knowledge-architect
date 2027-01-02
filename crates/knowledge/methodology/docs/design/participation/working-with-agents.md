# Working with agents

Which model leads, what agents may run without asking, how to end their work safely, and how far to check what they report.

## Choose the main session for judgement `subject:main-session-model`

In an early trial a small model carried a design discussion over four
turns. It reproduced the table it had been asked for. It also invented
states outside the agreed set and dropped questions that were still
open. A check of the format would have passed. See
`grounding@methodology@a-small-model-kept-the-format-and-lost-the-discussion`.

### What the discussion needs beyond the requested format

The main session weighs proposals with the owner, notices when a
discovery undermines an agreement and decides which reports deserve
reliance. Someone choosing a model for that role needs to know how it
handles an unfamiliar problem and a mistaken premise. Following a
response format tells them little about either.

We describe the abilities we count on in
`assumption@independent-engineering-judgement` and name no model.
The owner expects the models that have them to keep changing. The
trial above describes one model on one occasion and says nothing about
its successors.

- `relies-on` `assumption@independent-engineering-judgement`

### A missed instruction may never have arrived

The owner expects few lapses over a long task and very few on a simple
direction such as reading a file before an edit. That expectation lets
a method give a direction once, where the reader needs it. Repeating
it at every possible entry point would cost every reader attention to
guard against an omission we may never have observed.

When a direction does seem to have been missed, find out what the
session received. While working on the change in 102e30b5b, a session
asked for the principles, the assumptions and an index of the goals in one
command. The harness returned a shortened preview. The session then chose
what to open from the titles. A stronger reminder to read the foundations
would have missed the cause. See `design@knowledge@where-knowledge-was-lost`.
Repeated failures with the direction in plain view would count against
the expectation itself.

### Where a less capable worker fits

A smaller model can take an assignment whose context fits in its brief
and whose result the main session can check. The main session remains
responsible for what it concludes from the answer. See
`design@methodology@weighing-investigation-results` for how much
checking that calls for.

## Routine operations can proceed without continuous approval `subject:routine-tool-permissions`

An owner asked to approve every edit and every test has to stay with
the task from beginning to end, even when nothing calls for their
judgement. That defeats the reduction in supervision sought by
`goal@extensive-agent-assistance`. Our methods therefore suggest
unattended investigations and long verification runs on the expectation
that the project has arranged for them.

- `relies-on` `assumption@routine-agent-access`

### Our own tools can create the interruptions

We once kept feature worktrees inside the Git directory. A Codex session
allowed to write in its workspace still had only read access there, so
an ordinary edit to a Markdown file needed approval. The commit
b3b88e719 records the case. Wider permissions would have hidden the
problem. We moved the working files out and left Git's own records in
place, as described in `design@worktree-pool@pool-location`. When routine
work keeps stopping, ask what access the operation needs before asking
the owner to grant more.

### Being able to act settles nothing about being allowed to

| Question | Who answers it |
| --- | --- |
| Can the agent run this command here? | The operator, through the harness and the environment |
| Has the project entrusted this decision to the agent? | The owner, through the request and standing reservations |

A shell that can publish a release may belong to a project whose owner
has reserved the decision to release. A tool that starts a service with its own bill
says nothing about whether anyone agreed to the expense. Teach
contributors to check the authority for the action separately.

### Why we leave permissions to the operator

One operator may trust an agent with a whole machine while another
confines it to a container. A permission system of our own would
have to fit both and would still be unable to tell whether the owner
meant to incur this particular cost. AGENTS.md says when a session may
launch an agent, and we leave isolation to the operator.

We accept that an agent with wide access can overlook a reservation
written in prose. Reconsider this division if agents repeatedly take
reserved actions because a tool let them, or if intended adopters have
to work under continuous supervision.

## Reconcile a worker before releasing its checkout `subject:a-report-does-not-prove-the-worker-stopped`

### An answer can arrive before the work stops

An implementer here once handed back after three of its five steps and
said that two auditors it had started were still running. The main
session found no result files, took the auditors for stopped and
removed their checkouts. Both were still working. In thaum, six polling
loops outlived the reviewer that started them by more than an hour
until the owner noticed. See
`issue@harnesses@a-dispatched-agent-can-hand-back-while-its-own-agents-run`.

The implementer's report was accurate. The mistake was to read a missing
file as evidence that the work had ended.

### Three questions that one report cannot settle together

| Question | What helps answer it |
| --- | --- |
| Did we get a useful answer? | Read the report and its evidence. |
| Has the work stopped? | Examine the processes. A clean exit can leave descendants running. |
| Can someone else have the checkout? | Collect what matters and establish that nothing still uses the files. |

Releasing a checkout gives up the edits in it, and the next assignment
can overwrite files that a surviving process still reads. Decide
whether to stop a process or release a checkout independently of
report quality. A disappointing report can come from a worker that has
finished. An excellent one can come from a worker with a build still
running.

- `relies-on` `design@worktree-pool@release-relinquishes-the-slot`

### Some activity stays out of our sight

The incidents above happened with agents launched by the harness, the usual
route for reviews. Such an agent is asked to stop what it started, and the
main session asks the harness before it releases the slot. The release then names the
processes that work there, per `design@worktree-pool@release-names-what-still-runs`.
That finds most survivors. It misses one
that uses the slot from another directory, and a service on another host.

A systemd scope accounts for
every descendant, per `grounding@knowledge-architect@termination-evidence`. We start no workers ourselves, so we cannot give them one. The operator can
provide it, for a whole session or a heavy command.

- `relies-on` `design@methodology@routine-tool-permissions`
  The operator arranges isolation, so our advice has to be explicit about
  what a check cannot see.
- `relies-on` `grounding@harnesses@commands-outliving-an-agent`

### Look for the first attempt before paying for a second

An answer that never reached the caller may belong to a worker that is
still running or has already saved its report. A measurement agent
handed back here while nine helpers were still at work. The main session
did not see them and launched the same classification again, for about
2.1 million tokens. The duplicate served as a second reading, but nobody
had chosen to buy one.

A launch that got no answer has an unknown outcome. A timeout or a missing
file cannot show that nothing ran. Look for the session, its processes or
its report first. Repeating a read costs little. Repeating a paid or
irreversible action needs evidence that the first one never happened.

An agent that stopped without a report may only need to be asked for it. Two
investigations cut off after some 200 tool requests delivered after fewer
than ten more. See `grounding@harnesses@headless-resumption`.

## Verify claims in proportion to what depends on them `subject:weighing-investigation-results`

### Why a confident report deserves another look

The owner reports recurring lapses when sessions verify their own
claims. A successful exit or a report in the expected format establishes
neither accuracy nor coverage. In our first intake of retrospective
reports, 14 of 40 findings would have been recorded or applied wrongly
if taken as they stood. Some had already been repaired and others
rested on a false premise. See
`grounding@methodology@what-intakes-of-session-reports-showed`.

### Let the claim suggest the check

We used to require one independent check of each returned conclusion
before acting on it. The main session could do that check itself or
rely on another reader's verification. We dropped that requirement as
excessively costly and procedural. Repeating sound work gives up much of
what delegation saves. Look instead at what the decision depends on and
how the report supports it.

| What the report offers | A check that could change your mind |
| --- | --- |
| Evidence that directly settles the point | Read it and compare its conditions with your use. |
| A conclusion that rests on an inference | Look for another explanation of the same evidence. |
| A claim that nothing was found | Ask what the search could have matched. |
| A suggested repair or workaround | Try it, and judge separately whether it is the right choice. |

An absence is easy to overstate. A session here searched line by line
for a phrase it had meant to remove and found nothing. The phrase had
been wrapped across two lines, so that search could never have found it.
A workaround can be just as convincing. While preparing fecf832ea the author said that some refused
operations would need repair by hand, and the owner agreed to the
proposal. A reviewer tried another supported route and it worked.

### A wrong dismissal is harder to notice

A wrong confirmation can cause a bad edit that someone may later see.
A wrong refutation leaves the defect where it was and gives nobody
a reason to return. Examine doubtful dismissals as well as accepted
findings.

### When another check adds nothing

The main session can do the checking itself. What matters is whether
the second reading could avoid the mistake in the first, as in
`design@methodology@independent-judgement`. A verdict that adds no claim
needs no verdict of its own. An account of what a repair changed is a
new claim. Ask which remaining uncertainty would change the decision
and stop when none would.

Reconsider how much we leave to judgement if checked claims keep proving
wrong, or if repeated checks keep confirming what was already known.
