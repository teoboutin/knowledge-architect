. "$(dirname "$0")/lib.sh"
say K1 two branch names, one directory after removal; repo k1; W feature feat/x | head -1; git worktree remove .knowledge-architect/worktrees/features/feat+x; W feature feat+x
say K2 git in scratch; W take --agent a >/dev/null; (cd .knowledge-architect/worktrees/scratch/*/a && git rev-parse --show-toplevel | sed "s#$S/exp/##")
say K3 a worktree directory named @; git worktree add -b x1 -- $R/@ HEAD; echo "exit $?"; git branch --list x1
say K4 worktree add into an empty directory; mkdir e; git worktree add -q --detach e; echo "exit $?"; mkdir f; touch f/g; git worktree add -q -b y f; echo "exit $?"; git branch --list y
