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
  waits. The defaults listed under "Defaults awaiting the owner" are built, and the branch merges
  once the owner has ruled on each.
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
  Each is stated where it serves, with the setup that takes it again.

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
| `WorktreeVerb`, `Typed` | in `path@cli@src/cli/worktree.rs`: the enum of the verbs clap parses, and the enum of the pool's typed arguments that `WorktreeVerb::typed` converts it to and `run` dispatches |
| the merge predicate | the checks this repository's root `CLAUDE.md` runs before `gh pr merge`, in point 5 of `instructions@git-workflow` |

## What the work is

What exists today at each site the work touches:

- **The installed text says nothing on where a session does its own branch work.** Its worktree
  instructions are all for the agents a session dispatches: the review's invariants in
  `skill@knowledge-architect-review`, the adversarial reviewers, the planning skill's design-record
  auditor and the audit workflows each use `take` and `release`, per
  `design@agent-skills@slot-users` and `design@agent-skills@dispatch-shape`, but a test of the Cargo
  configuration, which runs in a worktree the dispatcher adds by hand outside the main checkout.
- **`design@agent-skills@branch-work-takes-no-slot`** keeps durable branch work out of the slots,
  since a slot is detached, the next `take` deletes its untracked files that no ignore rule covers,
  and a commit made there is held by no ref, so that the next `take` skips the slot.
- **This repository's root `CLAUDE.md`**, point 1 of `instructions@git-workflow`, has all work on a
  branch, in practice checked out in the main checkout; point 2 says "A branch that a live worktree
  has checked out is rewritten only after that worktree is removed"; point 5's commands run
  `gh pr merge <branch> --rebase --delete-branch`, then `git checkout main && git pull --ff-only`,
  and a bullet after them deletes with `git branch -D` a local branch `--delete-branch` left. Two sessions started in one checkout share one working
  tree and one HEAD.
- **The pool** (`path@knowledge-architect@crates/worktree-pool/`) has four verbs, `take`, `release`, `list` and `prune`,
  each a module of `path@worktree-pool@src/`. `Pool::open` in `path@worktree-pool@src/pool.rs`
  computes `<common>/klarch` from `common_dir`; `Pool::worktrees` gives `<common>/klarch/worktrees`,
  the one directory `list` and `prune` read slots from. `cli` declares the verbs in
  `path@cli@src/cli/worktree.rs`, in `WorktreeVerb`, converted to `Typed` by `WorktreeVerb::typed`
  and dispatched by `run`; `take --at` defaults to "HEAD of the worktree the command runs in". A
  refusal of `take` before its first write is an `Err`, exit 2.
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
- **The code-split scout's signal on `path@worktree-pool@src/pool.rs`**, that the words of an
  agent's entry and the text of a lease sit beside the disk layout and change apart from it: it
  holds over code this work does not write, and this work does not push it, so it is not acted on
  here, per `skill@knowledge-architect-development`; the harvest opens an issue of kind `design`.

## What is already decided

The decisions the design rests on and does not argue again:

- `design@worktree-pool@pool-location`: the pool lies under git's common directory, found by
  `common_dir` from the main worktree or a linked one alike. The procedure relies on it: every
  worktree of the clone, a feature worktree included, reaches the one pool. The harvest widens its
  layout with `features/`; the new heads list it under **Relies on**, which records the reliance the
  owner asked to record, round R3.
- `design@worktree-pool@slot-persistence`, `design@worktree-pool@slot-naming`,
  `design@worktree-pool@take-resets-slot`, `design@worktree-pool@slot-pruning`: unchanged; a feature
  worktree is none of these slots. The verb creates its directory exclusively before git adds the
  worktree, as `design@worktree-pool@slot-naming` has `take` do, since git accepts an existing empty
  directory.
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
- `design@agent-skills@cargo-configuration-outside-the-pool` and
  `design@agent-skills@target-dir-sentence`: the costs of the location for Cargo hold for a feature
  worktree too, its gates included, and are weighed under D5.
- `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`: the new ask reaches a
  project that already adopted the workflow through the Migration entry of the version that adds
  it, which step 3 writes.
- `issue@agent-skills@an-upgrade-re-reads-no-root-restatement`: a target project whose root
  `CLAUDE.md` restates where its sessions work is not told by the install that the primer now states
  it; the Migration entry of step 3 names the restatement for the project to remove.
- `design@knowledge-architect@printed-output-internal-unless-named`: the path `feature` prints is a
  printed form the installed text instructs an agent to act on, a member its rule admits.
- `goal@tasks-a-tool-does-better-are-the-tool-s`: the tool's taking in of the creation of feature
  worktrees, on the owner's word, D3.

The recorded decisions the work rewrites, each with the texts the rewrite repairs:

- `design@knowledge-architect@pool-component`: its purpose, "keeps a pool of permanent detached
  worktrees per clone", is argued again as the worktrees a clone keeps under its common directory
  for its sessions and its agents. Its argument on the dependency ground is corrected in the same
  rewrite: `check`, `query` and `create`, three of the would-be holders it names, depend on `model`,
  which `design@worktree-pool@pool-depends-on-git-alone` keeps the pool off, so the ground holds
  against them and fails against `git` alone; the rewrite judges that sentence against
  `issue@knowledge-architect@component-heads-may-argue-a-criterion-by-a-second-reason-to-change`.
  Texts it repairs, found by a search for "permanent detached" and for "pool of" followed by
  "worktrees needs" or "linked worktrees needs": the crate-level documentation of
  `path@worktree-pool@src/lib.rs`, `path@worktree-pool@README.md`, its `CRATES-IO.md`, the
  `description` of its `Cargo.toml`, its `CLAUDE.md`; the documentation of `Command::Worktree` in
  `path@cli@src/cli/mod.rs`, the verbs' documentation in `path@cli@src/cli/worktree.rs`, the
  `## worktree` section of `path@cli@README.md`; the root `path@knowledge-architect@README.md`, the
  comment of the root `path@knowledge-architect@Cargo.toml`, the Components table of the root
  `CLAUDE.md`; the module documentation of `path@git@src/worktree.rs`, the crate documentation of
  `path@git@src/lib.rs`, `path@git@README.md` and its `CRATES-IO.md`. Step 2 updates every text but
  the root `CLAUDE.md` row, which the harvest updates with the head.
- `design@worktree-pool@pool-location`: widened, as above. Texts: `path@worktree-pool@README.md`
  ("What it needs"), the module documentation of `path@worktree-pool@src/pool.rs`. Step 2 and the
  harvest.

`design@agent-skills@branch-work-takes-no-slot` stands unchanged: a feature worktree is not a slot,
and the new head of `thread@feature-worktrees@feature-mandatory-or-opt-in` says where durable branch
work goes; a change of that head would leave this one's text true, so it gains no reference.

The heads the work or its harvest touches without reversing or rewriting them, drawn from
`cargo klarch show` on each decision the work changes and a grep of "worktree" over the design
homes of every Component:

- `design@knowledge-architect@worktree-pool-and-klarch-worktree-names`: conformed in step 5, its
  list of verbs, which the owner's ranking of the names does not cover, replaced by a pointer to the
  heads of `register@worktree-pool@design` that decide them; the verb `feature` then writes nothing
  in it. The ranking's premise, a crate's name that "sets the pool apart from the worktree
  operations that stay in `git`", still holds: the new worktree operation stays in `git`.
- `design@agent-skills@slot-users`: names feature worktrees beside durable branch work, which takes
  no slot; its title states that limit.
- `design@knowledge-architect@printed-output-internal-unless-named`: retitled in step 5 to the
  rule its body argues, a form the installed text has an agent read and act on, each such form named
  there; its list gains the path `feature` prints.
- `principle@ask-by-reliance`: its list "What the rule admits today" gains the main checkout kept
  on the main branch; `design@agent-skills@asks-stated-in-installed-text` is unchanged, since the
  setup skill's list is the one statement of each ask.
- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`: its list "What the rule admits
  today" gains the verb `feature`.
- `design@agent-skills@primer-limit`: its list of members gains the primer's new section.
- `design@knowledge-architect@owner-pushes-the-release-tag`: it names the release step's
  `git checkout main && git pull --ff-only`, which git refuses in a feature worktree while the main
  checkout holds main; step 4 changes the step in `skill@klarch-release`, and the harvest the head.
- `design@knowledge-architect@scratch-worktree-outside-git-rules`: a feature worktree holds durable
  work, so it is inside every Git rule; the head is touched to say so beside its slots.

The entries the discussion's search gave a verdict whose outcome changed something, each with that
outcome; every other verdict is in [the discussion's search](search/discussion-1.txt):

- `design@worktree-pool@pool-location`, `design@knowledge-architect@pool-component`,
  `design@knowledge-architect@worktree-pool-and-klarch-worktree-names`,
  `design@agent-skills@branch-work-takes-no-slot`: graded `conflicts`; the first three are
  rewritten or touched as listed above, the purpose of the pool argued again
  (`thread@feature-worktrees@feature-in-pool-or-apart`); the fourth stands, as said above.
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
  measured not worsened: the transcript of the owner's run of round R4, a session that entered its
  worktree with `EnterWorktree`, carries `gitBranch` `main` on its 47 lines before the entry and the
  worktree's branch on its 21 lines after, counted by reading the `gitBranch` field of each line of
  that session's transcript file.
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

Binding on this work, since it is what the owner asked the work to do, round R1; whether it binds
later work as a goal is D4. Met by `thread@feature-worktrees@reviewer-pool-shared`.

## New names, in one place

```text
crates/git/src/worktree.rs        pub fn add_branch_worktree(root: &Path, path: &Path, branch: &str, commit: &str) -> io::Result<()>
crates/git/src/refs.rs            pub fn is_branch_name(root: &Path, name: &str) -> io::Result<bool>
crates/worktree-pool/src/feature.rs   the verb's module:
                                      pub struct FeatureArgs { pub branch: String, pub at: Option<String> }
                                      pub fn feature(root: &Path, args: &FeatureArgs) -> Result<ExitCode, String>
                                      pub(crate) fn feature_worktree(root: &Path, args: &FeatureArgs) -> Result<Made, String>
                                      pub(crate) struct Made { pub(crate) path: PathBuf, pub(crate) commit: String }
                                      pub(crate) fn dir_name(branch: &str) -> String      // each `/` made `+`
                                      pub(crate) fn made_text(made: &Made, branch: &str) -> String
crates/worktree-pool/src/take.rs  target_refusal made pub(crate), with a `why`; pub(crate) const SLOT_CLEAN_WOULD_DELETE: &str
crates/worktree-pool/src/lib.rs   mod feature; pub use feature::{feature, FeatureArgs};
crates/worktree-pool/src/pool.rs  Pool::features(&self) -> PathBuf          // <common>/klarch/features
crates/cli/src/cli/worktree.rs    WorktreeVerb::Feature(WorktreeFeatureArgs), pub struct WorktreeFeatureArgs { branch, at },
                                  Typed::Feature(FeatureArgs), its arm in WorktreeVerb::typed and in run
```

Existing names the work uses: `common_dir`, `add_detached_worktree`, `commit_of`, `list_refs`,
`ignores`, `worktree_prefix` of the `git` library; `Pool::open`, `Pool::worktrees` of the pool, and the refusal of an unignored
`target/` that `take` runs before its first write; `WorktreeVerb`, `Typed`, `WorktreeVerb::typed`
and `run` of `cli`.

## Decided design

### A feature worktree lives at `<common>/klarch/features/<name>` (`thread@feature-worktrees@feature-worktree-home`)

A feature worktree is a linked worktree under git's common directory, beside the slots and outside
`worktrees/`: `<common>/klarch/features/<name>`, `<name>` the branch name with each `/` replaced by
`+` (`thread@feature-worktrees@feature-path-from-branch`). It inherits what `design@worktree-pool@pool-location` measured of a
slot: the checker's walk never meets it, the main checkout's `git status` stays empty, and the
harness grants its agents their tools there. Nested in the main checkout's directory, it reads the
main checkout's `CLAUDE.local.md`, per `design@agent-skills@local-file-one-per-main-checkout`. It
inherits the location's costs too, weighed under D5: a cargo started in it reads the main
checkout's Cargo configuration files, per `design@agent-skills@cargo-configuration-outside-the-pool`,
so a key the branch removes from its own configuration is restored there, the gates of the branch
included; and a user-level `CARGO_TARGET_DIR` sends the builds of every feature worktree to one
directory, as `design@agent-skills@target-dir-sentence` says of slots. A git command of
`git log --oneline main -- .cargo/config.toml` counts the commits of this repository that change its
Cargo configuration file; it printed 4 lines on 2026-12-06.

`EnterWorktree` asks the owner's approval each time it enters a path outside `path@agent-config@worktrees/`,
and Claude Code's documentation says no permission rule suppresses that prompt, `bypassPermissions`
alone skipping it (Readings). So each session approves once, at its entry, D6. The owner reported,
ruling on D6, that this costs little in practice: a branch is created at a moment the owner is
present, usually at a checkpoint table, and the owner would use `bypassPermissions` were the prompt
a bother.

- Decision: feature worktrees under the common directory. Nearest rival: the harness's default
  `.claude/worktrees/<name>`, on a branch `worktree-<name>`. Defeated by: an ignore rule every
  project would need, the ground of `rejected@worktree-pool@pool-in-a-project-directory-with-a-checker-rule`,
  and, for a worktree the harness's `--worktree` makes, a prefix on every branch. The owner reported,
  ruling on D6, that a project that uses Claude Code likely already ignores that directory, which
  makes the ignore rule a small cost, while the rival asks no approval at the entry; so the two
  shapes survive, and the location is a fork's choice: the common directory over
  `path@agent-config@worktrees/`, the owner ranked one approval per session, given at a moment the owner is
  present, below an ignore rule in projects that may lack it and a location computed apart from the
  pool's, which no goal ranks. A directory outside the checkout loses on the permission prompts the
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

1. checks its arguments and `GIT_INDEX_FILE`, before any write, as the other verbs do: a branch
   name `git check-ref-format --branch` refuses is refused, through a function of `git`, before any
   path is computed from it, so that no name reaches outside `features/`;
2. refuses an unignored `target/`, by the check `take` runs before its first write, since the exit's
   `git worktree remove` refuses a worktree holding an untracked `target/`;
3. resolves `--at` to one commit with `commit_of`, by default HEAD of the worktree the command runs
   in, as `take` does;
4. refuses where the branch exists, asked with `list_refs` of `refs/heads/<branch>` and an exact
   match of the name, since `full_ref_name` fails on a revision that names nothing, the answer for a
   branch that is free, measured with git 2.53.0;
5. creates `features/` with its parents, then the worktree's directory with an exclusive create,
   refusing where it exists, as `design@worktree-pool@slot-naming` has `take` create a slot's
   directory: git accepts an existing empty directory, and git creates the branch before it refuses a
   path, so two sessions naming `a/b` and `a+b` at once meet the exclusive create and never git;
6. calls `add_branch_worktree` of `git`, which runs
   `git worktree add --quiet -b <branch> -- <path> <commit>`; where git refuses, as where another
   session created the branch meanwhile, it removes the empty directory step 5 created and returns
   git's reason;
7. prints two lines through the crate's writer: the absolute path of the feature worktree alone,
   then `branch <branch> at commit <full object name>`; warnings on stderr.

Each refusal of steps 1 to 5 is an `Err` that writes nothing, exit 2, as `take`'s refusals before
its first write are, per `principle@exit-code-ladder`: the command could not run on those
arguments. In a project that sits in a subdirectory of its repository, the printed path is the
worktree's top, which `EnterWorktree` takes, and the project's root lies under it at the same
relative path as under the main checkout. The verb takes no `--json`: no installed text reads it.

It is a verb of `worktree-pool`, whose purpose head is argued again: the worktrees a clone keeps
under its common directory for its sessions and its agents. The location is decided once, in
`design@worktree-pool@pool-location`, and computed once, in `Pool::open`.

- Decision: a verb of the tool creates the feature worktree. Nearest rival: the two git commands
  stated in the primer, `git worktree add -b <branch> "$(git rev-parse --path-format=absolute --git-common-dir)/klarch/features/<branch>"`.
  Defeated by: a second copy of the pool's location in every project's instructions, which a later
  change of the location breaks with no check reporting it. The taking in is on the owner's word:
  round R6 took in the verb of the `WorktreeCreate` hook; the session read that word as covering
  the creation of feature worktrees by the tool in both modes (`argument@feature-worktrees@arg-53`);
  the owner agreed to drop the hook in round R9, after the session wrote "The verb stays", and agreed
  on the checkpoint's table in round R10, whose row reads "taken in; no `--hook`". D3 puts that
  reading to the owner.
- Decision: the verb lives in `worktree-pool`. Nearest rival: a crate of its own, which the
  code-split scout signalled, since a feature worktree shares no lease, slot state or take record
  with a slot. Defeated by: such a crate would copy the pool's location or depend on the pool for
  it, so every change of the location would cross the boundary.
- Decision: the directory is created exclusively before git adds the worktree. Nearest rival: a
  check that the path is free, then the add. Defeated by: git accepts an existing empty directory,
  so two sessions could both pass the check, measured by the code-claims review of this spec with
  git 2.53.0 in a scratch repository.
- Decision: the default commit is HEAD of the worktree the command runs in. Nearest rival: HEAD of
  the main worktree. Defeated by: `take`'s default; run from the main checkout, as the primer
  instructs, the two are the same commit.
- Decision: no `--hook` mode. Nearest rival: `--hook`, reading Claude Code's `WorktreeCreate` JSON
  on stdin. Defeated by: it serves a spawn mode no project uses, which the owner confirmed (round
  R9), and its settings entry is a one-time setup with no place a project gets it from,
  `issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`. It was
  measured to work: a `WorktreeCreate` hook placed a worktree at `.git/klarch/features/hooked-x`,
  `claude -w hooked-x` launched the session there, on branch `hooked-x`, and the skill loaded from
  the worktree's copy.
- Decision: the verb's refusals are exit 2. Nearest rival: exit 1. Defeated by: a refusal before
  the first write is a run the arguments refuse, which `principle@exit-code-ladder` gives code 2,
  as `take` does.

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

Claude Code's documentation and the tool's own description add what was not measured: the entry
asks the owner's approval, D6; it moves "project configuration such as `CLAUDE.md` and settings" to
the worktree and clears the sections of the system prompt that depend on the working directory, so
the branch's `CLAUDE.md` may load there; `ExitWorktree` is described as a tool to call when the
user or the project's instructions ask, which the primer's section does (Readings).

So a session started in the main checkout follows the main branch's skills and agents for its
whole life. The owner argued, round R7, for accepting that cost rather than any shape that solves
it, since each such shape carries too many specific conditions of use; and chose, round R8, the
session's shape Y, which adds a mitigation in this repository's root `CLAUDE.md` only:

- a session whose branch changed or added a skill under `path@knowledge-architect@.claude/`, an
  installed skill or one of this repository's own, follows the worktree's copy, read whole with
  Read, instead of the Skill tool's;
- an agent its branch changed or added, dispatched at any step, goes out as a general-purpose agent
  whose brief opens with the worktree's agent file, body included. This departs, for that case, from
  `skill@knowledge-architect-review` and from the sentence of the root `CLAUDE.md`, section
  `instructions@repository-skills`, that dispatch an axis named by an agent as that agent; the
  departure is argued in the root `CLAUDE.md` beside the rule.

The trigger of both is read from the branch's own diff, `git diff --name-only origin/main -- .claude/`.

- Decision: `EnterWorktree` with `path`. Nearest rival: `cd`. Defeated by: the `cd` reverted in one
  run of three, and leaves the root's skills like `EnterWorktree`.
- Decision: no remedy in the installed text for the main branch's copies. Nearest rival: a shape
  that makes the session follow its branch's copies. Defeated by: the owner's argument, round R7,
  above; and the shape that launches the session in the worktree for such branches was withdrawn on
  the owner's argument that a session cannot control how it was launched.
- Decision: the mitigation here only. Nearest rival: no mitigation. Defeated by: a ranking at a
  fork, which no goal ranks: the session ranked the branch's own reviewer judging a branch that
  rewrites it above two more rules in this repository's `CLAUDE.md`, and the owner chose that shape,
  round R8; the ranking stays the session's.
- Reading of `goal@agents-work-without-drift`, D1: the default built is reading A, that until a
  branch merges, the main branch's copy of a skill is the design the project has recorded, which
  changes "only by a change that reverses it on purpose", and the branch is that change. Reading B,
  that the branch's edit is already the recorded design the session must follow, survives the
  goal's words too; against it stands a cost, a remedy in every target project's installed text,
  which ranks no reading of the goal, so the choice is the owner's.

### The main checkout stays on the main branch (`thread@feature-worktrees@main-checkout-state`)

The main checkout holds the main branch, with no uncommitted change, and moves by fast-forward
alone. It is a new ask of the second source of `principle@ask-by-reliance`: the verb's default
commit and the exit rely on it, and no mode serves its absence. The setup skill's list of asks gains
it.

### Every session that commits works so, in every target project, and the primer states it (`thread@feature-worktrees@feature-mandatory-or-opt-in`, `thread@feature-worktrees@skill-placement`, `thread@feature-worktrees@spawned-branch-name`)

The primer gains one section, `## Where a session works`, whose slug repeats this spec's name,
placed right before `primer@branch-commits`, stated for every session of every target project,
with no opt-in:

1. the main checkout stays on the main branch, clean, moved by fast-forward alone;
2. before its first edit, a session started in the main checkout runs `git pull --ff-only` there
   where the project has a remote, then `<command> worktree feature <branch>`, then enters the
   printed path with `EnterWorktree`; every edit, commit, gate and dispatch happens there;
3. the exit, per `thread@feature-worktrees@feature-exit`.

`<command>` is the project's declared command, as the installed text spells every command. The
instruction that a session whose worktree came with a generated name renames its branch
(`thread@feature-worktrees@spawned-branch-name`) is not written, the default of D2: the owner kept
it, round R6, while the hook placed a spawned session's worktree under `features/`; with the hook
dropped, such a worktree is the harness's own, which none of the three points covers.

- Decision: the primer. Nearest rival: a new skill of branch work, holding the worktree's life.
  Defeated by: the owner's argument, round R9, that every session touching the project needs it,
  which `design@agent-skills@primer-limit` supports: today each project writes the same instruction
  in its root `CLAUDE.md`; and a skill loads only at a moment the primer names, so the primer would
  hold a line that points to it anyway.
- Decision: mandatory. Nearest rival: an opt-in. Defeated by: the owner's argument, round R2, that
  no opt-in simplifies how the instructions are written, since an opt-in doubles every instruction
  that depends on where the session works; beside it, the owner's report that the target projects
  are mostly the owner's own, where the owner wants to work so.

### The exit, after the merge (`thread@feature-worktrees@feature-exit`)

Once the branch is ready to land and its merge checks hold:

1. `ExitWorktree` with `action: "keep"`, which returns the session to the main checkout and never
   removes a worktree entered by path;
2. the main checkout's main branch takes the branch's commits by fast-forward: where the project
   merges on a remote, the merge is done there and `git pull --ff-only` follows; where it merges
   locally, `git merge --ff-only <branch>` in the main checkout is the merge itself;
3. `git worktree remove <path>`: git refuses a worktree with a modified or an untracked file, and
   removes one whose only extra files are ignored, `target/` among them;
4. `git branch -D <branch>`: after a rebase merge the branch's commits carry other object names on
   main, so `-d` refuses.

Measured in a scratch repository: `git worktree remove` refused with an untracked `new.txt`, refused
with a modified tracked file, and removed the worktree once only an ignored `target/o` was left.

- Decision: plain git, after the project's merge checks. Nearest rival: a check that every commit of
  the branch has an equivalent patch on main, `git cherry`. Defeated by: the owner's argument, round
  R2, that the session's own judgement and one instruction to delete the worktree would be simpler
  and more reliable; and the session's reasons, `argument@feature-worktrees@arg-27`: git refuses a
  worktree holding uncommitted content, and a merge check such as this repository's merge predicate,
  which compares the pull request's head with `HEAD`, establishes that every commit landed.
- Claude Code's periodic sweep removes, past `cleanupPeriodDays`, worktrees Claude created for
  subagents and background sessions, and leaves one created with `git worktree add` outside
  `path@agent-config@worktrees/` (Readings): a feature worktree, which `git worktree add` creates under
  `features/`, is of the kind it leaves.

### This repository's `CLAUDE.md` follows the procedure (`thread@feature-worktrees@git-workflow-point-2`)

Point 1 of `instructions@git-workflow` gains the feature worktree; point 2's sentence "A branch
that a live worktree has checked out is rewritten only after that worktree is removed" is
reworded to a branch checked out in a worktree other than the one that rewrites it; point 5 runs
`gh pr merge <branch> --rebase` without `--delete-branch`, then the exit of
`thread@feature-worktrees@feature-exit`, then `git push origin --delete <branch>`, in place of
`git checkout main && git pull --ff-only`, and the bullet on a local branch `--delete-branch` left
goes, since the exit deletes the local branch. Step 11 of `skill@klarch-release`, whose
`git checkout main && git pull --ff-only` git refuses in a feature worktree while the main checkout
holds main, runs `git -C <main checkout> pull --ff-only` and reads the tree of the main checkout's
HEAD. The sentence of `instructions@repository-skills` that dispatches an axis named by an agent as
that agent names the mitigation's exception.

- Decision: `gh pr merge` without `--delete-branch`. Nearest rival: keep it. Defeated by: after
  the merge, `gh` deletes the local branch, and checks out the default branch where the branch is
  the current one; what it does in a feature worktree while the main checkout holds main was never
  measured, and the exit deletes the local branch itself, so the remote branch alone needs a command.
- Decision: reword point 2. Nearest rival: keep it. Defeated by: read literally, it forbids every
  amend and fixup inside a feature worktree, where every branch is then checked out.

### Several binaries may act on the pool at once (`thread@feature-worktrees@pool-version-skew`)

No mechanism is built. What a binary does with a file of the pool it cannot read, from
`path@worktree-pool@src/pool.rs` and the documentation of `take` in
`path@worktree-pool@src/take.rs`: a slot state or a take record it cannot read counts as missing,
which leaves the slot without the commit its last take detached it at, so `take` skips the slot
wherever its HEAD reaches a commit no ref reaches, per `design@worktree-pool@take-resets-slot` and
the comment of `path@worktree-pool@src/unrecorded.rs`; a lease
whose text it cannot parse reads as held by another tool, which no take resets. Successive sessions
of different versions already met one pool; only the concurrency is new.

- Decision: no format version in the pool. Nearest rival: a version written into the pool, checked
  by every binary. Defeated by: the behaviour above, where a file a binary cannot read costs at most
  a slot skipped, and never a commit or a lease.

### A feature worktree builds in its own `target/` (`thread@feature-worktrees@feature-build-warmup`)

Each branch pays one cold build in its feature worktree; nothing seeds it. The owner accepted that
cost, round R2, against the 10 to 15 cold builds per branch that reviews needed before the pool.

- Decision: no warmup. Nearest rivals: linking a slot's `target/`, copying it, or reserving a slot
  for the branch. Defeated by: the build's tie to its checkout and a slot's reviewers writing its
  target directory; a copy written whole on a file system with no reflink; and the owner's argument
  on reservation, all stated under Losing alternatives.

## Mapping tables

Empty: the work needs no total function over an existing domain.

## Losing alternatives

- **A patch-id check before removal** (`thread@feature-worktrees@feature-retire-guard`), superseded by `thread@feature-worktrees@feature-exit`:
  withdrawn on the owner's argument, round R2, and the session's reasons of
  `argument@feature-worktrees@arg-27`.
- **Plain git commands for the creation** (`thread@feature-worktrees@feature-verbs-or-text`), superseded by `thread@feature-worktrees@hook-home`: a
  second copy of the pool's location in every project.
- **The location of the skills' copies** (`thread@feature-worktrees@skills-from-which-checkout`) and **a session launched in
  its worktree** (`thread@feature-worktrees@session-launched-in-feature`), superseded by `thread@feature-worktrees@old-copies-on-the-branch`: measured,
  moving leaves the root's copies, and the owner said, round R6, that the owner would probably not
  use the harness's automatic worktrees and would likely avoid them.
- **A launch in the worktree for a branch that changes agent-facing text**
  (`thread@feature-worktrees@launch-in-worktree-departure`), withdrawn: a session cannot control how it was launched (the
  owner's argument, round R7).
- **Linking or copying a slot's `target/`, or reserving a slot for a branch** (rivals within
  `thread@feature-worktrees@feature-build-warmup`): the build is tied to its checkout, a slot's reviewers write its target
  dir, and the copy writes the target whole, since `stat -f` on the common directory printed the
  type `ext2/ext3`, which has no reflink, and `du -sh` printed 5.4 to 6.4 GB for the targets of the
  two largest slots of this repository on 2026-12-06. Reserving a slot loses on the owner's argument,
  round R3, that it is too much machinery; the scope limit to installed text that the same argument
  cited ended when the tool took the task in, and a slot is detached and reset by the next take, per
  `design@agent-skills@branch-work-takes-no-slot`. The owner accepted one cold build per branch,
  round R2, which `thread@feature-worktrees@feature-build-warmup` carries: a feature worktree builds
  in its own `target/`.
- **The harness's own worktrees, `.claude/worktrees/<name>`**: under `thread@feature-worktrees@feature-worktree-home` above,
  lost on the ignore rule every project would need, which
  `rejected@worktree-pool@pool-in-a-project-directory-with-a-checker-rule` already covers, and the
  prefix on every branch; the owner's premise that they lose the shared slots proved false by
  measurement, round R5, so that measurement favoured them.
- **A new skill of branch work**: under `thread@feature-worktrees@skill-placement` above.
  **Steps in the development and review skills**: two skills would each hold steps of an activity
  that is neither's, against `design@agent-skills@one-skill-per-activity`
  (`argument@feature-worktrees@arg-75`).
- **`--hook`**: under `thread@feature-worktrees@hook-home` above.

## Readings

Claude Code's documentation, read 2026-12-06 at `https://code.claude.com/docs/en/`, and measured
with Claude Code 2.1.337:

- `worktrees.md`: `--worktree <name>` makes `.claude/worktrees/<name>/` on a branch
  `worktree-<name>`; `EnterWorktree` with `path` enters a worktree `git worktree list` lists on
  first entry from the launch directory; `ExitWorktree` "will not remove a worktree entered this
  way". "An `EnterWorktree` permission rule or choosing "don't ask again" doesn't suppress this
  prompt; only `bypassPermissions` mode skips it." The periodic sweep "removes worktrees that Claude
  created for subagents and background sessions once they are older than your cleanupPeriodDays
  setting", and leaves one that was created with `git worktree add` outside
  `path@agent-config@worktrees/`.
- `tools-reference.md`: a `path` outside `path@agent-config@worktrees/` "prompts for your approval
  before entering"; the move takes "the session's working directory, write access, and project
  configuration such as `CLAUDE.md` and settings to that location". The tool's own description in
  the session, Claude Code 2.1.337: `ExitWorktree` takes `action`, `"keep"` or `"remove"`, and is
  called when the user asks; `EnterWorktree` is used when the user or the project's instructions
  direct it.
- `skills.md`: project skills load from the project's skills directory "in the directory where you start it and
  in every parent directory up to the repository root"; measured: the set does not change after
  `cd` or `EnterWorktree`.
- `remote-control.md`: the spawn mode `same-dir`, the default: "sessions share one copy of your
  files, so their edits can conflict".

These readings and the measurements of the harness go to a grounding file of `agent-skills`, per
the harvest; the heads that lean on them cite it.
- `hooks.md`: a `WorktreeCreate` hook replaces the default git behaviour and prints the path as its
  last stdout line; measured to accept a path under `.git/`. Recorded in this spec alone, since
  `--hook` is not built.

## Premortem

| # | cause | thread it stresses | verdict |
| --- | --- | --- | --- |
| 1 | a session edits in the main checkout before making its worktree, and two sessions mix their changes there | `thread@feature-worktrees@skill-placement`, `thread@feature-worktrees@feature-mandatory-or-opt-in` | dropped: a slip against the primer's instruction, which is its guard, and not silent, since the other session's `git status` shows changes it did not make; no tripwire |
| 2 | a release of Claude Code changes `EnterWorktree`, such as refusing a path outside `path@agent-config@worktrees/` | `thread@feature-worktrees@session-enters-feature` | dropped: not silent, since the call fails and the work stops there; no tripwire |
| 3 | abandoned feature worktrees accumulate under `<common>/klarch/features/`, each with a `target/` | `thread@feature-worktrees@feature-exit` | dropped: its evidence is the machine's disk alone, which reaches no occasion that reads the tripwires, and the owner sees it |
| 4 | the main checkout is not on the main branch when `feature` runs, so the branch starts from another commit | `thread@feature-worktrees@feature-default-commit`, `thread@feature-worktrees@main-checkout-state` | a claim of step 2: the verb prints the commit it used; the rebase check before the review catches the rest |
| 5 | two sessions run `feature` with one branch name at once | `thread@feature-worktrees@hook-home` | a claim of step 2: the second call fails and writes nothing |
| 6 | a later change moves the pool out of git's common directory | `thread@feature-worktrees@reviewer-pool-shared` | a claim of step 2, with its test: `take` run in a feature worktree leases a slot under `<common>/klarch/worktrees/`; the new heads list `design@worktree-pool@pool-location` under **Relies on** |
| 7 | a session follows the Skill tool's copy of a skill its branch changed | `thread@feature-worktrees@old-copies-on-the-branch` | dropped: a slip, which the review of that branch reports |

## Acceptance criteria

None: every check only the built code can apply is a claim of the step that builds it.

## Implementation sequence

### Step 1: `add_branch_worktree` and a branch name's check in `git`

Builds, in `path@git@src/worktree.rs`, `add_branch_worktree(root, path, branch, commit)`: refuses
under `GIT_INDEX_FILE` as its siblings do, runs `git worktree add --quiet -b <branch> -- <path> <commit>`,
carries git's reason on failure; and, in the module of `git` that holds `full_ref_name`, a function
that asks `git check-ref-format --branch <name>` whether a name is a valid branch name, its name
chosen at its writing. Its module documentation and the crate documentation of `path@git@src/lib.rs`
drop "a pool of worktrees needs" for the worktrees knowledge-architect's tools keep.

Claims:

- `add_branch_worktree` adds a worktree at `path` on a new branch `branch` at `commit`: a unit test
  over a scratch repository reads `git worktree list --porcelain`; shown to fail against an
  implementation that adds a detached worktree, by `cargo x mutate`;
- it fails with git's reason, writing no branch and no worktree, where `branch` exists: a unit test;
  shown to fail against an implementation that passes `-B`;
- it adds the worktree into an existing empty directory: a unit test, the guard of the order step 2
  relies on;
- the name check accepts `feat/x` and refuses `..`, `a..b` and a name starting with `-`: a unit test;
  shown to fail against an implementation that skips `--branch`.

Fails alone on: a worktree added on the wrong branch, or detached.

### Step 2: the verb `feature`

Builds `path@worktree-pool@src/feature.rs` with the seven steps of the decided design,
`Pool::features` in `path@worktree-pool@src/pool.rs`, the `mod` and `pub use` lines of
`path@worktree-pool@src/lib.rs`; in `path@cli@src/cli/worktree.rs`, `WorktreeVerb::Feature` with
`WorktreeFeatureArgs`, `Typed::Feature`, and their arms in `WorktreeVerb::typed` and `run`; in
`path@cli@README.md`, the usage block, the row of the exit-code table for `worktree feature`, and
its `## worktree` section. It updates the texts the rewrite of
`thread@feature-worktrees@feature-in-pool-or-apart` repairs, listed under "What is already
decided", but the root `CLAUDE.md` row, and the texts of the widened `design@worktree-pool@pool-location`:
the section "What it needs" of `path@worktree-pool@README.md` and the module documentation of
`path@worktree-pool@src/pool.rs`. The changelog entries of the crates whose interface a consumer
meets the change through, per `design@knowledge-architect@entry-owning-component`.

Claims:

- the verb makes `<common>/klarch/features/<name>` on a new branch at HEAD of the worktree it runs
  in, and prints the absolute path, then `branch <branch> at commit <sha>`: a unit test, `/` in the
  branch name giving `+` in the directory; shown to fail against an implementation that keeps `/`,
  by `cargo x mutate`;
- it refuses, writing nothing, where the branch exists, where the path exists, where the name is not
  a valid branch name, and where `target/` is not ignored: a unit test per case, the second call of
  two naming one branch included; each shown to fail against an implementation that skips the
  check;
- the directory is created exclusively: a unit test where an empty directory already sits at the
  path, which the verb refuses with no branch created; shown to fail against an implementation that
  only checks for a non-empty directory;
- where git refuses after the directory was created, the directory is removed: a unit test that
  creates the branch between the check and the add through a test seam, or, where no seam fits the
  module, a recorded reason why the case cannot be tested;
- `take` run in a feature worktree leases a slot under `<common>/klarch/worktrees/`: a unit test;
  shown to fail against an implementation of `Pool::open` that roots the pool at the worktree's top
  level;
- `list` and `prune` neither list nor touch a feature worktree: a unit test with a feature worktree
  beside a free slot;
- each field of `worktree feature` reaches the typed function: a unit test of `WorktreeVerb::typed`,
  as the tests of the other verbs do.

Fails alone on: a wrong path, a write after a refusal, a feature worktree listed or pruned as a
slot.

### Step 3: the installed text

Builds the primer's section of `thread@feature-worktrees@feature-mandatory-or-opt-in`, its title,
its slug and its place as stated there, in the source of the primer under
`path@agent-skills@content/`; the ask in the setup skill's list,
`skill@knowledge-architect-setup@asks-of-a-project`, with its line in that skill's paragraph on
verifying each ask the check does not judge; the changelog entry of `agent-skills`, with a Migration
entry that names the new ask, per `design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`,
and tells a project to remove any restatement in its root `CLAUDE.md` of where its sessions work;
then `cargo klarch install-agent-skills`. Written under
`skill@knowledge-architect-agent-configuration`, read whole, as `path@agent-skills@CLAUDE.md` says.

Claims: the installed primer holds the three points of `thread@feature-worktrees@feature-mandatory-or-opt-in`, each command
spelled with the declared command; read whole against that section, by the review's
agent-facing-text axis.

Fails alone on: an instruction a session cannot follow with what an installing project holds.

### Step 4: this repository's agent configuration

Builds points 1, 2 and 5 of `instructions@git-workflow` as `thread@feature-worktrees@git-workflow-point-2`
states them, the exception in the sentence of `instructions@repository-skills`, the mitigation of
`thread@feature-worktrees@old-copies-on-the-branch` with the argument of its departure beside it, and
step 11 of `skill@klarch-release`. Written under `skill@knowledge-architect-agent-configuration`,
read whole.

Claims: read whole against `thread@feature-worktrees@git-workflow-point-2` and `thread@feature-worktrees@old-copies-on-the-branch`, by the review's
agent-facing-text axis.

Fails alone on: a rule that contradicts the primer's section.

### Step 5: the conforming edits

Brings two heads to the rules, per `skill@knowledge-architect-planning@cutting-steps-and-slices`, on
the drafts of the design-record auditor dispatched on the heads this work touches:
`design@knowledge-architect@worktree-pool-and-klarch-worktree-names`, its list of verbs replaced by
a pointer to the heads of `register@worktree-pool@design` that decide them; and
`design@knowledge-architect@printed-output-internal-unless-named`, retitled to the rule its body
argues. The retitled head is judged alone by the auditor briefed to check, before the step's commit.
The correction of `design@knowledge-architect@pool-component`'s dependency ground goes with its
rewrite at the harvest, since that rewrite writes the head anew.

Fails alone on: a head whose text after the edit decides what it did not decide before.

### Step 6: the harvest

Per the Harvest section.

## Order rationale

- Step 1 before step 2: the verb calls the functions.
- Step 2 before step 3: the primer names a verb that must exist in the binary the project runs.
- Step 3 before step 4: this repository's `CLAUDE.md` adds to the primer's section and departs from
  the review skill, so the installed text it adds to comes first.
- Step 4 before step 5: the conforming edits touch the record alone, after every text the work
  changes is written.
- Step 5 before step 6: the harvest writes into heads that conform.

## Defaults awaiting the owner

Each is built as its default. The owner ruled on all six after the plan review: D1 to D5 accepted;
D6 agreed on its default, with the two facts the owner reported recorded beside it and in the
sections it bears on.

- **D1, the reading of `goal@agents-work-without-drift`** (`thread@feature-worktrees@old-copies-on-the-branch`). The record
  search graded the goal `conflicts` and put the choice of reading to the owner. Default: reading A,
  that until a branch merges the main branch's copy of a skill is the recorded design, so a session
  that follows it while its branch rewrites it does not drift; nothing is added to the installed
  text. Rival: reading B, that the branch's edit is already the recorded design, which would put a
  remedy in every target project's installed text.
- **D2, the instruction to rename a generated branch name** (`thread@feature-worktrees@spawned-branch-name`). The owner
  kept it, round R6, "I or another target project could want to use it later", while the hook placed
  a spawned session's worktree under `features/`. With the hook dropped, round R9, a spawned
  session's worktree is the harness's own, `.claude/worktrees/<name>` on `worktree-<name>`, which
  neither the creation nor the exit of the primer's section covers, and `goal@only-needed-instructions`
  gives no instruction to a case no project has. Default: the instruction is not written. Rival:
  write it, for a spawned session that renames its branch and works in the harness's worktree.
- **D3, the tool's taking in of the creation of feature worktrees** (`thread@feature-worktrees@hook-home`). Round R6 took in
  the verb of the `WorktreeCreate` hook; the session read it as covering creation in both modes, and
  the owner agreed to drop the hook in round R9 and agreed on the checkpoint's table in round R10.
  Default: the verb without `--hook` is taken in, on those words. Rival: the creation stays two git
  commands in the primer, the work then being installed text only.
- **D4, the parallel sessions as a goal** (`criterion@feature-worktrees@slots-shared`). The owner asked for several
  sessions, 2 to 5, working in parallel from one checkout and sharing the review slots, rounds R1
  and R2; no goal states it. Default: no goal; the agent-skills head of the procedure records it as
  the owner's report of expected use, open to challenge. Rival: a goal, drafted under
  `skill@knowledge-architect-goal-setting`, which every later design would then follow.
- **D5, the location's costs for Cargo** (`thread@feature-worktrees@feature-worktree-home`). A cargo run in a feature
  worktree reads the main checkout's configuration files, so a key a branch removes is restored
  for its gates; 4 commits of this repository ever changed its Cargo configuration file, and the
  blocking CI runs from a clean checkout. A user-level `CARGO_TARGET_DIR` sends every feature
  worktree's builds to one directory. Default: both accepted, stated in the new worktree-pool head
  of the verb. Rival: a worktree outside the main checkout, which loses on the permission prompts of
  `design@worktree-pool@pool-location`, or an instruction per build to set the target directory.
- **D6, one approval per session at its entry** (`thread@feature-worktrees@session-enters-feature`), found after the
  discussion closed. `EnterWorktree` asks the owner's approval for a path outside
  `path@agent-config@worktrees/`, and no permission rule suppresses it. Default: accepted, the location kept.
  Rival: feature worktrees under `path@agent-config@worktrees/`, where the entry asks nothing, at the cost of
  the ignore rule every project would need, which
  `rejected@worktree-pool@pool-in-a-project-directory-with-a-checker-rule` covers. Ruled: the default,
  on the owner's reports that a project that uses Claude Code likely already holds that ignore rule,
  that a branch is created while the owner is present, usually at a checkpoint table, and that
  `bypassPermissions` remains where the prompt bothers; the location stays a fork's choice, stated
  in `thread@feature-worktrees@feature-worktree-home`'s section.

## Harvest

The slugs the harvest chooses are recorded in its commit message, beside the threads they carry.

| what | threads | durable home | slugs |
| --- | --- | --- | --- |
| the layout widened with `features/` | `thread@feature-worktrees@feature-worktree-home`, `thread@feature-worktrees@reviewer-pool-shared` | `design@worktree-pool@pool-location`, rewritten in place, the location of `features/` against `path@agent-config@worktrees/` recorded as the owner's ranking at a fork, with the owner's reports of D6; its costs name `issue@worktree-pool@a-package-created-in-a-directory-of-the-pool-joins-the-main-checkout-s-workspace` | #feature-worktree-home and #reviewer-pool-shared → `design@worktree-pool@pool-location` |
| the verb `feature`: its path, its order of writes, its refusals, its output, its default commit, its own `target/`, no `--hook`, the costs of D5 | `thread@feature-worktrees@hook-home`, `thread@feature-worktrees@feature-default-commit`, `thread@feature-worktrees@feature-path-from-branch`, `thread@feature-worktrees@feature-build-warmup` | a new head of `register@worktree-pool@design`, **Relies on** `design@worktree-pool@pool-location`, citing the rejected entries of the last row but one | each → the new head |
| no format version in the pool | `thread@feature-worktrees@pool-version-skew` | a new head of absence of `register@worktree-pool@design` | #pool-version-skew → the new head |
| the purpose of the pool argued again, its dependency ground corrected | `thread@feature-worktrees@feature-in-pool-or-apart` | `design@knowledge-architect@pool-component`, rewritten in place; the root `CLAUDE.md` row of `worktree-pool` | #feature-in-pool-or-apart → `design@knowledge-architect@pool-component` |
| every session that commits works in a feature worktree, stated in the primer, and the main checkout kept on the main branch; the owner's report of expected use, per D4 | `thread@feature-worktrees@feature-mandatory-or-opt-in`, `thread@feature-worktrees@skill-placement`, `thread@feature-worktrees@main-checkout-state` | a new head of `register@agent-skills@design`, **Relies on** `design@worktree-pool@pool-location` | each → the new head |
| a session enters with `EnterWorktree`, one approval per session per D6, with the owner's reports of D6 as premises attributed to the owner | `thread@feature-worktrees@session-enters-feature` | a new head of `register@agent-skills@design`, test 3, citing the grounding file and the rejected entry of `cd` | #session-enters-feature → the new head |
| the exit | `thread@feature-worktrees@feature-exit` | a new head of `register@agent-skills@design`, test 3, citing the rejected entry of the patch-id check | #feature-exit → the new head |
| no remedy in the installed text for the main branch's copies, on reading A per D1 | `thread@feature-worktrees@old-copies-on-the-branch` | a new head of `register@agent-skills@design`, citing the grounding file | #old-copies-on-the-branch → the new head |
| the rename instruction not written, per D2 | `thread@feature-worktrees@spawned-branch-name` | the harvest's commit message, since no text states it | — |
| the Claude Code documentation and the harness's measurements | `thread@feature-worktrees@session-enters-feature`, `thread@feature-worktrees@old-copies-on-the-branch`, `thread@feature-worktrees@feature-exit` | a grounding file of `agent-skills`, `planned@agent-skills@docs/grounding/claude-code-worktrees.md`, as `path@agent-skills@docs/grounding/claude-code-memory.md` is | — |
| the heads touched | the threads above | `design@agent-skills@slot-users`, its title's limits; `design@knowledge-architect@printed-output-internal-unless-named`, the printed path; `design@knowledge-architect@scratch-worktree-outside-git-rules`, a feature worktree inside every Git rule; `design@agent-skills@primer-limit`, the new member; `principle@ask-by-reliance` and `principle@a-tool-s-writes-lose-nothing-the-project-wrote`, their lists of what the rule admits today; `design@knowledge-architect@owner-pushes-the-release-tag`, the release step's command | — |
| the mitigation and its departure from the review skill | `thread@feature-worktrees@old-copies-on-the-branch` | this repository's root `CLAUDE.md`, beside the rule: a decision stated by one text, whose reason lives in that text | — |
| the losing alternatives | every ruled-out, withdrawn and superseded thread, and the rivals within decided threads | judged by `skill@knowledge-architect-decision-recording@losing-alternatives`; candidates for `rejected` entries: `--hook` and a removal verb with a patch-id check, each a command-line change; `cd`, lost on a measurement; a feature worktree's `target/` seeded from a slot's, lost on the build's tie and a measurement; the harness's worktrees gain none, since `rejected@worktree-pool@pool-in-a-project-directory-with-a-checker-rule` covers their defeat | at their writing |
| the job count across takes | `thread@feature-worktrees@jobs-across-sessions` | an issue of `register@worktree-pool@issue`, kind `design`: builds from several sessions' takes exceed the bound of `design@worktree-pool@build-jobs-bound`; what would close it: a job count over every live lease | — |
| the scout's signal on `path@worktree-pool@src/pool.rs` | none | an issue of `register@worktree-pool@issue`, kind `design`, its re-entry point the design of the next work that changes that module | — |

## Later consequences

- A project that spawns sessions in harness worktrees reopens `thread@feature-worktrees@hook-home`: `--hook` was measured to
  work, and `issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`
  then needs its answer.
- A skill of branch work, when
  `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing` is designed,
  may take the primer's section, the primer keeping a pointer.
- The job count across takes, by the issue the harvest opens.
- The procedure removes the cause of
  `issue@transcript@list-branch-lists-a-session-that-did-no-work-on-the-branch` for the sessions
  that follow it, a shared main checkout moving under an earlier session; the issue stays open for
  the sessions that do not.
