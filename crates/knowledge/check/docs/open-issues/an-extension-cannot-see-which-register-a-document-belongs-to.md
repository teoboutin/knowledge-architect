---
kind: opportunity
---
# An extension cannot see which register, anchor or entry a document belongs to

The public API, under `design@check@the-facade-publishes-what-a-consumer-needs`, gives an extension the documents and what the scanner saw in them. It does not say which component or location owns a document,
whether it is an entry of a register or a design home, which entries exist, or what a citation resolves to. An extension that needs this has to
recognise paths, and is wrong wherever the manifest places a register elsewhere.

A fresh agent wrote an extension from the published documentation of 0.2.0 alone. It compiled at the first attempt, with tests like these.

```rust
fn is_issue_entry(doc: &Document) -> bool {
    // ... true when the path holds the two segments docs and open-issues in a row
}
fn is_design_home(doc: &Document) -> bool {
    // ... true for docs/design.md, or a file under docs/design/ other than its README
}
```

They miss the issues of a location, which sit directly under its path, as those of agent-config do here. They miss a register declared
with another `dir`. One of its checks asked that an issue name a design subject, and could only test how the citation began, not whether it resolved. For a
project with such an extension, a move that `design@check@deepest-anchor-wins` makes one line of the manifest also needs an edit of the extension.

That strains `goal@project-specific-capabilities`, which has a project add its checks "with what knowledge-architect provides, and with no change to knowledge-architect".
The one extension we know of, in Thaum, does without. It applies its rules to every document, apart from files that its own manifest table can name.

## A narrow view

`model` has the entity table and the anchors, for our own crates. An extension should not depend on that crate, which is internal and may change in any
release without a changelog entry, per `design@knowledge-architect@this-repository-s-consumer-interface`.

We lean to a small read-only view in the `extension` module, over making those types public as they are. It would answer who owns a path, which entry is at a
place, which entries a register has and what a span resolves to. It widens what `design@check@an-extension-builds-its-own-model` lists.
The open question is how it reaches `check`. A new parameter breaks every extension. A field of `Inputs` cannot be set by an extension's own test, since
`Inputs` is non-exhaustive and the fields of `Gathered` are private.

Before building it, see `issue@knowledge-architect@distribution-without-rust-extensions`. The owner would prefer to retire Rust extensions one day.

## Also missing in the documentation

The same trial found no complete `impl Extension` in the published documentation. There is still none. Two of our tests have one,
`path@testing@tests/extension_author.rs` and `path@testing@tests/extension_api.rs`, which a reader of docs.rs does not see.
