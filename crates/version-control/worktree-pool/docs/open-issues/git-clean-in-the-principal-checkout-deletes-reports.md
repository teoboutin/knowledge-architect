---
kind: defect
---
# `git clean -xdf` in the principal checkout deletes every agent's report

Scratch directories lie below .knowledge-architect/worktrees/, which the project
ignores. `git clean -xdf` removes ignored directories, so it deletes the
scratch of every take, including one whose agents still work. We tried it in a
repository made for that, with git 2.53.0. Slots survive, since Git skips a linked
worktree unless `-f` is given twice.

A report often has no other copy until someone saves it with the plan. The old
location inside Git's directory was out of reach of this command.
`design@worktree-pool@pool-location` weighs `cargo clean` and does not mention this
one.

## What to consider

Nobody has reported a loss this way. Saying it where the pool is taught may be enough.
A repository of its own in each scratch directory would make Git skip it, and
would also answer `issue@worktree-pool@git-in-scratch-reaches-the-principal-checkout`,
with the effect on `init` described there.
