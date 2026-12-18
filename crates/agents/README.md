# knowledge-architect-agents

Create a `WorkerRequest` with an opaque attempt key, shared instructions,
revision, scope, contract, time budget and a `WorkerEnvironment` holding
the lease's scratch, checkout, target and build job count. Use a new
`WorkerSession` per attempt. Pass each `Event` from `Backend::run` to
the journal and session as it arrives. Inspect the event history when
`response` returns no answer. A `WorkerResponse::Report` is ready for
verification. Other responses need judgement or follow-up. Keep the
checkout leased after `WorkerResponse::Unfinished`, an `Event::Surviving`,
a timeout or a cancellation until the activity is inspected.

For a local CLI, apply `WorkerEnvironment::apply` to the provider's
command, then pass it, `WorkerRequest::prompt()` and the decoder to
`process::execute` in `path@agents@src/process.rs`.

Use `Scripted` to exercise callers with the same observations, including
`Usage` when available. All these types live in `path@agents@src/lib.rs`.
This library is internal to knowledge-architect.

`path@agents@src/lib.rs` exports `CRATE_DIR` and `PACKAGE` for the
binary's build origin check and `component_dir` for its source walk.
