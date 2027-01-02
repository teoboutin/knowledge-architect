---
kind: opportunity
---
# A mutation cannot span several files, or create one

`mutate run` changes one file that exists. `--file` names it even when a patch already does. The limit was inherited and nobody chose it, as
`design@mutate@the-caller-writes-the-mutation` says.

## Where it stood in the way

- A test compared a workflow with an expected text and then checked one line of it. Only a change to both files could reach the second check. A
  reviewer changed the second file inside the command, where the tool does not restore it.
- In another project, a mutation of a limit set by a dependency needed the manifest and the call that uses it.
- In a third, an agent asked for `--file` to be optional with a patch.
- A reviewer wanted to add a workflow file, to see whether a test that reads the whole directory notices a new one.

Two runs cannot be nested, since the second finds the record taken.

## What it takes

The record holds one original and one mutant. It would hold one of each for every file, all written before the first file changes, and each
restored by its own comparison. For a created file the original is its absence, so restoring means deleting it, if
it still equals what the tool wrote. If one file cannot be restored, the others still should be.
