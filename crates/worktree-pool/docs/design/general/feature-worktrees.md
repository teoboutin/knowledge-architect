# Feature worktrees

## Feature worktrees share the principal checkout's pool `subject:feature-worktrees-under-the-common-directory`

Place new feature worktrees at `<pool>/features/<name>`, beside the slots, per
`design@worktree-pool@pool-location`. A session enters its feature worktree by
changing to the directory printed by `klarch worktree feature`. A pool query
from there must reach exactly the same slots as one from the principal checkout.

Using the harness's .claude/worktrees/ would require a separate
location policy. On 6 December 2026 the Claude Code documentation described
`--worktree` as prefixing branch names with `worktree-`. Entering
an existing worktree through `EnterWorktree` also interfered with
access to the shared pool in a historical trial.

Keeping feature worktrees inside the principal checkout lets a session
change into one without leaving the project's working directory.
In a Claude Code 2.1.337 trial a directory change outside the session's
working directories lasted only one call. Adding the directory with
`--add-dir` made it persist.

- `relies-on` `grounding@harnesses@claude-worktree-entry`
  The choice of `cd` over the native entry tool depends on access to
  the pool. The cost of other locations depends on directory handling.

A transcript can outlive the worktree. Give the caller both possible paths,
including `<common>/klarch/features/<name>`, even after removal. A directory name
alone can match two branches, as recorded in
`issue@worktree-pool@two-branch-names-share-one-feature-worktree-directory-once-the-first-is-removed`.

The original tradeoff also included a concern that work outside the
checkout might require repeated permissions. We have no measurement
of those prompts for ordinary shell use. The approval requirement
for `EnterWorktree` concerns a separate operation.

We accepted the cost of inheriting Cargo configuration from the principal
checkout. A branch that removes a key can still build with
that key locally. A clean checkout in CI tests the branch without the
principal checkout's configuration.

- `relies-on` `design@worktree-pool@pool-location`

## `klarch worktree feature` makes a feature worktree on a new branch `subject:feature-worktree-verb`

`klarch worktree feature <branch> [--at <commit>]` makes a linked worktree at
`<pool>/features/<name>`, per `design@worktree-pool@feature-worktrees-under-the-common-directory`.
It creates the branch at the requested commit or the caller's HEAD. Each `/` in the
branch becomes `+` in the directory name.

A refusal exits 2, per `design@cli@exit-code-ladder`. Check the following before creation.

- Ask `git check-ref-format --branch` before computing the path so no name reaches outside
  `features/`. Refuse `@` too. In a scratch repository with Git 2.53.0,
  `git worktree add -b x -- <dir>/@ HEAD` exited 255 after creating `refs/heads/x`.
- Refuse `GIT_INDEX_FILE` because the checkout would run against another index. Require
  ignore coverage for the pool and for `target/` in the caller's worktree.
- Require a commit and an unused branch. Check the destination in both layouts so an
  older worktree with the same encoded name remains intact.

Reserve the encoded name under `<common>/klarch/features/` first so an old
binary cannot create an alias. Create the directory exclusively under
`<pool>/features/` before invoking
`git worktree add -b`. The parent directory can already have been made when the
exclusive create detects a collision. What a failed run removes is
`design@worktree-pool@a-failed-feature-run-leaves-nothing-of-its-own`. Print the absolute
path alone on the first line for the session to use, then
`branch <branch> at commit <sha>`. Both lines are internal, per
`design@knowledge-architect@printed-output-internal-unless-named`. A feature worktree
holds no lease, slot state or take record.

The owner requested this capability. Instructions that compute the location
and run `git worktree add -b <branch>` would duplicate the path policy in every
project. A change to `design@worktree-pool@pool-location` could then leave those
instructions pointing to the wrong directory without a check reporting it.

- **The exclusive create before the add**, as `design@worktree-pool@slot-naming` has `take` create a
  slot's directory: git accepts an existing empty directory, and creates the branch before it
  refuses a path, measured with git 2.53.0 in a scratch repository, where
  `git worktree add -b a -- <empty> HEAD` over an existing empty directory exited 0, and
  `git worktree add -b b -- <full> HEAD` over a directory holding a file exited 128 with
  `refs/heads/b` made, so a check that the path is free lets two runs naming `a/b` and `a+b` share
  one directory.
- **`+` for `/`**: a nested directory would be left empty by `git worktree remove` of its last
  worktree, and the exclusive create refuses the second of `a/b` and `a+b`.
- **HEAD of the worktree it runs in** by default, as `take` does: from the main checkout, which holds
  the main branch per setup guidance, that is the main branch's
  head.
- **The refusal of an unignored `target/`**, asked in both worktrees: `git worktree remove` refuses a
  worktree holding an untracked file, so a build no rule ignores would block the removal.
- **No mode reads a harness's hook input**, per `design@worktree-pool@feature-worktree-takes-no-hook-input`,
  and **the worktree builds in its own `target/`**, per
  `design@worktree-pool@feature-worktree-builds-in-its-own-target`.
- **No verb removes a feature worktree**: removal stays with Git, and the session's exit does it, per
  session guidance. git refuses to remove a worktree holding uncommitted content, and the project's
  checks before a merge establish that every commit landed, so plain git after those checks loses
  nothing. A verb that removed the worktree and its branch after checking, with `git cherry`, that
  every commit of the branch has an equivalent patch on the main branch would be wrong where it
  matters most: `git cherry` compares patch identifiers, so it reports as not landed a commit whose
  patch a rebase merge changed in resolving a conflict, measured with git 2.53.0 in a scratch
  repository, where a branch's commit rebased with a conflict resolved and fast-forwarded onto the
  main branch was printed with `+` by `git cherry main <branch>`.


- `relies-on` `design@worktree-pool@feature-worktrees-under-the-common-directory`
- `relies-on` `design@cli@exit-code-ladder`

## A failed feature command removes only its own unchanged checkout and branch `subject:a-failed-feature-run-leaves-nothing-of-its-own`

Where git refuses the `git worktree add -b` of `design@worktree-pool@feature-worktree-verb`, the run
removes the worktree's directory it created, still empty. If checkout finishes with an unexpected branch, commit, hidden entry or
tracked change, keep the checkout for investigation. Verify the symbolic
target even when both branches reach the requested commit. Three other failures
come after git made the worktree and the branch: git failing after its checkout, as a failing
`post-checkout` hook makes it, measured with git 2.53.0 and taken again by the test
`a_failure_of_git_after_it_made_the_worktree_removes_it_with_its_branch` of
`path@worktree-pool@src/feature.rs`; a `target/` no rule ignores in the new
worktree, at its commit, which an `--at` commit or a rule held uncommitted in the worktree it runs
in leaves unignored, and which git cannot tell before the checkout exists; and a stdout that cannot
be written. On each it attempts to remove the worktree and the branch while it still points at the commit it
made it at, since a branch moved since then holds commits the run did not write, per
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`; it exits 2, and names anything a
removal left. Keep a worktree with hidden index entries, tracked changes or a changed HEAD, and its
branch, for inspection: a feature worktree is no slot and no release relinquished what it holds,
so the disposal of `design@worktree-pool@release-relinquishes-the-slot` never reaches it. The rival, keeping what git made and
naming it in the error, loses: the next run under the same name is refused by the branch and the
path it left, and a session would then need `git worktree remove` and `git branch -D`, which would require establishing that the branch has no work to lose.

- `relies-on` `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`

## `klarch worktree feature` reads no harness's worktree hook input `subject:feature-worktree-takes-no-hook-input`

The verb has no mode that reads the JSON of Claude Code's `WorktreeCreate` hook on stdin, which would
make the feature worktree of a session the harness spawns in a worktree of its own. Such a mode,
`--hook`, would make the feature worktree under the name the hook gives and print the path; it was
measured to work, a hook placing a session's worktree at `.git/klarch/features/hooked-x`. It is not
kept: the owner reported that, with remote control, the owner would probably not use the harness's
automatic worktrees; no project is known to use the spawn mode it serves; and its settings entry is
a one-time setup with no place a project gets it from,
`issue@methodology@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`. The owner also
reported that the owner or another target project could want to use that spawn mode later: a
project that comes to use it reopens this head.

## A feature worktree builds in its own `target/`, which nothing seeds `subject:feature-worktree-builds-in-its-own-target`

Each feature worktree builds in its own `target/`, from cold at the branch's first build. One cold
build per branch is small next to the usually 10 to 15 cold builds per branch that reviews needed before the
pool, as the owner reported. A target seeded from a slot loses: a build is tied to its checkout,
per `design@knowledge-architect@a-build-is-tied-to-its-checkout`, so the seeded build rebuilds. A
slot reserved for the branch loses too: it would add to the pool a lease held for a branch's life, a second kind of lease that `take`,
`release`, `list` and `prune` would each tell from a reviewer's, to save that one cold build, while
a slot is reset by its next take. Its cost: a
user-level `CARGO_TARGET_DIR` sends every feature worktree's builds to one directory. The rival, an instruction at each build to
set the target directory, loses: the session ranked one build command in every checkout above
keeping the builds of a user who sets that variable apart, which no goal ranks.

- `relies-on` `design@knowledge-architect@a-build-is-tied-to-its-checkout`

## The pool's files carry no format version `subject:pool-holds-no-format-version`

No file of the pool states the version of the format it was written in, and no binary checks one,
though binaries of two versions of knowledge-architect may act on one pool at once, as sessions
running in their own feature worktrees, each with the binary its branch builds, do. A binary that
cannot read a file of the pool degrades to a skip: missing or unreadable ownership or lease
information precludes reclamation, so `take` and `prune` skip a slot whose state, take record or
marker they cannot read, per `design@worktree-pool@take-resets-slot`; a lease whose text it cannot
parse reads as held by another tool, which no take resets. The pool no longer asks which commits
only a slot's HEAD reaches, since a release relinquishes them, per
`design@worktree-pool@release-relinquishes-the-slot`, so an unreadable record no longer guards a
commit. An older binary that still skips dirty slots keeps more than the contract asks, and loses
nothing. The nearest rival writes a version into the pool and has every binary check it; it loses
because the behaviour above costs at most a skipped slot, never a lease, and never a byte a release
did not relinquish.

- `relies-on` `design@worktree-pool@take-resets-slot`
- `relies-on` `design@worktree-pool@release-relinquishes-the-slot`
