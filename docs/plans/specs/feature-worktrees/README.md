# Feature worktrees: each session carries its branch in a worktree of its own under git's common directory, made by `klarch worktree feature`, so that several sessions work from one checkout and share the review slots

## Status and audience

This spec is the plan of the work that lets several sessions work in parallel from one checkout:
a session started in the main checkout makes a feature worktree with a new verb of the pool,
`klarch worktree feature <branch>`, enters it with the harness's `EnterWorktree` tool, does all its
branch work there, and removes it after the merge. The procedure is stated in the primer, for every
target project. It leaves the repository in a commit of its own once its work has landed, cited as
`spec@plans@feature-worktrees`.

- It is written for a session that did not witness the design discussion that produced it.
- Where it and a design home disagree on a point its section "What is already decided" does not
  list as reversed or rewritten, the design home wins, and the disagreement is a defect of the spec.
- Every name it uses is defined in it, under Names or New names, in one place, or exists in the
  tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits. No default awaits the owner when this spec is written.
- It was assembled from the transcript of one session. The discussion begins at the owner's message
  that opens "I want to change a little bit the work procedure that the workflow we ship uses", and
  ends at the owner's word on the last checkpoint, "Agreed on the table, write the spec". Find the
  session by that opening message. It holds ten messages of the owner,
  the rounds R1 to R10, each named by its opening words; "the reply to round n" is every message
  of the session between round n and round n+1. The threads and the arguments are in
  [the deliberation](deliberation.md).

  | round | the owner's message opens |
  | --- | --- |
  | R1 | "I want to change a little bit the work" |
  | R2 | "feature-worktree-home agreed" |
  | R3 | "Oh this is awesome ! nothing to do then" |
  | R4 | "you could test with a subagent and asking" |
  | R5 | "yes my premise of harness worktrees was" |
  | R6 | "hook-home: I agree on (a), take this" |
  | R7 | the owner quotes the session's "This repository's CLAUDE.md adds one departure", then "No. this is useless" |
  | R8 | "I prefer Y, the mitigation, here only." |
  | R9 | "Agreed to drop the hook, it serves no" |
  | R10 | "Agreed on the table, write the spec" |
- The discussion's measurements were taken in scratch repositories outside the project, with the
  release `klarch` built from main at the commit "[plans] The milestone on review rounds leaves:
  its last slice harvested and the review before the merge done", and with Claude Code 2.1.337.
  Each is stated in "Decided design" with the setup that takes it again.

## How the work is done

`skill@knowledge-architect-planning@working-a-slice`, read whole, as its paragraph on the work of a
spec says.

## Names

| name | what it names |
| --- | --- |
| the main checkout | the main worktree of the clone, the first entry `git worktree list` prints |
| the common directory, `<common>` | the directory `git rev-parse --git-common-dir` names, from the main worktree or a linked one alike; `common_dir` in `path@git@src/worktree.rs` |
| the pool | what `klarch worktree` keeps under `<common>/klarch/`, per `design@worktree-pool@pool-location` |
| a slot | a permanent detached worktree of the pool, `<common>/klarch/worktrees/<n>`, leased by `take` |
| a feature worktree | a linked worktree on a branch, at `<common>/klarch/features/<name>`, made by the new verb `feature`, holding one branch's work until that branch lands |
| `EnterWorktree`, `ExitWorktree` | the tools of the `claude` harness that move a session into a worktree and back out; `EnterWorktree` with its `path` argument enters a worktree that `git worktree list` lists, and `ExitWorktree` with `action: "keep"` returns to the launch directory and never removes a worktree entered so |
| the merge predicate | the checks this repository's root `CLAUDE.md` runs before `gh pr merge`, in point 5 of `instructions@git-workflow` |

## What the work is

What exists today at each site the work touches:

- **The installed text says nothing on where a session does its own branch work.** Its worktree
  instructions are all for the agents a session dispatches: the review's invariants in
  `skill@knowledge-architect-review`, the adversarial reviewers, the planning skill's design-record
  auditor and the audit workflows each use `take` and `release`, per
  `design@agent-skills@slot-users` and `design@agent-skills@dispatch-shape`.
- **`design@agent-skills@branch-work-takes-no-slot`** keeps durable branch work out of the slots,
  since a slot is detached and the next `take` resets it and deletes its untracked files.
- **This repository's root `CLAUDE.md`**, point 1 of `instructions@git-workflow`, has all work on a
  branch, in practice checked out in the main checkout; point 2 says "A branch that a live worktree
  has checked out is rewritten only after that worktree is removed"; point 5 ends with
  `git checkout main && git pull --ff-only`. Two sessions started in one checkout share one working
  tree and one HEAD.
- **The pool** (`path@knowledge-architect@crates/worktree-pool/`) has four verbs, `take`, `release`, `list` and `prune`,
  each a module of `path@worktree-pool@src/`. `Pool::open` in `path@worktree-pool@src/pool.rs`
  computes `<common>/klarch` from `common_dir`; `Pool::worktrees` gives `<common>/klarch/worktrees`,
  the one directory `list` and `prune` read slots from. `cli` declares the verbs in
  `path@cli@src/cli/worktree.rs`, `WorktreeCommand`; `take --at` defaults to "HEAD of the worktree
  the command runs in".
- **The `git` library** adds a detached worktree with `add_detached_worktree` in
  `path@git@src/worktree.rs`; it has no function that adds a worktree on a new branch.

What the work builds:

1. a function of `git` that adds a linked worktree on a new branch at a commit;
2. the verb `klarch worktree feature <branch> [--at <commit>]` of the pool;
3. a section of the primer that states the procedure for every session that commits, in every
   target project, with no opt-in, and the new ask it relies on in the setup skill's list;
4. this repository's root `CLAUDE.md`: points 1, 2 and 5 of `instructions@git-workflow`, and the
   mitigation of `thread@feature-worktrees@old-copies-on-the-branch`;
5. the record: the heads the harvest writes and the issue it opens.

Outside the work:

- **The slots** keep every behaviour they have: a feature worktree is no slot, and `take`, `release`,
  `list` and `prune` do not read `<common>/klarch/features/`.
- **A verb that removes a feature worktree**: removal is three git commands the primer states, git's
  own refusal guarding the uncommitted content, per `thread@feature-worktrees@feature-exit`.
- **A `--hook` mode for Claude Code's `WorktreeCreate` hook**: it serves a spawn mode no project
  uses, per `thread@feature-worktrees@hook-home`; a project that wants it reopens `thread@feature-worktrees@hook-home`.
- **A skill for the activity of branch work**: the procedure goes in the primer, per
  `thread@feature-worktrees@skill-placement`, and `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing`
  stays open.
- **The job count across several sessions' takes**: an issue the harvest opens, per
  `thread@feature-worktrees@jobs-across-sessions`; `design@worktree-pool@build-jobs-bound` stands.
- **The merge itself**, its invocation and its checks, stay each project's own, as
  `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request` keeps them.

## What is already decided

The decisions the design rests on and does not argue again:

- `design@worktree-pool@pool-location`: the pool lies under git's common directory, found by
  `common_dir` from the main worktree or a linked one alike. The procedure relies on it: every
  worktree of the clone, a feature worktree included, reaches the one pool. The harvest widens its
  layout with `features/` and states that reliance.
- `design@worktree-pool@slot-persistence`, `design@worktree-pool@slot-naming`,
  `design@worktree-pool@take-resets-slot`, `design@worktree-pool@slot-pruning`: unchanged; a feature
  worktree is none of these slots.
- `design@worktree-pool@pool-depends-on-git-alone` and
  `principle@an-operation-in-git-s-terms-is-the-library-s`: the worktree operation goes in `git`,
  the choice of its path in the pool.
- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`: the verb writes a new worktree and a
  new branch alone, and refuses before its first write where either exists.
- `principle@ask-by-reliance` and `design@agent-skills@asks-stated-in-installed-text`: the
  procedure relies on the main checkout being kept on the main branch, a new ask stated in the setup
  skill's list; it relies on `EnterWorktree` and `ExitWorktree`, a means of the `claude` harness ask
  that `goal@serves-one-kind-of-project` names.
- `design@agent-skills@primer-limit`: the primer holds "what every session needs and no installed
  skill delivers", and "a statement that the setup skill would have every root `CLAUDE.md` write
  alike belongs in the primer".
- `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`: the exit covers a merge
  made in the main checkout as well as one made on a remote.
- `design@knowledge-architect@a-build-is-tied-to-its-checkout`: a feature worktree's `target/` is
  its own.
- `design@agent-skills@local-file-one-per-main-checkout`: a feature worktree is nested in the main
  checkout's directory, so it reads the main checkout's `CLAUDE.local.md`.
- `design@agent-skills@cargo-configuration-outside-the-pool`: the cost of the location, Cargo
  reading the main checkout's configuration files, holds for a feature worktree too.
- `design@knowledge-architect@printed-output-internal-unless-named`: the path `feature` prints is a
  printed form the installed text instructs an agent to act on, a member its rule admits.
- `goal@tasks-a-tool-does-better-are-the-tool-s`: the owner took in the creation of feature
  worktrees, round R6.

The recorded decisions the work rewrites, each with the texts the rewrite repairs:

- `design@knowledge-architect@pool-component`: its purpose, "keeps a pool of permanent detached
  worktrees per clone", is argued again as the worktrees a clone keeps under its common directory
  for its sessions and its agents. Texts it repairs: the crate-level documentation of
  `path@worktree-pool@src/lib.rs`, `path@worktree-pool@README.md`, its `CRATES-IO.md`, the
  description of the `worktree` command in `path@cli@src/main.rs` and `path@cli@src/cli/worktree.rs`,
  the Components table of the root `CLAUDE.md`, and the module documentation of
  `path@git@src/worktree.rs` and the crate documentation of `path@git@src/lib.rs`, which say the
  operations are those "a pool of worktrees needs". Step 2 updates the code's texts; the harvest
  updates the head and the `CLAUDE.md` row.
- `design@worktree-pool@pool-location`: widened, as above. Texts: `path@worktree-pool@README.md`
  ("What it needs"), the module documentation of `path@worktree-pool@src/pool.rs`. Step 2 and the
  harvest.
- `design@agent-skills@branch-work-takes-no-slot`: its rule stands; the new head of `thread@feature-worktrees@feature-mandatory-or-opt-in`
  in agent-skills names where durable branch work goes, and this head is touched only to cite it.

The heads the work or its harvest touches without reversing or rewriting them, drawn from
`cargo klarch show` on each decision the work changes and a grep of "worktree" over the design
homes of every Component:

- `design@knowledge-architect@worktree-pool-and-klarch-worktree-names`: its verb list gains
  `feature`; the owner's ranking of the names is not reopened.
- `design@agent-skills@slot-users`: names feature worktrees beside durable branch work, which takes
  no slot.
- `design@knowledge-architect@printed-output-internal-unless-named`: its list gains the path
  `feature` prints.
- `design@agent-skills@asks-stated-in-installed-text`: the list of asks gains the main checkout kept
  on the main branch.
- `design@knowledge-architect@scratch-worktree-outside-git-rules`: a feature worktree holds durable
  work, so it is inside every Git rule; the head is touched to say so beside its slots.

The entries the discussion's search gave a verdict whose outcome changed something, each with that
outcome; every other verdict is in [the discussion's search](search/discussion-1.txt):

- `design@worktree-pool@pool-location`, `design@knowledge-architect@pool-component`,
  `design@knowledge-architect@worktree-pool-and-klarch-worktree-names`,
  `design@agent-skills@branch-work-takes-no-slot`: graded `conflicts`; each is a widening the
  harvest records, the purpose of the pool argued again (`thread@feature-worktrees@feature-in-pool-or-apart`).
- `design@worktree-pool@build-jobs-bound`: graded `conflicts`; the head stands, and the harvest
  opens an issue (`thread@feature-worktrees@jobs-across-sessions`).
- `issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`: graded
  `trigger-met`; settled by dropping `--hook`, which was the one-time setup (`thread@feature-worktrees@hook-home`).
- `goal@agents-work-without-drift`: graded `conflicts`, a reading of the goal; the session took
  reading A, below (`thread@feature-worktrees@old-copies-on-the-branch`).
- `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request` and
  `issue@agent-skills@installed-text-assumes-pull-requests-and-ci`: the exit covers a local merge
  (`thread@feature-worktrees@feature-exit`).
- `issue@transcript@list-branch-misses-a-session-that-worked-in-a-worktree`: graded `worsens`;
  measured not worsened: the transcript of a session that entered its worktree with `EnterWorktree`
  carries `gitBranch` `main` on its 47 lines before the entry and the worktree's branch on its 21
  lines after.
- `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing`: the owner
  placed the procedure in the primer (`thread@feature-worktrees@skill-placement`); the issue stays open.
- A searcher's "Met outside the task": point 2 of `instructions@git-workflow` would, read literally,
  forbid every amend inside a feature worktree (`thread@feature-worktrees@git-workflow-point-2`).

## Criteria

### The procedure runs under the `claude` harness `##runs-under-claude`

Binding, from `goal@serves-one-kind-of-project`, which names the `claude` harness among the asks.
Met by `thread@feature-worktrees@session-enters-feature` and `thread@feature-worktrees@feature-exit`.

### Nothing particular to one project, and no ignore rule per project `##nothing-per-project`

Binding, from `goal@every-target-project-can-adopt-it`. Met by `thread@feature-worktrees@feature-worktree-home`; the
mitigation particular to this repository stays in its root `CLAUDE.md`, per
`thread@feature-worktrees@old-copies-on-the-branch`.

### The tool does the task the owner took in `##the-tool-does-it`

Binding, from `goal@tasks-a-tool-does-better-are-the-tool-s`. Met by `thread@feature-worktrees@hook-home`.

### No instruction a case does not need `##only-needed`

Binding, from `goal@only-needed-instructions`. Met by `thread@feature-worktrees@hook-home`, `--hook` dropped, and by
`thread@feature-worktrees@feature-exit`, no removal verb.

### The verb loses nothing the project wrote `##loses-nothing`

Binding as a presumption, from `principle@a-tool-s-writes-lose-nothing-the-project-wrote`. Met by
`thread@feature-worktrees@hook-home`: the verb writes only a new worktree and a new branch, and refuses an existing one.

### An operation in git's terms is the `git` library's `##git-operation-in-git`

Binding as a presumption, from `principle@an-operation-in-git-s-terms-is-the-library-s`. Met by
`thread@feature-worktrees@feature-in-pool-or-apart`: the worktree operation in `git`, the path in the pool.

### Every new ask is stated `##asks-stated`

Binding as a presumption, from `principle@ask-by-reliance`. Met by `thread@feature-worktrees@main-checkout-state`, the ask
added to the setup skill's list.

### No installed instruction requires a pull request or CI `##no-pr-required`

Binding as a presumption, from
`design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`. Met by `thread@feature-worktrees@feature-exit`.

### The review slots stay shared across sessions `##slots-shared`

Binding, from the owner's request, round R1. Met by `thread@feature-worktrees@reviewer-pool-shared`.

## New names, in one place

```text
crates/git/src/worktree.rs        pub fn add_branch_worktree(root: &Path, path: &Path, branch: &str, commit: &str) -> io::Result<()>
crates/worktree-pool/src/feature.rs   the verb's module: pub struct FeatureArgs, pub fn feature(...)
crates/worktree-pool/src/pool.rs  Pool::features(&self) -> PathBuf          // <common>/klarch/features
crates/cli/src/cli/worktree.rs    WorktreeCommand::Feature(WorktreeFeatureArgs), pub struct WorktreeFeatureArgs
```

Existing names the work uses: `common_dir`, `add_detached_worktree`, `commit_of` of the `git`
library; `Pool::open`, `Pool::worktrees` of the pool; `WorktreeCommand` of `cli`.

## Decided design

### A feature worktree lives at `<common>/klarch/features/<name>` (`thread@feature-worktrees@feature-worktree-home`)

A feature worktree is a linked worktree under git's common directory, beside the slots and outside
`worktrees/`: `<common>/klarch/features/<name>`, `<name>` the branch name with each `/` replaced by
`+` (`thread@feature-worktrees@feature-path-from-branch`). It inherits what `design@worktree-pool@pool-location` measured of a
slot: the checker's walk never meets it, the main checkout's `git status` stays empty, the harness
grants its agents their tools there, and the main checkout's `CLAUDE.local.md` is read there. It
inherits the location's cost too: a cargo started in it reads the main checkout's Cargo
configuration files.

- Decision: feature worktrees under the common directory. Nearest rival: the harness's default
  `.claude/worktrees/<name>`, on a branch `worktree-<name>`. Defeated by: an ignore rule every
  project would need, the ground of `rejected@worktree-pool@pool-in-a-project-directory-with-a-checker-rule`,
  and a prefix on every branch. A directory outside the checkout loses on the permission prompts the
  harness may raise there, per `design@worktree-pool@pool-location`.
- Decision: `/` becomes `+` in the directory name. Nearest rival: nested directories. Defeated by:
  `git worktree remove` leaves the empty parent directory behind; the verb refuses an existing path,
  so `a/b` and `a+b` cannot share one directory.

### Every worktree of the clone reaches the one pool (`thread@feature-worktrees@reviewer-pool-shared`)

`klarch worktree take`, run in a feature worktree, leases slots of the main checkout's pool, at the
feature worktree's HEAD by default: the pool finds its directory with `common_dir`, which every
linked worktree answers with the main checkout's `.git`. Nothing is built for it. Measured in a
scratch repository holding a manifest written by `klarch init`: from a worktree at
`.git/klarch/features/feat-x`, `git rev-parse --git-common-dir` printed the main checkout's `.git`,
`klarch worktree take --agent rev1 --agent rev2` leased slots 1 and 2 under
`<repo>/.git/klarch/worktrees/`, and `klarch worktree list` printed the same two leases from the
main checkout. A worktree made in the same scratch repository with
`git worktree add -b harness-x .claude/worktrees/harness-x`, the harness's default directory,
leased slot 3 of the same pool.

- Decision: the shared pool needs no mechanism. Nearest rival: a session takes slots "from the root
  checkout" by some indirection. Defeated by: the measurement above.

### `klarch worktree feature <branch>` makes the feature worktree (`thread@feature-worktrees@hook-home`, `thread@feature-worktrees@feature-in-pool-or-apart`, `thread@feature-worktrees@feature-default-commit`)

The owner took in the creation of feature worktrees (round R6). The verb:

1. checks its arguments and `GIT_INDEX_FILE`, before any write, as the other verbs do;
2. resolves `--at` to one commit with `commit_of`, by default HEAD of the worktree the command runs
   in, as `take` does;
3. computes the path, `Pool::features()` joined with the directory name;
4. refuses, with exit 1 and no write, where the branch exists or the path exists;
5. calls `add_branch_worktree` of `git`, which runs `git worktree add -b <branch> -- <path> <commit>`;
6. prints the path and the commit, one line each, as `take` prints its lines; warnings on stderr.

It is a verb of `worktree-pool`, whose purpose head is argued again: the worktrees a clone keeps
under its common directory for its sessions and its agents. The location is decided once, in
`design@worktree-pool@pool-location`, and computed once, in `Pool::open`.

- Decision: a verb of the tool creates the feature worktree. Nearest rival: the two git commands
  stated in the primer, `git worktree add -b <branch> "$(git rev-parse --path-format=absolute --git-common-dir)/klarch/features/<branch>"`.
  Defeated by: a second copy of the pool's location in every project's instructions, which a later
  change of the location breaks with no check reporting it; the owner took the task in.
- Decision: the verb lives in `worktree-pool`. Nearest rival: a crate of its own, which the
  code-split scout signalled, since a feature worktree shares no lease, slot state or take record
  with a slot. Defeated by: such a crate would copy the pool's location or depend on the pool for
  it, so every change of the location would cross the boundary.
- Decision: the default commit is HEAD of the worktree the command runs in. Nearest rival: HEAD of
  the main worktree. Defeated by: `take`'s default; run from the main checkout, as the primer
  instructs, the two are the same commit.
- Decision: no `--hook` mode. Nearest rival: `--hook`, reading Claude Code's `WorktreeCreate` JSON
  on stdin. Defeated by: it serves a spawn mode no project uses, which the owner confirmed (round
  9), and its settings entry is a one-time setup with no place a project gets it from,
  `issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`. It was
  measured to work: a `WorktreeCreate` hook placed a worktree at `.git/klarch/features/hooked-x`,
  `claude -w hooked-x` launched the session there, on branch `hooked-x`, and the skill loaded from
  the worktree's copy.

### A session enters its feature worktree with `EnterWorktree`, and keeps the main checkout's skills and agents (`thread@feature-worktrees@session-enters-feature`, `thread@feature-worktrees@old-copies-on-the-branch`)

A session starts in the main checkout, runs `klarch worktree feature <branch>`, and enters the
printed path with `EnterWorktree` and its `path` argument. Measured with `claude -p` sessions in a
scratch repository whose root and feature worktree hold different copies of a skill and an agent:

| how the session moved into the worktree | skill copy | agent copy | a skill only on the branch |
| --- | --- | --- | --- |
| `cd`, which reverted at the next call in one run of three | root | root | not listed |
| `EnterWorktree` with `path`, run by the owner | root | root | not listed |
| read and edit files there, then `cd` | root | not tried | `Unknown skill` |
| launched there, `cd <path> && claude` | worktree | worktree | available |

So a session started in the main checkout follows the main branch's installed skills and agents for
its whole life. The owner accepted that cost (round R8), with a mitigation in this repository's
root `CLAUDE.md` only:

- a session whose branch changed or added an installed skill follows the worktree's installed copy,
  read whole with Read, instead of the Skill tool's;
- an agent its branch changed, dispatched at a review, goes out as a general-purpose agent whose
  brief opens with the worktree's agent file, body included. This departs, for that case, from
  `skill@knowledge-architect-review`, which dispatches an axis named by an agent as that agent; the
  departure is argued in the root `CLAUDE.md` beside the rule.

The trigger of both is read from the branch's own diff, `git diff --name-only origin/main -- .claude/`.

- Decision: `EnterWorktree` with `path`. Nearest rival: `cd`. Defeated by: the `cd` reverted in one
  run of three, and leaves the root's skills like `EnterWorktree`.
- Decision: accept the main branch's copies, with the mitigation here only. Nearest rival: accept
  them with no mitigation. Defeated by: a ranking at a fork, which no goal ranks: the session
  ranked the branch's own reviewer judging a branch that rewrites it above two more rules in this
  repository's `CLAUDE.md`, and the owner chose that shape, round R8; the ranking stays the
  session's. A rival that launches the session in the
  worktree for such branches was withdrawn: a session cannot control how it was launched.
- Reading of `goal@agents-work-without-drift`, reading A: until a branch merges, the main branch's
  copy of a skill is the design the project has recorded, which changes "only by a change that
  reverses it on purpose", and the branch is that change. The rival reading B, that the branch's
  edit is already the design the session must follow, would put a remedy in every target project's
  installed text.

### The main checkout stays on the main branch (`thread@feature-worktrees@main-checkout-state`)

The main checkout holds the main branch, with no uncommitted change, and moves by fast-forward
alone. It is a new ask of the second source of `principle@ask-by-reliance`: the verb's default
commit and the exit rely on it, and no mode serves its absence. The setup skill's list of asks gains
it.

### Every session that commits works so, in every target project, and the primer states it (`thread@feature-worktrees@feature-mandatory-or-opt-in`, `thread@feature-worktrees@skill-placement`, `thread@feature-worktrees@spawned-branch-name`)

The primer gains one section, stated for every session of every target project, with no opt-in
(the owner's choice, round R2: one procedure keeps the instructions simple):

1. the main checkout stays on the main branch, clean, moved by fast-forward alone;
2. before its first edit, a session started in the main checkout runs `git pull --ff-only` there
   where the project has a remote, then `<command> worktree feature <branch>`, then enters the
   printed path with `EnterWorktree`; every edit, commit, gate and dispatch happens there;
3. a session whose worktree came with a generated name renames its branch with
   `git branch -m <name>` once its task is known;
4. the exit, per `thread@feature-worktrees@feature-exit`.

`<command>` is the project's declared command, as the installed text spells every command.

- Decision: the primer. Nearest rival: a new skill of branch work, holding the worktree's life.
  Defeated by: the owner's argument, round R9, that every session touching the project needs it,
  which `design@agent-skills@primer-limit` supports: today each project writes the same instruction
  in its root `CLAUDE.md`; and a skill loads only at a moment the primer names, so the primer would
  hold a line that points to it anyway.
- Decision: mandatory. Nearest rival: an opt-in. Defeated by: the owner's choice, round R2; an
  opt-in doubles every instruction that depends on where the session works.

### The exit, after the merge (`thread@feature-worktrees@feature-exit`)

Once the merge is done:

1. `ExitWorktree` with `action: "keep"`, which returns the session to the main checkout and never
   removes a worktree entered by path;
2. the main checkout's main branch moves by fast-forward: `git pull --ff-only` where the merge was
   made on the remote, `git merge --ff-only <branch>` in the main checkout where the project merges
   locally;
3. `git worktree remove <path>`: git refuses a worktree with a modified or an untracked file, and
   removes one whose only extra files are ignored, `target/` among them;
4. `git branch -D <branch>`: after a rebase merge the branch's commits carry other object names on
   main, so `-d` refuses.

Measured in a scratch repository: `git worktree remove` refused with an untracked `new.txt`, refused
with a modified tracked file, and removed the worktree once only an ignored `target/o` was left.

- Decision: plain git, after the project's merge checks. Nearest rival: a check that every commit of
  the branch has an equivalent patch on main, `git cherry`. Defeated by: the owner's argument, round
  2, that the session's judgement and one instruction suffice: git refuses uncommitted content, and
  a merge check such as this repository's merge predicate, which compares the pull request's head
  with `HEAD`, establishes that every commit landed.

### This repository's `CLAUDE.md` follows the procedure (`thread@feature-worktrees@git-workflow-point-2`)

Point 1 of `instructions@git-workflow` gains the feature worktree; point 2's sentence "A branch
that a live worktree has checked out is rewritten only after that worktree is removed" is
reworded to a branch checked out in a worktree other than the one that rewrites it; point 5 ends
with the exit of `thread@feature-worktrees@feature-exit` in place of `git checkout main && git pull --ff-only`.

- Decision: reword point 2. Nearest rival: keep it. Defeated by: read literally, it forbids every
  amend and fixup inside a feature worktree, where every branch is then checked out.

### Several binaries may act on the pool at once (`thread@feature-worktrees@pool-version-skew`)

No mechanism is built. The pool already skips a slot whose state or take record it cannot read,
per `design@worktree-pool@take-resets-slot`, and successive sessions of different versions already
met one pool.

## Mapping tables

Empty: the work needs no total function over an existing domain.

## Losing alternatives

- **A patch-id check before removal** (`thread@feature-worktrees@feature-retire-guard`), superseded by `thread@feature-worktrees@feature-exit`:
  withdrawn on the owner's argument, round R2.
- **Plain git commands for the creation** (`thread@feature-worktrees@feature-verbs-or-text`), superseded by `thread@feature-worktrees@hook-home`: a
  second copy of the pool's location in every project.
- **The location of the skills' copies** (`thread@feature-worktrees@skills-from-which-checkout`) and **a session launched in
  its worktree** (`thread@feature-worktrees@session-launched-in-feature`), superseded by `thread@feature-worktrees@old-copies-on-the-branch`: measured,
  moving leaves the root's copies, and the owner will not have sessions spawned in harness worktrees.
- **A launch in the worktree for a branch that changes agent-facing text**
  (`thread@feature-worktrees@launch-in-worktree-departure`), withdrawn: a session cannot control how it was launched (the
  owner's argument, round R7).
- **Linking or copying a slot's `target/`, or reserving a slot for a branch** (rivals within
  `thread@feature-worktrees@feature-build-warmup`): the build is tied to its checkout, a slot's reviewers write its target
  dir, and the copy writes 5.4 to 6.4 GB on ext4, which has no reflink; reserving a slot adds
  machinery past the installed text, the owner's argument, round R3. The owner accepted one cold build per branch, round R2.
- **The harness's own worktrees, `.claude/worktrees/<name>`**: under `thread@feature-worktrees@feature-worktree-home` above;
  the owner's premise that they lose the shared slots proved false by measurement, round R5.
- **A new skill of branch work, or steps in the development and review skills**: under
  `thread@feature-worktrees@skill-placement` above.
- **`--hook`**: under `thread@feature-worktrees@hook-home` above.

## Readings

Claude Code's documentation, read 2026-12-06 at `https://code.claude.com/docs/en/`, and measured
with Claude Code 2.1.337:

- `worktrees.md`: `--worktree <name>` makes `.claude/worktrees/<name>/` on a branch
  `worktree-<name>`; `EnterWorktree` with `path` enters a worktree `git worktree list` lists on
  first entry from the launch directory; `ExitWorktree` "will not remove a worktree entered this
  way". Recorded in the agent-skills head of `thread@feature-worktrees@feature-mandatory-or-opt-in`.
- `skills.md`: project skills load from the project's skills directory "in the directory where you start it and
  in every parent directory up to the repository root"; measured: the set does not change after
  `cd` or `EnterWorktree`. Recorded in the same head.
- `hooks.md`: a `WorktreeCreate` hook replaces the default git behaviour and prints the path as its
  last stdout line; measured to accept a path under `.git/`. Recorded in this spec alone, since
  `--hook` is not built.

## Premortem

| # | cause | thread it stresses | verdict |
| --- | --- | --- | --- |
| 1 | a session edits in the main checkout before making its worktree, and two sessions mix their changes there | `thread@feature-worktrees@skill-placement`, `thread@feature-worktrees@feature-mandatory-or-opt-in` | named as a cause for the harvest to judge; not silent, since the other session's `git status` shows changes it did not make |
| 2 | a release of Claude Code changes `EnterWorktree`, such as refusing a path outside `path@agent-config@worktrees/` | `thread@feature-worktrees@session-enters-feature` | named as a cause for the harvest to judge; not silent, since the call fails and the work stops |
| 3 | abandoned feature worktrees accumulate under `<common>/klarch/features/`, each with a `target/` | `thread@feature-worktrees@feature-exit` | dropped: its evidence is the machine's disk alone, which reaches no occasion that reads the tripwires, and the owner sees it |
| 4 | the main checkout is not on the main branch when `feature` runs, so the branch starts from another commit | `thread@feature-worktrees@feature-default-commit`, `thread@feature-worktrees@main-checkout-state` | a claim of step 2: the verb prints the commit it used; the rebase check before the review catches the rest |
| 5 | two sessions run `feature` with one branch name at once | `thread@feature-worktrees@hook-home` | a claim of step 2: the second call fails and writes nothing |
| 6 | a later change moves the pool out of git's common directory | `thread@feature-worktrees@reviewer-pool-shared` | a claim of step 2, with its test: `take` run in a feature worktree leases a slot under `<common>/klarch/worktrees/`; the new heads list `design@worktree-pool@pool-location` under **Relies on** |
| 7 | a session follows the Skill tool's copy of a skill its branch changed | `thread@feature-worktrees@old-copies-on-the-branch` | dropped: a slip, which the review of that branch reports |

## Acceptance criteria

None: every check only the built code can apply is a claim of the step that builds it.

## Implementation sequence

### Step 1: `add_branch_worktree` in `git`

Builds `add_branch_worktree(root, path, branch, commit)` in `path@git@src/worktree.rs`: refuses
under `GIT_INDEX_FILE` as its siblings do, runs `git worktree add --quiet -b <branch> -- <path> <commit>`,
carries git's reason on failure.

Claims:

- it adds a worktree at `path` on a new branch `branch` at `commit`: a unit test over a scratch
  repository reads `git worktree list --porcelain`; shown to fail against an implementation that
  adds a detached worktree, by `cargo x mutate`;
- it fails with git's reason, writing nothing, where `branch` exists: a unit test; shown to fail
  against an implementation that passes `-B`.

Fails alone on: a worktree added on the wrong branch, or detached.

### Step 2: the verb `feature`

Builds `planned@worktree-pool@src/feature.rs`, `Pool::features` in `path@worktree-pool@src/pool.rs`,
`WorktreeCommand::Feature` and `WorktreeFeatureArgs` in `path@cli@src/cli/worktree.rs`, the
dispatch in `cli`, and the texts the rewrite of `thread@feature-worktrees@feature-in-pool-or-apart` repairs in the code: the
crate documentation, the README, `CRATES-IO.md`, the command's description, and the documentation
of `path@git@src/worktree.rs` and `path@git@src/lib.rs`. The changelog entries of the crates whose
interface a consumer meets the change through, per
`design@knowledge-architect@entry-owning-component`.

Claims:

- the verb makes `<common>/klarch/features/<name>` on a new branch at HEAD of the worktree it runs
  in, and prints the path and the commit: a unit test, `/` in the branch name giving `+` in the
  directory; shown to fail against an implementation that keeps `/`, by `cargo x mutate`;
- it refuses, writing nothing, where the branch or the path exists, the case of two sessions naming
  one branch included: a unit test per case; shown to fail against an implementation that skips the
  check;
- `take` run in a feature worktree leases a slot under `<common>/klarch/worktrees/`: a unit test;
  shown to fail against an implementation of `Pool::open` that roots the pool at the worktree's top
  level;
- `list` and `prune` neither list nor touch a feature worktree: a unit test with a feature worktree
  beside a free slot.

Fails alone on: a wrong path, a write after a refusal, a feature worktree listed or pruned as a
slot.

### Step 3: the installed text

Builds the primer's section, per `thread@feature-worktrees@feature-mandatory-or-opt-in`, in the source of the primer under
`path@agent-skills@content/`; the ask in the setup skill's list,
`skill@knowledge-architect-setup@asks-of-a-project`; the changelog entry of `agent-skills`; then
`cargo klarch install-agent-skills`. Written under `skill@knowledge-architect-agent-configuration`,
read whole, as `path@agent-skills@CLAUDE.md` says.

Claims: the installed primer holds the four points of `thread@feature-worktrees@feature-mandatory-or-opt-in`, each command
spelled with the declared command; read whole against that section, by the review's
agent-facing-text axis.

Fails alone on: an instruction a session cannot follow with what an installing project holds.

### Step 4: this repository's root `CLAUDE.md`

Builds points 1, 2 and 5 of `instructions@git-workflow` and the mitigation of
`thread@feature-worktrees@old-copies-on-the-branch`, with the argument of its departure beside it.

Claims: read whole against `thread@feature-worktrees@git-workflow-point-2` and `thread@feature-worktrees@old-copies-on-the-branch`, by the review's
agent-facing-text axis.

Fails alone on: a rule that contradicts the primer's section.

### Step 5: the harvest

Per the Harvest section.

## Order rationale

- Step 1 before step 2: the verb calls the function.
- Step 2 before step 3: the primer names a verb that must exist in the binary the project runs.
- Step 3 before step 4: this repository's `CLAUDE.md` adds to the primer's section and departs from
  the review skill, so the installed text it adds to comes first.
- Step 4 before step 5: the harvest records the decisions as built, the root `CLAUDE.md` included.

## Defaults awaiting the owner

None.

## Harvest

| what | threads | durable home | slugs |
| --- | --- | --- | --- |
| the layout widened with `features/`, and the reliance of every worktree of the clone on the one pool | `thread@feature-worktrees@feature-worktree-home`, `thread@feature-worktrees@reviewer-pool-shared`, `thread@feature-worktrees@feature-path-from-branch` | `design@worktree-pool@pool-location`, rewritten in place | #feature-worktree-home and #reviewer-pool-shared → `design@worktree-pool@pool-location`; #feature-path-from-branch → the new head below |
| the verb `feature`: its path, its refusals, its default commit, no `--hook` | `thread@feature-worktrees@hook-home`, `thread@feature-worktrees@feature-default-commit`, `thread@feature-worktrees@feature-path-from-branch` | a new head of `register@worktree-pool@design`, slug chosen at its writing, **Relies on** `design@worktree-pool@pool-location` | #hook-home, #feature-default-commit, #feature-path-from-branch → the new head |
| the purpose of the pool argued again | `thread@feature-worktrees@feature-in-pool-or-apart` | `design@knowledge-architect@pool-component`, rewritten in place; `design@knowledge-architect@worktree-pool-and-klarch-worktree-names`, its verb list | #feature-in-pool-or-apart → `design@knowledge-architect@pool-component` |
| the procedure in the primer, mandatory, its exit, the main checkout's ask, the harness's behaviour it rests on, and the session's old copies | `thread@feature-worktrees@feature-mandatory-or-opt-in`, `thread@feature-worktrees@skill-placement`, `thread@feature-worktrees@session-enters-feature`, `thread@feature-worktrees@feature-exit`, `thread@feature-worktrees@main-checkout-state`, `thread@feature-worktrees@spawned-branch-name`, `thread@feature-worktrees@old-copies-on-the-branch` | a new head of `register@agent-skills@design`, **Relies on** `design@worktree-pool@pool-location`, and the member it adds to `design@agent-skills@asks-stated-in-installed-text`; `design@agent-skills@branch-work-takes-no-slot` and `design@agent-skills@slot-users` touched to cite it | each → the new head; #main-checkout-state also → `design@agent-skills@asks-stated-in-installed-text` |
| the printed path a member of the list | `thread@feature-worktrees@hook-home` | `design@knowledge-architect@printed-output-internal-unless-named` | — |
| a feature worktree inside every Git rule | `thread@feature-worktrees@git-workflow-point-2` | `design@knowledge-architect@scratch-worktree-outside-git-rules`, touched | — |
| the mitigation and its departure from the review skill | `thread@feature-worktrees@old-copies-on-the-branch` | this repository's root `CLAUDE.md`, beside the rule: a decision stated by one text, whose reason lives in that text | — |
| the losing alternatives | every ruled-out, withdrawn and superseded thread | judged by `skill@knowledge-architect-decision-recording@losing-alternatives`; the harness's worktrees and `cd` are candidates for `rejected` entries, since their defeat turns on a measured behaviour of the harness | at their writing |
| the job count across takes | `thread@feature-worktrees@jobs-across-sessions` | an issue of `register@worktree-pool@issue`, kind `design`: builds from several sessions' takes exceed the bound of `design@worktree-pool@build-jobs-bound`; what would close it: a job count over every live lease | — |
| premortem causes 1 and 2 | `thread@feature-worktrees@skill-placement`, `thread@feature-worktrees@session-enters-feature` | judged by `skill@knowledge-architect-decision-recording@ruled-tripwires` | — |

## Later consequences

- A project that spawns sessions in harness worktrees reopens `thread@feature-worktrees@hook-home`: `--hook` was measured to
  work, and `issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`
  then needs its answer.
- A skill of branch work, when
  `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing` is designed,
  may take the primer's section, the primer keeping a pointer.
- The job count across takes, by the issue the harvest opens.
