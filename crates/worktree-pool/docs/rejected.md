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

### A mode of `feature` that reads a harness's worktree hook `##feature-hook-mode`

`live`. A `--hook` mode would read the JSON of Claude Code's `WorktreeCreate` hook on stdin, make the
feature worktree under the name it gives, and print the path, for a session the harness spawns in
a worktree of its own. It was measured to work, a hook placing a session's worktree at
`.git/klarch/features/hooked-x`. It was not kept because the owner reported that, with remote control, the owner would
probably not use the harness's automatic worktrees, and no project is known to use the spawn mode it
serves, and its settings
entry is a one-time setup with no place a project gets it from,
`issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`. The owner also reported that the owner or another target project could want that spawn mode
later: a project that comes to use it reopens this entry.

### A feature worktree's `target/` seeded from a slot's `##feature-target-seeded-from-a-slot`

`live`. A feature worktree would start with a slot's build, its `target/` linked to the slot's or
copied from it. It was not kept because a build is tied to its checkout, per
`design@knowledge-architect@a-build-is-tied-to-its-checkout`, so the seeded build rebuilds; a link
shares the target with the slot's reviewers; and a copy writes the target whole on a file system
with no reflink, which `stat -f -c %T .git` names and `du -sh <slot>/target` sizes.

### A verb that removes a feature worktree once every commit of its branch has landed `##feature-removal-verb-with-a-patch-check`

`live`. A verb would remove a feature worktree and its branch after checking, with `git cherry`,
that every commit of the branch has an equivalent patch on the main branch. It was not kept because
git refuses to remove a worktree holding uncommitted content, and the project's checks before a
merge establish that every commit landed, so plain git after those checks loses nothing, as
`primer@feature-worktrees` has a session do; and its check would be wrong where it matters most:
`git cherry` reports as not landed a commit whose patch a rebase merge changed in resolving a
conflict, since it compares patch identifiers, measured with git 2.53.0 in a scratch repository, a
branch's commit rebased with a conflict resolved and fast-forwarded onto the main branch, which
`git cherry main <branch>` printed with `+`.

### One workspace file shared at the scratch root `##one-scratch-workspace-at-the-root`

`live`. One `Cargo.toml` holding `[workspace]` at `<common>/klarch/scratch/` would keep every
package made in a scratch directory out of the main checkout's workspace with one file written once.
It was not kept because Cargo writes each package made under it into that file's `members`, as
`<take id>/<agent>/<name>`, and once `prune` deletes a take directory listed there, every cargo
command under any other take fails, exit 101, a member's manifest missing. Measured with cargo
1.98.0, in a directory outside any workspace:

```sh
mkdir -p r/t1/a r/t2/b && printf '[workspace]\nresolver = "2"\n' > r/Cargo.toml
(cd r/t1/a && cargo new -q --vcs none p) && (cd r/t2/b && cargo new -q --vcs none q)
rm -r r/t1 && (cd r/t2/b/q && cargo build)    # exit 101: failed to load manifest for member r/t1/a/p
```

A file per agent, `design@worktree-pool@scratch-holds-a-workspace-of-its-own`, lists only that
agent's packages, which `prune` deletes with it.
