# Execute the shared methodology through project tools

## Status and audience

This document guides the main session, implementers and reviewers through one refactor.
Read the [decisions](deliberation.md) before reopening a choice. The [first discussion](transcripts/1.txt)
opens “hey, this is a project I develop to provide methodologies and documentation framework for developing Rust projects with heavy agentic assistance.”
The same session reopened the design at “well while I was out of quota and you had to wait, I got a few more ideas that might completely reverse our design.”
The [continuation](transcripts/2.txt) uses L92 onward. The second discussion prevails over
the first wherever it replaces the proposed delivery mechanism.

The design homes prevail outside the reversals and rewrites listed here and in the slice
specs. Names below are defined here or exist in the tree. For a pending owner ruling follow
`skill@knowledge-architect-plan-execution@working-a-slice`. For removal follow
`skill@knowledge-architect-plan-execution@plan-document-leaves` with the timing below.
These references identify the workflow in force when planning. Preserve a readable baseline
until the last session has finished using it.

## How the work is done

Read `skill@knowledge-architect-plan-execution@working-a-slice` whole before each slice.
Merge the plan separately. L135–138 authorize this experiment for implementation only.

1. Use one long-lived feature branch and one integration PR. A slice is a checkpoint.
   Start each session by reading the current slice, the last checkpoint and outstanding
   questions. Map the next change to its affected decisions, premises and code. Run a focused
   investigation where an assumption changed, a conflict surfaced or the plan leaves a gap.
   Reuse applicable evidence. The usual full design audit before every slice is waived.
   For a focused investigation with no new search, put the question, checked sources,
   answer and affected claims in the slice and name them at checkpoint. Omit the fit
   and search files in that case. When running a design audit, keep both artifacts as
   usual. A focused check cannot settle a new owner choice.
2. Keep commits reviewable by subject. Write the reasoning while it is available. For every
   deliberate inconsistency name the two sides, the risk, the next check and the slice
   responsible for reconciling them. Carry this list in the checkpoint commit message until
   the new Work facilities can help. Do not rely on local state as the sole handoff.
3. At each checkpoint report claims, tests, mutations, criteria, omissions and remaining
   inconsistencies. Run affected gates. Obtain independent code and record review at least
   at the first working search, mixed execution, workflow replacement and cutover. Review
   high-risk boundaries earlier, particularly storage and cleanup. Run transcript review at
   those checkpoints and before losing access to any participating session. Preserve session
   starts, reviewer scopes and outcomes. Keep reviewers independent and one blind.
4. Defer whole-record coherence and full end-to-end review while a named later slice owns
   the gap. Keep specs live until integration. Record what earlier review missed, what repeated,
   what work was discarded or saved and what another session could recover. Compare those
   observations with the usual per-PR process in the closing retrospective. This trial settles
   no rule for other projects.
5. Aim for a passing commit range. Consolidate coupled changes before final review. If the
   rewrite would consume disproportionate effort, show the failing range and cost to the
   owner and settle a branch-specific exception before changing gates. Current CI still runs
   the range check. Finish all applicable reviews, verification, transcript accounting and
   harvest on the integration branch. Close every temporary inconsistency or reopen the
   relevant design. Keep the final branch reviewable by a human.

## Names

**Work** is a purpose to which sessions, evidence and operations contribute. An **operation**
is a program-managed activity such as a grounding search. A **worker** is an independent
agent started by an execution backend. The **main session** is the owner's ordinary interactive
agent. **MCP** is the Model Context Protocol. **Delivery** is the bounded material offered to a
recipient. **Baseline** means the last working checkout of this plan before implementation.
Use the command the project declares, here `cargo klarch`. The interface names below omit it.

## What the work is

Today `path@agent-skills@content/` supplies the primer, skills, agent definitions and Claude
workflows. In `path@check@src/agents.rs`, shipped and install_into render and install the
bundle. The check function in `path@check@src/check/agents.rs` compares installed files.
SectionHome::of in `path@model@src/entity.rs` recognizes the root instructions by path.
Follow run in `path@cli@src/cli/mod.rs`, write in `path@query@src/worklist/write.rs`,
verify in `path@query@src/worklist/judge.rs` and Corpus in `path@transcript@src/reader.rs`
for dispatch, partition, verification and Claude evidence. The main agent carries
control flow, file transport and much of the recovery by following prose.

Move repeatable coordination into typed Rust operations. Leave investigation, choice,
interpretation and conversation with agents. Support Claude Code and Codex independently and
in combination. Pi informed the investigation and remains outside the supported set. Preserve
ordinary shell use, including outside active Work. No proprietary UI, general extension
platform, authorization engine or always-running service is required.

## What is already decided

`goal@supported-agent-harnesses`, `goal@the-owner-decides`, `goal@agents-get-a-complete-workflow`,
`goal@only-needed-instructions` and `goal@the-workflow-improves-through-real-use` govern.
Keep `design@agent-skills@main-session-model`, `design@agent-skills@routine-tool-permissions`
and `design@agent-skills@at-least-one-independent-verification`. The owner chooses each new
supported harness. Read the [original search](search/discussion-1.txt) for the initial
alternatives and the [second search](search/discussion-2.txt) for the revised scope. A prior
verdict on installing native files supplies history only.

Start with the baseline inventory at the end of the deliberation.
The inventory records files to inspect, including matches that may need no change.
Before replacing any head, use its inbound list and a wording search over documentation,
comments, README files, authored text, tests and issues. Assign every dependent statement to
the same repair or to a named cutover change. Regenerate installed copies while still active.
In particular the delivery, audit and search heads under `register@agent-skills@design`,
`path@model@src/entity.rs`, `path@check@src/commands/history/tree.rs` and project setup
must agree at integration. Slice specs assign the corresponding contracts.

## Criteria

### One project can change main harness without changing its methodology `##portable-work`

Required by the supported harness goal. Exercise each main harness with its own supported
workers and a mixed configuration, including CLI-only delivery.

### The program preserves evidence without choosing for the owner `##judgement-contract`

Required by owner authority and transcript review. A suspended question, unresolved finding
or missing result survives interruption with its source and uncertainty intact.

### A new session can recover the work `##recoverable-contract`

Owner direction at L135–152. A session with no inherited conversation can locate outstanding
work and its evidence. Durable knowledge remains in Git after cleanup.

## New names, in one place

Provisional implementation names below identify ownership. Refine spellings at the first
use and update callers together. Convert each planned path as its file appears.

```text
`planned@knowledge-architect@crates/knowledge/src/lib.rs`         ProjectBuilder, ProjectKnowledge, RecordId
`planned@knowledge-architect@crates/methodology/src/lib.rs`       Activity, Role, GuidanceRequest, Delivery, DeliveryBudget
`planned@knowledge-architect@crates/work/src/lib.rs`              WorkId, OperationId, Obligation, Evidence, Resolution
`planned@knowledge-architect@crates/work/src/store.rs`            SQLite state and artifact references
`planned@knowledge-architect@crates/agents/src/lib.rs`            WorkerRequest, WorkerSession, WorkerResponse, Backend
`planned@knowledge-architect@crates/orchestration/src/lib.rs`     Action, Event, Transition, Operation
`planned@knowledge-architect@crates/orchestration/src/ground.rs`  SearchState, SearchEvent
`planned@knowledge-architect@crates/orchestration/src/review.rs`  ReviewScope, ReviewResult
`planned@knowledge-architect@crates/exploration/src/lib.rs`       KnowledgeSelection
`planned@knowledge-architect@crates/harnesses/claude/src/lib.rs`    Claude adapter
`planned@knowledge-architect@crates/harnesses/codex/src/lib.rs`     Codex adapter
`path@transcript@src/lib.rs`        common evidence queries, existing crate
`path@cli@src/cli/mod.rs`           orient, inspect, guidance, explore, ground, resume, review,
                            audit, verify, record, resolve, mcp
`planned@knowledge-architect@crates/mcp/src/lib.rs`               MCP request conversion and response rendering
```

## Decided design

### Ordinary sessions choose activities

The main agent chooses its next move and talks to the owner in chat. CLI and MCP call the
same typed operations. Let the server return ordinary questions or blockages and terminate
the call. The main agent can investigate, seek a ruling or resume through either interface.
Deep customization would tie remote interaction and session management to one harness.
Use the main harness's own facilities. Keep the ability to compose operations programmatically.

### Work remembers what remains open

Create lightweight Work implicitly for substantive work. Allow a direct query without one.
Keep facts, agent conclusions and owner rulings distinct. Derive outstanding requirements from
evidence where possible and accept explicit concerns. Several findings can share a repair.
An obsolete concern can be retired with its reason. A fixed sequence of phases would force
routing instructions for every return from review to design. Only individual operations have
specified transitions. Guidance can be requested directly or selected from observed context.

### Port existing assurances by activity

Preserve the methodological floor first. Develop methodology beside agent-skills and judge
what survives at each port. A single pinned executable keeps target-specific registration
available. Send brief instructions when applicable, allow explicit retrieval and deliver
project additions in the same response. Replace shared methodology citations with local
reasons, checked project records or ordinary activity names. The project pin selects behaviour.
A catalogue could preserve spelling while the cited rationale changes beneath a decision.

### Constrain automation to what it can establish

Choose a candidate scope mechanically. Keep independent outward investigation for what the
selection missed, and inward review for application of delivered knowledge. Keep decisions
and evidence accessible when a tool fails. A successful call proves neither receipt of every
word nor correct application. An agent's account of an owner ruling remains open to comparison
with the actual conversation. Never promote a default to owner intent by recording it.

### Dependency direction and the first usable path

Start with the knowledge needed for the search. Keep project reading and reference
resolution independent of methodology. Exploration consumes knowledge. Methodology can use
selected knowledge and role information without knowing which process or protocol delivers
it. Work retains domain-neutral identities and evidence. Orchestration composes these and
requests effects through the common worker contracts. The harness adapters implement
execution and transcript access independently. An interactive transcript can exist without
a worker. Compose configured adapters in the application. Neither the checker nor common
operations must link both provider implementations just to read a project.

Orient identifies the project and possible Work. Inspect shows what is known and missing.
Guidance and exploration answer direct questions. Ground, review and audit can suspend.
Resume supplies a matching answer or new evidence. Verify records checks against a scope.
Record and resolve attach evidence and dispositions without granting authority. These are
capability names. Stabilize the actual arguments and schemas at the interface checkpoint.
A narrow command can serve several activities. Avoid a command for every former skill.

## Mapping tables

| Existing responsibility | Destination | What remains for judgement |
| --- | --- | --- |
| Setup, Component creation, agent configuration | Adoption and guidance | Scope and local additions |
| Design, goal setting, decision recording, issue tracking | Guidance, exploration and grounding | Authority, merits, knowledge worth keeping |
| Bounded work, planning, plan execution | Work and activity guidance | Scale, ordering and changes of direction |
| Development | Guidance and verification | Implementation, claims and discriminating tests |
| Review and project audit | Independent operations | Findings, evidence and dispositions |
| Retrospective and intake | Evidence, guidance and grounding | What real experience warrants changing |

## Losing alternatives

The first discussion's shared skill tree, native subagent renderers, symlinks, generated root
concatenation and installed primer all lose to direct capability delivery. A custom interactive
harness would duplicate the owner's preferred interaction facilities. MCP-only delivery would
exclude shell-only access. Automatic acknowledgement of every lightweight verdict would charge
the agent for hundreds of bookkeeping actions. Keeping every old design head would preserve
the cost of defending obsolete file layouts.

## Readings

Treat the protocol observations in the continuation as versioned probes. Recheck supported
MCP versions, worker interfaces, authentication conditions, transcript schemas and output
limits against installed versions and official documentation before relying on them. The probes
establish neither permission to route subscription credentials through other products nor a
guarantee of shared prompt caches. Use supported provider execution paths. Expose unavailable
execution explicitly and retain independent local operations.

## Premortem

| Cause | Where judged |
| --- | --- |
| A process dies after launch but before acknowledgement | State and worker claims on uncertain effects |
| A resumed tool reads another checkout or a stale build | Interface and adoption claims |
| Filtering a large result hides a question or omission | Delivery claims and portability criterion |
| A worker is mistaken for the owner | Transcript fixtures and judgement criterion |
| A new workflow silently loses a duty | Port inventory and integration replay |
| The new checker rejects earlier trees | Adoption range rehearsal before migration |
| The old instructions disappear before the new ones can run | Baseline recovery drill at integration |
| Temporary decisions vanish across sessions | Checkpoint handoff and recoverable criterion |

## Acceptance criteria

### A supported session cannot reach the shared operations `##access-fails`

For `thread@executable-methodology@delivery-contract`, judge in integration. Reopen the ordinary-harness
choice if a supported main session with working project tools cannot discover and complete a
required activity by any supported path after an adapter defect is ruled out.

### A resumed operation cannot establish its subject `##identity-fails`

For `thread@executable-methodology@state-contract`, judge in mixed execution. Reopen shared storage
if two concurrent sessions with valid distinct scopes cannot be distinguished even from the
available checkout, operation, worker and evidence identities.

### Removing instruction entities loses a necessary project guarantee `##reference-loss`

For `thread@executable-methodology@references-contract`, judge at adoption. Reopen removal if a real
consumer contract depends on a specific instruction and neither a local decision nor a
documented capability can carry the needed guarantee. Count migration work separately.

## Implementation sequence

1. [Construct and select project knowledge](project-knowledge/README.md) — A worker would see the wrong entry for a valid identity.
2. [Share working files outside Git metadata](shared-pool/README.md) — The same lease has two identities across checkouts, or an ordinary scratch write still requires writing through the principal checkout's protected Git directory.
3. [Persist Work and pending effects](work-state/README.md) — A resumed operation silently duplicates an effect or loses an open obligation.
4. [Run an independent worker](worker-backend/README.md) — A missing worker result looks like an independent verification.
5. [Assemble bounded guidance and project additions](dynamic-guidance/README.md) — The delivered brief omits an applicable requirement without signalling it.
6. [Run one real search from the CLI](grounding-search/README.md) — A verified-looking search can hide a missing report or unresolved demand.
7. [Keep Claude behaviour while separating transcript evidence](transcript-evidence/README.md) — A Claude-only result changes with the adapter but no second backend present, or a displayed message loses its source coordinate.
8. [Read Codex sessions alongside Claude sessions](codex-history/README.md) — A known Codex owner message cannot be recovered exactly or a mixed query silently selects a different session with the same prefix.
9. [Exercise both worker backends](mixed-execution/README.md) — The result of one harness can satisfy another worker’s outstanding request.
10. [Serve the same operations through CLI and MCP](public-interfaces/README.md) — Changing transport alters a decision or continues against a different project.
11. [Orchestrate reviews and audits](independent-verification/README.md) — A complete report set can certify the wrong scope.
12. [Replace the installed methodology by activity](workflow-port/README.md) — A necessary duty disappears when its installed trigger disappears.
13. [Migrate setup, references and checking](project-adoption/README.md) — Adoption damages authored work or changes the meaning of an old reference.
14. [Use the replacement and close the experiment](final-integration/README.md) — The replacement depends on the very suite it retires.

## Order rationale

Establish project identity before resolving shared resources from a linked checkout.

Shared location and lease discovery must be reliable before recording operation ownership.

A real worker can incur cost before replying, so exercise it under the pending-action contract.

Concrete worker inputs expose which responsibilities the first guidance needs to cover.

Grounding can now deliver a scoped brief and account for incomplete replies.

A working search supplies real delegation, interruption and repair events for the Claude
evidence model.

The second reader tests whether the common evidence model retained provider distinctions.

Codex session identities now let the execution adapter correlate a worker with its evidence.

Two different adapters reveal which outcomes can safely cross both public interfaces.

Both interfaces need a shared suspension protocol before reviews can return questions.

The remaining activities can now rely on working grounding, review and audit operations.

Replace installed files only after every responsibility has an available destination.

Once this checkout can migrate, use the result to verify itself before retiring the baseline.

## Defaults awaiting the owner

None. Technical proposals left to implementation are identified as such. A provider restriction,
new support commitment, goal change or relaxation of the final range gate goes back to the owner.

## Harvest

The slice harvests supply the permanent record. At integration record the supported set,
dependency boundaries and single executable in `register@knowledge-architect@design`. Record
the trial's observations in a retrospective before deleting temporary material. Keep durable
outcomes independent of these temporary thread and criterion identifiers. Reconcile all
inbound references, including the references to this milestone, before its removal.

## Later consequences

Leave semantic citation expansion, reuse of applicability judgements, automatic compaction
recovery and redefinition of review axes for separate work. The workflow refactor can collect
examples for those decisions. The code design method and the cost of checking old trees have
their own open questions. Do not expand the public Rust extension surface to ship a methodology
platform. A project can continue to use its existing checker extensions.
