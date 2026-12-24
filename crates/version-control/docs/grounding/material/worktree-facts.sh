#!/bin/bash
# usage: worktree-facts.sh <dir to create> ; uses `git` from PATH. Each fact in a new repository.
set -u; D=$1; rm -rf "$D"; mkdir -p "$D"; D=$(cd "$D" && pwd)
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null GIT_CEILING_DIRECTORIES="$D" GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e.invalid GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e.invalid
n=0
# A repository with main at A, and a branch side whose two commits conflict with main.
repo() { n=$((n+1)); mkdir "$D/r$n"; cd "$D/r$n" || exit 1; git init -q -b main; mkdir d; echo a>f; echo d>d/f; git add .; git commit -qm A; git switch -qc side; echo b>f; git commit -qam B; echo c>f; git commit -qam C; git switch -q main; echo m>f; git commit -qam M; }
say() { printf '%-4s %s\n' "$1" "$2"; }
ok() { if "$@" >/dev/null 2>&1; then echo 0; else echo $?; fi; }
yes() { if "$@" >/dev/null 2>&1; then echo yes; else echo no; fi; }
begin() { case $1 in merge) git merge side;; cherry-pick) git cherry-pick side;; pick-series) git cherry-pick side~1 side;; revert) git revert HEAD~1;; rebase) git rebase side;; bisect) git bisect start HEAD HEAD~1;; esac >/dev/null 2>&1; }
marks() { local g; g=$(git rev-parse --git-dir); (cd "$g" && ls -d MERGE_HEAD CHERRY_PICK_HEAD REVERT_HEAD REBASE_HEAD rebase-merge rebase-apply sequencer BISECT_START 2>/dev/null | tr '\n' ' '); }
git --version
for op in merge cherry-pick pick-series revert rebase bisect; do
  repo; git worktree add -q --detach ../w$n; cd ../w$n; begin $op; before=$(marks); git checkout -q --force --detach main; after=$(marks); cd ../r$n
  say S1 "$op under way ($before): checkout --force --detach leaves '$after'"
  repo; git worktree add -q --detach ../w$n; (cd ../w$n; begin $op); say S2 "$op under way: worktree remove --force exits $(ok git worktree remove --force ../w$n)"
done
repo; git worktree add -q --detach ../w$n; touch .git/worktrees/w$n/index.lock; say S3 "stale index.lock: checkout --force exits $(ok git -C ../w$n checkout --force --detach main), worktree remove --force exits $(ok git worktree remove --force ../w$n)"
repo; git worktree add -q --detach ../w$n; mkdir ../w$n/ro; echo x>../w$n/ro/x; chmod a-w ../w$n/ro; say D1 "a read-only directory inside: worktree remove --force exits $(ok git worktree remove --force ../w$n), records left $(git worktree list | wc -l) (1 = main only), files left $(yes test -e ../w$n/ro/x)"; chmod u+w ../w$n/ro
repo; git config extensions.worktreeConfig true; git config --worktree x.y z; git worktree add -q --detach ../w$n; say C1 "config --worktree of the main worktree is copied to a new one: $(git -C ../w$n config --worktree x.y || echo no)"
repo; git sparse-checkout set --cone d >/dev/null 2>&1; echo r>root; mkdir e; git worktree add -q --detach ../w$n; say C2 "worktree added from a sparse one: core.sparseCheckout there is $(git -C ../w$n config core.sparseCheckout || echo unset)"
repo; git worktree add -q --detach ../w$n; rm -rf ../w$n; say A1 "directory deleted by hand: worktree add on the path exits $(ok git worktree add --detach ../w$n), add --force $(ok git worktree add --force --detach ../w$n)"
repo; git worktree add -q --detach ../w$n; git worktree lock ../w$n; rm -rf ../w$n; say A2 "the same, locked: add --force exits $(ok git worktree add --force --detach ../w$n), --force twice $(ok git worktree add --force --force --detach ../w$n)"
repo; git worktree add -q --detach ../w$n; rm -rf ../w$n; say A3 "directory deleted by hand: worktree remove exits $(ok git worktree remove ../w$n), records left $(git worktree list | wc -l)"
repo; mkdir ../e$n; say A4 "worktree add onto an empty directory exits $(ok git worktree add --detach ../e$n)"
repo; mkdir ../e$n; echo x>../e$n/x; say A5 "worktree add -b new onto a directory with a file exits $(ok git worktree add -b new ../e$n), branch left $(git branch --list new | wc -l)"
repo; mkdir ../e$n; say A6 "worktree add -b new at <dir>/@ exits $(ok git worktree add -b new -- ../e$n/@ HEAD), branch left $(git branch --list new | wc -l)"
repo; git worktree add -q --detach ../w$n; git -C ../w$n worktree add -q --detach ../w$n/in; git -C ../w$n clean -ffdxq; say N1 "clean -ffdx in a worktree holding a nested one: nested directory left $(yes test -e ../w$n/in), its record left $(git worktree list | grep -c /in)"
repo; echo /target/ >.gitignore; r=$(ok git check-ignore target); s=$(ok git check-ignore target/); mkdir target; say I1 "rule /target/, directory absent: check-ignore target exits $r, target/ exits $s; directory present: target exits $(ok git check-ignore target)"
repo; echo /target/ >.gitignore; mkdir ../o$n; ln -s ../o$n target; say I2 "rule /target/, target a link: check-ignore target/ exits $(ok git check-ignore target/)"
repo; git switch -q side; git switch -q main; git switch -qc topic main; echo t>t; git add t; git commit -qm T; git switch -q main; echo z>f; git commit -qam Z; git switch -q topic; echo k>f; git commit -qam K; git rebase -q main >/dev/null 2>&1; echo r>f; git add f; GIT_EDITOR=true git rebase --continue >/dev/null 2>&1; git switch -q main; git merge -q --ff-only topic 2>/dev/null; say R1 "a commit rebased with a conflict resolved, then merged: git cherry marks the old one $(git cherry main topic@{1} 2>/dev/null | tail -1 | cut -c1)"
repo; git switch -q side; git checkout -q --detach; echo e>d/f; git merge -q --autostash main >/dev/null 2>&1; b=$(git stash list | wc -l); git checkout -q --force --detach main 2>/dev/null; say S5 "merge --autostash stopped by a conflict: $b entries in the stash, after checkout --force $(git stash list | wc -l)"
