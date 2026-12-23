---
kind: question
---
# The job count divides the machine among the agents of one take, not among every live lease of the pool

`take` gives each of its slots the machine's parallelism divided by the number of agents of that
take. Several sessions, each in its feature worktree, run takes at once on one pool, and each
feature worktree builds too, so the builds running at once can together exceed the machine's
parallelism and its memory, which the count exists to bound.

## Context

Instances: the design discussion of the spec of feature worktrees, whose record search graded
`design@worktree-pool@build-jobs-bound` as conflicting with sessions run in parallel. The owner
reported in that discussion using several checkouts of one project before feature worktrees
existed; the session assumed that each ran its own takes and that those takes met the same bound,
which nobody measured.

Memory did run out twice since. On 21 and 23 December 2026 the largest
processes were two rust-analyzer instances and two `klarch` runs, and not
builds of several takes. The machine lost one worker the first time and a
whole terminal the second. See `grounding@knowledge-architect@memory-exhaustion`,
which also shows how a scope of its own keeps a heavy command from ending the
session.

The suspected mechanism, in one sentence: the count divides the machine by the agents of the take
that prints it, and no take sees the leases of another take, nor the build of a feature worktree.

A shared pool makes another count possible: the machine's parallelism divided by every lease the
pool holds when the take runs. A feature worktree's own build holds no lease, so such a count still
misses it.

## Why it matters

`design@worktree-pool@build-jobs-bound` is argued from a machine of 30 GB of memory and 32 logical
CPUs run out of memory by eleven cold builds at Cargo's default job count. Two to five sessions
taking slots at once can start that many builds again, each at the job count of its own take.

## Possible resolution

The re-entry point: the design discussion of the next work that changes how `take` computes the job
count, or a report of a machine run out of memory, or slowed past use, by builds of several
sessions' takes, from a retrospective file or the owner. The discussion decides between the count
over every live lease, a count that also reads the feature worktrees, and the present count with
this cost recorded in the head. Consider too whether the pool should suggest or
provide a scope for a slot's builds.
