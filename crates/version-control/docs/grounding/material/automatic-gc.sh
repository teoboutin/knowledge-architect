#!/bin/bash
# usage: automatic-gc.sh <dir to create>. Which commands start Git's automatic collection?
set -u; mkdir "$1" && cd "$1" || exit 1
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null GIT_CEILING_DIRECTORIES="$PWD"
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e.invalid GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e.invalid
git init -q -b main r && cd r || exit 1
echo a >f; git add f; git commit -qm A; A=$(git rev-parse HEAD)
echo b >f; git commit -qam B; B=$(git rev-parse HEAD); git reset -q --hard "$A"
git config gc.auto 1; git config gc.autoDetach false
for i in $(seq 800); do echo "o$i" >.git/tmpf$i; done
git hash-object -w .git/tmpf* >/dev/null; rm .git/tmpf*
t() { echo "$1: $(GIT_TRACE=1 "${@:2}" 2>&1 | grep -cE 'gc --auto|maintenance run')"; }
git --version
t "update-ref" git update-ref refs/heads/x "$A"
t "update-ref -d" git update-ref -d refs/heads/x "$A"
t "read-tree" git read-tree -u -m "$A" "$B"; git read-tree -u -m "$B" "$A"
t "hash-object -w" git hash-object -w f
t "mktree" git mktree </dev/null
t "merge-tree" git merge-tree --write-tree --merge-base "$A" "$A" "$B"
t "commit-tree" git commit-tree -m x "$A^{tree}"
t "worktree add" git worktree add -q --detach ../w
t "checkout" git -C ../w checkout -q --force --detach "$B"
t "worktree remove" git worktree remove --force ../w
t "worktree prune" git worktree prune
t "commit, for comparison" git commit -q --allow-empty -m x
