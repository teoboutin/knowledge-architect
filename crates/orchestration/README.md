# knowledge-architect-orchestration

Internal coordination for knowledge-architect. Adopting projects use the
CLI package.

## From an assignment to an answer

Use `path@orchestration@src/investigations.rs` to prepare a group of
independent searches or reviews. Each member can return a report, ask
a question or need intervention while the others continue. Inspect
receipts and gaps separately from the answer. Follow up by conversation
and exchange position. An explicit replacement starts with new context.

The coordinator drives durable requests through execution. Checkout
preparation, the worker and collection run under supervision. The driver
can recover a saved request without launching a second copy of an
already claimed attempt. See `design@orchestration@coordinator-recovery`.

The migration reader in `path@orchestration@src/legacy.rs` reports old
launches and leases. It never schedules a request from earlier Work data.
