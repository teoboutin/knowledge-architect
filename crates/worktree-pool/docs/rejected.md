# Rejected designs

The designs worktree-pool did not keep, each with the reason it was not kept. Each is cited by the
design heads of `register@worktree-pool@design` whose argument covers it. An entry stays `live` while
its reason holds, and is marked `void` when it no longer does.

### A worktree made for each review and removed at its end `##worktree-made-and-removed-per-review`

`live`. Each agent of a review would get a worktree made for it and removed once its findings have
their outcomes. It was not kept because each such worktree starts with no `target/`, so every agent
of every review builds cold, and it saves no disk at the peak of a review, as the measurement and
the argument of `design@worktree-pool@slot-persistence` show. A test whose result depends on the
Cargo configuration takes such a worktree all the same, since a slot gives it a wrong result, per
`design@agent-skills@cargo-configuration-outside-the-pool`: for that class, the cold build is the lesser cost.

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

### A scratch root the caller names to `take` `##scratch-root-named-by-the-caller`

`live`. `take --scratch <root>` would make each agent's scratch directory under a root its caller
names, so a session keeps a batch's reports where it chooses. It was not kept because each
dispatch then chooses and passes a path, and the reports of the takes spread over as many places
as callers chose, where a take that makes them under `<common>/klarch/scratch/` keeps every take's
reports in one place, found later by its take id.
