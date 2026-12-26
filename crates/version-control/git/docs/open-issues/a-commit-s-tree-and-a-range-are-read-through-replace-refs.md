---
kind: question
---
# A commit's tree and a range are read through replace refs, while its message is read as stored

`klarch commits` judges the message of each commit and the files of the newest one, apart from private files, which it looks for in each. It reads a message with `--no-replace-objects`. The range, in `rev_list` of
`path@git@src/history.rs`, and the tree, in `snapshot_entries` of `path@git@src/snapshot.rs`, are read without it. If a replace ref
names the newest commit, its stored message is judged beside the tree of the replacement, and the two can belong to
different commits. The trees of earlier commits only serve to resolve what a message cites.

To reproduce it, replace a clean newest commit with one whose tree has a finding, using `git replace`. `commits` then reports the finding under the stored
commit. It no longer does with `core.useReplaceRefs=false`, so the answer also depends on the user's settings, against
`design@git@git-output-read-in-a-form-no-configuration-changes`. (Git 2.53.0)

We do not know whether anybody uses `commits` in a clone with a replace ref.

## What is to be decided

Whether `commits` judges the stored objects or their replacements. Then the tree, the range and the message have to be read the
same way, each with a test over a replace ref. `blob_bytes` and `merge_base` follow replace refs too.

Do not pass `--no-replace-objects` to every call in `Invocation::run`, although a setting that every
call needs belongs there. Tried on 2026-12-25 with git 2.53.0, on a commit replaced by one with another
tree. `git --no-replace-objects worktree add` checks out the stored files. The user's own `git status`
then shows them as edits of the replacement, and `git worktree remove` refuses. The option also reaches
hooks, as `GIT_NO_REPLACE_OBJECTS=1`. So it belongs on each read alone.
