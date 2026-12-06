---
kind: design
---
# The module of the pool's disk layout also holds the words of an agent's entry and the text of a lease, which change apart from it

## Summary

`path@worktree-pool@src/pool.rs` holds where each file of the pool lies, and beside it the rule for
the words an agent's entry may hold and the text of a lease with its parse. The code-split scout
dispatched at the grounding of the spec of feature worktrees reported that these parts change apart,
a signal for a split that the module guidelines of `skill@knowledge-architect-development` name.

## Details

### What

Instances: the scout's report at that grounding, on the module as it stood before the verb
`feature` was added; the verb added `Pool::features` to the layout alone, touching neither the
words of an entry nor the lease. The suspected mechanism, in one sentence: the module was cut by
"the pool on disk", and the words of an entry and the lease text are each read against their own
reference, the rule of `take`'s arguments and the lease format.

### Why it matters

A review of a change to the lease format reads the disk layout with it, and a change to the layout
puts the lease in its diff, the failures the second signal of the module guidelines names. No
design head is strained.

### What would close it

The re-entry point: the design, or the planning, of the next work that changes
`path@worktree-pool@src/pool.rs`. It weighs the split against the signals against one, and either
plans the move as a step before that work, or records why the module stays whole.
