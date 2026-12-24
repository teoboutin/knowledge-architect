---
kind: question
---
# The ask that a project ignores `target/` has its home in one of the three Components that rely on it

`design@worktree-pool@build-output-is-ignored` explains why a project has to ignore
`target/`. The gate `clean` and the history commands need it as well, since both want
a clean tree. Someone who meets their refusal has no reason to look in the pool.

## Leads

- `design@gates@merge-checks-behind-one-flag` relies on the pool's subject, although `gates` does
  not use the pool.
- `design@knowledge-architect@ask-by-reliance` names the three tools together. The
  explanation could move beside it. Decide with the root part of
  `plan@plans@record-migration`.
