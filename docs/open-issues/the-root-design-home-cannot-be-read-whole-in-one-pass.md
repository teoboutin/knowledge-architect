---
kind: design
---
# The root design home is one file too long for a session to read whole in one pass

## Summary

docs/design.md, `register@knowledge-architect@design`, is one file, and a session's read of all its
lines is refused by the harness's limit on one read, so a review or a grounding reads it in parts.
`skill@knowledge-architect-decision-recording@current-design` keeps a design home in one file "or a
directory once the file is too long for a session to read whole in one pass"; the root's has passed
that point and is still one file.

## Details

### What

The instances, each a read of the whole file with the Claude Code `Read` tool on the owner's
machine, which refuses a read above 25000 tokens and returns the first lines with the count:

- at main, at the commit "[plans] Slice 4 of the per-crate changelogs is harvested: its spec moves
  under the milestone's harvested/", a read was refused at 46872 tokens;
- in the harvest of slice 5 of `milestone@plans@per-crate-changelogs`, on its working tree, the
  read was refused at 49457 tokens, for a file of 1845 lines by `wc -l`, and returned lines 1 to
  793.

Re-taken by a `Read` of docs/design.md with no offset and no limit; `wc -l docs/design.md` gives the
line count. The count of tokens is the harness's, not measured by any command of this repository.

The file holds seven level-two subjects, from "1. The Components and how they depend on each other"
to "7. What the tools and the workflow hold to together". `register@agent-skills@design` already
has the directory shape: a `README.md` that is the head and the index, linking one subdocument per
subject. A split of the root's home into that shape moves the heads without changing their text: a
reference names a slug, never a file, so no citation changes.

The suspected mechanism, in one sentence: each harvest that writes into the root's home adds heads
to one file, and no step of the harvest measures the file against the limit of one read.

Re-entry point: the design or the planning of the next work that writes into the root's design
home, whose step before the harvest takes the split, as
`skill@knowledge-architect-decision-recording@current-design` says of a split the planning finds.

### Why it matters

A session that grounds in the root's design or reviews a change to it reads the file in parts, so
a head in a later part is read only where the session thinks to read it, and a reviewer of the
decision-record axis may judge a head without the heads of the same subject beside it. That works
against `goal@records-reach-their-reader`: a recorded item reaches the work it bears on only where
the work reads it.

### What would close it

The root's design home split into a directory behind a `README.md`, one subdocument per level-two
subject, its heads moved with their text unchanged, in a commit that relocates and decides nothing;
and each subdocument read whole in one pass by the same tool.
