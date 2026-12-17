# knowledge-architect-agents

Create a `WorkerRequest` with an opaque attempt key, shared instructions,
checkout, revision, scope, contract and time budget. Use a new
`WorkerSession` per attempt. Pass each `Event` from `Backend::run` to
the journal and session as it arrives. Inspect the event history when
`response` returns no answer. A `WorkerResponse::Report` is ready for
verification. Other responses need judgement or follow-up.

For a local CLI, pass `WorkerRequest::prompt()` and the provider's
command and decoder to `process::execute` in `path@agents@src/process.rs`.

Use `Scripted` to exercise callers with the same observations, including
`Usage` when available. All these types live in `path@agents@src/lib.rs`.
This library is internal to knowledge-architect.

`path@agents@src/lib.rs` exports `CRATE_DIR` and `PACKAGE` for the
binary's build origin check and `component_dir` for its source walk.
