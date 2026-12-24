. "$(dirname "$0")/lib.sh"
P=.knowledge-architect/worktrees/slots; H() { git rev-parse HEAD; }
rel() { W release $(last) >/dev/null; }
K=$S/bin/klarch-noguard
say C5 a per-worktree setting in the principal; repo c5; git config extensions.worktreeConfig true; git config --worktree user.name me; W take --agent a; echo "exit $?"
say C9 interrupted git operations left in a released slot; repo c9; git checkout -qb o; echo 1>src/main.rs; git commit -qam o; git checkout -q main; echo 2>src/main.rs; git commit -qam m
W take --agent merge --agent cherry --agent rebase --agent bisect --agent lock >/dev/null
(cd $P/1; git merge o -q >/dev/null 2>&1); (cd $P/2; git cherry-pick o >/dev/null 2>&1); (cd $P/3; git rebase o >/dev/null 2>&1); (cd $P/4; git bisect start >/dev/null 2>&1); touch .git/worktrees/5/index.lock
rel; W take --agent next; echo "exit $?"; rel; W take --agent a --agent b --agent c --agent d
for i in 1 2 3 4; do git -C $P/$i status | head -3; done
