---
kind: todo
---
# A refused Claude stream reports neither the session nor the reply it had already read

## Summary

`decode` returns an error for a row it refuses, so the events it had established are lost. The Codex
decoder keeps the known thread in the same case.

## Details

### What

`decode` in `path@claude@src/wire.rs` builds its events only after the whole stream passes. For a refused
row it returns `Err`, and `execute` of the `agents` crate, in `path@agents@src/process.rs`, then emits
`Event::Failure` without `Event::Session` or `Event::Reply`. It still reports process exit.
 `decode` of `path@codex@src/wire.rs` pushes a failure after the events it already
has. The session id asked for still stands in the launch detail of the Claude worker.

Found by a searcher of the record search for the rule on late notices, which makes the case rarer and
does not change it.

### Why it matters

A main session that investigates the failure is not told that the provider confirmed the session, nor that a
complete result was read before the refused row. `design@claude@process-evidence` has the adapter
preserve uncertain execution.

### What would close it

A refused stream yields the session once its init is read, then the failure, as the Codex decoder does, with
a test. Whether a reply read before the refused row is reported as evidence is decided with it, under
`design@agents@worker-response`.
