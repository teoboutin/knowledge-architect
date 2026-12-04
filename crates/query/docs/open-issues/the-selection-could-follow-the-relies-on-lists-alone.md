---
kind: todo
---
# The record search's selection could follow the `**Relies on:**` lists alone once they are complete

## Summary

The selection of a record search follows every citation of a seed, one hop each way, per
`design@query@seeded-selection`, about half of which, between heads, are pointers rather than
premises. Once every head marks what it stands on in a `**Relies on:**` list, the selection could
follow the lists alone and read less. Whether it should is undecided.

## Details

### What

A stratified sample of the citations between heads, 80 here and 50 in thaum at their heads of
2026-12-04, found 46% and 50% that express reliance; the rest are pointers, member lists and
contrasts. A selection that followed the lists alone would drop those edges. It cannot today: the
lists are partial, since the conformance pass marked only the reliances a head's body already cites
and argues, and `issue@knowledge-architect@heads-stand-on-heads-they-do-not-cite` holds the
reliances no head cites; every item of a list is cited in its body, so a list can only remove an
edge, and a selection on partial lists would reach less than the one measured, which is why the
selection follows every citation.

### Why it matters

The cost of a search follows its selection, per `design@query@seeded-selection`, and about half of
the edges it follows between heads are no reliance: once the lists are complete, the selection reads
entries through those edges that no premise of the seeds names.

### What would close it

Once the lists are complete, a design discussion under `skill@knowledge-architect-design` that
reopens `design@query@seeded-selection` on that fact and decides whether the selection follows the
lists alone, measured over a corpus of past searches as the head's counts were; then the head and
`path@query@src/selection.rs` changed to it, or the recorded decision that the selection keeps every
citation, with its reason.
