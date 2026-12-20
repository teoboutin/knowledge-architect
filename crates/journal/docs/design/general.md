# Design

## Original observations and discovery `group:original-observations-and-discovery`

### Preserve evidence independently of execution `##passive-observations`

A worker can finish after the caller goes away. An investigation can
still succeed when journal storage fails. Save the original reply in
execution first. The runner offers the journal a reference after the run.
A coordinator or later reader can offer it again. A gap in this secondary
record cannot justify launching another worker.

Use the scope and observation identity to distinguish reports. Two
workers can return identical answers. They share the content address
but have different origins. A retry of publication after an interruption
must identify the same observation. Keep the original operation's session
association on catch-up, even if a different session does the reading.

Store original events beside their context under a project prefix in a
clone-wide SQLite database. Record the order in which information became
available separately from when an activity occurred. An observation
recovered later cannot retroactively enter an earlier review's scope.
Keep the listing disposable so that changes to discovery do not require
editing or collecting the original evidence again.

**Relies on:**

- `design@local-state@immutable-publication`

### Distinguish availability from delivery `##review-scope`

A reviewer starting late could otherwise see another reviewer's findings
as evidence the implementer had. Take one journal position and a native
prefix at group dispatch. Check the original file identity and bytes
before interpreting that prefix. An unavailable source is a gap. Allow
explicit inspection of later evidence, including a source found later.

A shell call may run several queries. Give each invocation its own identity.
Keep the request and response distinct so that a broken pipe can coexist
with a complete answer. A successful write cannot establish what a reader
saw. Keep transport traffic and journal consultation out of this record.
The latter would recursively reproduce observations on every lookup.

The history directory holds quotations. Checking them as maintained
citations would either prevent quoting past mistakes or require editing
the evidence as references change. Leave these files in the tree listing
but outside the current and historical content walks.
