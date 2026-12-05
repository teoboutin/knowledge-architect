# Rejected designs

The designs worktree-pool did not keep, each with the reason it was not kept. Each is cited by the
design heads of `register@worktree-pool@design` whose argument covers it. An entry stays `live` while
its reason holds, and is marked `void` when it no longer does.

### A worktree made for each review and removed at its end `##worktree-made-and-removed-per-review`

`live`. Each agent of a review would get a worktree made for it and removed once its findings have
their outcomes. It was not kept because each such worktree starts with no `target/`, so every agent
of every review builds cold: the issue that recorded the review's worktrees counted 0.7 to 2.3 GB of
build output per reviewer, over ten sessions from 2026-10-31 to 2026-11-25, and 32 GB of builds left
in one session's scratch directory. The disk a pool's slots hold is spent at the peak of a review
under this design too, since every agent holds its worktree while it runs.

### The pool in a directory of the project's tree, with a rule of the checker requiring its ignore rule `##pool-in-a-project-directory-with-a-checker-rule`

`live`. The slots would sit under `.klarch/worktrees/` in the project's tree, ignored by a rule the
project writes, and the checker would report a project whose ignore rules do not cover the
directory. It was not kept because git walks no file of its common directory, so a pool under
`<common>/klarch/` needs neither the ignore rule nor the checker's rule, and every adopting project
would otherwise meet one more rule and one more finding.

### Slots named by the axis or the agent that uses them `##slots-named-by-axis`

`live`. A slot would be named by its use, such as `adversarial-1`, so a name tells whose worktree,
and whose scratch directory, it is. It was not kept because two sessions that run one axis at once
compete for one name, and every name ever used keeps a warm `target/` of its own, so the pool grows
with the names used rather than with the peak number of agents leased at once; naming the scratch
directory by the agent, within a take, tells whose it is with slots that stay anonymous.
