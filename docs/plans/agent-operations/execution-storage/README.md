# Local state and execution persistence `##execution-storage`

Read the milestone `plan@plans@agent-operations` first. This slice relies on the revised
goals, principles and lighter methods from `plan@plans@project-foundations` (phases 0a to 1).
It needs nothing from the transcript, journal or handbook work. Execution, runner supervision and
the review and search drivers later in this milestone build on its storage. Work stays in place
and keeps working until its callers move in phase 6.

## Builds

1. Create a local-state crate that finds a project inside the shared clone and publishes and
   verifies immutable bytes. Move the location checks from former crates/work/src/store.rs into it while
   the Work tests still exercise them. These checks cover the anchored ignore rule for
   .knowledge-architect/state/, no indexed state, no redirected path component, no hard-linked
   database file or sidecar, and recovery when a database is missing beside surviving files. Do
   the same for the publication protocol in former crates/work/src/artifact.rs. That protocol writes a
   temporary file beside the target, syncs it, publishes without overwriting and verifies length
   and digest on every read. Give the new artifacts their own location, separate from Work's
   `artifacts` and `retained` directories. An older executable that inspects unreferenced Work
   files cannot know about new references, so it must never see them. Inspection creates no
   directories, database or project registration. Two projects in one repository keep distinct
   identities across all worktrees. Opening local state never writes to `work.sqlite`.
2. Create an execution crate with its own SQLite database in the same ignored state area. It
   gets its own application id and schema version and follows the same format rules. Initialize
   only an empty database. Migrate inside an immediate transaction. Refuse unknown versions with
   recovery instructions. Store each kind of information in its own rows so that independently
   changing records never share a snapshot. The Work store keeps a whole Work as one JSON snapshot,
   so one worker's update makes another worker's copy stale.
   - An operation holds the driver's decision state. Commit that state together with any newly
     requested actions.
   - A conversation binds an opaque native handle, its harness and any location needed to resume
     or inspect it. Keep a requested handle separate from one the harness confirmed. Requests to
     the same conversation run one at a time. Other conversations proceed independently.
   - An exchange is identified by its position in a conversation. It links the immutable request
     and subject revision, the comparison base when there is one, and evidence references. It
     keeps every later attempt.
   - An attempt records a conditional dispatch claim with the runner and its intended supervision
     scope. Attach the observed session, output references, termination and lease facts to it.
3. Add the driver checkpoint. A driver supplies a versioned encoding of its state, a typed batch
   of actions and the checkpoint revision it expects. Execution commits the batch and the new
   checkpoint in one conditional transaction, or it rejects both. The encoding stays private to
   persistence, and execution never reads a review subject. Before a new coordinator advances a
   saved driver, check that its version is compatible. A completed attempt stays inspectable when
   the driver version is unknown.
4. Make claims conditional. A runner whose claim fails must never launch. A committed claim gives
   permission to try the action. It cannot show that the harness received anything. A claim
   interrupted after commit may already have launched, so it requires reconciliation before any
   retry. A stale timestamp cannot pass permission from a delayed runner to another one. Before
   authorizing a replacement, record evidence that the old runner can no longer launch. When
   recovery is ambiguous, avoid a second paid launch even if progress stops.
5. Record results without the coordinator. A runner first saves its correlated answer to execution
   under a stable observation identity. Separate attempt-owned files hold large output, and the
   rows reference those files. Report a missing or truncated capture as a visible limit on
   recovery. Incorporating a result into an operation is idempotent. Applying it twice or creating
   a duplicate follow-up must be impossible. No transaction stays open across an external process
   or a long file operation.
6. Add request discovery. Recovery reuses an existing request identity. A newly submitted identical
   brief starts a separate investigation. Let callers list recent operations for their current
   session. Show enough of the request, target and timing to tell similar investigations apart.
   Lookup never launches a worker. Caller-supplied request keys are left for a later integration
   that needs them.
7. Keep execution and Work separate. Never read old obligations as queued operations. Before the
   new execution path takes a lease, report outstanding Work workers and leases. Keep all completed
   execution data. Explicit maintenance can come later. Reclaim no shared bytes until both owners
   and any in-progress publication are accounted for.

## Claims

- A conditional claim race between processes launches at most once. A runner interrupted after its
  claim commits leaves an action that every contender reads as claimed and needing reconciliation.
  The database alone cannot tell whether that interrupted runner launched. Only recorded external
  evidence can authorize another attempt.
- A checkpoint that expects a stale revision commits neither its state nor its actions. A driver
  with an unknown version cannot advance. Its completed attempts and their outputs stay readable.
- One attempt can record a correlated reply and an unsuccessful exit, with a lease that is still
  held. Another can record a clean exit with no reply. Both read back as separate facts. A clean
  exit establishes no answer. The lease stays held until supervision records that releasing it is
  safe.
- A collection repeated under one observation identity leaves a single result. Two independent
  identical answers stay two results. A result recorded after the coordinator exits is visible to a
  later coordinator, which incorporates it exactly once.
- Inspecting a clone without local state leaves it unchanged. Two nested projects keep distinct
  identities from every worktree. Redirected, indexed or hard-linked state is refused before any
  write.
- Work's existing store, cleanup and effects tests pass without change. New artifacts never appear
  in Work's artifact review.

## Fixtures

Run a contender race of eight processes over a single ready claim. Stand in for a launch by
appending to a file outside the transaction. Interrupt the first process before the claim
commits, after it commits but before the append, and after the append but before completion is
recorded. Expect one, zero and one lines after contention. Reuse the pattern from
former crates/work/src/store/tests/effects.rs, where a test process exits without unwinding and the parent
inspects what remains. Use a temporary repository with two projects and linked worktrees for
identity and inspection. Use controlled processes rather than harnesses. Live dispatch belongs to
the runner slices.

## Audit subjects

Carry the surviving reasons from former work decision `work-identity`, former work decision `revision-commit`,
former work decision `work-discovery` and former work decision `immutable-artifacts` into the new components. These
include the trusted local filesystem assumption, case variants of the state path, the refusal of
non-UTF-8 prefixes and the discovery failure where an artifact was written before SQLite refused
the transaction. Recheck former work decision `dispatch-intent` and former work decision `event-correlation` for
rules that move to attempts and observation identities. Also recheck them for rules that only
applied because the snapshot was shared. Check former work decision `reversible-retention` against shared
bytes with two owners. Leave its purge rule unchanged. Apply `principle@protect-project-work`
to ambiguous claims and ownership, and keep `design@knowledge-architect@the-record-lives-in-the-repository` for
anything that must outlive this clone.

## Fails alone on

The storage can pass every controlled race and still allow a duplicate launch if a runner starts
work before its claim commits or retries after a timeout. Actual harness dispatch, cancellation
racing a launch, reconciliation of a delayed runner and duplicate initial requests remain untested
here. A checkpoint that commits correctly protects nothing if a driver keeps decisions in memory
outside its encoded state. Request discovery helps only if the caller's session identity reaches
execution. A Work cleanup run from an older binary can still affect any bytes placed under its
directories.

## Premises that expire

The claim trial used local SQLite with a file effect on Linux. Recheck it when supervision,
cancellation or another host is introduced. Retention rules wait for measured storage costs. Work's
location checks and artifacts remain duplicated until its callers move and Work retires in phase 6.
At that point, decide where its project identities and surviving design reasons go. Caller request
keys and automatic maintenance stay open until a real integration needs them.
