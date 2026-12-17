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

### Publish immutable bytes before referencing them `##immutable-artifacts`

Large material stays outside SQLite to bound the cost of rewriting a snapshot.
Write a temporary file beside the destination, sync it and publish without
overwriting a winner. Verify a duplicate and every read by length and digest.
A missing or mismatched file cannot establish evidence. An interruption can
leave an unreferenced file. Its mere age grants no authority to remove it.

The store is local and unencrypted. Keep credentials and unrelated transcript
content out. Decisions and unresolved matters that must survive this clone
belong in the repository per `principle@the-record-lives-in-the-repository`.
Local loss requires reconciling surviving effects against Git and session
evidence. Automatic replay could launch a second worker or repeat a write.
