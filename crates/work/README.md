# knowledge-architect-work

A Work identifies a purpose across sessions, branches and linked checkouts.
A session can contribute to several purposes. Inspect candidates and select
by identity. Never infer identity from a branch alone.

## Local files

The principal checkout must ignore `/.knowledge-architect/state/` with that
exact line in its root `.gitignore`. Each project in the clone has its own
identity in `work.sqlite`. Immutable artifacts live in `artifacts/` by SHA-256.
Keep both together. The files are local, unencrypted and absent from a new clone.
Keep credentials out of requests and artifacts.

If the schema is incompatible, retain the directory and use a compatible
binary. If local state is lost, consult the Git record, session evidence
and surviving resources before starting new work. A lost operation cannot
be presumed never to have run. Record decisions and unresolved matters in
the repository while their evidence is available.

Use `Store::existing` for discovery and inspection. An absent project
returns `None` without creating files or registering a prefix. A present
project requires a protected state directory and current database schema.
Use `Store::open` to initialize, migrate or change Work.

## Interface map

`path@work@src/lib.rs` exports `CRATE_DIR` and `PACKAGE` for the
binary's build origin check and `component_dir` for its source walk.

The crate root defines `Work`, `ProjectId`, `WorkId` and `Context`, and exposes
`Store` from `path@work@src/store.rs` and `Artifact` from `path@work@src/artifact.rs`.
No consumer facade re-exports them. Adopting projects use the CLI package.

The crate root also exposes `Operation`, `OperationId`, `Action`, `Effect`,
`Attempt`, `Dispatch`, `Event`, `Observation` and `Status` from
`path@work@src/operation.rs`. Allocate an operation id, reserve a request,
then claim each action. Run only a returned dispatch. On restart inspect
the affected actions and preserve uncertainty until the backend or the
main session can reconcile them.

`Question`, `Authority` and `Answer` are defined alongside the operation types.
Inspect `Operation::questions` for unanswered requests. Pass the original
attempt and an attributed decision to `Store::resume`. Recording an answer
does not send it to a backend.

`path@work@src/evidence.rs` defines the crate root's `Record`, `Verification`,
`Resolution`, `Disposition`, `Assessment`, `Evidence`, `Obligation` and
`ObligationId`. Use `Store::record` for sourced changes and `Work::assessment`
to derive coverage and open concerns. The assessment describes recorded
evidence. Read the underlying artifacts to verify their continued availability.

Use `Store::review_artifacts` to inspect `ArtifactReview` and
`ArtifactDisposition` from `path@work@src/store/cleanup.rs`. Select an
unreferenced artifact explicitly with `Store::retain_unused` to move it
to `retained/`. Use `Store::restore_retained` to put it back. Keep the
whole state directory together during recovery. Investigate unexpected
files and interrupted moves before changing either copy. These operations
do not reclaim disk space.
