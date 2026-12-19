# knowledge-architect-journal

A passive record of information gathered during development. An observation
can help reconstruct an investigation. It does not certify that a report
is true, that its recipient read it or that a task is complete.

The internal library opens one SQLite journal under the principal
checkout's ignored operations directory. Each project in the clone has
its own view. Linked worktrees of that project share observations.
Worker reports refer to the immutable bytes written by execution.
Preserve those files with the journal.

See [the storage design](docs/design.md) for publication and recovery.
