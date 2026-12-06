---
kind: todo
---
# The documentation lints are asked of every published crate, while the review relies on them for the crates of the consumer interface alone

## Summary

The setup asks every crate a target project publishes to warn on three documentation lints, which
the clippy gate turns into failures. Under `principle@ask-by-reliance` that ask holds because the
review relies on the lints. Since the code-claims reviewer asks its question on documentation for
the consumer interface alone, nothing relies on the lints in a published internal crate. The ask
narrows to the crates in the consumer interface, or partly in it: decided, not yet built.

## Details

### What

- `design@agent-skills@documentation-presence-is-linted`: the code-claims axis does not judge
  whether an item is documented, so the review relies on the lints, which makes them an ask; the
  head states that the ask covers every published crate while the reliance covers the crates of the
  consumer interface, and that the narrowing is decided and not yet built.
- `design@agent-skills@documentation-completeness-read-on-the-consumer-interface-alone`: the
  question on documentation reads the consumer interface alone, since an internal item's callers
  are all in the project and change with it in the same change. The code-claims reviewer reads that
  narrowing since the step of the slice "the rule in the installed text" of the milestone of the
  consumer interface that narrowed it.
- `principle@ask-by-reliance` admits an ask only where an instruction or a tool needs the property,
  and leaves unasked what nothing relies on; its list names the documentation lints, now with the
  reliance on the crates of the consumer interface.
- The setup skill's asks, `skill@knowledge-architect-setup@rust-project`, still ask the lints of
  every published crate, and so do this repository's `design@knowledge-architect@doc-lints-table`
  and `path@knowledge-architect@docs/design/build-and-tests.md`.

The decision: the ask narrows to the crates in the consumer interface, or partly in it, as its heads
record them, and the lints on any other published crate become a recommendation listed under what
the principle leaves unasked. It is the session's derivation from `principle@ask-by-reliance`,
since no instruction of the installed text reads the documentation of an internal item for its
completeness, and the owner agreed to it. It changes an ask every target project meets, so it is
built in a change of its own, after the merge of the slice that narrowed the reliance.

### Why it matters

While the ask is wider than the reliance, a target project keeps lints and a gate exception on its
internal crates that no instruction needs, against `principle@ask-by-reliance`.

### What would close it

The change that builds the narrowing: the setup skill's ask and its verification, the principle's
list, `design@agent-skills@documentation-presence-is-linted` and
`design@agent-skills@documentation-lints-fail-through-the-clippy-gate`, the gates library's rule on
a project's gate list where it names the lints' gate, this repository's lint table brought to it,
and a Migration entry for the changed ask.
