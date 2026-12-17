# knowledge-architect-query

Tools over a project's record, or the changelogs of its dependencies: one entry whole and what cites it, the issues and the
tripwires one row each, the anchors and each register's home, whether an id is free, the work list of a record search
over the selection its seeds give, with the title listing its seed review reads, its left-out list and the check of its
reports, and the changelogs of the project's dependencies over a range of versions,
from the sources cargo fetched. They run no check, and this crate depends on nothing of the checks.

For audit assignments, `audit_inventory` returns the complete design-record or tripwire list
with reading locations, per `design@query@audit-inventory`.

A project that uses knowledge-architect names the package `knowledge-architect` alone, whose binary `klarch` offers these
commands, and never names this crate; their usage is `path@cli@README.md`. It is internal, not intended for use outside knowledge-architect, per
`design@knowledge-architect@this-repository-s-consumer-interface`; its API is at <https://docs.rs/knowledge-architect-query>.

## Who it serves

knowledge-architect serves one kind of project, a target project, which holds all of these, per
`goal@serves-one-kind-of-project`:

- the code it builds and ships is Rust, built by Cargo, apart from the code in another language that a platform it is built for requires;
- AI agents drive its development: its code, its documents, its entries and its reviews;
- its main branch has a linear history, with no merge commit;
- its owner has decided to use knowledge-architect;
- it takes knowledge-architect from a version knowledge-architect publishes, unless it is
  knowledge-architect's own repository.

It asks more of a target project than these conditions: among what it asks, the project is a git
repository, and its agents run under the `claude` harness. Nothing is guaranteed outside these
conditions, or where an ask is not followed.

## What a program does with it

Build a manifest with `Manifest::find` of `knowledge-architect-model`, and call a function: `show`, `issues`, `tripwires`,
`anchors`, `id`, `worklist` or `changelog`. Each prints as it works and returns its exit code. It takes the manifest as a caller's
extensions have configured it, as `cli::run` does before it calls one, per `design@query@a-function-takes-a-configured-manifest`, so a project with an extension's table is read as the
binary that registers the extension reads it only where the caller has called `extension::configure`, an item of
`knowledge-architect-check`, which this crate does not depend on. A caller that configures no extension reads such a project with
the extension's generated files in its walk, and `id` and `worklist --out` refuse its table.

Why it is shaped this way is `register@query@design`.

## Programmatic verification

`path@query@src/worklist/reports.rs` defines `SearchSnapshot`,
`CheckedSearch` and `CheckedVerdict`, re-exported by the crate root.
Bind the original assignment list, work description and shown entries
to one revision. Use `check` for repair and `verify` for a whole set of
identified reports. Use the resulting rows to account for demands.
A subject file can omit a verdict that names no subject.

Use `SearchRequest::prepare` for the preceding selection. `SearchRequest`
and `PreparedSearch` in `path@query@src/worklist.rs` are re-exported by
the crate root. Supply a configured manifest and validated subject ids.
Retain the returned work text, title listing and partition files together.
The library writes nothing on this route. Callers must still check that
the inputs remain current before relying on an earlier review.
