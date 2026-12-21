# How a run restores

## The restore compares bytes, and writes only what the run produced `subject:restore-by-comparison`

Write the restored bytes afresh. Renaming a saved copy back can restore
its old timestamp too, leaving Cargo to run the last mutant's binary.

Before restoring, the run reads the target back and compares it with the mutant it wrote. It writes
the pre-image only on equality. When the file differs it writes nothing at all and prints the
mutation's patch, which reverses the hunk and leaves a concurrent edit standing. The restore can
never remove content the run did not itself put there, which is what lets a mutation run over
uncommitted work, per `design@knowledge-architect@no-operation-loses-content`, and what
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote` asks of the crate's own
writes. Holding the mutation
in a worktree instead, so that it could never touch uncommitted work, loses on build cost alone: a
worktree created for a run carries no `target/` directory, so every mutation check would pay a full
cold build of the workspace, on the mid-work case the tool exists for. It was measured in thaum by
dispatching an agent into an isolated worktree and reading `git status`, `git rev-parse HEAD` and
`ls -d target` inside it. That a worktree cannot see uncommitted work is no reason, since a tool can
copy the modified files in, so a shape that removed the cold build would reopen the choice. The
slots of `worktree-pool` that an isolated reviewer runs in fall outside it: a slot persists with its
build between leases, and a mutation run there is governed by
`design@mutate@discard-is-the-callers-word`.

The patch is the fallback, and its bound is measured: `git apply -R` matches the hunk's three
context lines, so any edit inside them makes it refuse; `-C1` narrows the match to one line either
side and recovers an edit two or more lines from the mutation; an edit adjacent to the mutated line,
or on it, reverses under neither, as thaum's commit "[mutate] The review's findings repaired: an
unsound discharge dropped, and the binary put under test" measured. Byte comparison has no such
bound. Every failure of either is a refusal that writes nothing.

- `relies-on` `design@knowledge-architect@no-operation-loses-content`
- `relies-on` `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`

## Nothing discharges a recovery record but the caller's `--discard` `subject:discard-is-the-callers-word`

A restore that refuses leaves the record standing, and the caller drops it with `--discard` once
they have unwound the mutation themselves. `--discard` writes no file, so it cannot be wrong about
the tree. A test that answers "somewhere in this file" where the question is "at this position"
clears a record over a live mutation, and the record is the only copy of the pre-image. Such a test
was adopted first, in thaum where the tool was built: after a refused restore unwound with the
`git apply -R` the tool offers, it applied its own patch forward with `git apply --check` to notice
that the mutation had gone. A reproduction refuted it: `git apply` places a hunk at any offset, so
a command that duplicated the pre-mutation region satisfied the check while the mutant sat
untouched at its site, and the tool reported the record cleared, deleted the pre-image and exited 0
with the mutation live.

The rule binds this crate. Outside it, one boundary applies: a slot of `worktree-pool` that its
holder released. The release relinquishes the slot's whole contents, its mutation record and the
mutant included, per `design@worktree-pool@release-relinquishes-the-slot`, and the pool's next take
removes the record in the slot's own private Git directory before it resets the slot, per
`design@worktree-pool@take-resets-slot`. That removal is no discharge by this crate: the release
is the caller's word, given for the whole slot, and the reset discards the mutated file with its
record, so no mutant outlives the record that describes it in the slot's tracked files. The
target directory may still hold the mutant's build, per
`issue@mutate@the-target-directory-holds-the-last-mutant-s-build-after-a-run`. While a lease holds the slot, and in every other checkout, a feature worktree and the
principal checkout among them, the record stands until `restore` or `--discard`.

## The recovery record is written whole before the target is touched, and kept while the target may lack its content `subject:record-survives-the-run`

The pre-image, the mutant and the patch are written, complete, before the target is written. A hard
kill at any later instant leaves the original recoverable by `restore`, and a record that reports
itself present always carries its pre-image. A write of the mutant that fails after the file was
opened has truncated it, so the record stays unless the file still holds its pre-image. The record
is where the content is kept when the crate cannot put it back, so that the crate's own writes lose
none of it, per `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`.

The guarantee holds for live work: in a feature worktree, in the principal checkout, and in a slot
while its lease holds. A released slot's record is relinquished with the slot, per
`design@mutate@discard-is-the-callers-word`, so a session that needs the pre-image restores before
it releases. The crate's own writes are the same everywhere; only the pool's reclamation differs.

- `relies-on` `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`

## A hard kill of a run does not reach the command it started `subject:hard-kill-leaves-the-command`

The run starts the caller's command with `std::process` and waits on it, and the command does not
share its fate: a `SIGKILL` of the run leaves the command running, with nothing waiting on it. The
tree is unaffected, since the record is whole before the target is touched, per
`design@mutate@record-survives-the-run`, so `restore` puts the file back whether or not the command
still runs. What is left is a stray process, and, where the command writes to its target, one that
can write into a file a later run has claimed. That later run then loses nothing either: its restore
writes only over the mutant it wrote, per `design@mutate@restore-by-comparison`, so a file the stray
command changed is left as it is and reported. Whether a command a session passes writes to its own
target is not established. Stopping the command would take what `std::process` does not offer: a
`SIGKILL` runs no handler, so only `prctl(PR_SET_PDEATHSIG)` through `libc` reaches the child, a
call the prctl(2) manual page marks Linux-specific, and a process group of the command's own
reaches it on the signals a handler can catch, never on `SIGKILL`. The stray process over a
dependency on `libc`: the session ranked a dependency on `libc` and code for one platform above a
stray process that can write into a file a later run has claimed, which no goal ranks.

- `relies-on` `design@mutate@record-survives-the-run`
- `relies-on` `design@mutate@restore-by-comparison`

## The recovery record lives in the git directory `subject:record-lives-in-the-git-directory`

The record is at the path `git rev-parse --git-path knowledge-architect-mutate` names. The mutation command requires a Git worktree independently of the
documentation workflow. This supplies a recovery location where neither `cargo clean`
nor `git clean` reaches the only copy of a pre-image. No project writes an ignore rule for it, the
checker's walk, which lists untracked files that no ignore rule covers, per
`design@model@git-supplies-the-walk`, never reads it, and each worktree of a repository gets its
own. A directory of the working tree, as thaum's tool keeps under its own directory, would ask every
project to choose and ignore one, and `target/` would lose the record to a routine `cargo clean`.
