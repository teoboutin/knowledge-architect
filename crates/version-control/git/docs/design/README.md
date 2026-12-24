# Design of the Git library

Several of our tools read a project through Git or change its history. This
library is how they do it. How Git itself behaves is
`register@version-control@grounding`, and problems the library shares with the history commands and the
pool are in `register@version-control@design`.

- `design-area@git@calling-git` — How do tools use Git without each writing a wrapper?
- `design-area@git@changing-history` — How do we change commits, refs and files safely?
- `design-area@git@worktrees` — Which worktree operations are here, and which are the pool's?
