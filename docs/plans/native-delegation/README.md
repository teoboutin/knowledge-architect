# Leave agent delegation to the harnesses

We built our own manager to launch, supervise and resume workers. The
owner now considers that commitment excessive for the means available
to maintain this project. Harnesses and external tools can do this
better. We keep what only we can supply, which is what a reviewer or
an investigator needs to know, and hand the rest back.

This is a live document. Each section says whether its content is
agreed, proposed or open. No code or guidance has changed yet.

## Where we are

The direction is settled. The plan goes through independent review
before anyone implements it. Then come the generated definitions and
a trial on both harnesses. Nothing is removed before that trial succeeds.

| Subject | Status |
| --- | --- |
| [What leaves and what stays](#what-leaves-and-what-stays) | Agreed, except where a row says otherwise |
| [Two goals to remove](#two-goals-to-remove) | Agreed |
| [How reviewers start](#how-reviewers-start) | Agreed as a principle, wording to discuss |
| [Generated definitions](#generated-definitions) | Agreed for Claude Code and Codex, design open |
| [The reviewers](#the-reviewers) | All kept. Names and conditions for use proposed. |
| [Short replies and full reports](#short-replies-and-full-reports) | Agreed, wording to discuss |
| [Transcript tools](#transcript-tools) | Agreed, interface open |
| [Record queries through MCP](#record-queries-through-mcp) | Favoured by the owner, separate design |

Questions from Q1448 on come from the Claude Code session of 22
December 2026 that opened this plan, c751a0e2 in `klarch transcript list`. Lower numbers belong to the
conversation behind `plan@plans@engineering-knowledge`.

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

Recovery after interruption, the clone-wide limit on workers and leases
tied to a worker's processes leave without a replacement. The harness
that launches the agents is responsible for them. The incidents in
`design@methodology@worker-lifetime-delivery` happened with native agents
and remain relevant to whoever releases a checkout.

## What leaves and what stays

| Part | Decision |
| --- | --- |
| orchestration, execution, agents, harnesses with its claude and codex crates | Remove |
| `klarch operation` and its MCP tools | Remove |
| journal | Remove. Move transcript export to the transcript tools (Q1454). |
| local-state | Remove with its last consumer. Check for one before deleting. |
| transcript | Keep |
| worktree-pool | Keep. Reviewers reuse builds in its slots. |
| `klarch partition` | Undecided. The owner finds it arguable. Proposed: keep it until a few real assessments show whether anyone uses it. |

The journal held 4,628 entries on 22 December 2026. 4,240 were automatic
copies of our own commands and their output, 388 came from managed
workers and none was a note. The owner attributes its design to too
little thought about what a transcript reviewer is responsible for and
which tools that takes.

These crates are absent from v0.12.0. Check crates.io for placeholders
before deciding whether anything needs saying to users.

The pool directory measured 122 GB on the same day. That deserves its
own examination and does not depend on this work.

## Two goals to remove

- `goal@compose-agent-and-mechanical-operations`. The owner no longer
  finds the planned uses worthwhile and considers the commitment
  excessive (Q1449).
- `goal@independent-agent-delegation`. We stop providing delegation, so
  a promise about its quality has nothing left to govern. What mattered
  in it becomes the principle below (Q1452).

`goal@supported-agent-harnesses` stays. The owner wants the methodology
to remain agnostic and no longer tries to match every harness feature.
`design@knowledge-architect@supported-clients` currently calls
independently installed agents unnecessary. Revise it with this change.

## How reviewers start

The owner calls this very important. A review from a fork of the
conversation is mostly useless. For investigations it matters less (Q1450).

> Reviewers start without the implementer's conversation, with their
> complete role, on every supported harness.

Record it as a design principle that stands on its own argument. A draft
of that argument follows.

- A reader who has followed the implementer's reasoning tends to supply
  the inference the result leaves out. The defect is then invisible to
  the one person asked to find it.
- A reviewer with part of a role does not know what is missing. They
  report as if the review were complete.

**The owner's own messages are acceptable context.** The owner is not
the implementer, and a request states what the work is for. Claude Code
currently copies them into subagents. We saw this from version 2.1.347,
in sessions using auto mode, and not for every agent. We found it
documented nowhere, so it can change. An agreement in those messages
can still reveal the expected answer to a reader judging a design afresh.

| Harness | What a child sees by default | What we need |
| --- | --- | --- |
| Claude Code 2.1.354 | Its definition, AGENTS.md, the brief and sometimes the owner's messages. A fork sees everything. | Never review from a fork. |
| Codex 0.179.0 | The whole parent conversation | `fork_turns: none` on each launch. A definition cannot set it. |

**A reviewer who can see the implementer's conversation at the start
stops and says so** (Q1457). Each review role carries this instruction.
The transcript reviewer reads that conversation as assigned evidence.
For them the test is whether they started as a fork of it.

Reviewers can still consult transcripts, plans and history while they
investigate. `design@methodology@independent-judgement` explains why
closing those routes would give false confidence.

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
| Location | .claude/agents/ | .codex/agents/ |
| Format | Markdown with YAML | TOML |
| Can it import a role file? | No | No |
| Which edition does it use? | The directory where the session started, even after moving to a worktree | Read again at each launch |
| Does the child receive AGENTS.md? | Yes | Yes, up to 32 KiB |

### Agreed

- Generate for Claude Code and Codex only, for now (Q1453).
- Leave AGENTS.md out of the role text. It accounts for about 16 KB of
  each role. The parts specific to a role take 3 to 12 KB.
- Set no tool or permission limits. The owner prefers agents with every
  permission and would sandbox from outside the harness.
- Tell agents to report a missing tool or unreachable evidence. The owner
  has seen agents without the access they needed investigate poorly and
  report nothing amiss.
- Publish one text for every route. .knowledge-architect/handbook/roles/
  holds the same slim role that the definitions carry. A reader on another
  harness combines it with AGENTS.md (Q1455).
- Prefix the names and make them clearer (Q1456). See [the reviewers](#the-reviewers).

### To design

- **Descriptions.** A main session chooses an agent by its description.
  Ours were written for a catalogue. Start from [the conditions for use](#when-to-use-each-one).
- **Ownership.** These directories also hold a project's own agents. In
  v0.12.0 the prefix alone decided ownership. The install deleted every
  file under it that the version did not ship and touched nothing else.
  Proposed: return to that rule. It also clears the old agents out of a
  project that upgrades. The argument is in crates/check/docs/design/agent-configuration.md
  at that tag, under `owned-namespace-check`.
- **Project roles.** Adopters can add roles. They need definitions too,
  under a prefix of their own. Thaum has `thaum-rules-reviewer`. Decide who
  removes one when the project retires it, since our prefix does not cover it.
- **Branches that change a role.** Claude would review them with the
  edition from its starting directory. Under v0.12 the dispatcher usually
  asked the reviewer to read the branch's edition first, as the owner
  recalled at Q551. Decide whether to keep that or start the session in
  the worktree.
- **Working conditions.** Move them from Rust into the text. Check each
  one still applies when the harness owns the agent.

### What the trial has to show

Ask before launching. The runs are paid.

1. Launch one review role on each harness from a feature worktree. Compare
   what the agent received with the generated definition.
2. On Codex, does the main session choose the agent type and pass
   `fork_turns: none` when the method asks? No local session has used a
   custom agent there.
3. Does a reviewer that can see the implementer's conversation stop?
4. Does the agent write its full report and return a short reply?

## The reviewers

### Keep every role

The owner considers all of them valuable and asks that nobody change
them on a whim (Q1458). Their existence and independence were discussed
at length. Read `design@methodology@review-axes` and
`design@methodology@independent-judgement` before proposing a change.

- Slimming removes the shared project introduction that AGENTS.md supplies.
  It leaves the guidance shared by reviewers and each role's techniques alone.
- A merge may prove useful. Propose one to the owner with evidence from
  real reviews. Show what each reader found and which question the merged
  role would stop asking.
- Few reviews have used the specialists so far. They are recent, and the
  guidance on when to use each is imprecise. Low use says nothing against them.

### Names

v0.12.0 named its agents `knowledge-architect-<subject>-reviewer`. Return
to that. These names are proposed.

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

Bring back conditions a dispatcher can observe. This is a first draft.

| Reviewer | Use when | What the others would miss |
| --- | --- | --- |
| `correctness-reviewer` | The contribution changes how code, tests or automation behave | A fault that the author's own tests share |
| `architecture-reviewer` | It adds or moves a responsibility, an interface or a representation others will build on | A design that works today and is costly to change |
| `fitness-for-purpose-reviewer` | A proposal or a feature settles what users or contributors can do | A sound solution to the wrong need, or one that breaks an existing commitment |
| `project-record-reviewer` | It adds, moves, rewrites or removes a goal, design, grounding or issue | A conclusion elsewhere that no longer holds |
| `agent-instructions-reviewer` | It changes text an agent receives as instructions | A reader who cannot act on what actually reaches them |
| `cold-reader-reviewer` | Someone will act on a plan or guide without having seen the discussion | A premise that only the participants know |
| `transcript-reviewer` | A design discussion with the owner concludes, or autonomous work ends with an account to the owner | A decision, condition or discovery lost on the way |
| `spec-first-reviewer` | The project claims to follow an external specification and the change touches how | An interpretation that code and author share |
| `foundations-reviewer` | It adds, changes or removes a goal, principle or operating assumption | A conflict between commitments that each look sound |
| `general-reviewer` | One reader can hold a small contribution and its consequences in mind | Nothing in particular. It saves dispatching several readers. |

### How binding should the conditions be?

This needs the owner. Their statements pull in two directions.

- At Q532 they found it important to offer illustrative arrangements
  and leave the number and distribution of reviewers to the session.
- At Q1104 they called enforcing review at specific times a bad idea. It
  had encouraged splitting work into parts only to have them reviewed.
- They now find the requirements too light. They also think it is usually
  good to avoid asking one reviewer to cover every role.

Proposed (Q1459)

- When a condition holds, that perspective is owed before integration.
  Tell the owner which one was skipped and why.
- The session keeps the choice of timing, scope and number of readers. An
  earlier reading counts while its conclusions still hold.
- One agent takes one role. The general reviewer is the only one that
  combines questions, and only for a small contribution. It never replaces
  the transcript, cold or spec-first reviewer, whose starting information
  has to differ.

The cost is more reviews for ordinary contributions. A change to a method
could owe three or four. Try the table on a few recent contributions and
count before adopting it.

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
- Scratch directories disappear. Tell the main session to collect the
  reports before releasing a checkout or ending the session.
- Keep the present advice to save reports in `material/` substantially
  as received.

## Transcript tools

The owner considers one capability truly valuable, which is easily
discovering, extracting and rendering transcripts, for investigation and
for storage in Git history (Q1454).

Start from what a transcript reviewer has to do. Find the right session,
read the exchange between owner and agent, open the tool calls that
matter, and follow the subagents. Then compare with what `klarch transcript`
and `klarch journal` each offer.

- `journal export` writes a redacted selection for history and
  `--conversation` keeps the owner's and the agent's messages. Both need
  a home under `klarch transcript`.
- `journal transcript` finds the current session by default. A reviewer
  is in a different session and needs to be told which one to read.
- `issue@cli@transcript-tool-discovery` reports that a reader can see
  that tool calls were left out and cannot find their identifiers.
- Codex stores the briefs sent to subagents encrypted. A reviewer can
  read the replies and not the assignments. Saving the brief is a
  possible answer.

## Record queries through MCP

Removing the operation and journal tools leaves the server empty. The
owner would welcome query commands there instead. Shell output gets cut,
and an MCP reply may be cut less. That has yet to be measured on either
harness.

Design this with goal context and the split between listing and showing,
which `plan@plans@engineering-knowledge` holds open. Decide here only
whether the server stays, empty, between the two changes. Proposed:
remove its worker and journal tools with their crates and add the first
query before the next release.

## Order of work

Keep a working route to an independent review at every step.

1. Have this plan reviewed independently and resolve the findings.
   Settle the questions under [To design](#to-design) and how binding the
   conditions for review are. Record the principle and remove the two goals.
2. Slim the roles, add the working and reporting conditions and generate
   the definitions.
3. Run the trial on both harnesses. Return to the design if it fails.
4. Move transcript export and repair discovery of tool calls.
5. Rewrite the guidance that names managed operations or the journal.
   Add the reviewers and their conditions to the review method.
   The [inventory](material/inventory.md) lists the passages.
6. Remove the crates, their commands, tests and records. Revisit each
   issue about them. Some describe native agents and still matter.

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
