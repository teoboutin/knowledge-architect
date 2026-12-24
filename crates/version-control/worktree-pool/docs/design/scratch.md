# Scratch directories

## Whose report is this? `subject:scratch-per-agent-of-a-take`

In October 2026 agents sharing one directory overwrote each other's
files. An agent also needs to write where its slot's next holder will not
clean.

### One directory for each agent of each take

A take makes `scratch/<take id>/<agent>/` for every agent it names and
prints the path beside the slot. The id is the time of the take, so directories sort by age.
Names are limited to letters, digits, `-` and `_`, which are safe as a
directory name everywhere.

The caller chooses no location. An early proposal let it name one. The owner suggested to
"maybe make it simpler by putting the scratch dir beside the worktree". They saw that it "might
not have automatic cleanup", but "at least it makes finding it later easier". Someone has to run `prune` for that reason.

## Why does each scratch directory hold a `Cargo.toml`? `subject:scratch-holds-a-workspace-of-its-own`

On 7 December 2026 two reviewers ran `cargo new` in their scratch
directories. Cargo looks for a workspace in the directories above, found the principal
checkout's, and added the new packages to its `Cargo.toml` and `Cargo.lock`.
Nobody noticed until a later pull refused, because the review only looked at the feature
worktree.

### Give Cargo a workspace to find there

A take writes a `Cargo.toml` with an empty workspace into each directory. `cargo new
<name>` then works and touches nothing outside. Two things follow from it.

- `cargo init` in the directory itself refuses, since it has a manifest already.
- A command such as `cargo klarch` fails there. Run it in the slot. Without the
  file it would run the principal checkout's code, not the commit under review.

`resolver = "2"` keeps features apart as a package alone would have them. A virtual workspace
otherwise falls back to the oldest resolver. `"3"` needs Cargo 1.84, which a
project may not have.

### Why not one file for all of them?

The owner suggested one at the top of the scratch directories. Cargo writes
each new package into it. We tried it, and once `prune` had deleted one listed
package, every build under every other take failed.

### Git and our own commands look upwards too

This settles it for Cargo alone. A Git command in scratch reaches the principal checkout,
per `issue@worktree-pool@git-in-scratch-reaches-the-principal-checkout`. A
pool command run in a trial repository is
`design@worktree-pool@the-pool-is-the-repository-s-own`.

## When can a report left in scratch disappear? `subject:take-deletes-no-scratch`

An agent writes its report in its scratch directory, and for a while that is the
only copy. Its slot may already belong to someone else.

### Not when the slot changes hands

Releasing a slot does not say that anyone has read the report. So no take or release
touches scratch, and only `prune` deletes it, per
`design@worktree-pool@slot-pruning`. The owner first agreed to empty scratch at the
next take, then to this once that difficulty was pointed out.

No report is known to have been lost by deletion.

### Scratch is not an archive

Copy a report worth keeping beside the plan it serves. `git clean -xdf` in the
principal checkout deletes every scratch directory, per
`issue@worktree-pool@git-clean-in-the-principal-checkout-deletes-reports`.
