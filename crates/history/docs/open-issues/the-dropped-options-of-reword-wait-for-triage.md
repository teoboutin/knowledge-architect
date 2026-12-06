---
kind: todo
---
# The options of tcfd's `reword` that `klarch history reword` drops wait for a triage of need

## Summary

`klarch history reword` takes each new message whole, from a file: `--message-for <commit> <file>`,
repeatable, or `--message-file <file>` with one named commit. The port drops every other way tcfd's
`reword` has to say a message, per `design@history@reword-takes-each-message-from-a-file`, and the two
options that lift a refusal `klarch history reword` does not make. Each dropped option waits here
for a triage of whether a caller needs it.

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
- `--filter`: a command the caller names, run on each message;
- `--allow-other-refs`: a rewrite of a range into which another ref points, which tcfd refuses
  without the option. `klarch history reword` refuses no such range and names no such ref in its
  plan, per `design@history@reword-refuses-no-range-another-ref-points-into`, so the option has
  nothing to lift; that head's ranking of not naming such refs over naming them in the plan is
  reopened by this triage;
- `--allow-detached-notes`: a rewrite of a commit that carries a note, which tcfd refuses without
  the option, since the note stays on the old commit, which only the backup ref keeps.
  `klarch history reword` names each such commit in its plan and refuses nothing, so the option has
  nothing to lift.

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
