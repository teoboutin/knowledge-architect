# knowledge-architect-worktree-pool

The worktrees a clone keeps under git's common directory for its sessions and its agents: a pool of permanent detached
worktrees, one slot leased to each agent of a batch, such as the reviewers of one review, at one commit, with a scratch
directory of its own, the target directory for its builds and a build job count; and the feature worktrees, each a linked
worktree on a new branch, where a session carries its branch. A slot outlives its lease, so its `target/` stays warm and its
next build is incremental.

A project that uses knowledge-architect names the package `knowledge-architect` alone, whose binary `klarch` offers the
command `worktree`, and never names this crate. It is internal, not intended for use outside knowledge-architect, per
`design@knowledge-architect@this-repository-s-consumer-interface`; its API is at <https://docs.rs/knowledge-architect-worktree-pool>.

## Who it serves

knowledge-architect serves one kind of project, a target project, defined by the five conditions of
`goal@serves-one-kind-of-project`, and asks more of it, among which that the project is a git repository; nothing is
guaranteed outside these conditions, or where an ask is not followed.

## What it asks of a project

**The project's ignore files, or the clone's `.git/info/exclude`, ignore `target/`.** `take` deletes the untracked files of a
slot that no ignore rule covers, under the rules a commit can hold and the clone's own exclude file, while the per-user ignore
file is pinned away; a `target/` that no such rule ignores would lose its build at each take. So `take` asks git whether
`target/` is ignored, in the worktree it runs in before it writes anything, and in each slot at the commit taken before it
cleans it, and refuses otherwise, naming the rule to add: `/target/` in the project's `.gitignore`, as `cargo new` writes
`/target` there, or in `.git/info/exclude`. `feature` asks the same, in the worktree it runs in and in the new worktree at
its commit, since `git worktree remove` refuses a feature worktree holding an untracked build. A project that runs neither
meets no refusal.

## What it needs

- **`git` 2.36 or newer** on the path for NUL-terminated worktree listings. The checker already requires 2.38.
- **A project inside a git worktree**: the pool lies under the clone's common directory, `<common>/klarch/`, from the main
  worktree or a linked one alike, so a take run in a feature worktree leases a slot of the same pool. The slots are
  `<common>/klarch/worktrees/<n>`, and the feature worktrees `<common>/klarch/features/<name>`.
- **`GIT_INDEX_FILE` unset**: every verb refuses to run while it is set, as under a commit hook, since a worktree operation
  belongs to no commit.

## What a program does with it

Call one function per verb with the project's root and its arguments; each prints as it works and returns its exit code.

- `take`, with `TakeArgs`: one slot per agent, at one commit, HEAD by default. It prints the take id, then per agent its slot
  number, the slot's path, the target directory to export as `CARGO_TARGET_DIR`, the scratch directory and the job count to
  export as `CARGO_BUILD_JOBS`, the machine's parallelism divided by the number of agents; with `json`, one JSON object. A
  slot whose tracked files differ from its HEAD, whose git directory holds a record of `cargo x mutate`, or that holds a
  commit no ref reaches past the commit its last take detached it at, such as one made in it, is skipped, and a lease older than 24 hours is reported, each on stderr. Where git fails after it made a new slot's
  worktree, as a failing `post-checkout` hook makes it, the take is refused, names git's error, and
  removes that worktree, or names why git refused its removal. An agent's entry is `<name>` or `<name>=<kind>`, read by
  `parse_agent`; a kind prefers a free slot whose last take had it.
- `release`, with `ReleaseArgs`: the leases of one take, or of named slots of it; `ReleaseArgs::Force` ends the leases of named
  slots whoever holds them, which the owner decides, since the holder may still run. A take id is read by `parse_take_id`,
  which refuses any other shape than the one `take` prints.
- `list`, with `ListArgs`: each slot, its lease, its last take, kind and use, and the size of its `target/`; each take
  directory and its age.
- `prune`, with `PruneArgs`: the free slots and the take directories unused for a number of days, never a leased slot nor a
  take directory whose take holds a lease; a take directory can hold a report's only copy, so the owner decides it.
- `feature`, with `FeatureArgs`: a feature worktree at `<common>/klarch/features/<name>`, `<name>` the branch with each `/`
  written `+`, on a new branch at one commit, HEAD by default. It prints the worktree's absolute path alone on the first line,
  then `branch <branch> at commit <sha>`. It refuses, writing nothing, a name `git check-ref-format --branch` refuses or
  whose directory would be `@`, a branch that exists, a path that exists, and a `target/` no rule ignores, since
  `git worktree remove` refuses a worktree that holds an untracked build. Where `target/` is ignored in the worktree it runs
  in but not in the new worktree at its commit, where git fails after its checkout, as a failing `post-checkout` hook makes
  it, or where its output cannot be written, it removes the worktree, and the branch while it still points at its commit,
  and names anything a removal left. No verb removes a feature worktree, nor lists, prunes or leases one: `git worktree remove`
  and `git branch -D` do, once its branch has landed.
- `feature_path`, no verb: the path a branch's feature worktree has, or would have, computed as `feature` computes it,
  printing nothing; `klarch transcript --branch` asks for it.

Each scratch directory a take makes holds a `Cargo.toml` that holds `[workspace]` and `resolver = "2"` alone, so a package made
there with `cargo new <name>` joins that workspace and leaves the main checkout's `Cargo.toml` and `Cargo.lock` as they are.
`cargo init` in the scratch directory itself refuses, since it holds that manifest, and so does a cargo command that names a
package of the project, such as `cargo klarch`: run it in the agent's slot. No verb deletes a scratch directory but `prune`. Every path printed is absolute, as the system writes it.

Why it is shaped this way is `register@worktree-pool@design`.
