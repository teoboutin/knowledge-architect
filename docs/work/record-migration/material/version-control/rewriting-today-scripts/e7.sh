# Do the open issues still reproduce?
. "$(dirname "$0")/lib.sh"; . "$(dirname "$0")/proj.sh"
q() { h "$@" | grep -vE '^(undo|clean up|base:|range:)'; }
for bit in assume-unchanged skip-worktree; do new hidden-$bit; echo a>f; ci -m base; git switch -qc topic; echo b>b; ci -m b; git switch -q main; echo up>f; ci -m up; git switch -q topic; git update-index --$bit f; echo MINE>f; q move-commits --onto main --base main; q move-commits --onto main --base main --apply; cat f; done
proj case; echo 'build/' >.gitignore; printf '\nSee `path@core-mock@Build/out.txt`.\n' >>README.md; g x; $K check | grep -E 'Build|PASSED|FAILED'; git config core.ignorecase true; $K check | grep -E 'Build|PASSED|FAILED'
proj pathspec; for v in LITERAL GLOB NOGLOB ICASE; do env GIT_${v}_PATHSPECS=1 $K check 2>&1 | head -1 | cut -c1-160; done
$K commits -- --stdin; echo "exit $?"; $K commits '^HEAD'; echo "exit $?"
proj cafe; echo x>docs/design/café.md; echo y>docs/design/plain.md; ci -m names; git log -1 --format=%cs --name-only --relative -- docs | cat
p=$(printf 'dir\xff'); mkdir "$p"; cd "$p"; cp -r ../knowledge-architect.toml ../README.md ../docs . ; git add -A; git commit -qm nonutf; cd "$S/exp/cafe/$p"; $K worktree list 2>&1 | head -3; h move-commits HEAD --after HEAD~2 --base HEAD~2 | tail -3
proj shallowc; echo a>a; ci -m a; printf 'bad' >/dev/null; echo b>b; ci -m b; cd ..; rm -rf shc; git clone -q --depth 1 --no-single-branch file://$PWD/shallowc shc; cd shc; git switch -q topic; $K commits origin/main..HEAD | tail -2; cd ../shallowc; $K commits main..HEAD | tail -2
