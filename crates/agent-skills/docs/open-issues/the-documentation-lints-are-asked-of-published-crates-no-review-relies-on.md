---
kind: todo
---
# The documentation lints are asked of every published crate, while the review relies on them for the crates of the consumer interface alone

## Summary

The setup asks every crate a target project publishes to warn on three documentation lints, which
the clippy gate turns into failures. Under `principle@ask-by-reliance` that ask holds because the
review relies on the lints. Since the code-claims reviewer asks its question on documentation for
the consumer interface alone, nothing relies on the lints in a published internal crate, so the ask
is wider than the reliance.

## Details

### What

- `design@agent-skills@documentation-presence-is-linted`: the code-claims axis does not judge
  whether an item is documented, so the review relies on the lints, which makes them an ask; the
  head states that the ask covers every published crate while the reliance covers the crates of the
  consumer interface, the defect this entry records.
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

What `principle@ask-by-reliance` requires: the workflow asks nothing it does not rely on, so the
ask covers no more than the crates the review relies on the lints for, those in the consumer
interface, or partly in it, as its heads record them; no instruction of the installed text reads
the documentation of an internal item for its completeness. The repair changes an ask every target
project meets, so it is built in a change of its own, after the merge of the slice that narrowed the
reliance. The shape it builds was decided before that merge, and is recorded in the message of the
commit "[agent-skills, knowledge-architect, plans] Repairs of the decision-record re-review before
the merge of slice 1 of the consumer interface: the premortem trigger's narrowing reverted, the
lint-ask issue holding the defect alone, and the re-export rule brought to the plan".

### Why it matters

While the ask is wider than the reliance, a target project keeps lints and a gate exception on its
internal crates that no instruction needs, against `principle@ask-by-reliance`.

### What would close it

The change that brings the ask to the reliance, building the shape that commit message records: the
setup skill's ask and its verification, the principle's list,
`design@agent-skills@documentation-presence-is-linted` and
`design@agent-skills@documentation-lints-fail-through-the-clippy-gate`, the gates library's rule on
a project's gate list where it names the lints' gate, this repository's lint table brought to it,
and a Migration entry for the changed ask.
