---
kind: question
---
# A reference to an anchor's own directory breaks when the anchor moves, where every other reference survives the move

`design@check@deepest-anchor-wins` has a relocation of an anchor edit its one line of the manifest and no
document. The same head gives an anchor's own directory
no spelling under its own name, so it is named from an ancestor, as `path@<parent-anchor>@<dir>/`,
and recording guidance tells every session to write it so. Such a reference names the
old location after a move, and must be repaired by hand.

## Context

- The head says of that form: "a reference that names a location, which a move is expected to
  break". It is an exception the head states to its own property.
- An old goal said that a relocation must cost mechanical edits alone. Nothing claims that any more, so this is
  an inconvenience and not a broken promise.
- `grep -rhoE 'path@knowledge-architect@(crates|tools)/[a-z-]+/' --include=*.md --include=*.rs .`
  finds no such reference in this repository's tree, so no move here has met it yet.

## Why it matters

A session moving an anchor meets a broken reference that the rest of the grammar spares it, and no goal ranks the
exception against the cost of a new spelling. It strains `design@check@deepest-anchor-wins`.

## Possible resolution

If someone meets it, the checker could gain a spelling of an anchor's own directory under its own
name.
