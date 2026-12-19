---
kind: design
---
# The ask that a project ignores `target/` has its home in one of the three Components that rely on it

## Summary

`design@worktree-pool@clean-under-the-pin` holds the ask that a project's ignore files, or the
clone's `.git/info/exclude`, cover `target/`, under a title about the pool's take alone. Three
Components rely on the ask: `worktree-pool`, `history` and `gates`, whose gate `clean` joined them.
A rule several Components follow, none enclosing the others, belongs in the root's design home.

## Details

### What

The instances, read in the tree at the branch that built the clean gate:

- `design@worktree-pool@clean-under-the-pin` states the ask, and names the tree-changing history
  commands and the gate `clean` as relying on it too;
- `design@gates@the-clean-gate` lists it under `**Relies on:**`, a head of a Component that `gates`
  does not depend on;
- `design@knowledge-architect@ask-by-reliance` names the three among the tools relying on the ask.

The suspected mechanism: the ask was written where its first relying tool was built, and each later
tool joined it there.

### Why it matters

A session reading the gates or history design homes for why `target/` must be ignored is sent into
the pool's head, whose title names the pool's take alone, and a change to the take's refusal would
rewrite the statement the two other Components rest on. It strains
`design@worktree-pool@clean-under-the-pin`.

### What would close it

The ask moved to a head of the root's design home, which the three relying heads cite and the pool's
head no longer states. Its re-entry point: the design discussion of the next work that adds a tool relying on the ask, or that changes the
pool's take refusal: which then moves it.
