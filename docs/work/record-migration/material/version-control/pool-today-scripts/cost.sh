. "$(dirname "$0")/lib.sh"
rm -rf $S/exp/cost; git clone -q --local --no-hardlinks file:///home/teo/dev/knowledge-architect --depth 50 $S/exp/cost && cd $S/exp/cost || exit 1
test "$(git rev-parse --show-toplevel)" = "$S/exp/cost" || exit 1
printf '[project]\nname = "trial"\nhandbook = "v1"\nchecker-version = "0.12.0"\ncomponents = []\n[walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n' > knowledge-architect.toml
find . -name Cargo.toml -not -path "./.git/*" -delete; git add -A; git commit -qm trial; mkdir -p $S/shim; printf '#!/bin/sh\necho "$@" >> %s/calls\nexec /usr/bin/git "$@"\n' $S > $S/shim/git; chmod +x $S/shim/git
run() { : > $S/calls; s=$(date +%s.%N); PATH=$S/shim:$PATH $K worktree "$@" > $S/out 2>&1; c=$?; e=$(date +%s.%N); echo "$* : exit $c, $(grep -vc 'rev-parse --path-format=absolute --git-common-dir$' $S/calls) + $(grep -c 'git-common-dir$' $S/calls) git runs, $(echo "$e - $s" | bc) s"; }
git ls-files | wc -l
run take --agent a; run take --agent b --agent c --agent d --agent e; cp $S/calls $S/calls4
for t in $(ls .git/klarch/takes); do run release $t; done
run take --agent a --agent b --agent c --agent d; run list; run release $(last); run prune --unused-for 0; run feature f
sed 's/^\(-c [^ ]* \)*//' $S/calls4 | awk '{print $1,$2,$3,$4}' | sort | uniq -c | sort -rn | head -20
