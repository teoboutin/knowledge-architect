---
kind: question
---
# A commit's tree and a range are read through replace refs, while its message is read as stored

`klarch commits` judges each commit of a range by its message and its tree. `commit_message` of
`path@git@src/history.rs` reads the message from the stored object, with `--no-replace-objects`, while
`rev_list` of the same file and the `ls-tree` of `snapshot_entries` in `path@git@src/snapshot.rs` pass
no `--no-replace-objects`. Where a replace ref names a commit of the range, or its tree, the checker
judges the stored message beside the replacement's tree, and whether it follows the replacement
depends on `core.useReplaceRefs` and `GIT_NO_REPLACE_OBJECTS`.

## Context

- Read from the code on 2026-12-14: `rev_list` runs `git rev-list --reverse --topo-order <range>`,
  and `snapshot_entries` runs `git ls-tree -r -z <tree-ish>`, neither with `--no-replace-objects`;
  `commit_message` calls `read_commit_object`, which passes it.
- Measured on 2026-12-14 by a design-conformance reviewer, with git 2.53.0 in a scratch repository
  holding one replaced commit: `git cat-file commit <id>` gives the replacement by default, and the
  stored commit under `-c core.useReplaceRefs=false` or `GIT_NO_REPLACE_OBJECTS=1`. The invocation
  of `path@git@src/invocation.rs` removes neither variable.
- Not established: whether a replace ref in a project's clone is a case `klarch commits` meets in
  use.

## Why it matters

`design@git@git-output-read-in-a-form-no-configuration-changes` states that a read of git's output
relies on no default of git and no configuration of the caller; the tree and range reads rely on
both where a replace ref exists. A commit's message and its tree can then describe two different
commits.

## Possible resolution

A ruling on which objects `klarch commits` judges, the stored ones or those a replace ref names,
and the tree, range and message reads brought to it, each with a test over a replace ref.

Do not pass `--no-replace-objects` to every call in `Invocation::run`, although a setting that every
call needs belongs there. Tried on 2026-12-25 with git 2.53.0, on a commit replaced by one with another
tree. `git --no-replace-objects worktree add` checks out the stored files. The user's own `git status`
then shows them as edits of the replacement, and `git worktree remove` refuses. The option also reaches
hooks, as `GIT_NO_REPLACE_OBJECTS=1`. So it belongs on each read alone. `blob_bytes` and `merge_base`
follow replace refs too.
