# knowledge-architect-query

Tools over a project's record, or the changelogs of its dependencies: one entry whole and what cites it, the issues and the
tripwires one row each, the anchors and each register's home, whether an id is free, balanced partitions of a register, and the changelogs of the project's dependencies over a range of versions,
from the sources cargo fetched. They run no check, and this crate depends on nothing of the checks.

For audit assignments, `audit_inventory` returns the complete design-record or tripwire list
with reading locations, per `design@query@audit-inventory`.

A project that uses knowledge-architect names the package `knowledge-architect` alone, whose binary `klarch` offers these
commands, and never names this crate; their usage is `path@cli@README.md`. It is internal, not intended for use outside knowledge-architect, per
`design@knowledge-architect@this-repository-s-consumer-interface`; its API is at <https://docs.rs/knowledge-architect-query>.

## Who it serves

We focus on substantial Rust and Cargo projects, including mixed-language
projects. See `design@knowledge-architect@development-scope` for the
conditions of the development workflow.

## What a program does with it

Build a manifest with `Manifest::find` of `knowledge-architect-model`, and call a function: `show`, `issues`, `tripwires`,
`anchors`, `id`, `partition` or `changelog`. Each prints as it works and returns its exit code. It takes the manifest as a caller's
extensions have configured it, as `cli::run` does before it calls one, per `design@query@a-function-takes-a-configured-manifest`, so a project with an extension's table is read as the
binary that registers the extension reads it only where the caller has called `extension::configure`, an item of
`knowledge-architect-check`, which this crate does not depend on. A caller that configures no extension reads such a project with
the extension's generated files in its walk, and `id` refuses its table.

Why it is shaped this way is `register@query@design`.

## Independent selection

`partitions` returns the inventory, identifiers and body collection of
each group. The CLI can show them directly. A worker assignment can use
the same material as a starting point or request a classification for
each identifier. See `design@query@register-partitions`.
