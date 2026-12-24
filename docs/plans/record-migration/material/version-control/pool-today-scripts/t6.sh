. "$(dirname "$0")/lib.sh"
P=.knowledge-architect/worktrees/slots; rel() { W release $(last) >/dev/null; }
say H1 read-only directory left in a released slot, outside and inside target; repo h1; W take --agent a --agent b >/dev/null; mkdir -p $P/1/ro/d $P/2/target/d; touch $P/1/ro/d/f $P/2/target/d/f; chmod 555 $P/1/ro/d $P/2/target/d; rel; W take --agent c; rel; W prune --unused-for 0; echo "prune exit $?"; ls $P $P/* 2>&1; W list; W take --agent z; chmod -R u+w $P
say H2 is a branch name with + reported helpfully; repo h2; W feature a/b >/dev/null; W feature a+b
say H3 deleted leased slot directory: messages; repo h3; W take --agent a >/dev/null; rm -rf $P/1; W list; W take --agent b; W release $(ls .git/klarch/takes | head -1); W release --force 1; W prune --unused-for 0
