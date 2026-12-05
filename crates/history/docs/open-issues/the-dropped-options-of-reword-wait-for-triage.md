---
kind: todo
---
# The options of tcfd's `reword` that `klarch history reword` drops wait for a triage of need

## Summary

`klarch history reword` takes each new message whole, from a file: `--message-for <commit> <file>`,
repeatable, or `--message-file <file>` with one named commit. The port drops every other way tcfd's
`reword` has to say a message, the default D5 of `milestone@plans@history-commands`, which the owner
approved. Each dropped option waits here for a triage of whether a caller needs it.

## Details

### What

The options of tcfd's `reword`, in
`path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/reword/command.py`, that the port drops:

- `-m`, `--message`: the whole new message of the one target, given on the command line;
- `--subject`: a new subject line, the body kept;
- `--append`: text appended to the message;
- `--replace`: a literal edit of the message, one match required;
- `--all`: the one-match rule of the `--replace` or `--replace-re` before it lifted;
- `--replace-re`: an edit by a regular expression;
- `--filter`: a command the caller names, run on each message.

The owner holds that at least `--filter` and `--replace` would be useful to agents, since tcfd's
shape was designed for agents. `--filter` runs a command the caller names, which the milestone
holds outside its work, so its triage meets that decision. The rival D5 weighed: the literal edits
kept, for a tag fixed across a range in one call, at the cost of an order-preserving parse of the
options and about twenty tests.

### Why it matters

A caller that would fix one word across the messages of a range writes one file per commit
instead, a cost each such use pays, under `goal@tasks-a-tool-does-better-are-the-tool-s`. Without
the list, a later session does not know which of tcfd's options were weighed and dropped, and
which were never read.

### What would close it

Each option judged under `skill@knowledge-architect-design`: built in `reword`, with its tests, or
recorded as a design not kept in `register@history@rejected` with its reason; `--filter`'s judgement
reading the decision that holds a command the caller names outside the history commands.
