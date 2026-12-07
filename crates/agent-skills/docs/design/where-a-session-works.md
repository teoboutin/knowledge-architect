# Agent skills design: Where a session works

## Where a session works

### Every session that changes a project carries its branch in a feature worktree, and the primer states it for every target project, with no opt-in `##session-works-in-a-feature-worktree`

The primer's section `primer@feature-worktrees` tells every session of every target project: the
main checkout holds the main branch, with no uncommitted change, and moves by fast-forward alone;
before its first edit, a session started there runs `git pull --ff-only` where the project has a
remote, then `klarch worktree feature <branch>`, spelled with the project's declared command, and
moves into the printed path, per `design@agent-skills@session-moves-in-by-cd`; every edit,
commit, gate and dispatch happens in that feature worktree; and the session leaves it as
`design@agent-skills@feature-exit-in-plain-git` says. The main checkout kept on the main branch is
an ask of the setup skill's list, `skill@knowledge-architect-setup@asks-of-a-project`, per
`principle@ask-by-reliance`, since the verb's default commit and the exit rely on it and no mode
serves its absence.

The owner reported, as expected use, several sessions, two to five, started from one checkout,
each carrying its own branch while their reviewers share the slots of one pool. Sessions that share
one working tree share its index and its HEAD, so each sees the other's uncommitted changes and
commits on the branch the other checked out; the harness's own documentation says of sessions
spawned in one directory that "their edits can conflict", per
`path@agent-skills@docs/grounding/claude-code-worktrees.md`. A feature worktree gives each session
its own, and still reaches the one pool, per `design@worktree-pool@pool-location`.

- **The primer, not a skill of branch work**: every session that touches the project needs it, and the primer holds what every session needs and no skill delivers at the
  moment it is needed, per `design@agent-skills@primer-limit`; a skill loads only at a moment the
  primer names, so the primer would hold a line pointing to it anyway.
- **Mandatory, not an opt-in**: an opt-in doubles every instruction that depends on where the
  session works; and the owner reported that the target projects are mostly the owner's own,
  where the owner wants to work so.

**Relies on:**

- `design@agent-skills@primer-limit`
- `design@worktree-pool@pool-location`
- `principle@ask-by-reliance`

### The installed text gives no instruction for a session the harness spawned in a worktree of its own `##no-instruction-for-a-spawned-session`

A session Claude Code spawns in a worktree of its own, with `--worktree`, works in
`path@agent-config@worktrees/` on a branch `worktree-<name>`, per
`path@agent-skills@docs/grounding/claude-code-worktrees.md`, which neither the creation nor the exit
of `primer@feature-worktrees` covers. No installed text tells such a session what to do, such as
renaming the generated branch.

The rival, an instruction for that case in the primer, loses on `goal@only-needed-instructions`,
which gives no instruction to a case its projects do not meet: no project is known to spawn sessions
so, and the owner reported that, with remote control, the owner would probably not use the
harness's automatic worktrees. The owner also reported that the owner or another target project
could want to use them later; a project that comes to spawn sessions so reopens this head, as it
reopens `design@worktree-pool@feature-worktree-takes-no-hook-input`.

**Relies on:**

- `design@worktree-pool@feature-worktree-takes-no-hook-input`

### A session moves into its feature worktree by `cd`, and sends no other command in the message that holds the `cd` `##session-moves-in-by-cd`

A session started in the main checkout moves into the path `klarch worktree feature` printed alone
on its first line, per `design@worktree-pool@feature-worktree-verb`, by a `cd` in its shell, and
sends no other command in the message that holds the `cd`; at the
exit it returns to the main checkout by a `cd`, per `design@agent-skills@feature-exit-in-plain-git`,
under the same rule, since the exit's next command, `git pull --ff-only`, would otherwise run in the
feature worktree.
Measured with Claude Code 2.1.337, per `path@agent-skills@docs/grounding/claude-code-worktrees.md`:
a `cd` into a directory inside the session's working directories carries to the calls of every
later message; a call sent in the same message as the `cd` runs in the directory the session had before
it, in every run, so a command sent beside the `cd` lands in the main checkout. The feature
worktrees lie under git's common directory, per
`design@worktree-pool@feature-worktrees-under-the-common-directory`, which a clone made by
`git clone` holds as `.git` inside its main checkout, so the `cd` stays inside the session's working
directories. The step relies on that, and on a session started at the main checkout's root, so the
setup skill asks both of a project, `skill@knowledge-architect-setup@asks-of-a-project`, per
`principle@ask-by-reliance`. A clone whose common directory lies outside its checkout, a
submodule's or one made with `--separate-git-dir`, keeps its feature worktrees there, where the
`cd` reverts at the next call, measured, unless the session's working directories include it, as
`--add-dir` makes them; no mode is shipped for it, per `goal@only-needed-instructions`, since no
target project is known to work so. A subagent the
session dispatches can enter its slot in each of its commands and write its report in its scratch
directory, measured, as `skill@knowledge-architect-review@review-invariants` has it do.

The nearest rival, the harness's `EnterWorktree` with its `path` argument, loses: it isolates the
session, and every subagent it dispatches, to the worktree, refusing a command that names a path
under `.git/` and a write outside the worktree, so a reviewer is refused a `cd` into its slot, a
command naming it, or the write of its report by its file tool, as four reviewers were; and it gives the session nothing a `cd` does not, measured for the skills and the
agents, which stay the main checkout's either way, and, by the owner's report, for the `CLAUDE.md`
loaded and the write access, where the harness's documentation says the tool moves the project
configuration, as the grounding file records:
`rejected@agent-skills@session-enters-by-enter-worktree`. A session
launched in the feature worktree, which would load the branch's skills and agents, is no rival a
session can take: a session cannot control how it was launched.

**Relies on:**

- `design@worktree-pool@feature-worktree-verb`
- `design@worktree-pool@feature-worktrees-under-the-common-directory`
- `principle@ask-by-reliance`

### A session leaves its feature worktree with plain git once the project's checks before a merge hold `##feature-exit-in-plain-git`

Once the branch is ready to land and the project's checks before a merge hold, the session returns
to the main checkout by a `cd`, per `design@agent-skills@session-moves-in-by-cd`, which leaves the
feature worktree in place; brings the main branch to the branch's commits by fast-forward in the
main checkout, `git pull --ff-only` after a merge made on the remote, `git merge --ff-only <branch>`
where the project merges locally, so the exit serves a project with no remote and no pull request,
per `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`; then runs
`git worktree remove <path>` and `git branch -D <branch>`, `-D` since after a rebase merge the
branch's commits carry other object names on the main branch, so `-d` refuses the branch where its
upstream, or HEAD where it has none, does not hold them.

It loses no work: `git worktree remove` refused a worktree holding an untracked or a modified file
and removed one whose only extra file was ignored, its build, measured, per
`path@agent-skills@docs/grounding/claude-code-worktrees.md`, and the project's checks before a merge
establish that every commit landed. Claude Code's periodic sweep leaves a worktree that
`git worktree add` created outside its own directory, per the same file, so the exit is the only
removal. The nearest rival, a verb that removes the worktree once a patch check shows every commit
landed, loses on the checks before a merge, which already establish it, and on its patch check,
which a rebase merge's conflict resolution misleads: `rejected@worktree-pool@feature-removal-verb-with-a-patch-check`.

**Relies on:**

- `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`

### The installed text gives no remedy for a session that follows the main branch's copies of the skills and agents its branch rewrites `##no-remedy-for-the-main-branch-copies`

A session started in the main checkout keeps, for its whole life, the skills and agents the harness
loaded there, the main branch's copies, under their own names, after a `cd` as after `EnterWorktree`,
measured, per `path@agent-skills@docs/grounding/claude-code-worktrees.md`; the same file records the
harness listing a skill of a directory the session's agents worked in under a scoped name, which no
installed text names. The installed text adds nothing for a branch that rewrites one of them.

It rests on a reading of `goal@agents-work-without-drift`, which keeps agents within "the design the
project has recorded" and lets a recorded decision change "only by a change that reverses it on
purpose": until a branch merges, the main branch's copy is the recorded design, and the branch is
the change. The rival reading, that the branch's edit is already the recorded design the session
must follow, the goal's words admit too; the owner chose the first among the readings the goal's
words permit. Under the rival, every target project's installed text would carry a remedy. A shape
that makes a session follow its branch's copies, a read of the branch's skill file in place of the
Skill tool or a dispatch that opens with the branch's agent file, also loses: it holds conditions of
use, which copies the branch changed and at which step each is read, that every target project's
installed text would carry for a case the session assumed most of their branches never meet. A project whose branches
often rewrite its own reviewers states its own mitigation in its root `CLAUDE.md`.
