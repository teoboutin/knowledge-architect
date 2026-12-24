---
kind: opportunity
---
# Agents that must commit have no place in the pool

A slot is detached, and its commits go at the next take. So an agent that
implements something needs a branch and a worktree that somebody makes for it.

On 7 December 2026 a session gave work to several implementers. It made 13
worktrees on branches by hand, which ended with 91 GB of builds, and the harness reset its
working directory four times. The session's retrospective proposed a
`take --branch`. We found no decision about it, and the owner has not been asked.

## Leads

- An agent can commit in its slot, and the caller can put a branch on the
  commit before releasing. We have not tried how well that works.
- A slot leased with a branch would keep its build, which a new worktree does
  not. It would also be a slot that a take must not reset.
- Most implementation is now done by the session that holds the design. Look
  at whether the need still arises before building anything.
