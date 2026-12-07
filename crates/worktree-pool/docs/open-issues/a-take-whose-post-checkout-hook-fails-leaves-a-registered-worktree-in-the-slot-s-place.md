---
kind: defect
---
# A take whose `post-checkout` hook fails leaves a registered worktree in the slot's place

## Summary

`git worktree add --detach` runs the clone's `post-checkout` hook after its checkout, and exits
non-zero when the hook fails, with the worktree made and registered. `take_slots` reads that exit
as a refusal before any write, tries to remove the slot's directory, which is no longer empty, and
returns the error, leaving a registered worktree at the slot's path with no slot state.

## Details

### What

- Reproduction, by the adversarial reviewer of the review before the merge of feature worktrees,
  with git 2.53.0, in a scratch repository whose `.git/hooks/post-checkout` exits 2:
  `klarch worktree take --agent a` exited 2 with `fatal: '…/worktrees/1' already exists`, and left
  a registered detached worktree at `.git/klarch/worktrees/1`.
- The site: the arm `if let Err(e) = added` of `take_slots` in `path@worktree-pool@src/take.rs`,
  which removes the directory with `remove_dir`, ignoring its failure.
- `feature` met the same exit and now removes what git made, per
  `design@worktree-pool@a-failed-feature-run-leaves-nothing-of-its-own`: it tests for the worktree's `.git` file after a
  failed add.

### Why it matters

A slot directory left registered with no slot state is held by no lease, and every later take skips
its number, since its exclusive create of the directory finds it there (the `AlreadyExists` arm of
the same loop), until the owner removes it by hand. A hook that fails where a tool it calls is missing, such as Git LFS's, meets it at every take.

### What would close it

`take_slots` removing a worktree git made before it failed, as `feature` does, with a test whose
hook exits 1 and whose next take, the hook gone, leases slot 1; or a decision that a slot made under
a failing hook is kept and leased, recorded with its reason.
