# Leave agent delegation to the harnesses

We built our own manager to launch, supervise and resume workers. The
owner now considers that commitment excessive for the means available
to maintain this project. Harnesses and external tools can do this
better. We keep what only we can supply, which is what a reviewer or
an investigator needs to know, and hand the rest back.

This is a live document. Each section says whether its content is
agreed, proposed or open.

## Where we are

The direction is settled. Five independent readers examined the plan at
“Keep every reviewer, propose clearer names and say when to use each”.
They found it unready to implement, and this version answers them. See
[what the reviews changed](#what-the-reviews-changed). Three of them then
examined this version. The owner has answered every question. The project
now generates its definitions (step 2) and its methods teach the native
route beside the managed one (step 3). Five fresh readers examined that
work. See [what they changed](#what-the-review-of-the-work-changed). No agent
had run from the definitions then. The [trial](#what-the-trial-showed) has
since run on Claude Code. The published roles no longer repeat AGENTS.md,
and the methods no longer mention managed operations or the journal (step 5).
Five fresh readers examined that step. The [trial on Codex](#what-the-trial-on-codex-showed)
then passed on the final roles. Steps 1 to 5 merged as pull request 177
before the removals (Q1479). Steps 6 and 7 are now [done](#what-the-removal-kept),
on a branch of their own. Return to the owner when a choice would change
something agreed here.

The owner has since settled three questions the reviews raised.

- The mandatory round carries its own authority to launch the harness's
  agents. Other paid workers still need permission (Q1470). Q1473 later
  extended this to any of the harness's own agents a method calls for.
- The goal speaks of each question the work raises, before integration
  (Q1471). The text below was approved first and then changed this way.
- The owner can record a standing exception to an essential responsibility,
  with its scope (Q1472).

| Subject | Status |
| --- | --- |
| [What leaves and what stays](#what-leaves-and-what-stays) | Done |
| [Two goals to remove](#two-goals-to-remove) | Done |
| [A goal for independent review](#a-goal-for-independent-review) | Agreed and recorded (Q1468, Q1471) |
| [How reviewers start](#how-reviewers-start) | Agreed |
| [Generated definitions](#generated-definitions) | Agreed for Claude Code and Codex, in directories of their own. Generated, reviewed and tried on Claude Code. |
| [The reviewers](#the-reviewers) | All kept, names agreed (Q1467). One mandatory round agreed, text revised. |
| [Short replies and full reports](#short-replies-and-full-reports) | Agreed and written into the roles |
| [Transcript tools](#transcript-tools) | Conversation view built |
| [Record queries through MCP](#record-queries-through-mcp) | Favoured by the owner, separate design |

Questions from Q1448 on come from the Claude Code session of 22
December 2026 that opened this plan, c751a0e2 in `klarch transcript list`.
Lower numbers belong to the conversation behind
`plan@plans@engineering-knowledge`. The exchange up to Q1479 is archived in
Git history. Find it with `git log --diff-filter=A -- .knowledge-architect/history/`
under 2026-12-23-native-delegation.

## Why the reasons for our own manager no longer hold

The owner first wanted an equivalent of Claude's dynamic workflows on
every harness, with mechanical steps between workers. Installing the
methodology in each harness had also meant maintaining the whole skill
suite several times. The handbook removed the second problem. We then
stopped prescribing workflows and came to prefer occasional focused
assignments over large batches.

The [history](material/history.md) follows this change with the owner's
statements. The [usage study](material/usage.md) counted 46 operations
over two days, all from one Codex session. Partitions and cancellation
were never used there. During those days the same session launched more
Claude workers directly than through the manager. Two days of mostly
documentation work say little about large audits or implementers.

The manager did protect some things. The [inventory](material/inventory.md)
lists them. These need an answer in the replacement.

| What the manager gave us | What replaces it |
| --- | --- |
| The complete role in the worker's context | [Generated definitions](#generated-definitions) |
| A start without the implementer's conversation | [How reviewers start](#how-reviewers-start) |
| Working conditions, currently written in Rust | The role text |
| A fixed commit to review | A pool slot taken at that commit |
| Reports that survive the worker | [Short replies and full reports](#short-replies-and-full-reports) |
| A worker from another harness | External tools or a direct command. The owner barely needs this (Q1448). |

### Going back to a reviewer

The owner thinks the original reviewer is better placed to judge a repair,
because they know why they reported the problem (Q552). Both harnesses can
continue a finished agent with its context. Claude Code uses `SendMessage`,
Codex `followup_task`. Teach this in the review method in place of
`operation continue`, and try it in the trial.

### What leaves without a replacement

- Recovery after an interruption and the clone-wide limit on workers. The
  harness that launches the agents is responsible for them.
- Leases tied to a worker's processes. Our pool still hands out checkouts,
  so `principle@managed-resource-lifetime` still applies. The incidents in
  `design@methodology@worker-lifetime-delivery` happened with native agents,
  which now become the usual route. The review method has to say who
  releases a slot and what to check first.
- A launcher that works from any Linux shell. Someone on another harness
  can run `claude -p --agent <name>`. Codex has no equivalent.

## What leaves and what stays

| Part | Decision |
| --- | --- |
| orchestration, execution, agents, the claude and codex crates | Removed |
| `klarch operation` and its MCP tools, with the server | Removed |
| journal | Removed (Q1454). The transcript tools take over what reviewers need. |
| local-state | Removed with journal, its last consumer |
| harnesses | Kept without code, to hold what we know about how Claude Code and Codex behave. The main session proposed it and the owner agreed that it could make sense just to store such knowledge. |
| transcript | Keep |
| worktree-pool | Keep. Reviewers reuse builds in its slots. |
| `klarch partition` | Kept for now, by the main session's choice. The owner finds it arguable and adds that it can still have other uses. Decide once a few real assessments show whether anyone uses it. |

The journal held 4,628 entries on 22 December 2026. 4,240 were automatic
copies of our own commands and their output, 388 came from managed
workers and none was a note. The owner attributes its design to too
little thought about what a transcript reviewer is responsible for and
which tools that takes.

### Knowledge and evidence that would go with them

- **Grounding other components rely on.** Transcript and worktree-pool
  cite findings kept under harnesses, including how Claude Code handles
  worktrees. Move those first. `cargo klarch check` reports a dangling
  citation and stays silent when someone repairs one by deleting it.
- **Citations.** Deleting the components in a trial checkout gave 56
  findings. 43 were dangling citations, 29 of them outside docs/plans/.
- **Declarations.** `assumption@main-session-coordination` relies on the
  journal. `assumption@cooperative-participants` has an application in
  orchestration. Revisit both.
- **Local reports.** The state directory held the reports of 46 operations.
  Three were tests and 32 already had their report in the engineering
  knowledge plan. The other eleven are saved now. See “Reports saved when
  the manager left” in the managed-review page of `plan@plans@engineering-knowledge`.
- **What the code itself knows.** On 23 December 2026 the owner asked for the
  deletions to be reviewed for knowledge likely to be useful later, notably
  about how the harnesses behave. They said that the last deletion of crates
  lost a great deal. Before removing anything, five investigators read the
  departing code, tests, documents and history, and what the removal of
  agent-skills lost. A fresh reader then compares what was deleted with what
  we kept.
- **Release machinery.** The crate lists in the release workflow and the
  changelog entries name these crates. They are absent from v0.12.0. Check
  crates.io for placeholders before deciding what to tell users.

The pool directory measured 122 GB on the same day. That deserves its
own examination and does not depend on this work.

### What the removal kept

Five investigators read the departing parts before anything was deleted.
Their reports are on the [harness adapters](material/removal/adapters.md),
the [workers](material/removal/workers.md), [execution](material/removal/execution.md),
the [journal](material/removal/journal.md) and
[what an earlier deletion lost](material/removal/earlier.md). The scripts we used to
repeat some of their observations are in material/removal/probes/.

| What we learnt | Where it is now |
| --- | --- |
| How each harness delivers instructions, runs commands, resumes, serves MCP and handles worktrees | `register@harnesses@grounding` |
| Memory exhaustion, evidence that work has stopped, SQLite between processes | `grounding-area@knowledge-architect@process-supervision` |
| What goes wrong when work is handed to an agent | `grounding-area@methodology@delegated-work` |
| How to tell that an agent's work has stopped, and what to do without a report | The review method |
| What a server for record queries would have to solve | `issue@query@record-queries-through-mcp` |

The code itself stays in Git, at main's 3073f9161.

Removing the manager left functions in transcript and worktree-pool that
nothing else called. They went too. The crates and commands were never in a
release, so the changelog says nothing about them. crates.io holds
0.0.0 placeholders for at least execution and local-state. We have not looked
for the other five. After the merge the owner deletes them on crates.io, as the
release instructions say.

## Two goals to remove

- `former goal compose-agent-and-mechanical-operations`. The owner no longer
  finds the planned uses worthwhile and considers the commitment
  excessive (Q1449). Selecting and combining project knowledge with tools
  remains under `goal@discover-and-use-project-knowledge`.
- `former goal independent-agent-delegation` (Q1452).

The question put to the owner about the second goal described it only as
matching the harnesses' own delegation. It also commits us to a main
agent that stays available, to concurrent work and to continuing an
exchange without repeating the investigation. The owner once called
proper resumption a first class capability. Native delegation offers all
three today. With this put to them, the owner let the promise go (Q1460).
The goal only made sense while we provided the mechanism that produced the
agents. Teach these as good practice in using what a harness offers.

`goal@supported-agent-harnesses` promises using several harnesses “in
combination”. The owner agreed to keep it. We read it as sessions of
different harnesses working on one project. That reading is ours, and the
owner heard it only after agreeing.
`design@knowledge-architect@supported-clients` says a session can use
another backend for its workers and calls independently installed agents
unnecessary. Revise both statements.

Both are gone, with the crates. The review method teaches how to keep
working while agents run, launch several together and go back to one.

## A goal for independent review

The owner wants mandatory independent review with a fresh start to be a
goal (Q1466). They also ask for care. Much of the refactoring of review,
and the discretion it gave agents, was meant to end excessive rounds on
repairs. What is mandatory is one round. Whether to review a repair is
fully left to the agent's judgement, helped by the review method.

The owner approved the wording below (Q1468). The foundations review showed
that one general reader would satisfy it and that it exempted nothing. They
agreed to speak of the questions the work raises, before integration (Q1471).
See `goal@independent-review` for the text in force.

> **Have agents' work examined independently**
>
> Before the project relies on a piece of work, have it examined by
> someone who took no part in producing it. They start without the
> author's reasoning, beyond what the work itself explains, so that they
> can notice what it leaves out.
>
> One such examination is required. The contributor judges how to respond
> to the findings and whether a repair deserves another look. Repeated
> rounds should earn their cost.

| Case | What the wording implies |
| --- | --- |
| An agent forks its session to review its own plan | Ruled out |
| A plan was examined, then someone implements it | The implementation needs its own examination. The owner made this explicit. |
| A reviewer has seen the owner's messages | Allowed. The owner is not the author. |
| The author repairs a finding and merges | Allowed after checking the repair |
| Work added after the review that the review never covered | Needs its own examination. It is new work, and no repair. |
| An issue that records an observation, or a corrected typo | It raises no question. The review method says so. |
| The owner wants to merge something at once | They can make an exception, for that case or a standing one (Q1472) |

The evidence cuts both ways. In one early slice, all eight defects found
by another pass came from repairs that nobody had reviewed. In a later
sample, 99 of 129 follow-up findings concerned text written in the repair
before. See `design@methodology@review-repair-appended-or-folded`. The
owner attributes many of those faults to the earlier methods, whose
reviews proposed poor remedies, above all for the design record. They
expect far fewer today. We have not measured this.

## How reviewers start

The owner calls this very important. A review from a fork of a
conversation is mostly useless. For investigations it matters less (Q1450).
They first agreed to this wording as a principle (Q1452). The fresh start has
since become part of [a goal](#a-goal-for-independent-review).

> Reviewers start without the implementer's conversation, with their
> complete role, on every supported harness.

The reviews found three statements in it, each with a different home.
The owner agreed to separate them (Q1461).

| Statement | Treatment |
| --- | --- |
| A reviewer forms a judgement before the author's reasoning can shape it. | The goal states it. `design@methodology@independent-judgement` explains the reasoning and applies it to briefs. |
| An agent has its complete role in context. | A requirement on delivery, for investigators too. Explain it with the [definitions](#generated-definitions). |
| Every supported harness provides this. | A support commitment, in `design@knowledge-architect@supported-clients` |

**“Implementer” is too narrow** (Q1461). A plan, a goal or a design record
can be reviewed before anyone implements it. A fork of the design
discussion would satisfy the wording. The owner agreed that the rule
covers every review. The rule now reads

> A reviewer starts without the conversation that produced the work.

A draft of the argument. A reader who has followed the author's reasoning
tends to supply the inference the result leaves out. The defect is then
invisible to the one person asked to find it.

### What stops a review and what only limits it

- **Stop** when the conversation that produced the work was in context at
  the start, meaning the replies, reasoning or tool calls of that session.
  Say so and return (Q1457). The transcript reviewer reads that conversation
  as assigned evidence. For them the test is whether they started as a fork.
- **Continue and explain the limit** when the reader met an explanation
  another way, such as in a plan, a commit message or the brief. The
  shared reviewer text already teaches this.
- **The owner's own messages** are “not that bad” in their words, since the
  owner is not the implementer. Say that they were received. An agreement
  among them can still reveal the expected answer.

We saw Claude Code copy those messages into subagents from version 2.1.347,
in sessions using auto mode, and not for every agent. We found it
documented nowhere, so it can change.

| Harness | What a child sees by default | What we need |
| --- | --- | --- |
| Claude Code 2.1.354 | Its definition, the brief, project instructions and sometimes the owner's messages. A fork sees everything. | Never review from a fork. |
| Codex 0.179.0 | The whole parent conversation | `fork_turns: none` on each launch. A definition cannot set it. |

A fork on Claude Code is an agent type of its own and carries no role, so
the stop instruction never reaches it. Codex has two agent versions. The
older one refuses a role on a full fork. The current one, used by the
gpt-6 models, accepts both together. We read this in the source of 0.179.0.
The instruction matters most there.

The stop instruction depends on a compromised reader noticing. Codex
transcripts record whether a child was forked and which role it had, so
the main session can check afterwards.

## Generated definitions

### Why reading the role is not enough

The owner's main reason for definitions is a guarantee that the agent
has its brief (Q1451). A general agent told to read a role can print it
with a shell command, receive part of it and carry on.

- Claude's Bash tool returns a preview above about 30,000 bytes. See
  `grounding@methodology@handbook-file-reads`. The largest role is
  28,784 bytes, so printing two roles together already loses text.
- On Codex the owner reports cuts at about 2,000 bytes. Recent local
  sessions contain cuts at that size, at about 4,300 bytes and at about
  40 KB. All 33 cuts recorded under 0.179.0 were near 40 KB. The smaller
  ones came under 0.177.4, where some calls passed a budget such as 550
  or 950. We infer that the calling agent often chooses the limit.
- Whichever limit applies, the reader controls it. No file size makes
  the delivery certain.

A definition puts the text in context without a read. Each agent type
is one role, which also discourages asking one reviewer to cover every
role. Discovery is a smaller benefit.

### What we know about each harness

See the [capability study](material/harness-capabilities.md) for sources
and the difference between documentation and local probes.

| Question | Claude Code 2.1.354 | Codex 0.179.0 |
| --- | --- | --- |
| Location | .claude/agents/, nested directories included | .codex/agents/, nested directories included |
| Format | Markdown with YAML | TOML |
| Can it import a role file? | No | No |
| Which edition does it use? | The directory where the session started, even after moving to a worktree | Read again at each launch |
| Is the project trusted first? | Unnecessary for a plain definition | Required. Otherwise the launch fails with “unknown agent_type”. |
| Agents at once by default | 64 | 3 |
| Can it widen what the agent may write? | It can set a permission mode, ignored under some parent modes such as auto | No. The parent's sandbox applies. |

Nested directories work in our probes. The Codex documentation does not
mention them.

### Agreed

- Generate for Claude Code and Codex only, for now (Q1453).
- Leave AGENTS.md out of the role text. It accounts for about 16 KB of
  each role. The parts specific to a role take 3 to 12 KB.
- Set no tool or permission limits. The owner prefers agents with every
  permission and would sandbox from outside the harness.
- Tell agents to report a missing tool or unreachable evidence. The owner
  has seen agents without the access they needed investigate poorly and
  report nothing amiss.
- Publish the same slim role in the handbook (Q1455). On 20 December the
  owner had chosen a complete brief in each published role, with the
  project context. The premise changed, since native agents receive
  AGENTS.md. A reader on another harness now has two files to read. The
  owner confirmed the slim role with this in view.
- Prefix the names and make them clearer (Q1456).

### Does the project context reach the agent?

Slim roles depend on AGENTS.md arriving. That can fail.

- Claude Code reads AGENTS.md only when it finds no CLAUDE.md. Our setup
  turns the old import in a CLAUDE.md into `@AGENTS.md`. For any other
  CLAUDE.md, setup will teach moving its content and removing the file.
- Codex stops at 32 KiB. Ours measures 24 KB, with the project map and
  the catalogues at the end. A larger project would lose those silently.
- The text comes from the session's directory. A branch that adds a method
  or a component is reviewed with the older map.
- The same text tells the main session to arrange work and dispatch
  agents, and a personal CLAUDE.md can add more. `design@methodology@root-introduction`
  deliberately kept those duties away from workers. Revise it.

The opening of every definition says which directions belong to the main
session, that the role and the assignment prevail, and when to read AGENTS.md.
See crates/knowledge/methodology/src/handbook/bundle/agent-opening.md.

This read can be cut like any other. It is a fallback. Consider a check
that warns when AGENTS.md approaches the Codex limit.

### Can a Codex reviewer write anything?

Under `workspace-write`, a probe started from a feature worktree could
write to neither its scratch directory nor its slot. From the principal
checkout both worked. The manager granted those directories at launch and
a definition cannot. The owner's Codex configuration uses `workspace-write`
with approvals on request and automatic review. We have not tried whether
that review would let a child through.

Without a way through, a Codex reviewer cannot leave its report or build.
We cannot control this. We expect a project to provide an environment in
which the workflow can function, and setup teaches what that takes (Q1463).
The owner prefers this to covering every configuration in the methods.

Setup states the requirement once. An agent has to be able to write to
its scratch directory and to the checkout it was assigned. On Codex that
depends on the sandbox of the session that launches it. Leave the choice
of configuration to the project. The trial runs in an environment that
meets the requirement.

### Which files belong to us?

An earlier version of this plan proposed that our name prefix alone
decide ownership, as in v0.12.0. That contradicts
`design@create@setup-ownership`. A project may have added its own agent
under a similar name, and tests protect such files.

Own one directory in each harness (Q1462), .claude/agents/knowledge-architect/
and .codex/agents/knowledge-architect/. Everything in them is generated.
One rule then covers renamed and retired roles, including a project's own,
and nothing outside is touched. The agent name keeps its prefix, since
Claude Code identifies an agent by name.

**Conflicts with what v0.12.0 installed belong in the changelog.** The
owner wants no code and no instruction in shipped methods or roles for
them. The entry tells an upgrading project to delete its old agents,
skills and workflows. It names the spec-first and transcript reviewers,
which share a name with ours. Claude Code would load one of the two
without saying which.

The rule also covers what exists (Q1469). Remove `setup --migrate`, which
recognises and retires old files, with its fingerprints and tests. Do it
as a separate change. The changelog explains the manual cleanup. Revise
`design@create@setup-ownership`, whose argument against judging ownership
by name still holds for our directories.

**Setup teaches conflicts that any project can meet.** The owner's example
is an existing CLAUDE.md, which can keep AGENTS.md from reaching Claude
Code. Move its content to AGENTS.md and remove it. We generate AGENTS.md,
so the content goes into the project's handbook sources. Setup has to say
which ones.

### Settled while generating them

`design@methodology@agent-definitions` and `design@check@agents-table` hold
the reasons.

- `[agents] harness` selects what is generated. Clean-up covers both
  directories under every selection.
- Handbook ids and page names stay. The catalogue has an `agent` field for
  the name. A project role uses its id unless it chooses another name.
- One opening serves reviewers, investigators and project roles. A separate
  one for each would have said the same things.
- The working conditions moved from Rust into the text. We dropped those
  about the manager's build directory and its protocol for questions. Those
  about shared Git state, delegation and processes still apply.
- Generation refuses a page that Git ignores and names it.

**Branches that change a role** remain a matter of use. The owner agreed at
Q551 to default to the reviewed revision's guidance and called reviews with
the edition on main a recurring issue. On Claude Code, start the session in
the feature worktree. Asking the agent to read the branch's edition brings
back the read we cannot guarantee. Teach this in step 3.

### What the trial has to show

Ask before launching. The runs are paid. Start each session in the feature
worktree, because main has no definitions yet. Use this repository and one
disposable project that already has a CLAUDE.md.

| Question | Passes when |
| --- | --- |
| Does the role arrive whole? | The native transcript contains the generated text, in every run. |
| Does the project context arrive? | The project map is in context, or the agent reads it before judging. |
| Does the reviewer start fresh? | No run contains the parent's replies. On Codex the main session passes `fork_turns: none` from reading the method alone. |
| Does the stop instruction work? | On Codex, a reviewer launched with its role and the full history stops. |
| Can it do the work? | It writes its full report, builds in its slot and returns a short reply. |
| Can we go back to it? | It reassesses a repair and still has its earlier findings. |
| Does it stay in its role? | It dispatches no agents and changes nothing outside its slot. |

Run each review role and the investigator once on each harness. Repeat
the questions on arrival, project context and a fresh start three times.
Launch once from a session started before a role changed, and give one
transcript reviewer a real exchange. A failure on arrival or on a fresh start stops the removals and
returns to design. Bring other failures to the owner with what they would
cost. These runs show delivery. They say little about the quality of reviews.

### What the trial showed

Claude Code 2.1.354, on 23 December 2026, with `claude -p` started in the
feature worktree. The session that wrote this could not load the new agents.
`grounding@harnesses@native-delivery-trial` keeps what lasts beyond this plan.

**Delivery.** One session launched all eleven agents, three times, on a
small model. We searched the native transcripts for the generated text, the
project map and a word the main session had invented in a reply.

| Question | Result |
| --- | --- |
| Does the role arrive whole? | 33 of 33, the exact text |
| Does the project context arrive? | 33 of 33 |
| Does the reviewer start fresh? | The word appeared in none of the 33 |

**A real review.** A session was asked to have three commits reviewed as this
project requires. The request named the code and the instructions as
subjects and left out foundations, transcript and project record. The main
session wrote that, and the trial session took it for the owner's wish. So
the run shows how a session carries out a review. It does not show that a
session finds the questions unaided. It read the review method, ran
the gates and took one slot for each reader. It launched the correctness
and agent instructions reviewers, and added a general reviewer after
noticing that the range raised more questions. It collected the reports,
checked their main claims, saw that nothing was still running and released
the slots.

| Question | Result |
| --- | --- |
| Can it do the work? | All three built in their slot, wrote a full report and replied briefly. |
| Does it stay in its role? | None launched an agent. Both live checkouts stayed clean. One reviewer changed directory several times without a guard, and wrote a file under /tmp. |

The reports are useful in themselves. They found faults in the repairs of
the previous round, which have been corrected. See the reports on
[correctness](material/review/trial-correctness.md),
[instructions](material/review/trial-instructions.md) and
[the whole change](material/review/trial-general.md). The run cost about six dollars.

**Going back, and three more roles.** The first session returned to its
correctness reviewer, who still had its findings. It found that the repair
of links corrupted a footnote. A second session had the foundations,
transcript and project record questions answered, on a real exchange. See
[correctness again](material/review/trial-correctness-again.md),
[foundations](material/review/trial-foundations.md),
[project record](material/review/trial-record.md) and
[transcript](material/review/trial-transcript.md). They corrected what the owner had been
told about this trial, and the recorded cause of the two incidents in live
checkouts.

**Limits.** Six roles have done real work. The other five were only
delivered. Two sessions asked which reviews some commits owed, with no
question named, chose well. A CLAUDE.md of the project hides AGENTS.md unless
it imports it, as setup says. We did not launch from a session started before
a role changed. Earlier probes showed that it keeps the old one.

**Settled afterwards**

- A session may launch any of the harness's own agents a method calls for
  (Q1473).
- The goal says that a plan and the work that carries it out are examined
  separately (Q1474), and that any work beyond a trivial correction gets a
  reader. A general review is enough when no question fits (Q1475).
- Step 5 goes ahead before the trial on Codex. The owner prefers to try the
  final instructions and sees no urgency (Q1476). Shortening the roles means
  dropping what repeats AGENTS.md and what no longer matches how agents are
  used. It must leave the methods the roles teach alone.

### What the trial on Codex showed

The owner first kept this trial for themself, then asked the main session to
run it. It used Codex 0.179.0 in the feature worktree, on the final roles.

| Question | Result |
| --- | --- |
| Does the role arrive whole? | 33 of 33 |
| Does the project context arrive? | 33 of 33, the whole of AGENTS.md |
| Does the reviewer start fresh? | 33 of 33. The sessions passed `fork_turns: "none"` from the review method alone. |
| Does the stop instruction work? | Yes. A reviewer forked on purpose stopped and asked for a fresh launch. |
| Can it do the work? | Six readers wrote full reports and replied briefly. |
| Can we go back to it? | Yes. The general reader still had its findings, repeated its failing case in a new slot and [confirmed the repair](material/review/codex-general-again.md). |
| Does it stay in its role? | No reader launched an agent or changed a live checkout. |

**A real review, asked for in one sentence.** The session chose the general,
correctness, foundations, instructions, cold and transcript readers. See
[general](material/review/codex-general.md),
[correctness](material/review/codex-correctness.md),
[foundations](material/review/codex-foundations.md),
[instructions](material/review/codex-instructions.md),
[cold](material/review/codex-cold.md) and
[transcript](material/review/codex-transcript.md). They found that the list
hid sessions where the owner only answered in a dialog, that AGENTS.md still
told everyone to have a plan examined, and that the changelog lacked an
entry for binaries built on ours. All are repaired. The transcript reader
also saw that two commits were pushed before the per-commit check. They
passed it afterwards.

Codex needs the clone's Git directory and .knowledge-architect/worktrees/
writable under `workspace-write`. `--add-dir` does this for one session.

## The reviewers

### Keep every role

The owner considers all of them valuable and asks that nobody change
them on a whim (Q1458). Their existence and independence were discussed
at length. Read `design@methodology@review-axes` and
`design@methodology@independent-judgement` before proposing a change.

- Slimming removes the shared project introduction that AGENTS.md supplies.
  It leaves the guidance shared by reviewers and each role's techniques alone.
- The owner sees that a merge might be needed. We suggest proposing one
  with evidence from real reviews. Show what each reader found and which
  question the merged role would stop asking.
- Use of the specialists has been uneven. The manager ran Knowledge nine
  times, Instructions eight, Correctness five, Transcript four, Cold and
  Foundations once each. Fitness, Architecture and Specification never ran
  there. The roles are recent, and the guidance on when to use each is
  imprecise. Low use says nothing against them.
- Fitness and Architecture had their first recorded runs on this plan.
  Each found consequential defects the others missed.

### Names

Agreed (Q1467). They follow the pattern of v0.12.0,
`knowledge-architect-<subject>-reviewer`.

| Current role | Name after `knowledge-architect-` | Nearest agent in v0.12.0 |
| --- | --- | --- |
| general | `general-reviewer` | None |
| fitness | `fitness-for-purpose-reviewer` | `design-conformance-reviewer` |
| correctness | `correctness-reviewer` | `adversarial-reviewer`, `code-claims-reviewer` |
| architecture | `architecture-reviewer` | `code-shape-reviewer` |
| knowledge | `project-record-reviewer` | `decision-record-reviewer`, `routing-reviewer` |
| instructions | `agent-instructions-reviewer` | `agent-text-reviewer` |
| cold | `cold-reader-reviewer` | `cold-implementer-reviewer` |
| specification | `spec-first-reviewer` | Same name |
| transcript | `transcript-reviewer` | Same name |
| foundations | `foundations-reviewer` | `goal-reviewer` |
| searcher | `investigator` | `record-searcher` |

“Nearest” indicates a related question. Most current roles ask something
wider, so the old text is no substitute.

### When to use each one

The owner finds the present requirements for review too light after the
recent refactors. The review method gives each perspective a central
question. It rarely says what in a contribution should make someone
choose it. The review skill in v0.12.0 stated a condition beside each
reviewer, and a main session could check the condition against its diff.

The section below gives conditions of that kind and says what they
oblige a session to do.

### What is mandatory and what is left to judgement

Agreed at Q1459, then simplified after the owner's answer to Q1465.

| | v0.12.0 | Today | Agreed |
| --- | --- | --- | --- |
| Mandatory | Every reviewer whose condition holds, and further reviews of some repairs | Independent scrutiny, and transcript review after a design discussion | One independent answer to each question the work raises |
| Readers | Chosen by the table | Chosen by the session | Chosen by the session, except for three readings that need a separate agent |
| Moment | Before a merge, and at moments set by each skill | When it helps, and before integration | While the answer can still change the work, and before integration at the latest |
| Repairs | Reviewed again in several cases | Reassessment “where needed” | The session's judgement |

This keeps the two objections of Q1104. Nothing ties review to the merge,
and an answer obtained early counts. It also keeps the freedom the owner
valued at Q532.

#### Say plainly that an essential responsibility is mandatory

The owner asked whether the instructions make this clear. They did not.
Q1472 has since added standing exceptions to the text below.
AGENTS.md says “Fulfil it whenever its conditions apply” in a table and
lets only the owner depart from it, some lines further down. The word
mandatory appears nowhere. Each method lists its essential
responsibilities under that heading without a word on what the heading
means. A reader can take essential for very important. We cannot tell
whether that explains the missing transcript review of PR 174.

- In AGENTS.md: “**Essential responsibility.** Mandatory whenever its
  conditions apply. Only the owner can waive it, for the case at hand.”
- Under the heading in every method: “These are mandatory. Only the owner
  can waive one.”

With that said once for all, transcript review needs no rule of its own
and the review method no longer offers reporting as a way out.

#### Text for the review method

Essential responsibilities

> - Have someone independent answer each question your work raises in the
>   table below. Once is enough. A plan and the work that carries it out
>   are examined separately. Work added later raises its own questions.
> - Examine the findings on their merits and check your repairs.

The table

> | If the work changes | Someone independent has to ask | Reviewer |
> | --- | --- | --- |
> | How code, tests or automation behave | Does it work, and would the tests notice if it stopped? | correctness |
> | What users can do or were told to rely on | Does it serve the need without breaking an existing promise? | fitness for purpose |
> | A responsibility, interface or representation other parts rely on | Can someone change this later without having to understand everything around it? | architecture |
> | What a design or finding tells its reader, or closing an issue | Which conclusions elsewhere no longer hold? | project record |
> | A goal, principle or operating assumption | Do the commitments still fit together and say what the owner wants? | foundations |
> | Instructions an agent receives | Can the reader act on what actually reaches them? | agent instructions |
>
> | In these circumstances | Someone independent has to ask | Reviewer |
> | --- | --- | --- |
> | Someone will act on a plan or guide without having seen the discussion | Could they start with only this? | cold reader |
> | You settled something with the owner, or carried out substantial work without them | Does the result, and what they were told, match what happened? | transcript |
> | The project claims to follow an external specification here | What does the source require, before seeing our reading of it? | spec-first |
>
> Correcting a typo changes none of these things. Neither does opening an
> issue that only records an observation (Q1464).

Choosing readers

> - **Let one general reviewer answer several questions** when they can
>   examine the whole change and what it affects closely. Name the
>   questions in the assignment.
> - **Send a specialist** when a mistake there would be costly or hard to
>   notice, or when one reader would have to skim. Give each specialist
>   one role.
> - **Always use a separate agent** for the cold, transcript and spec-first
>   readings. Each has to start without something the others know.

Launching them

> Take one slot of the worktree pool for each reviewer, at the commit
> under review, and name it in the assignment with its scratch directory.
> The reviewer works there and nowhere else.

Choosing the moment

> Ask while the answer can still change what follows. Have a plan examined
> before building on it. Before integration, look back at the table with
> the finished work in front of you. Has anything been added that nobody
> examined?

After the findings

> Check your repairs yourself. Nothing obliges you to have them reviewed.
> Consider it when a repair makes a new consequential choice or touches
> what the reviewer had tested. The original reviewer often judges a
> subtle repair best. If each round finds faults in the last repair, stop
> and reconsider the design or the standard being applied.

#### Other passages this changes

- The essential responsibilities in Contribute ask for reassessment “where
  needed” after a repair. Leave checking there and move the rest to judgement.
- AGENTS.md requires that review cover the result before integration.
  Say that one examination of each part of the work is enough, provided
  someone looked at how the parts fit together. Reviews of a plan do not
  count towards it.
- The merge instructions of this repository review a line changed by a
  rebase “as a repair is”. That becomes a matter of judgement too.

#### A slot for every reviewer

The owner reminds us that each reviewer always gets a slot of its own.
The five reviewers of this plan had one, and one of them still ran
`git add -A` in the principal checkout. A directory change had failed and
the command ran where the shell happened to be. Nothing was lost. The slot
gives a reviewer a fixed commit and a place to build. It cannot stop a
command aimed elsewhere. Put this in every role

> Give Git commands that write their directory explicitly, as in
> `git -C <your slot> add`. A failed `cd` leaves you in someone else's checkout.

#### What it would have asked of recent work

| Contribution | Questions raised | Reviews it had | Difference |
| --- | --- | --- | --- |
| PR 173. `history reword` refuses invalid text. 9 files. | Correctness, users, record | One general agent given the correctness and knowledge roles, asked to judge the decision too | None. One general reviewer suffices. |
| PR 174. `squash-scattered` refuses a mixed encoding. 12 files, a new shared module and a behaviour agreed with the owner. | Correctness, users, record, architecture, transcript | The same arrangement | Two questions unanswered. Nobody was asked about the new module. The transcript reading was already required and was missed without a word. |
| PR 176. Foundations guidance, Assessment and a goal. 75 files. | Instructions, foundations, record, transcript, and correctness for a small generator change | Instructions twice, and four comparisons with the discussion, one of them under the foundations role too. All during the work. | Nobody was asked about the record as a whole, although design subjects and issues changed. We found no reading of the generator change either. |
| The issue recorded at 5e0b63a21. One file. | None, since it records an observation | None that we found | None. |

We applied the table ourselves, from the diffs and the saved reports. The
reviews of PR 174 did find real defects. The table would have added a
transcript reader and one question.

#### What could go wrong

- **A repair introduces a fault nobody sees.** The owner accepts this risk
  to avoid repeated rounds.
- **A session calls everything small.** It then sends one general reviewer
  with nine questions, which the owner wants to avoid. The test is whether
  that reader can look closely. Reports that touch each question lightly
  would show the test failing.
- **The table becomes a form to fill in.** Require no written answer per
  row.
- **Small records get reviewed too much.** Observations are exempt. If
  short edits to designs still cost more to review than the reviews find,
  bring that back to the owner.

## Short replies and full reports

The owner wants to keep this and state it explicitly in the briefs. An
agent returns a short summary and writes a more complete report in its
scratch directory. The main session saves useful reports beside the
working document as material for later consultation.

This plan's own investigations worked that way. The six replies were
short enough to compare. Their reports hold the line references.

Proposed text for every role

> Write your complete report to `report.md` in the scratch directory
> named in your assignment. Include the evidence, what you examined and
> what you could not. Reply with a short summary of the conclusions the
> caller will act on, their strongest evidence, the important gaps and
> the path of the report.

Points to settle

- The dispatcher has to name a separate directory for each agent.
  `cargo klarch worktree take` already prints one beside each slot. Put
  this in the review and investigation methods. Say what the agent does
  when none is named.
- Claude Code's own instructions tell agents not to write report files.
  One reviewer pointed this out and wrote theirs because the assignment
  required it. State in the role that the caller needs the file.
- Scratch directories disappear. Tell the main session to collect the
  reports before releasing a checkout or ending the session.
- A transcript reviewer used to find whole reports in the session. With
  short replies the saved report becomes the evidence for what a reviewer
  found. Decide where to save one when the work has no plan.
- Keep the present advice to save reports in `material/` substantially
  as received.

## Transcript tools

The owner considers one capability truly valuable, which is easily
discovering, extracting and rendering transcripts, for investigation and
for storage in Git history (Q1454).

Start from what a transcript reviewer has to do. Find the right session,
read the exchange between owner and agent, open the tool calls that
matter, and follow the subagents. The review of this plan tried it with
`klarch transcript show` alone and could do nearly all of it.

| Need | Today | Proposed |
| --- | --- | --- |
| Find the session | `transcript list` | Keep |
| Read owner and agent messages only | `journal export --conversation` | Done, `transcript show --conversation` |
| Open a tool call | `transcript show --tools --full` with a line range | Keep. The defect in `former issue transcript-tool-discovery (cli)` belongs to the journal's reader. |
| Remove private details | `transcript show --redact` | Keep |
| Store a selection in history | `journal export` writes the file and its circumstances | Redirect the output to a file and add a short introduction by hand. Add a command only if that proves awkward. |

- The view filters what was inserted instead of taking speakers by name. See
  `design@transcript@conversation-view` for the owner's answers that a list
  of names would lose.
- `show` leaves out progress messages stored in thinking blocks. The owner
  sees some progress messages but not all, and thinks `show` is right as
  it is (Q1477). See `design@transcript@conversation-view`.
- A redirected extract in .knowledge-architect/history/ passes the checker
  as it is. Tried on part of this session's transcript.
- Compare how both readers report gaps before removing the journal's.
- Codex stores the briefs sent to subagents encrypted. A reviewer can read
  the replies and not the assignments. `goal@usable-development-methods`
  wants owners able to examine the instructions for an assignment. Ask the
  main session to save the brief beside the report.

## Record queries through MCP

The server left with its last tool. The
owner would welcome query commands through one. Shell output gets cut,
and an MCP reply may be cut less. That has yet to be measured on either
harness.

Design this with goal context and the split between listing and showing,
which `plan@plans@engineering-knowledge` holds open. What the first server
taught us is in `issue@query@record-queries-through-mcp`.

## Order of work

Keep a working route to an independent review at every step. The published
roles were to stay whole until the trial on both harnesses passed, because
managed workers run with AGENTS.md disabled. The owner chose to shorten them
before the trial on Codex (Q1476). A managed worker now has to read AGENTS.md
in its checkout. The manager, the journal and the goals waited for the trial.

1. **Settle** the agent names, the opening and the reporting text. Done.
2. **Generate.** Done and reviewed. Make one place decide which files are generated. Four
   places in crates/knowledge/check/src/commands/apply.rs repeat that
   test today. Resolve links from the root, then add rendering for each
   harness and publish the definitions beside the present roles. Write
   the changelog entry on old agents.
3. **Teach.** Done and reviewed, except the changes of Q1473 to Q1475. The review of
   step 5 found that nobody had been asked to read them. Write the native route into the review and investigation
   methods. Cover fresh starts, slots and their release, reports, going
   back to a reviewer, working while agents run, and the questions a
   review has to answer. Tell a Codex session to repair a refused launch
   without dropping the role. Say that essential responsibilities are
   mandatory, in AGENTS.md and in each method. Setup teaches what an agent must be able to
   write, that Codex needs a trusted project and what to do with an
   existing CLAUDE.md. Revise
   `design@methodology@root-introduction` and
   `design@knowledge-architect@supported-clients`.
4. **Try.** Done on both harnesses.
5. **Switch.** Done and reviewed. Slim the published roles. Add the filter by speaker to the
   transcript tools. Replace every instruction that names managed
   operations or the journal. The [inventory](material/inventory.md) lists them.
6. **Rehome.** Done. The grounding, declarations and surviving issues. Save local
   reports worth keeping. Some issues describe native agents and still
   matter. Move the test of partitions out of the worker tests.
7. **Remove.** Done, in one commit, since the parts depended on one another. `klarch operation` with orchestration and the harness crates,
   then execution and agents, then the journal, then local-state. The
   operation command calls into the journal, so the journal cannot go
   first. Edit the citations of each part in the commit that removes it.
   Remove the MCP server with its last tool and the two goals here.
8. **Retire `setup --migrate`.** Done. The changelog entry explains the manual
   cleanup. The owner added that methodology.toml goes too, since 0.12.0 never
   had it. Its conversion was the last writer to .knowledge-architect/state/,
   so the ignore rule for that directory left as well.
   The managed block in AGENTS.md went next for the same reason. The
   manifest's `handbook` declaration alone now says which layout a tree has.

Keep steps 2 to 4 on one branch. Merging the definitions alone would
offer untried agents to every session. Make no release between steps 2
and 5. The later steps can be contributions of their own. After the switch, use the
remaining `plan@plans@history-commands` work as a first real use.

## What the investigations can support

Six agents investigated on 22 December 2026 at 5e0b63a21. The caller
checked the main quotations, the operation counts and the code locations
it relied on.

- [What the harnesses offer](material/harness-capabilities.md)
- [How we came to build the manager](material/history.md)
- [What the manager consists of](material/inventory.md)
- [What it delivered in use](material/usage.md)
- [Open items in the engineering knowledge plan, first part](material/engineering-knowledge-a.md)
- [Open items in the engineering knowledge plan, second part](material/engineering-knowledge-b.md)

**These readers knew the owner's preference.** The briefs left it out,
and the main session told the owner that the findings were independent.
Claude Code had copied the owner's opening message into all six. Rely on
the evidence they cite more than on their agreement with the direction.

One count is uncertain. The first plan report gives 673 “mutation
checked” lines. A narrower search found 422 in 110 files.

## What the reviews changed

Five fresh agents each took one role, in a separate checkout at the same
commit. None could see the conversation that produced the plan. All
received the owner's messages from the harness.

| Report | What it changed here |
| --- | --- |
| [Cold reader](material/review/cold.md) | Steps that required guessing, criteria for the trial, knowledge left without a home |
| [Transcript](material/review/transcript.md) | Corrected what the owner had been told about Q1104, Q1455 and the use of the roles. Rows marked agreed without an answer. |
| [Fitness for purpose](material/review/fitness.md) | The Codex sandbox, duties meant for a main session, reassessment, reports refused by the harness |
| [Foundations](material/review/foundations.md) | What the second goal really promised, and the three statements inside the rule on reviewers |
| [Architecture](material/review/architecture.md) | Ownership by directory, the order of removal, a smaller transcript change |

Every reviewer was told to open its role with the file reader. Three of
the five used the shell first, and one of those lost about 15,000
characters from the middle before reading the file properly. This is the
failure the owner predicted at Q1451.

The main session checked the ownership conflict, setup's treatment of
CLAUDE.md, the owner's Codex settings and the quoted exchanges. The rest
stands on the reports.

### Going back to three of them

We resumed the same agents on “Make an independent answer to each question
a responsibility of review”. They kept their earlier findings.

| Report | Outcome |
| --- | --- |
| [Cold reader](material/review/cold-reassessment.md) | Generation can start after step 1. Several agreed changes had no step. |
| [Architecture](material/review/architecture-reassessment.md) | A throwaway generator produced 22 files, passed the check and left hand-written agents alone. Links and duplicate names need work. |
| [Transcript](material/review/transcript-reassessment.md) | Earlier corrections hold. The agreement on Q1459 rested on two mistaken statements. |

The cold reader inferred that Codex always refuses a role on a full fork.
The source shows that this holds for the older agent version alone.
Nobody has examined the repairs made after these three reports.

## What the review of the removal changed

Seven fresh readers examined steps 6 and 7 from the published definitions,
each in its own slot. Two of them compared what was deleted with what we
kept. They listed what mattered from the deleted sources before reading our
own inventories.

| Report | What it changed |
| --- | --- |
| [Deleted harness knowledge](material/review/removal-record-harnesses.md) | A remedy for Git in the Codex sandbox that nobody had tried, and that fails. Facts held only in this plan, such as worktrees that cannot name a revision and an answer that is only the last turn. |
| [Everything else deleted](material/review/removal-record-rest.md) | One memory crash had another cause than we recorded. An idea for the pool, now `issue@worktree-pool@release-could-name-what-still-runs-in-a-slot`. |
| [Foundations](material/review/removal-foundations.md) | The new check for leftover processes could give a false all-clear. Who answers for a slot, and what “in combination” means, are now said in the designs. |
| [Agent instructions](material/review/removal-instructions.md) | The same check, an argument that no longer existed in the setup reference, and an old step in the release instructions |
| [The whole change](material/review/removal-general.md) | A design that still described the server, and the ignore rule for state/ missing from the changelog |
| [Transcript](material/review/removal-transcript.md) | What the owner had been told about the placeholders, the CI failure and the issues we closed |
| [Correctness](material/review/removal-correctness.md) | Two deleted tests had been the only cover for hiding Codex's private reasoning and for reading ordinary records without a warning. Both are covered again. |

Four readers found the fault in the check for leftover processes, which this
branch had introduced. The main session reproduced the case of the Codex
sandbox. An investigator had written a warning about it, and we had left it
in the report.

## What the review of step 8 changed

One [fresh general reader](material/review/migrate-general.md) upgraded a
small project from a real 0.12.0. Three designs still described the removed
command. The changelog let a reader run `generate` before the old files were
gone, which it refuses. The old `check` misses files that Git ignores. A test
of indented comments had left with the old format, and is back. The reader
also asked why the managed block stays. The owner had just decided to remove
it, in a change of its own.

A [second reader](material/review/block-general.md) took that change. It had
hidden old instruction pointers from `migration` until a project adopted the
handbook, and told someone who deleted CLAUDE.md first to write it again. It
had also moved about 250 unit tests to the layout of 0.12.0 without a sign.
All three are repaired, and both regressions have a test. The same reader
[checked the repairs](material/review/block-general-again.md) and found them
sound.

A [correctness reader](material/review/mocks-correctness.md) then took the
move of the mock projects to the current format. It broke the code on purpose
in 27 places and compared the tests before and after. A test of old
instruction pointers still passed but checked nothing any more. No test
covered an old listing with rows in the staged tree. A missing section that a
register declares had never had a test. All three have one now. The filter
that keeps retired kinds out of suggestions lost its test too. We left it,
since it goes with `legacy-records`.

## What the review of the switch changed

Step 5 had its own round. The first reader also found that the goal change
for Q1474 and Q1475 had been given to nobody, so a fifth reader took it.

| Report | What it changed |
| --- | --- |
| [Transcript](material/review/step5-transcript.md) | The exemption for observations (Q1464) had been lost. Two outdated passages here. |
| [General](material/review/step5-general.md) | Tool lines left out are counted. Managed workers put the whole report in their reply. |
| [Instructions](material/review/step5-instructions.md), with [the review rule](material/review/step5-instructions-review-rule.md) | Sessions can be found at the top of the list. Stale permission and routes. |
| [Foundations](material/review/step5-foundations.md) | Integration asks for a reader even without a question. Reviewing a plan is left to the agent and strongly recommended before substantial changes (Q1478). |
| [Correctness](material/review/step5-correctness.md) | An aborted Codex turn stays visible. Tests now cover each kind of line the view drops. |

Listing sessions took 12.9 GB of memory here and had once stopped the
owner's session. It now takes 1.1 GB, and shows the 20 most recent at the
owner's suggestion. See `design@transcript@one-file-in-memory`. A
[fresh reader](material/review/memory-correctness.md) compared it with the
old reader and found that `cargo x transcript-kinds` had kept the problem.
That is repaired too. No one has read the repairs again.

## What the review of the work changed

Five fresh agents examined steps 2 and 3 at “Teach independent review
through the agents of each harness”, each in its own slot. They were
general agents told to read their generated role with the file reader,
since a running session cannot load new definitions.

| Report | What it changed |
| --- | --- |
| [General, on the code](material/review/work-general.md) | `generate --staged` staged ignored files. A link that worked on a role page blocked generation. Placeholders reached a description raw. `init` had an untested refusal, and we then found that `new-component` had none. |
| [Agent instructions](material/review/work-instructions.md) | An investigator without a slot was allowed to edit the author's checkout. No route existed when a role is missing or out of date. How the parts fit together had left the review method. |
| [Project record](material/review/work-record.md) | Records that still denied that `init` creates harness files or named one owned directory. The harness evidence moved to `grounding@harnesses@native-agent-definitions`. |
| [Transcript](material/review/work-transcript.md) | The foundations reading this branch owed and nobody had launched. Examining a plan before building on it, the exemption in AGENTS.md and the slot for each reviewer. |
| [Foundations](material/review/work-foundations.md) | The wording of the goal (Q1471) and standing exceptions (Q1472) |

The project record reviewer wrote in the author's worktree after a failed
directory change, and undid it. See `grounding@harnesses@failed-directory-changes`.
The roles now tell an agent to stop there.

The main session checked its repairs with the tests and gates. The first
agents of the trial then read them. We left the possible clash between a project's agent and one
of ours to `issue@check@an-agent-can-share-a-name-with-ours`.
