# Changing commits, refs and files

## Why does a rewrite copy the stored commit? `subject:commits-rewritten-from-the-raw-object`

A rewrite replaces a commit's message, its parent or its files. Everything
else should stay as it was, including what we never thought of.

### Commands that make a commit do more than asked

An interactive rebase passes a message through an editor's clean-up. In
October 2026 one removed two lines that began with `##`. `git commit-tree` takes the
author from the environment and drops any header it does not know. `%B` changes
the message while reading it, per `grounding@version-control@a-commit-message-can-change-when-read-or-written`.

So `read_commit_object` takes the bytes Git stored, and `write_commit_object` stores
them with only the wanted lines replaced. A commit in which nothing changes
keeps its id.

### A signature is dropped

It covers the bytes that changed, so it would no longer verify. The rewrite names each
commit that lost one, since nothing in the new commit says so. Signing again
is left to the person who holds the key.

### Read what is stored, not a stand-in

A replace ref or a grafts file can hide a commit's parents, per
`grounding@version-control@replaced-objects`. A merge would then look like an ordinary commit.
We read the stored object. Nobody has met this, and it costs one option.

### No index is involved

`write_tree` builds directories one level at a time from their entries. It could
have used a temporary index, which would also have meant setting `GIT_INDEX_FILE` for it.

## Why merge commit by commit, and not run `git rebase`? `subject:replay-and-fold-answer-one-commit-at-a-time`

Reordering, folding and rebasing all apply a series of commits to another
parent. `git rebase` does that, in the working tree.

### What agents met with a rebase

- A harness refused `git rebase -i` and the variable that replaces its editor.
- A conflict stops it halfway, in the middle of someone's files.
- A conflict in a generated file stops it too, though generating the file
  again would settle it. The history commands need to step in there.

`git merge-tree` applies one commit's change to another without touching any file,
per `grounding@version-control@merge-tree`. `replay` and `fold` call it once per commit and
hand back each result. The caller can change the tree before it is written, or stop. Which
conflicts it accepts is its own business. No ref moves until the caller moves one.

### The price

A conflict cannot be resolved inside. The caller falls back on a
rebase by hand.

### It gives the same result

`path@history@tests/matches_rebase.rs` compares the results with those of
`git rebase` on several histories, including a renamed file and a
change that is partly there already. `git replay` could do this one day. It is still
experimental and newer than the version we support.

- `relies-on` `grounding@version-control@merge-tree`

## A write to a ref says what it expects to find there `subject:ref-writes-never-overwrite-another-writer`

Two sessions share one repository. If one commits to a branch while the
other rewrites it, an unconditional write would drop the new commit from the
branch. So `move_ref` and `delete_ref` pass the value their caller read, and Git
refuses if the ref has moved. `create_ref` refuses an existing name.
`create_unique_ref` tries the next free name, so two rewrites in the same second
both keep their backup.

### Write the ref that was named

A symbolic ref points to another ref, and Git by default writes or deletes the
one it points to. Every write passes `--no-deref`. `create_ref` checks for a
symbolic ref as well, since some versions of Git replace one that points
nowhere, per `grounding@version-control@writing-a-symbolic-ref-writes-its-target`. `current_branch` follows a
chain to its end, so a caller that means the branch HEAD is on gets its real
name.

### How far this goes

Between that check and the write, another process could create such a link and
an older Git would replace it. We accept that. The link holds no commit, and
a history command can expect nobody else to be writing the refs it works on,
per `design@version-control@work-worth-protecting`.

## How do the files follow a branch that has moved? `subject:worktree-brought-to-the-new-tip-after-the-branch-moves`

A rewrite makes its new commits without checking anything out, then moves the
branch. The index and the files are still those of the old tip.
`update_worktree` runs `git read-tree -u -m <old> <new>`, which writes only the
files that differ between the two.

### Git refuses what it would lose, except an ignored file

If someone edited one of those files in the meantime, Git refuses and changes
nothing. `git checkout --force` would overwrite the edit. An ignored file
at a path the new tip tracks is overwritten all the same, so a caller that
must keep it asks `untracked_entries` first. See
`grounding@version-control@what-git-overwrites-silently`.

### Refresh the index first

A tool can write a file again with the same content, as `mutate` does when it
restores one. Git then took it for an edit and refused, after the branch had
moved. Refreshing the index first settles that, per
`grounding@version-control@stale-index-entries`.

The function refuses to run while `GIT_INDEX_FILE` is set, per
`design@git@index-file-variable-kept`, since it would update another index.

- `relies-on` `grounding@version-control@stale-index-entries`
- `relies-on` `grounding@version-control@what-git-overwrites-silently`
