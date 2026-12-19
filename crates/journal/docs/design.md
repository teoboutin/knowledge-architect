# Design

## Original observations and discovery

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
