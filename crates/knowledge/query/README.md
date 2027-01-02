# knowledge-architect-query

Find explanations and their uses, search the text of a project, see what a change may affect, list issues and register locations,
check whether a name is taken or divide a register among readers.
For upgrades, follow the dependency graph into published changelogs.

This crate uses Model without depending on Check. The commands that read
the record refuse one that could not be read in full. Otherwise they return
an `Answer`, which holds what was found and the citations of the record that name nothing. Show
these too, since a list of references leaves them out. See
`design@knowledge@validity-for-exploration`.

A project that uses knowledge-architect names the package `knowledge-architect` alone, whose binary `klarch` offers these
commands, and never names this crate; their usage is `path@cli@README.md`. It is internal, not intended for use outside knowledge-architect, per
`design@knowledge-architect@this-repository-s-consumer-interface`; its API is at <https://docs.rs/knowledge-architect-query>.

## Who it serves

We focus on substantial Rust and Cargo projects, including mixed-language
projects. See `design@knowledge-architect@built-for-rust-projects-developed-by-agents` for the
conditions of the development workflow.

## What a program does with it

Locate the manifest with `Manifest::find` and supply the configuration
of the project's extensions, as the CLI does. Otherwise generated files
can enter the walk and `id` can reject an unclaimed table.
See `design@query@a-function-takes-a-configured-manifest`.

Each command is a function that returns its answer and prints nothing. The module `render`
prints an answer and chooses the exit code. The entries of a listing and
the state of each identifier are separate values. An answer of `show` is
text, with the reference and whether it named something beside it.

## Independent selection

`partitions` returns the inventory and body collection of
each group. A worker assignment can use
the same material as a starting point or request a classification for
each identifier. See `design@query@register-partitions`.
