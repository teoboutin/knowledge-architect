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
now generates its definitions (step 2). No one independent has examined
that work and no agent has run from them. Teaching the native route is next.

| Subject | Status |
| --- | --- |
| [What leaves and what stays](#what-leaves-and-what-stays) | Agreed, except where a row says otherwise |
| [Two goals to remove](#two-goals-to-remove) | Agreed |
| [A goal for independent review](#a-goal-for-independent-review) | Agreed and recorded (Q1468) |
| [How reviewers start](#how-reviewers-start) | Agreed |
| [Generated definitions](#generated-definitions) | Agreed for Claude Code and Codex, in directories of their own. Generated, untried. |
| [The reviewers](#the-reviewers) | All kept, names agreed (Q1467). One mandatory round agreed, text revised. |
| [Short replies and full reports](#short-replies-and-full-reports) | Agreed, wording to discuss |
| [Transcript tools](#transcript-tools) | Capability agreed, interface proposed |
| [Record queries through MCP](#record-queries-through-mcp) | Favoured by the owner, separate design |

Questions from Q1448 on come from the Claude Code session of 22
December 2026 that opened this plan, c751a0e2 in `klarch transcript list`.
Lower numbers belong to the conversation behind
`plan@plans@engineering-knowledge`. Claude Code deletes transcripts after
30 days by default. Save this exchange to history before the branch merges.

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
| orchestration, execution, agents, harnesses with its claude and codex crates | Remove |
| `klarch operation` and its MCP tools | Remove |
| journal | Remove (Q1454). The transcript tools take over what reviewers need. |
| local-state | Remove after journal, its last consumer |
| transcript | Keep |
| worktree-pool | Keep. Reviewers reuse builds in its slots. |
| `klarch partition` | Undecided. The owner finds it arguable and adds that it can still have other uses. Proposed: keep it until a few real assessments show whether anyone uses it. |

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
- **Local reports.** The state directory still holds reports that committed
  material cites by operation. Save the ones worth keeping before their
  reader disappears.
- **Release machinery.** The crate lists in the release workflow and the
  changelog entries name these crates. They are absent from v0.12.0. Check
  crates.io for placeholders before deciding what to tell users.

The pool directory measured 122 GB on the same day. That deserves its
own examination and does not depend on this work.

## Two goals to remove

- `goal@compose-agent-and-mechanical-operations`. The owner no longer
  finds the planned uses worthwhile and considers the commitment
  excessive (Q1449). Selecting and combining project knowledge with tools
  remains under `goal@discover-and-use-project-knowledge`.
- `goal@independent-agent-delegation` (Q1452).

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

Remove the goals together with the crates. Removing them alone breaks
six citations, one of them in an issue that stays open until then.

## A goal for independent review

The owner wants mandatory independent review with a fresh start to be a
goal (Q1466). They also ask for care. Much of the refactoring of review,
and the discretion it gave agents, was meant to end excessive rounds on
repairs. What is mandatory is one round. Whether to review a repair is
fully left to the agent's judgement, helped by the review method.

The owner approved this wording (Q1468). It is recorded as `goal@independent-review`.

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
| An issue that records an observation, or a corrected typo | Nothing yet relies on it, or nothing changed. The review method states both exemptions. |
| The owner wants to merge something at once | They can waive it for that case, as for any commitment of theirs |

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

## Order of work

Keep a working route to an independent review at every step. Published
roles stay whole until the trial passes, because managed workers run with
AGENTS.md disabled and read only the role. Nothing is removed before then,
including the goals.

1. **Settle** the agent names, the opening and the reporting text. Done.
2. **Generate.** Done, awaiting review. Make one place decide which files are generated. Four
   places in crates/knowledge/check/src/commands/apply.rs repeat that
   test today. Resolve links from the root, then add rendering for each
   harness and publish the definitions beside the present roles. Write
   the changelog entry on old agents.
3. **Teach.** Write the native route into the review and investigation
   methods. Cover fresh starts, slots and their release, reports, going
   back to a reviewer, working while agents run, and the questions a
   review has to answer. Tell a Codex session to repair a refused launch
   without dropping the role. Say that essential responsibilities are
   mandatory, in AGENTS.md and in each method. Setup teaches what an agent must be able to
   write, that Codex needs a trusted project and what to do with an
   existing CLAUDE.md. Revise
   `design@methodology@root-introduction` and
   `design@knowledge-architect@supported-clients`.
4. **Try** both harnesses against the table above.
5. **Switch.** Slim the published roles. Add the filter by speaker to the
   transcript tools. Replace every instruction that names managed
   operations or the journal. The [inventory](material/inventory.md) lists them.
6. **Rehome** the grounding, declarations and surviving issues. Save local
   reports worth keeping. Some issues describe native agents and still
   matter. Move the test of partitions out of the worker tests.
7. **Remove** `klarch operation` with orchestration and the harness crates,
   then execution and agents, then the journal, then local-state. The
   operation command calls into the journal, so the journal cannot go
   first. Edit the citations of each part in the commit that removes it.
   Remove the MCP server with its last tool and the two goals here.
8. **Retire `setup --migrate`** and write the changelog entry that
   replaces it. This can happen at any point before the release.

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
