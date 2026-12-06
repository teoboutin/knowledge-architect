---
kind: question
---
# The documentation lints are asked of every published crate, while the review relies on them for the crates of the consumer interface alone

## Summary

The setup asks every crate a target project publishes to warn on three documentation lints, which
the clippy gate turns into failures. Under `principle@ask-by-reliance` that ask holds because the
review relies on the lints. Since the code-claims reviewer asks its question on documentation for
the consumer interface alone, nothing relies on the lints in a published internal crate. Whether the
ask narrows to the crates of the consumer interface, or the head states another reliance, is open.

## Details

### What

- `design@agent-skills@documentation-presence-is-linted`: the code-claims axis does not judge
  whether an item is documented, so the review relies on the lints, which makes them an ask; the
  head states that the ask covers every published crate while the reliance covers the crates of the
  consumer interface.
- `design@agent-skills@consumer-interface-documentation-completeness-is-reviewed` reads the
  consumer interface alone, since an internal item's callers are all in the project and change with
  it in the same change. The code-claims reviewer reads that narrowing since the step of the slice
  "the rule in the installed text" of the milestone of the consumer interface that narrowed it.
- `principle@ask-by-reliance` admits an ask only where an instruction or a tool needs the property,
  and leaves unasked what nothing relies on; its list names the documentation lints, now with the
  reliance on the crates of the consumer interface.
- The setup skill's asks, `skill@knowledge-architect-setup@rust-project`, still ask the lints of
  every published crate, and so do this repository's `design@knowledge-architect@doc-lints-table`
  and `path@knowledge-architect@docs/design/build-and-tests.md`.

The design-record auditor found the gap, briefed to check the head at the harvest of that slice.
The narrowing was made by that slice, so the gap is no older debt. The harvest did not narrow the
ask: narrowing changes an ask every target project meets, the setup skill's instruction, the
principle's list and a Migration entry, which the slice's spec did not plan, its harvest row having
assumed the lints stay on a published internal crate; so it is put to the owner, the default being
the narrowing below.

The question: does the ask narrow to the crates in the consumer interface, or partly in it, as its
heads record them, the lints on any other published crate becoming a recommendation listed under
what the principle leaves unasked; or does something else rely on the documentation of a published
internal crate, which the head then states? The derivation that answers it reads every instruction
of the installed text that reads an item's documentation, and `principle@ask-by-reliance`.

### Why it matters

While the ask is wider than the reliance, `design@agent-skills@documentation-presence-is-linted`
holds an ask its argument does not fully hold, against `principle@ask-by-reliance`, and a target
project keeps lints and a gate exception on its internal crates that no instruction needs.

### What would close it

A decision under `skill@knowledge-architect-design` that narrows the ask, with the setup skill, the
principle's list, the gates library's rule and this repository's lint table brought to it, and a
changelog entry for the changed ask; or one that states the other reliance in the head.
