# Design of the worktree pool

An agent that reviews or investigates needs a checkout of its own, a place to
build and a place to write. A session that changes the project needs a branch.
The pool provides these.

A **slot** is a numbered checkout that an agent leases with `take` and gives
back with `release`. A **scratch directory** belongs to one agent of one take and
sits outside the slot. A **feature worktree** holds a session's branch and has
nothing to do with leases.

Which of these can hold someone's only copy is
`design@version-control@work-worth-protecting`.

- `design-area@worktree-pool@slots` — How does an agent get a checkout, and when does it end?
- `design-area@worktree-pool@scratch` — Where do agents write, and how long does it stay?
- `design-area@worktree-pool@feature-worktrees` — Where does a session work on its branch?
- `design-area@worktree-pool@location` — Where does the pool live, and which project does it serve?
