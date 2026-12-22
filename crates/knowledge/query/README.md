# knowledge-architect-query

Find explanations and their uses, list issues and register locations,
check whether a name is taken or divide a register among readers.
For upgrades, follow the dependency graph into published changelogs.

This crate uses Model without depending on Check. Commands currently
differ in what they reject. Run `klarch check` before relying on an
absence. See `design@knowledge@validity-for-exploration`.

A project that uses knowledge-architect names the package `knowledge-architect` alone, whose binary `klarch` offers these
commands, and never names this crate; their usage is `path@cli@README.md`. It is internal, not intended for use outside knowledge-architect, per
`design@knowledge-architect@this-repository-s-consumer-interface`; its API is at <https://docs.rs/knowledge-architect-query>.

## Who it serves

We focus on substantial Rust and Cargo projects, including mixed-language
projects. See `design@knowledge-architect@development-scope` for the
conditions of the development workflow.

## What a program does with it

Locate the manifest with `Manifest::find` and supply the configuration
of the project's extensions, as the CLI does. Otherwise generated files
can enter the walk and `id` can reject an unclaimed table.
See `design@query@a-function-takes-a-configured-manifest`.

The command functions `show`, `issues`, `tripwires`, `anchors`, `id`
and `changelog` produce output. For a selection the caller can use
directly, see below. The separate `audit_inventory` function has no
production caller here. See `design@query@audit-inventory`.

## Independent selection

`partitions` returns the inventory, identifiers and body collection of
each group. The CLI can show them directly. A worker assignment can use
the same material as a starting point or request a classification for
each identifier. See `design@query@register-partitions`.
