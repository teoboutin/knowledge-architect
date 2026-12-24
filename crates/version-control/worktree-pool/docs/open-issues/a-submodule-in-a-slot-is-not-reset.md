---
kind: defect
---
# A submodule checked out in a slot is not reset

An agent that runs `git submodule update --init` in its slot leaves that checkout to the next one.
An untracked file in the submodule stays, because `git clean` does not go into it. After an edit to
one of its tracked files, every take at that commit skips the slot. The next agent should find the files of
its commit and nothing else, per `design@worktree-pool@take-resets-slot`.

A reviewer found it in December 2026. We know of no project that uses submodules with the pool.

## Leads

- A take could remove the directory of every submodule after the reset. Git fills it again on request, from
  the clone it keeps.
- `issue@worktree-pool@git-in-scratch-reaches-the-principal-checkout` is another case of a
  repository inside the pool.
