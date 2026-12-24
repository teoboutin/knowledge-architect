. "$(dirname "$0")/lib.sh"
P=.knowledge-architect/worktrees/slots; H() { git rev-parse HEAD; }
rel() { W release $(last) >/dev/null; }
say E1 two projects of one repository share the pool: whose cache survives; repo e1; for p in one two; do mkdir $p; cp -r Cargo.toml src knowledge-architect.toml .gitignore $p/; done; git rm -qr --cached Cargo.toml src knowledge-architect.toml; rm -rf Cargo.toml src knowledge-architect.toml; git add -A; git commit -qm two
(cd one; W take --agent a | tail -1); (cd $P/1/one && cargo build -q --offline; ls); (cd one; rel; true); W list 2>&1 | head -2; (cd one; W release $(ls ../.git/klarch/takes|tail -1)); (cd two; W take --agent b | tail -1); ls $P/1/one; 
say E2 manifest cannot be read or asks another version; repo e2; W take --agent a >/dev/null; T=$(last); cp knowledge-architect.toml m; echo 'x = [' >> knowledge-architect.toml; W release $T; echo "exit $?"; sed 's/0.12.0/0.11.0/' m > knowledge-architect.toml; W release $T; echo "exit $?"; cp m knowledge-architect.toml; W release $T; echo "exit $?"
say E3 messages; W release $T; W release 20200101-000000; W release $T 9; W release --force 1; W release --force; W take; W take --agent a --agent a; W take --agent 'a b'; W take --agent a --at nosuch; W prune; W prune --unused-for 3
say E3b feature messages; W feature 'a..b'; W feature @; W feature main; W feature a; W feature a/b; mkdir -p .knowledge-architect/worktrees/features/x+y; W feature x/y; GIT_INDEX_FILE=.git/index W feature z;  GIT_INDEX_FILE=.git/index W list
say E4 what an agent running in a slot sees for take and HEAD; repo e4; W take --agent a >/dev/null; (cd $P/1; git commit -q --allow-empty -m exp; W take --agent sub | head -1; H); H
say E5 rebase quit and bisect reset clear what a forced checkout leaves; (cd $P/1; git bisect start -q; git bisect reset -q HEAD; ls $(git rev-parse --git-dir))
say E6 failing post-checkout as when git-lfs is missing; repo e6; W take --agent a >/dev/null; rel; printf '#!/bin/sh\necho no lfs >&2; exit 2\n' > .git/hooks/post-checkout; chmod +x .git/hooks/post-checkout; W take --agent b; echo "exit $?"; W feature f; echo "exit $?"; ls $P .knowledge-architect/worktrees/features
say E7 stale lease message; repo e7; W take --agent sleeper >/dev/null; printf 'klarch worktree take %s\nagent sleeper\ntime 1\n' $(last) > .git/worktrees/1/locked;  W take --agent b
say E8 lock by another tool; repo e8;  W take --agent a >/dev/null; rel; git worktree lock --reason mine $P/1; W take --agent b; W list; W prune --unused-for 0;  W release --force 1
