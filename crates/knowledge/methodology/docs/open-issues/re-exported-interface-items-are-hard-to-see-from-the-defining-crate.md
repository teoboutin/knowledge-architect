---
kind: question
---
# An item re-exported to our users is hard to see from the crate that defines it

A type that a promised package re-exports is part of what we promise, per
`design@knowledge-architect@this-repository-s-consumer-interface`. The code, its edits and its
lints live in the crate that defines it. Nothing leads from one to the other.

For example, `path@cli@src/lib.rs` re-exports `Document`, `Manifest` and `Model` from `check`,
which re-exports them from `model`. The documentation of `model` calls the crate internal and
says "Only the items that a promised crate re-exports are kept stable". It calls a few types
"the nouns every consumer meets" and does not say that others, such as `Parsed`, are promised
too. Someone who edits a method of `Model` can be sure that it is promised only by following
`pub use` through two crates. If they do not, they break a user and believe that they changed
something internal.

`path@cli@tests/public_paths.rs` stops building when a promised path disappears. It only names
the paths, so by itself it does not notice a changed method. For the rest we rely on review.

The more finely a project is split into crates, the more of these chains it has. The owner has
wondered whether this repository has too many, see
`design@knowledge-architect@when-to-make-a-crate`.

## A type that is reached without a path

`Model::changelog_crates` returns a type that `knowledge-architect` does not re-export. An
extension can hold the value and cannot name its type. By the design cited above we promise the
method, since `Model` is re-exported, and not the type, which has no promised path. May a promised
method return such a type? If not, we re-export the type or stop offering the method to users.

## Options, none weighed

- The documentation of an internal crate names the items it lends to a promised one.
- A command or a check lists them for each crate, for instance from the JSON output of rustdoc.
- A promised crate wraps an internal type instead of re-exporting it.
- Fewer crates, so fewer chains. Count the chains of each layout before deciding.
- Review and the list in the test are enough.

A user's build broken by a re-export that someone missed would be a reason to choose.
