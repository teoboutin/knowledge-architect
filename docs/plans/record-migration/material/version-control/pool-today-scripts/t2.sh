. "$(dirname "$0")/lib.sh"
P=.knowledge-architect/worktrees/slots/1
say A1b builds and incremental reuse; repo b1; W take --agent a; (cd $P && cargo build --offline 2>&1 | tail -3; ls -A); W release $(last); W take --agent b; (cd $P && cargo build --offline 2>&1 | tail -3)
SC=$(ls -d .knowledge-architect/worktrees/scratch/*/b | tail -1)
say B1 README says: klarch init child --vcs git in scratch; (cd $SC && $K init child --vcs git 2>&1 | grep -v 'checker source' | tail -4; echo "exit ${PIPESTATUS[0]}"; ls -A child)
say B2 docs only; (cd $SC && $K init child2 --vcs git --docs-only 2>&1 | grep -v 'checker source'| tail -3; ls -A child2)
say B2b cargo new in scratch, cargo init in scratch, plain copied package; (cd $SC && cargo new p --vcs none 2>&1 | tail -2; cargo init 2>&1 | tail -2; mkdir q && cp -r $R/src q && printf '[package]\nname="q"\nversion="0.1.0"\nedition="2021"\n' > q/Cargo.toml && cd q && cargo build --offline 2>&1 | head -3)
say B3 list size for a project in a subdirectory; repo b3; mkdir proj; git mv Cargo.toml src knowledge-architect.toml proj/; printf '/target/\n/.knowledge-architect/worktrees/\n' > proj/.gitignore; git add -A; git commit -qm sub; cd proj; W take --agent a; (cd ../$P/proj && cargo build -q --offline && du -sb target); W list
say B4 build in slot redirected by CARGO_TARGET_DIR to target printed: is it list-visible; W list --json | grep -o 'target_bytes":[0-9]*'
