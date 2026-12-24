---
kind: question
---
# Which exit code should a command give when it finds nothing?

It depends on the command today. `path@cli@README.md` has the list. Nobody decided it as a whole, and we know of no
script that was misled. The codes are promised to users, so a change needs the owner's agreement and a
changelog entry.

## Where someone could be misled

- `partition` ends with 2, as if it could not run, when the register has no entry. The commands that
  search give 1.
- `history list-large-paths` gives 1 for a branch without large files. In a gate that is the good result.
- `issues` gives 1 in a project with no open issue, and `show` gives 0 for the same empty register.
- `issues --kind` with a kind that does not exist gives the same answer as a kind with no issue. `partition` names what exists.

## Proposal

Keep the rule that `grep` has taught everyone. A command that searches gives 0 if it found something and 1 if not. A command
that shows a whole collection or acts on nothing gives 0.

Only `partition` breaks that rule clearly, so change it to 1. `list-large-paths` follows it, and its help now says
that 1 means none. Turning it round would suit a gate and break anyone who reads it as a search. Let `issues` refuse a kind or a
group that the project does not have, with the names that exist.
