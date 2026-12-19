# knowledge-architect-create

Creates a knowledge-architect project, its manifest, the shared root introduction, and every document and home the check
requires, and adds a Component to one. Every refusal comes before the first write.

A project that uses knowledge-architect names the package `knowledge-architect` alone, whose binary `klarch` offers `setup`, `init` and
`new-component`, and never names this crate; their usage is `path@cli@README.md`. It is internal, not intended for use outside knowledge-architect, per
`design@knowledge-architect@this-repository-s-consumer-interface`; its API is at <https://docs.rs/knowledge-architect-create>.

## Who it serves

We focus on substantial Rust and Cargo projects, including mixed-language
projects. See `design@knowledge-architect@development-scope` for the
conditions of the development workflow.

## What a program does with it

Call `init` with `InitOptions` before a project is located, since it makes one, or `new_component` with the manifest of a located
one. Each prints as it works and returns its exit code. `Err` is a refusal, nothing written; after the first write a failure
is exit 1 with the files in place.

Why it is shaped this way is `register@create@design`.
