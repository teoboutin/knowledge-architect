---
kind: question
---
# Do the heads that argue a Component's existence argue its interface by a second reason to change, which the criteria do not admit?

## Summary

At the design audit of slice 1 of `milestone@plans@history-commands`, the design-record auditor
found that `design@knowledge-architect@cli-crate` argued a default criterion of a Component by "Its
interface ... changes on its own when a command's flags change", a second reason to change, which
`skill@knowledge-architect-component-creation@component-criteria` says is no ground; an independent
verification confirmed it, and the slice's conforming step repaired that head. The same phrase
stands in seven other heads of `path@knowledge-architect@docs/design/components.md`, not judged.

## Details

### What

`grep -n "changes on its own when" docs/design/components.md`, taken on 2026-12-05, returns the
seven heads, arguing the Components `agent-skills`, `model`, `check`, `query`, `testing`, `gates`
and `mutate`, each in the form "Its interface, ..., changes on its own when <one kind of change>, and stays
as it is when <another>". Whether each sentence is the argument of a criterion, and so a ground the
criteria refuse, or a description beside a ground the head argues elsewhere, is not established.

The verifier also named `design@knowledge-architect@transcript-crate`, which states "depends on
`git` alone among the workspace's crates" inside the head that argues the Component's existence, as
`design@knowledge-architect@pool-component` did before the slice's conforming step moved that
decision into the design home of `worktree-pool`: possibly two decisions in one head,
not verified.

The auditor that checked that move found a third case: `design@knowledge-architect@pool-component`
says "the dependency ground does not either, since no dependency of a would-be holder is one the
pool must not have", while `design@worktree-pool@pool-depends-on-git-alone` argues that the pool
must not take `check`'s dependencies, `check` and `create` being would-be holders; and
`design@knowledge-architect@transcript-crate` argues the same fact as its dependency ground. The
text was in the head before the move.

### Why it matters

A head that argues a Component on a ground the criteria refuse misleads the next creation or split,
which reads these heads as the shape to follow, against
`goal@projects-are-split-into-modular-units`.

### What would close it

The design-record auditor run on the eight heads, each draft verified, and the conforming edits
applied, or a verdict that each sentence is a description beside a ground the head argues.
