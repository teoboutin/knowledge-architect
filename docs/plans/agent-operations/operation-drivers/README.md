# Drive concurrent operations and expose them to callers `##operation-drivers`

Read the milestone `plan@plans@agent-operations` first. This slice builds on
`item@agent-operations@execution-storage`, `item@agent-operations@worker-exchanges` and
`item@agent-operations@worker-supervision`. Those slices provide the project identity, immutable
bytes, the identities of an operation and its conversations, exchanges and attempts, the
harness adapters, the intervention marker, durable claims, supervised runners, leases and
shared capacity. This slice adds purpose-specific drivers, the operations callers use and the
executable modes that run them. Review briefs and other methodology content come from the
project foundations milestone.

## Builds

1. Prototype search and review as ordinary synchronous Rust drivers in orchestration, in the
   vocabulary of each activity. Keep selection, brief construction, validation and aggregation
   as pure functions over typed inputs. Give a driver a small set of calls for external
   effects. These prepare scratch files, launch a batch, collect files, await ready events and
   deliver a question. Introduce state or action types only where they clarify a real decision.
   This slice adds no workflow language, script format, general dependency graph or child
   orchestration.
2. Express concurrency as a tree of tasks. A driver starts a group of independent
   investigations, examines each result as it becomes ready and joins only where a step needs
   results together. A branch can run steps in sequence or open a smaller group. Surface a
   question at once. It suspends only its own branch. Other branches continue, including
   branches still queued for capacity. Once supervision has reconciled a conversation's
   process, the conversation can wait for an answer with its identity and earlier exchange
   only. It holds no process, lease or capacity. The driver decides whether the available
   results are enough to proceed. An incomplete report can need intervention after every
   worker has stopped.
3. Use the driver checkpoint from local-state. A driver supplies a versioned encoding of its state
   and a typed batch of actions with the checkpoint revision it expects. Execution commits both
   conditionally in one transaction without interpreting them. Persist the frozen selection,
   assignment identities, group members, exchange identities, accepted results and the inputs
   used to publish an aggregate. Never persist open files, live processes or closures. A
   replacement coordinator reconstructs which work is ready from saved data and never replays
   the driver from its first external effect. Guard incorporation against applying a result
   twice or producing a duplicate follow-up. Check that a driver version is compatible before
   advancing it. An unknown version still permits inspecting completed attempts.
4. Run the coordinator as an ephemeral internal mode of the same executable. Wake it with
   channels or process notifications, and recheck persisted outcomes on wake and after
   interruption so that a missed notification loses nothing. Use scoped threads only for
   bounded work owned by the coordinator. When all remaining work needs outside input, the
   coordinator exits at a checkpoint. A driver can ask for fewer simultaneous workers than the
   shared limit allows.
5. Choose preparation per assignment. Within a batch, run the planned expensive builds one at a
   time, each with ordinary build parallelism in its leased checkout's persistent target
   directory. Launch each worker as soon as its own prerequisites are ready. Allow
   project-specific preparation commands and settle their configuration format with the first
   concrete use. Remove automatic job sharing from worker launches. The output of the
   standalone pool command is a separate question. Run whole-operation and per-checkout
   preparation as ordinary driver steps.
6. Use one search driver for both exploratory search and systematic examination, with the
   difference carried by the briefs. Accept ordinary text, references to documents and material
   prepared by the main session. A question with no selected corpus needs no worklist. For a
   partition, write an inventory and a searchable collection of entries into each worker's
   scratch space. Before paid dispatch, show the proposed scope, the assignment sizes and the
   worker count. Callers can bound the worker count without a confirmation round. When an
   operation calls for checked files, name each path in advance and supply a template and a
   local check command. Apply the same individual validator to the collected bytes, then combine
   a complete set in assignment order. A failed validation leaves a usable draft with its
   diagnostic and cannot request a paid launch.
7. Have the review driver take the assignments chosen by the session, using reusable or
   project-defined briefs. Resolve the subject and any comparison to concrete commits. Deliver
   the brief from the guidance of the reviewed revision. Let reviewers explore in their own
   checkout while the invoking checkout stays dirty and in use. Allow a preview of the assembled
   assignment before paid dispatch. Report execution status separately from the reviewer's
   conclusions. Completion of the operation establishes no verdict. Leave review of uncommitted
   changes for later.
8. Expose the same user operations through CLI and MCP. These operations start, wait, show,
   continue, cancel, list recent operations and inspect a running worker. Start returns an
   identity while execution continues. By default, wait returns on completion, failure or a
   need for intervention, and it can return on new partial results instead. Bound waits in the
   serial MCP server. Allow a longer background CLI wait that can notify the main agent. Ending
   a wait leaves the operation running. Cancelling workers is a separate request. Show never
   launches. It presents each reply with its execution observations, keeping a clean exit with
   no reply distinct from a reply with a failed exit, a recognized question and an ambiguous
   marker. List shows the request, target and timing of recent operations in the current
   session. In phase 3, inspect reads the transcript without holding a write lock across a wait. It
   distinguishes an unavailable transcript from one with no new events.
9. Make continuation a new exchange on an identified conversation. Prepare a fresh invocation
   from the current lease and paths. Name the revision under examination and the comparison
   base, and reassign scratch, checkout, target and obsolete paths explicitly. Serialize
   requests to one conversation. If a native handle is unavailable or ambiguous, the caller
   must explicitly choose a replacement that receives selected material with its provenance.
   The new request states that its context was reconstructed. Let the caller copy selected
   files from an earlier attempt into the new scratch space while the prior version stays
   identifiable. Resubmitting an identical brief starts a new investigation. Recovery reuses
   the existing request identity.
10. Move command dispatch and its exceptional cases behind a small library entry point in cli.
    These cases are init, history without a manifest, MCP startup, version and checkout checks
    and the internal execution modes. The embedding program supplies configuration, extensions
    and command prefix. Launch the coordinator and runners from `/proc/self/exe` with the
    embedding prefix, resolved in the process that launches its own successor. Dispatch uses
    the command of the invoking worktree, which can differ from the revision under review.
    Update the generated maintenance binary and the compiled example together.
11. Version the persisted operation format separately from the executable release. Compatible
    builds cooperate across worktrees. An incompatible invocation reports which operations
    cannot continue and preserves the available evidence. It migrates nothing automatically
    and keeps no per-operation binary copies.
12. Move the existing ground and review commands onto these drivers. Leave old Work data
    untouched and never read old obligations as queued operations. At the transition, check
    for outstanding workers and leases. The journal remains an optional sink, so an ordinary
    review finishes without it.

### Coordinating after interruption

Own coordinator startup here. Start creates a durable operation before
launching its coordinator. Continue or an explicit recovery request can
wake it later. Give each active operation one coordinator at a time,
for example through an operation-specific OS lock dropped at process exit
and never inherited by runners. Verify exclusivity before preparing scratch
or taking leases. Conditional claims still guard runner effects after loss.
If another coordinator owns the operation, deliver the input through
persisted state and wake it. Race two recovery requests in a test.

Inspection, listing and waiting cannot restart dispatch. If the coordinator
dies, a wait can return the available results and identify stalled work
requiring explicit recovery. A runner records its own result independently.
Recovering the driver can schedule already authorized queued work. It
cannot silently retry an uncertain paid attempt.

Capture caller association in phase 2 at entry to CLI and MCP. Preserve
provider identity when supplied reliably and distinguish a worker's
explicit attempt identity from inherited parent session information.
Allow manual calls with no session. Use explicit project-scoped discovery
by request, subject and time when the session is unknown. No guessed
attribution. Phase 2 exposes the attempt status and available handle.
Phase 3 adds inspection of a growing transcript. Phase 6 connects the
two driver paths tested here to the final handbook, journal and methods.
Use an explicitly supplied role in the earlier controlled trials.

## Claims

- Run a search with A, B and C at capacity two. A asks for judgement. Once A's process is
  reconciled, C takes the released place. B and C appear as they finish. Every arrival order
  produces the same aggregate in assignment order. Stop and restore the coordinator while A
  waits. B and C remain available, and answering A continues only A.
- Give a review transition a question and a completed report in either order. The report stays
  visible and the questioning worker is never relaunched. An answer produces a continuation
  request that can be examined without running it. Showing an operation after a lost response
  performs no launch.
- A reviewer returns a reproducer, and the same reviewer tests a repair at a new revision with
  the reproducer copied into fresh scratch. Both observations survive. The two drivers use
  the same small set of execution capabilities.
- Dispatch a review at A with unrelated edits, move the invoking checkout to B while the
  reviewer runs, then follow up at B in a replacement slot. Each exchange receives the
  intended revision, comparison, role text and checkout. The report against A remains, and
  other reviewers are untouched.
- Two coordinators race for the last place under the shared limit. Exactly one launches.
- An incompatible invocation cannot reset the shared worker count, reclaim a live lease or
  retry an uncertain launch.
- Run the coordinator and runner across a rebuild, and dispatch from a feature checkout whose
  binary differs from main. Run both a standalone invocation without a prefix and an embedded
  one with a project prefix.
- Integration exercise. Start three conversations and disconnect the caller. Collect a partial
  answer, continue A and interrupt C while B runs. Prepare another assignment from the results
  with a filesystem step. Reconnect and verify what can still be collected.

## Fixtures

Test driver decisions over typed inputs and constructed events, with no processes. The
controlled harness stand-in prints a session identifier, waits for a signal file, prints an
answer and exits with 0 or 7. Scripted variants emit a question marker, a malformed reply or no
reply. Use real checkouts leased from a pool in a temporary repository holding a mock project
from the testing crate. Supervised exercises need a host with a working systemd user manager.
Run small live Claude and Codex trials only after the controlled exercise passes.

## Audit subjects

Inspect the loop that stops at the first unresolved assignment in
former crates/orchestration/src/ground/drive.rs, together with former crates/orchestration/src/review/drive.rs
and former crates/orchestration/src/worker.rs. Share the individual check and set verification in
former crates/query/src/worklist/reports.rs between worker and collector. Trace the dispatch example in
`path@cli@src/lib.rs`, the use of `current_exe` in `path@cli@src/cli/workflow/server.rs`, the
capture of review sources in former crates/cli/src/cli/ground/verify.rs and the job suggestion in
`path@worktree-pool@src/take.rs`.

## Fails alone on

Controlled processes cannot show what a real harness delivers, how much an operation costs, or
whether its reports help the receiving agent. A driver can pass every typed test while a CLI or
MCP view merges a reply with its exit status. The exercises leave a user manager restart,
machine failure and interrupted storage writes untested. The default of 20 workers is the
owner's starting preference and has not been measured.

## Premises that expire

Reconsider synchronous Rust if multiplexing many live streams or concurrent transport requests
becomes a substantial part of the implementation. Review bounded MCP waits if the server stops
handling calls serially. Caller-supplied request keys, richer native notifications, caching
shared across workers and section syntax for combining results by subject all wait for a
concrete need. Choose automatic retention after measuring storage. Revisit embedding and
internal launches with `issue@knowledge-architect@distribution-without-rust-extensions`.
