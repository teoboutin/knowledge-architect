# The old head

## Every rewrite keeps the old head in a backup ref before it moves the branch `subject:old-head-kept`

A rewrite with `--apply` creates `refs/klarch-history/<command>/<branch>/<UTC YYYYMMDDTHHMMSSZ>` at
the old head, after its verification and before the branch moves, by `create_unique_ref`, which takes
the suffix `-<n>` where the name exists, and prints its name with the undo command. No command drops
a backup ref by itself. The rival, relying on the remote as the safety net, as the triocfd tool does,
leaves a branch not yet pushed with no copy on origin, and the reflog, the only other place that
keeps the old head after the rewrite where no other ref holds it, counts as a loss under
`design@knowledge-architect@no-operation-loses-content`; the owner reported that agents kept losing
commits in history edits, and that recovering from the reflog was painful.

- `relies-on` `design@knowledge-architect@no-operation-loses-content`

## `backups` drops, with `--apply`, only a backup ref whose commits another ref holds `subject:backups-drop-only-what-another-ref-holds`

`klarch history backups [--older-than <n>d] [--drop <ref>...] [--apply]` lists every backup ref,
marking each that holds a commit no other ref holds. `--older-than` selects the backup refs older than
n days by the time in their name, and `--drop` the refs it names, each only where another ref holds
its commits; a `--drop` naming a backup ref that holds a commit no other ref holds refuses the whole
run, exit 1, nothing dropped, naming the ref and each such commit. Another ref holds a backup ref's
commits where `commits_only_reached_by` of `git`, with the prefix `refs/klarch-history/` excluded,
finds none, its holders being those of `design@history@a-holder-reaches-the-commits-through-no-backup-ref`;
another backup ref holds nothing, per `design@history@another-backup-ref-holds-nothing`; and a
grafts file holds nothing, per
`design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`. So no command of the crate
loses content, per `design@knowledge-architect@no-operation-loses-content`; deleting a backup ref that alone holds a
commit stays an operation by hand, `git update-ref -d <ref>`, which `goal@owner-direction-and-authority` reserves
to the owner as an action that cannot be undone. The rivals, a drop by age or by name whatever the
backup ref holds, lose a commit no other ref holds for a branch never pushed, or after a rewrite that
changes trees.

- `relies-on` `design@knowledge-architect@no-operation-loses-content`
- `relies-on` `design@git@stored-objects-read-whatever-replace-refs-and-grafts-say`
- `relies-on` `design@history@a-holder-reaches-the-commits-through-no-backup-ref`
- `relies-on` `design@history@another-backup-ref-holds-nothing`

## A holder of a backup ref's commits is a ref or a worktree's HEAD followed to the end of its chain, one ending under the backup prefix holding nothing, and no HEAD of a worktree git marks prunable is one `subject:a-holder-reaches-the-commits-through-no-backup-ref`

The holders `commits_only_reached_by` of `git` counts, with the prefix `refs/klarch-history/`
excluded, are every ref whose own name, and whose target where it is a symbolic ref, followed to the
end of its chain, lie outside the prefix, and the HEADs of the worktrees of
`design@history@a-worktree-head-holds-a-backup-ref-s-commits`, each followed to the end of its chain
in the same way. Nothing else is a holder, a reflog entry included, per
`design@history@no-reflog-entry-holds-a-backup-ref-s-commits`. A holder is what still reaches the
commits once the backup ref is dropped, so a drop it allows loses nothing at the moment of the
drop, per `design@knowledge-architect@no-operation-loses-content`:

- a symbolic ref or a HEAD whose chain ends under the prefix reaches them through a backup ref, so
  dropping that backup ref leaves it dangling and the commits reached by nothing: counted, it
  would make the backup ref its own holder;
- a worktree git marks prunable, its directory removed, loses its record with its HEAD at
  `git worktree prune`, and a locked worktree whose directory is gone is not marked prunable and
  keeps its HEAD.

The nearest rival, git's own reachability, `git rev-list <tip> --not
--exclude=refs/klarch-history/* --all`, counts each ref by its own name and every worktree's HEAD:
it counts a symbolic ref into the prefix, which `--exclude` does not match, and the HEAD of a
prunable worktree, and with either as the one holder `backups --apply` drops the backup ref and the
commits are then reached by no ref, the second once the record is pruned. Measured with git 2.53.0,
each script run in a new empty directory. The first, by this script: `%(symref)` of
`for-each-ref` and the `branch` field of the porcelain listing name the end of a chain of two
symbolic refs, `rev-list` counts the symbolic ref as a holder and prints `0`, and once the backup
ref is dropped no ref contains the commit and the worktree's HEAD dangles:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
git init -q -b main r; cd r; git commit -q --allow-empty -m a; git commit -q --allow-empty -m b
O=$(git rev-parse HEAD); git update-ref refs/klarch-history/x $O; git reset -q --hard HEAD~1
git symbolic-ref refs/heads/s refs/klarch-history/x; git symbolic-ref refs/heads/s2 refs/heads/s
git for-each-ref --format='%(refname) %(symref)' refs/heads/s2    # refs/heads/s2 refs/klarch-history/x
git worktree add -q --detach ../w; git -C ../w symbolic-ref HEAD refs/heads/s2
git worktree list --porcelain | grep '^branch'                    # main, then refs/klarch-history/x
git rev-list $O --not --exclude='refs/klarch-history/*' --all | wc -l     # 0
git update-ref -d refs/klarch-history/x
git for-each-ref --contains $O | wc -l; git -C ../w rev-parse -q --verify HEAD || echo dangling  # 0, dangling
```

The second, by this script: its listing marks the removed worktree `prunable` and the removed
locked one `locked` alone, and it prints `0`, `0` after `git worktree prune`, which keeps the
locked record, and `1` once that record is unlocked and pruned too:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
git init -q -b main r; cd r; git commit -q --allow-empty -m a; git commit -q --allow-empty -m b
O=$(git rev-parse HEAD); git update-ref refs/klarch-history/x $O; git reset -q --hard HEAD~1
git worktree add -q --detach ../wt $O; git worktree add -q --detach ../lk $O; git worktree lock ../lk
rm -rf ../wt ../lk; git worktree list --porcelain           # wt: prunable; lk: locked alone
git rev-list $O --not --exclude='refs/klarch-history/*' --all | wc -l     # 0
git worktree prune; git rev-list $O --not --exclude='refs/klarch-history/*' --all | wc -l  # 0
git worktree unlock ../lk; git worktree prune
git rev-list $O --not --exclude='refs/klarch-history/*' --all | wc -l     # 1
```

- `relies-on` `design@knowledge-architect@no-operation-loses-content`

## The HEAD of every worktree git does not mark prunable holds a backup ref's commits `subject:a-worktree-head-holds-a-backup-ref-s-commits`

`commits_only_reached_by` of `git`, with the prefix `refs/klarch-history/` excluded, counts as a
holder the HEAD of every worktree, a bare repository's included, that names a commit, is detached
or on a branch outside the prefix, and whose record `git worktree list --porcelain` does not mark
`prunable`, its chain followed as
`design@history@a-holder-reaches-the-commits-through-no-backup-ref` says. The rival that counts the
refs alone, no worktree's HEAD, refuses a drop that loses nothing at the moment of the drop, per
`design@knowledge-architect@no-operation-loses-content`: a commit checked out detached in another
worktree is held by that HEAD and by nothing else, and git keeps it as it keeps one a ref reaches.
Any holder, a branch included, can move after the drop. Measured with git 2.53.0 by this script, run in a new empty directory: `for-each-ref` names no ref
outside the prefix that contains the commit, and the commit survives the drop of the backup ref,
every reflog expired and `git gc --prune=now`:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e
git init -q -b main r; cd r; git commit -q --allow-empty -m a; git commit -q --allow-empty -m b
O=$(git rev-parse HEAD); git update-ref refs/klarch-history/x $O; git reset -q --hard HEAD~1
git worktree add -q --detach ../w $O
git for-each-ref --contains $O --exclude='refs/klarch-history/*' | wc -l  # 0
git update-ref -d refs/klarch-history/x
git reflog expire --expire=now --all; git -C ../w reflog expire --expire=now --all
git gc -q --prune=now; git cat-file -t $O                         # commit
```

- `relies-on` `design@knowledge-architect@no-operation-loses-content`

## No reflog entry holds a backup ref's commits `subject:no-reflog-entry-holds-a-backup-ref-s-commits`

`commits_only_reached_by` of `git` counts no reflog entry as a holder of a backup ref's commits. A
reflog entry keeps a commit only until it expires, and `design@history@old-head-kept` counts a
commit that a reflog alone holds as lost, which is why a rewrite keeps a backup ref at all: the
rival, a reflog entry counted as a holder, would let `backups` drop the one ref that keeps the
commit.

- `relies-on` `design@history@old-head-kept`

## Another backup ref is no holder of a backup ref's commits `subject:another-backup-ref-holds-nothing`

`backups` counts no ref under `refs/klarch-history/` as a holder of another backup ref's commits.
The rival, another backup ref counted as a holder, has two backup refs of the same commits each count
as the other's holder, so one run would drop both and lose the commits no other ref holds.

## A ref under the backup prefix that is a symbolic ref, or whose object is no commit, is no backup ref `subject:a-symbolic-or-non-commit-ref-is-no-backup-ref`

`backups` lists such a ref apart, never selects it, and refuses a `--drop` that names it, exit 2.
The rival, such a ref taken for a backup ref, has the holder test judge what it cannot judge: a
symbolic ref lists its target's commit, and a blob reaches none.
