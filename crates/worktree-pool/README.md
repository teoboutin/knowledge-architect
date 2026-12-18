# knowledge-architect-worktree-pool

One clone shares a pool of detached Git worktrees. A take leases one slot per agent
at a common commit and gives each a scratch directory, build directory and job count.
The slot keeps its build between leases. A session can also create a linked worktree
on a new branch for its own work.

**A release gives up everything in the slot but its build directory.** The next take of
the slot, or a prune of it once it is old enough, discards its tracked and staged edits,
commits made on its detached HEAD, a record of an unfinished `cargo x mutate` run, and
every untracked or ignored file but the assigned target directory. This applies to every
slot, including slots made by an earlier version and slots taken by hand. Before
releasing, keep findings in the report or the take's scratch directory, and move work
worth keeping to a branch. Before upgrading, move any work still kept in an existing slot:
the first take or prune by the new version can discard it at once, whichever version
made the slot or still uses the clone.

A project that uses knowledge-architect names the package `knowledge-architect` alone, whose binary `klarch` offers the
command `worktree`, and never names this crate. It is internal, not intended for use outside knowledge-architect, per
`design@knowledge-architect@this-repository-s-consumer-interface`; its API is at <https://docs.rs/knowledge-architect-worktree-pool>.

## Who it serves

knowledge-architect serves one kind of project, a target project, defined by the five conditions of
`goal@serves-one-kind-of-project`, and asks more of it, among which that the project is a git repository; nothing is
guaranteed outside these conditions, or where an ask is not followed.

## What it asks of a project

**Put /.knowledge-architect/worktrees/ in the project's `.gitignore`.**
The pool creates working files under `path@agent-config@worktrees/` at the
principal checkout root, even when called from a linked worktree. If the project
is in a subdirectory, add that same line at the checkout root too. Before allocating,
the tool checks the literal line and effective coverage in the principal checkout
and refuses tracked files under the pool.

Use this version to list and prune a mixed pool. Older versions see only the old
layout and can fail to prune when a regular file reserves a name for a new take.

**The project's ignore files, or the clone's `.git/info/exclude`, ignore `target/`.** A build in a slot writes its output
there, and the history commands and the `clean` gate run in the slot judge its checkout clean only where that output is ignored
under the rules a commit can hold and the clone's own exclude file, while the per-user ignore file is pinned away. So `take`
asks git whether `target/` is ignored, in the worktree it runs in before it writes anything, and in each slot at the commit
taken before it cleans it, and refuses otherwise, naming the rule to add: `/target/` in the project's `.gitignore`, as
`cargo new` writes `/target` there, or in `.git/info/exclude`. `feature` asks the same, in the worktree it runs in and in the new worktree at
its commit, since `git worktree remove` refuses a feature worktree holding an untracked build. A project that runs neither
meets no refusal.

## What it needs

- **`git` 2.36 or newer** on the path for NUL-terminated worktree listings. The checker already requires 2.38.
- **A project inside a Git worktree.** Under the pool directory, `slots/<n>` holds
  a detached worktree, `features/<name>` a session's checkout and
  `scratch/<take id>/<agent>` an agent's scratch files. The clone's common Git
  directory holds slot state and take records under `klarch/`. Older slots, features
  and reports can still live there. Use the paths the command prints. Leave the
  reservation files there so older binaries cannot allocate the same number or id.
- **`GIT_INDEX_FILE` unset**: every verb refuses to run while it is set, as under a commit hook, since a worktree operation
  belongs to no commit.

## What a program does with it

Call one function per verb with the project's root and its arguments; each prints as it works and returns its exit code.

- `take`, with `TakeArgs`: one slot per agent, at one commit, HEAD by default. It prints the take id, then per agent its slot
  number, the slot's path, the target directory to export as `CARGO_TARGET_DIR`, the scratch directory and the job count to
  export as `CARGO_BUILD_JOBS`, the machine's parallelism divided by the number of agents; with `json`, one JSON object. A
  free slot is reclaimed whole: its `cargo x mutate` record is removed, its index and tracked files are reset to the commit,
  hidden entries included, and every untracked or ignored file but the assigned target directory is deleted. A slot whose
  ownership, identity or lease cannot be verified, that is attached to a branch, holds an unfinished Git operation, a sparse
  checkout, per-worktree configuration or a Git lock, whose target directory is a link or holds a tracked path, or that a
  checkout hook leaves in an unexpected state, is skipped, and a lease older than 24 hours is reported, each on stderr. A
  kept target directory may hold an earlier lease's build, a mutant's included: rebuild through Cargo before treating a
  binary as evidence. Where git fails after it made a new slot's
  worktree, as a failing `post-checkout` hook makes it, the take is refused, names git's error, and
  removes that worktree, or names why git refused its removal. An agent's entry is `<name>` or `<name>=<kind>`, read by
  `parse_agent`; a kind prefers a free slot whose last take had it.
- `release`, with `ReleaseArgs`: the leases of one take, or of named slots of it, giving up each slot's contents to the next
  take; `ReleaseArgs::Force` ends the leases of named slots whoever holds them, which the owner decides, since the holder may
  still run. A take id is read by `parse_take_id`,
  which refuses any other shape than the one `take` prints.
- `list`, with `ListArgs`: each slot, its lease, its last take, kind and use, and the size of its `target/`; each take
  directory and its age.
- `prune`, with `PruneArgs`: the free slots and the take directories unused for a number of days, never a leased slot nor a
  take directory whose take holds a lease. A slot is removed whole, whatever it holds, once its identity is verified; a slot
  that cannot be verified is skipped and reported. A take directory can hold a report's only copy, so the owner decides it.
- `feature`, with `FeatureArgs`: a feature worktree at `features/<name>` in the pool, `<name>` the branch with each `/`
  written `+`, on a new branch at one commit, HEAD by default. It prints the worktree's absolute path alone on the first line,
  then `branch <branch> at commit <sha>`. It refuses, writing nothing, a name `git check-ref-format --branch` refuses or
  whose directory would be `@`, a branch that exists, a path that exists, and a `target/` no rule ignores, since
  `git worktree remove` refuses a worktree that holds an untracked build. Where `target/` is ignored in the worktree it runs
  in but not in the new worktree at its commit, where git fails after its checkout, as a failing `post-checkout` hook makes
  it, or where its output cannot be written, it attempts to remove the worktree and its unchanged branch.
  It reports what remains. Inspect any checkout with hidden index entries, changed files, a different
  branch or an unexpected commit before deciding what can be removed. No verb removes a feature worktree, nor lists, prunes or leases one: `git worktree remove`
  and `git branch -D` do, once its branch has landed.
- `feature_path` returns the registered feature path or the proposed path for a
  new feature. It refuses ambiguous registrations or a conflicting branch.
  `feature_paths` gives transcript search both possible paths for a branch,
  including a path whose worktree has been removed. Neither function prints.

For a separate project inside an agent's scratch directory, run
`klarch init child --vcs git` there. The new Git repository lets the checker
see the child project's files. The enclosing repository ignores the whole pool.

Each scratch directory a take makes holds a `Cargo.toml` that holds `[workspace]` and `resolver = "2"` alone, so a package made
there with `cargo new <name>` joins that workspace and leaves the main checkout's `Cargo.toml` and `Cargo.lock` as they are.
`cargo init` in the scratch directory itself refuses, since it holds that manifest, and so does a cargo command that names a
package of the project, such as `cargo klarch`: run it in the agent's slot. No verb deletes a scratch directory but `prune`. Every path printed is absolute, as the system writes it.

Why it is shaped this way is `register@worktree-pool@design`.

## Programmatic leases

The crate root re-exports `lease`, `LeaseOutcome`, `Taken` and `Leased`
from `path@worktree-pool@src/take.rs`, and `release_take` from
`path@worktree-pool@src/release.rs`. Both calls leave output to the
caller. Inspect warnings even when allocation fails. Record the successful
take id and slot assignments before dispatch. Release only slots whose
workers are accounted for and have stopped every command they started: the
next take discards the slot's contents. An empty slot list releases all remaining
leases of that take. A release leaves scratch available for investigation.
