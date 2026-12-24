---
kind: opportunity
---
# `worktree prune` cannot remove slots and leave the scratch directories

An agent may remove free slots, and has to ask before it deletes another session's scratch
directory, per `design@worktree-pool@slot-pruning`. `prune --unused-for <days>` takes one age and does both.
Every take leaves a scratch directory, so on 24 December 2026 any age that reached an old slot of this
clone would also have deleted dozens of them.

## Possible resolution

An option for slots alone would let an agent recover disk space, which is where nearly all of it is, without
asking. Showing what would go before doing it, as the `history` commands do, would help whoever is asked about the
rest.
