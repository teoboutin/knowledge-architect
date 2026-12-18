# knowledge-architect-codex

`Codex` in `path@codex@src/lib.rs` implements `Backend` from
`path@agents@src/lib.rs`. Supply the name or absolute path of a separately
installed Codex executable. The owner must have configured access
for the intended use through that client. No login or credential handling
is implemented here.

The adapter runs independent investigations in the CLI's
`workspace-write` sandbox. It starts in the request's scratch and can
write there and in the checkout. Project instruction loading stays
disabled. Shell commands can incur costs, so run workers on an isolated
host with a trusted checkout. Inspect the reported session and scratch
directory before retrying an interrupted invocation.

With permission to consume provider quota, run
`cargo test -p knowledge-architect-codex --lib tests::live_read -- --ignored --exact`
to check a real read, a write in the checkout and replay on a temporary fixture. Normal tests
use only local processes and sanitized events.

`path@codex@src/lib.rs` exports `CRATE_DIR` and `PACKAGE` for the
binary's build origin check and `component_dir` for its source walk.
