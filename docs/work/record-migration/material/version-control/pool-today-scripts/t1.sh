. "$(dirname "$0")/lib.sh"
say A1 ordinary cycle; repo a1; W take --agent reader --at HEAD; echo "exit $?"
find .git/klarch .knowledge-architect -path '*/slots/1/*' -prune -o -type f -print | sort; ls .git/worktrees/*/ ; cat .git/klarch/slots/1 .git/klarch/takes/$(last) .git/worktrees/*/locked
P=.knowledge-architect/worktrees/slots/1; (cd $P && cargo build -q --offline 2>&1; ls)
git worktree list; git status --short; W list; W release $(last); echo "exit $?"; W release $(last); echo "again exit $?"
echo junk > $P/junk; W take --agent two; echo "exit $?"; ls $P; W list
say A2 release then the holder still builds from cache; (cd $P && cargo build --offline 2>&1 | tail -2)
W release $(last) 1; W list --json | head -c 900
say A3 feature; W feature feat/x; echo "exit $?"; F=.knowledge-architect/worktrees/features/feat+x; ls -A $F; git branch -a; W feature feat/x; echo "exit $?"; W feature feat+x;echo "exit $?"
find .git/klarch/features; (cd $F && W take --agent from-feature); W list
git worktree remove $F; git branch -D feat/x; W feature feat/x; echo "again exit $?"
say A4 unmerged D1: subdirectory project list size; repo a4; mkdir proj; git mv Cargo.toml src knowledge-architect.toml proj/; printf '/target/\n/.knowledge-architect/worktrees/\n' > proj/.gitignore; git add -A; git commit -qm sub; cd proj; W take --agent a; cd ..; T=.knowledge-architect/worktrees/slots/1/proj; (cd $T && cargo build -q --offline); du -sb $T/target; cd proj; W list
