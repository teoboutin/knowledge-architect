# Supervise concurrent workers and recover their attempts `##worker-supervision`

Read the milestone `plan@plans@agent-operations` first. This slice builds on
`item@agent-operations@execution-storage` for project identity across checkouts and verified
immutable bytes, and on `item@agent-operations@worker-exchanges` for conversation requests,
prepared invocations and provider decoding. It extends the execution crate for phase 2.
That crate owns dispatch claims, attempts, supervision, capacity, leases and checkpoints.
It holds no review or search decision rules. Later drivers can rely on it without moving here.

## Builds

1. Use the execution database from local-state in the ignored state area, located through local
   state so that linked worktrees and parallel main sessions of one clone share it. Store
   operations, conversations, exchanges and attempts in separate rows. An operation advances
   its decision state and publishes newly requested actions in one conditional transaction
   against an expected checkpoint revision. The driver supplies a versioned encoding of its
   state and a typed batch of actions. The encoding stays private to persistence. Serialize
   requests to the same native conversation and let others progress independently. Keep
   transactions clear of external processes and long file operations. Leave Work data
   untouched and never read old obligations as queued operations. During transition, check
   Work for outstanding workers and leases before execution uses the same slots. Retain
   completed execution information and provide explicit maintenance only.
2. Claim each attempt conditionally before any paid launch. Record the runner and a unique
   supervision identity before spawn. A runner that loses the claim never launches. A
   committed claim without a confirmed launch is uncertain and must be reconciled before
   any retry. A stale timestamp transfers no permission. Ensure an old runner can no longer
   launch before authorizing a replacement. Recovery reuses an existing request identity,
   while a newly submitted identical brief is a separate investigation. Let callers discover
   recent operations for the current session with enough of the request, target and timing
   to tell similar investigations apart.
3. Supervise each attempt in one transient systemd user scope. Check for a working user
   manager before launching a paid worker and refuse with a diagnostic otherwise. Builds,
   ordinary tools and independent tests stay usable without it. Keep the runner outside the
   scope and keep the supervisor choice internal to execution so another can replace it.
   Take the prepared invocation from the adapter and keep provider flags and formats out of
   execution. Avoid persisting the inherited environment. A stored command grants no
   permission to run it. Prepare a fresh invocation with the current lease and paths for
   each attempt, carrying over only the provider conversation and intended subject.
4. Capture output in attempt-owned files with explicit limits, replacing the anonymous files
   and the post-exit decoding in `path@agents@src/process.rs`. Feed records to the decoder
   as they arrive and persist a confirmed session identifier early. Record truncation or
   capture failure as a visible limit on recovery. Record these observations independently.
   A correlated reply is preserved even if later execution fails. A successful harness exit
   leaves descendants possible. Established stopping permits releasing the matching lease
   once collection is safe, even after a failed exchange. Uncertain termination retains the
   lease with an explanation while other slots remain usable.
5. Run the ephemeral coordinator and the independent runners as internal modes of the same
   klarch executable. A runner owns one attempt through cleanup and records its result even
   after the caller and coordinator have gone. Use ordinary synchronous Rust. Wake the
   coordinator through channels or process notifications and check persisted outcomes on
   wake and after interruption, so a missing notification loses nothing. Use scoped threads
   only for bounded work that belongs to the calling process. When all remaining work needs
   outside input the coordinator exits at a checkpoint. Bound MCP waits and allow a longer
   background CLI wait. Ending a wait leaves the operation running. Cancelling workers is a
   separate request.
6. Default to 20 concurrent workers per clone across all klarch operations. Allow local
   configuration and a smaller limit per operation. Count active attempts, including those
   whose coordinator has exited. A conversation waiting for an answer after its process stops
   consumes no capacity. Add no task weights, load monitoring or accounting for unrelated
   sessions. Lease a pool slot per attempt and move lease acquisition and release from
   former crates/orchestration/src/worker.rs into execution. Remove automatic job sharing from
   worker launches. The output of the standalone pool command is a separate question.
7. Choose checkout preparation per assignment. Allow project-specific preparation commands
   and decide their configuration format with the first concrete use. Within a batch run the
   planned expensive builds one at a time, with ordinary build parallelism and the persistent
   target directory of each leased checkout. Launch each worker as soon as its prerequisites
   are ready. Give each attempt its own scratch location outside the disposable checkout and
   collect requested files under the attempt identity.
8. Reconcile an interrupted attempt before release or retry. Losing the runner can leave the
   exit status unknown. Offer the confirmed native session handle and the location of local
   output when known. A harness transcript can supply the answer and still cannot establish
   exit status or checkout availability. After an ambiguous interruption, prefer keeping
   useful evidence visible over making a second paid launch. After a machine restart,
   recover what remains.

## Claims

- Two coordinators in different worktrees of one clone race for the last place under the
  shared limit. Exactly one attempt launches and the other stays queued.
- Eight runners race for one ready attempt with interruptions before the claim, after the
  commit and after launch. One launch happens at most. Contenders never launch an attempt
  that is already claimed. The claimed cases are reported as needing reconciliation.
- With capacity two, A asks a question while B runs. C takes A's place once A's process and
  lease are reconciled, and outcomes arrive in the order A, C, B. Stopping and restoring the
  coordinator while A waits leaves B and C available. No path relaunches A.
- A runner killed after the session identifier appears and before the answer leaves the
  scope running with captured output. A replacement reconciles the attempt and retains the
  lease until stopping is established. It requests no second launch.
- A correlated reply followed by a failed exit keeps the reply and the failure. A clean exit
  without a reply reports no answer. A surviving descendant retains the lease.
- Reading an operation after a lost initial response performs no launch.
- Without a user manager, paid dispatch is refused before spawn, while the build and
  checks still pass.
- In a batch, A investigates while B's tests compile and C starts at once without preparation.

## Fixtures

Use a mechanical stand-in that prints a session identifier, waits for a signal file, prints
an answer and exits with 0 or 7. Lease real checkouts from a temporary pool. Exercise claim
races with separate processes against one database. Test coordinator loss, runner loss and
caller disconnect as distinct cases. Run controlled processes before any live harness trial.
Make tests that need a user manager say so when it is unavailable.

## Audit subjects

Inspect `path@agents@src/process.rs`, former crates/orchestration/src/worker.rs,
`path@worktree-pool@src/take.rs`, `design@worktree-pool@build-jobs-bound` and
former crates/work/src/store.rs. Check how the current Work store handles conditional claims,
repeated events and interrupted effects, and keep those protections in the new store.
Check every current caller of the worker lease path before moving it into execution.

## Fails alone on

Controlled processes cannot show whether a real harness received a request after a claim,
whether a provider reuses an identifier or how cancellation races with launch. Mechanical
trials did not cover a user manager restart, machine failure or interrupted storage writes.
These can each fail with every claim above passing.

## Premises that expire

Twenty workers reflects the owner's starting preference and was never measured on a
machine. Revisit it with experience. Revisit synchronous scheduling if multiplexing many
live streams or concurrent transport requests becomes substantial. Revisit the single
transient scope if rare unknown exits become common enough to justify an inner launcher
that publishes exit status. Revisit retention once storage costs are measured.
