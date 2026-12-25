# Scratch directories

## Whose report is this? `subject:scratch-per-agent-of-a-take`

In October 2026 agents sharing one directory overwrote each other's
files. An agent also needs to write where its slot's next holder will not
clean.

### One directory for each agent of each take

A take makes `scratch/<take id>/<agent>/` for every agent it names and
prints the path beside the slot. The id is the time of the take, so directories sort by age.
Names are limited to letters, digits, `-` and `_`, so that none is a path or leads
out of the take's directory.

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

This settles it for Cargo alone.

## What does Git run in a scratch directory act on? `subject:git-stays-in-scratch`

Git looks upwards for a repository as well. From a scratch directory it found the principal checkout, where `git add -A` stages whatever someone left
unfinished. Two reviewers did that when their trial project had failed to appear, see `grounding@harnesses@failed-directory-changes`. The checkout was clean both
times. In 0.12 the directories lay inside `.git`, where Git refuses.

### Each scratch directory is an empty repository

A take runs `git init` in it. We tried what changes.

| Command | Before | Now |
| --- | --- | --- |
| `git add -A` in scratch | Stages files of the principal checkout | Stays there |
| `git clean -xdf` in the principal checkout | Deletes every scratch directory with its reports | Skips them. With `-f` given twice it still deletes them. |
| `klarch init` in a subdirectory of scratch | Refused, since Git ignores the place | With `--docs-only` it works, and the project belongs to the repository of the scratch directory. Otherwise the `Cargo.toml` there refuses it. |
| Other `klarch` commands in scratch | Reached the project around it | Refused, with the reason. Run them in the slot. |

Scratch outside every checkout would do the same, but the sandbox of an agent may allow the project's directory alone. An agent that makes a
directory of its own elsewhere in a checkout is not protected.

Several trial projects in one scratch directory share its repository, so `git add -A` in one stages the others and the report. `init --vcs git` or
`git init` gives a trial a repository of its own.

A pool command run in a trial repository is `design@worktree-pool@the-pool-is-the-repository-s-own`.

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

Copy a report worth keeping beside the plan it serves.
