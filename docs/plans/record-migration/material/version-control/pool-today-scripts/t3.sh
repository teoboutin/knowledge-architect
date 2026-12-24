. "$(dirname "$0")/lib.sh"
P=.knowledge-architect/worktrees/slots; H() { git rev-parse HEAD; }
rel() { W release $(last) >/dev/null; }
say C1 a take at a commit that tracks target, then ordinary takes; repo c1; mkdir target; echo x>target/keep; git add -f target/keep; git commit -qm tracked; OLD=$(H); git rm -q --cached target/keep; git commit -qm untracked
W take --agent a --agent b; rel; W take --agent c --at $OLD; echo "exit $?"; W take --agent d; echo "exit $?"; W list; W prune --unused-for 0; echo "prune exit $?"
say C2 a hook that edits a tracked file: repeated takes; repo c2; printf '#!/bin/sh\necho "// $(date)" >> src/main.rs\n' > .git/hooks/post-checkout; chmod +x .git/hooks/post-checkout; for i in 1 2 3; do W take --agent a; echo "exit $?"; done; ls $P
say C3 a hook that prepares an ignored file; repo c3; echo .env>>.gitignore; git commit -qam ig; printf '#!/bin/sh\necho X=1 > .env\n' > .git/hooks/post-checkout; chmod +x .git/hooks/post-checkout; W take --agent a | tail -1; ls -A $P/1; W feature f | head -1; ls -A .knowledge-architect/worktrees/features/f
say C4 sparse checkout in the principal; repo c4; mkdir big; echo b>big/b; git add -A; git commit -qm big; git sparse-checkout set src .; W take --agent a; echo "exit $?"; W take --agent a; echo "exit $?"; ls $P; git worktree list | wc -l; W feature f; echo "feature exit $?"
say C5 a per-worktree setting in the principal; repo c5; git config extensions.worktreeConfig true; git config --worktree user.name me; W take --agent a; echo "exit $?"
say C5b the setting is made after slots exist; repo c5b; W take --agent a; rel; git config extensions.worktreeConfig true; git config --worktree user.name me; W take --agent a; echo "exit $?"
say C6 submodule; rm -rf $S/exp/sub; repo sub; repo c6; git submodule --quiet add $S/exp/sub dep; git commit -qm dep; ONE=$(H); (cd $S/exp/sub && echo z>z && git add z && git commit -qm z); (cd dep && git pull -q); git commit -qam bump
W take --agent a --at $ONE; ls dep $P/1/dep; (cd $P/1 && git submodule --quiet update --init); rel; W take --agent b; echo "exit $?"; rel; W take --agent c --at $ONE; rel; W prune --unused-for 0
W feature f|head -1; (cd .knowledge-architect/worktrees/features/f && git submodule --quiet update --init); git worktree remove .knowledge-architect/worktrees/features/f; echo "remove exit $?"
say C7 bare repository with worktrees; rm -rf $S/exp/c7; mkdir $S/exp/c7; repo c7src; cd $S/exp/c7; git clone -q --bare ../c7src .git; git worktree add -q main; cd main; W take --agent a; echo "exit $?"; W feature f; echo "exit $?"
say C8 no pool rule; repo c8; echo /target/ > .gitignore; git commit -qam x; W take --agent a; echo "exit $?"; printf '/target/\n.knowledge-architect/worktrees/\n' > .gitignore;  W take --agent a; echo "exit $?"
say C9 interrupted git operations left in a released slot; repo c9; git checkout -qb o; echo 1>src/main.rs; git commit -qam o; git checkout -q main; echo 2>src/main.rs; git commit -qam m
W take --agent merge --agent cherry --agent rebase --agent bisect --agent lock >/dev/null
(cd $P/1; git merge o -q >/dev/null 2>&1); (cd $P/2; git cherry-pick o >/dev/null 2>&1); (cd $P/3; git rebase o >/dev/null 2>&1); (cd $P/4; git bisect start >/dev/null 2>&1); touch .git/worktrees/5/index.lock
rel; W take --agent next; echo "exit $?"; rel; W prune --unused-for 0; echo "prune exit $?"
