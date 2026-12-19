# knowledge-architect-agents

Supply a `WorkerRequest` with its assignment, attempt key, target and
leased environment. Choose `Conversation::Start` for an independent context.
Use `Conversation::Continue` with the worker's confirmed binding for a
follow-up. Explicitly identify any reconstructed context and its sources
when a replacement must start from selected material.

`Backend::prepare` builds a command, input and decoder without spawning.
`Backend::exchange` drives the current local process bridge. Collect
`Event` values in one `AttemptEvents` per attempt. Inspect its events even
when `response` returns nothing. A protocol failure can follow useful text.
Use `interpret` to distinguish an ordinary answer from a request for
judgement. The caller verifies the actual report.

Use `Scripted` to exercise callers with the same observations, including
`Usage` when available. All these types live in `path@agents@src/lib.rs`.
This library is internal to knowledge-architect.

`path@agents@src/lib.rs` exports `CRATE_DIR` and `PACKAGE` for the
binary's build origin check and `component_dir` for its source walk.

For a file-producing exchange, describe the paths and local checks in
`WorkerRequest::outputs`. Use `OutputFile::prepare` before launch and
`OutputFile::collect` once the writer has stopped. Inspect the returned
draft even on a failed verdict. Use `Supplements::collect` to gather
optional evidence separately.
