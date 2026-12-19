# Design

## Identity and storage

### Work survives the context that started it `##work-identity`

Allocate opaque random identifiers for each project in the database and
each purpose. The principal checkout locates the database. The project's
checkout-relative prefix distinguishes nested projects. A rename of that
directory requires explicit reconciliation. A branch rename, rebase or
new session adds context to the same Work. A branch can support several
requests and a discussion can precede its branch. Treat matching contexts
as evidence for selection and leave ambiguous choices to the caller.

Use a separate ignored directory for state. Pool pruning and Cargo cleaning
have no authority over the local record. Refuse missing ignore coverage,
indexed state and redirected directories before writing. Reserve ASCII case
variants too so a change of host cannot hide a tracked database. A prefix
outside UTF-8 cannot identify a project by lossily decoded text. Reject it
before creating storage. Run within the
owner's trusted local filesystem. These path checks catch mistaken placement
and do not protect against a concurrent hostile replacement.

### A revision commits as one SQLite update `##revision-commit`

The stored bytes participate in the comparison. A serialization change
can invalidate a previously readable snapshot even when its meaning is
unchanged. Preserve canonical bytes or migrate them explicitly.

SQLite serializes writers from different processes. A single conditional
update compares the project, identity, revision and complete prior snapshot.
One winner advances the revision. A stale writer must inspect current state
before proposing another change. Never hold a transaction over external work.
Writing a JSON file for each operation would require implementing locking
and crash recovery across files.

The SQLite application id and schema version identify the format. Initialize
only an empty database. Migrate inside an immediate transaction so a failed
step leaves the old schema readable. Refuse unknown versions with recovery
instructions. A missing database beside a journal or artifacts needs recovery.
Opening a new empty database there could remove the journal. Reject a database
file or sidecar with multiple links because each path could then use a different
journal for the same data. Validate the stored identity, revision and canonical
encoding before accepting a snapshot. A change of snapshot encoding needs a migration because the
prior bytes participate in concurrency control. Bundle SQLite to use the
same implementation on every host.

### Discover existing Work without initializing it `##work-discovery`

Orientation can precede adoption. If the state directory is absent, leave
it absent. Check every existing path component for redirection. Where
the state directory exists, enforce the placement and recovery checks
of `design@work@work-identity` and `design@work@revision-commit` before
opening the database. Read only the current schema. A project with no
registered prefix has no candidates. Reserve registration and migration
for explicit use of the writable store.

A discovery fixture using a read-only SQLite connection still created
an artifact before the database refused the ownership insert. SQLite
accepted the immediate transaction. Check write access before entering
a transaction that can change files.

**Relies on:**

- `design@work@work-identity`
- `design@work@revision-commit`

### Publish immutable bytes before referencing them `##immutable-artifacts`

Large material stays outside SQLite to bound the cost of rewriting a snapshot.
Write a temporary file beside the destination, sync it and publish without
overwriting a winner. Verify a duplicate and every read by length and digest.
A missing or mismatched file cannot establish evidence. An interruption can
leave an unreferenced file. Its mere age grants no authority to remove it.

The store is local and unencrypted. Keep credentials and unrelated transcript
content out. Decisions and unresolved matters that must survive this clone
belong in the repository per `design@knowledge-architect@the-record-lives-in-the-repository`.
Local loss requires reconciling surviving effects against Git and session
evidence. Automatic replay could launch a second worker or repeat a write.

## Pending effects

### Commit authorization before any effect `##dispatch-intent`

A request reserves an operation with one or more immutable actions. Allocate the
operation id before submitting the request. A retry reuses it and must match
the scope and every input. An action identifies its input by content address
and states whether it reads, writes or launches a worker. Verify input bytes
again at claim under `design@work@immutable-artifacts`. Compute the transition
on a snapshot under `design@work@revision-commit`. Return the dispatch only
to the writer whose revision update commits the attempt. A database lock
cannot cover a worker launch. Even holding one until a reply would leave the
operation ambiguous if the caller died after the external effect.

| Durable observation | Permitted recovery |
| --- | --- |
| Queued | Claim the action once. |
| Intent committed, no reply | Reconcile against external evidence. A read may retry. |
| Launch identified | Follow the recorded worker. |
| No launch, confirmed by evidence | Claim a new attempt. |
| Failure with diagnostics | Preserve affected resources. A read may retry. |
| Report received | Check its contents before crediting any coverage. |
| Cancellation requested | Stop new dispatch. Keep uncertain and running effects visible until accounted for. |

A timeout or a missing reply establishes no absence. Evidence that an action
never started must come from a backend or a reconciliation decision. The
storage layer preserves the evidence and cannot decide its merits. The
process interruption fixture exits without unwinding on either side of a
simulated launch. The parent sees identical uncertainty in both databases.

**Relies on:**

- `design@work@revision-commit`
- `design@work@immutable-artifacts`

### Match each observation to a dispatch `##event-correlation`

A ticket carries project, Work, operation, action index, attempt number and
dispatch revision. Compare all fields. Another worker can advance the Work
revision while this action is running. Using that global revision as the
dispatch identity would discard valid sibling results. A retry replaces
only its action's ticket. Receive backend facts against the current Work
under the writer lock. The dispatch ticket survives unrelated updates between
claim, process start and delivery. Keep decisions and stop confirmations on
the explicit snapshot path so new judgements cannot silently cross revisions.

Within the operation, retain accepted event ids, contents and original outcomes.
A repeated delivery with the same contents returns its receipt without advancing
the revision, even if the caller lost the response and still has its original
snapshot. A different payload at an existing id conflicts. Reject a stale
snapshot for any new transition. Schema 2 adds operations. An empty list
encodes by omission so upgrading a schema 1 database preserves snapshot bytes.

Derive current status from the attempt list and receipts. A separate queued
flag could contradict an outstanding authorization. Validate stored ticket
identities, retry eligibility and the outcome of each receipt before acting.
Recheck the artifact proving nonexecution before retrying. Missing proof
requires reconciliation. This detects inconsistent data and assumes a trusted
local writer.

### A question suspends one action `##question-authority`

Keep the question text, alternatives, source and required authority on its
attempt. An observation can raise a question. Only an explicit resume supplies
an answer, naming the same question, the respondent, authority, decision and
source. A main-session judgement cannot settle an owner question. The record
retains an attribution for later review. It cannot authenticate the owner or
infer approval from silence.

Other actions can continue. A suspended action cannot report completion until
its question is answered. Resume records the answer and returns the continuation
to the caller. It launches nothing. If the worker has stopped, preserve the
question until answered and keep the worker stopped after the answer. Losing a
worker cannot decide an open design question. Schema 3 adds these events and
statuses. Operations without questions keep their schema 2 encoding.

## Evidence and concerns

### Verify a report against its inputs `##verification-coverage`

Receiving bytes establishes delivery. A verifier records the exact attempt,
report, basis for its assessment, coverage and findings. Keep the request
itself among the dependencies. Additional inputs identify both the subject
and the version examined. Callers must encode that identity into the input
when identical bytes in different subjects could change independently.

Record the reservation revision because input can change while an action
waits to be claimed. A changed request blocks its queued dispatch. Reject
verification when a declared dependency changed after reservation. A change
after verification invalidates just the affected coverage and creates an
obligation to check it again. Keep the verification and original findings.
Treating all earlier evidence as obsolete would repeat unrelated work.
Preserving all of it as current would silently credit a different input.

### Keep the history of a concern `##concern-history`

A finding, changed coverage or explicit concern gives a reason and a source.
Assign an ordinal within its Work in order of creation. Replay the records
to derive current obligations and their history. One resolution can address
several of them. Refuse the whole update if any identity or disposition
conflicts. Preserve the reason for retirement and the source of each
reopening. Deleting the earlier concern would make an agent's decision to
drop it indistinguishable from an oversight.

Questions and pending effects have their own correlation rules. Inspect those
alongside the assessment. Closing a finding cannot answer a question or
establish completion. Schema 4 adds the record list and reservation revision.
Older operations predate changes recorded in this format.

## Local cleanup

### Retain only by recorded location and current non-use `##reversible-retention`

Schema 5 records the project and location of each newly created artifact.
Finding matching bytes proves their content alone. Leave preexisting files
unclaimed, including files from older schemas. A project may use another
project's live bytes without taking ownership. A retained artifact requires
explicit restoration by its original project.

Check all project prefixes in this clone under the same writer lock used
to publish references. Match by digest because lengths can disagree about
a single path. Keep every input, event source and evidence reference,
including those for retired concerns. Validate new references under that
lock too. Otherwise a move between preparation and commit can strand them.

For an explicitly selected move, create a second name without replacing
anything, verify the bytes and keep that name before releasing the first.
Refuse filesystems without hard links. A crash can leave two names or a
name that disagrees with the database. Treat those, ambiguous spellings
and unknown ownership as questions under
`principle@protect-project-work`. Never infer disposal authority from
elapsed time. The store provides no purge operation. Keep Work intact until
durable outcomes are recorded and the owner decides on irreversible removal.

**Relies on:**

- `principle@protect-project-work`
