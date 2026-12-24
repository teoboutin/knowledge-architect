# Rebase and reorder in a project with generated files (an assembled changelog of two crates).
. "$(dirname "$0")/lib.sh"
W=/home/teo/dev/knowledge-architect/.git/klarch/worktrees/5; V=$(cd $W; $K --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
cl() { printf '# Changelog of %s\n\nThis file holds the entries of this crate only. The changelog of the whole project is ALL-CHANGES.md in its repository.\n\nCategories, in order: Migration, New features.\n\n## Next release\n\n%s' "$1" "$2"; }
proj() { new $1; cp -r $W/crates/testing/tests/projects/core/. .; sed -i "s/checker-version = \"fixture\"/checker-version = \"$V\"/; s|components = \[\]|components = [{ path = \"lib\", description = \"Test lib records\" }]|" knowledge-architect.toml
printf '\n[changelog]\nassembled = "ALL-CHANGES.md"\ncategories = ["Migration", "New features"]\n' >>knowledge-architect.toml
mkdir -p lib/docs/design lib/docs/open-issues; echo '# lib

The library.' >lib/README.md; printf '# lib — design\n\nNo decision recorded yet.\n' >lib/docs/design/README.md; printf '# Open issues — lib\n\nNothing outstanding.\n' >lib/docs/open-issues/README.md
printf '[package]\nname = "core-root"\nversion.workspace = true\n\n[workspace]\nmembers = ["lib"]\n\n[workspace.package]\nversion = "0.1.0"\n' >Cargo.toml
printf '[package]\nname = "core-lib"\nversion.workspace = true\ninclude = ["/src/**", "/CHANGELOG.md"]\n' >lib/Cargo.toml
cl core-root '- Migration, minor: the root moves.
' >CHANGELOG.md; cl core-lib '' >lib/CHANGELOG.md; g base; git switch -qc topic; }
g() { git add -A; $K generate >$S/exp/g 2>&1 || { echo "generate failed"; cat $S/exp/g; }; git add -A; git commit -qm "$1"; }
proj gen-onto; cl core-lib '- New features, patch: beta adds.
' >lib/CHANGELOG.md; g beta; git switch -q main; cl core-root '- Migration, minor: the root moves.
- New features, minor: alpha adds.
' >CHANGELOG.md; g alpha; git switch -q topic
git switch -qc r; git rebase main >$S/exp/o 2>&1; echo "git rebase exit $?"; grep CONFLICT $S/exp/o; git rebase --abort; git switch -q topic
h move-commits --onto main --base main --apply | grep -v '^undo\|^clean'; git status --short; $K commits main..HEAD | tail -2
proj gen-same-place; cl core-lib '- New features, patch: beta adds.
' >lib/CHANGELOG.md; g beta; git switch -q main; cl core-lib '- New features, patch: gamma adds.
' >lib/CHANGELOG.md; g gamma; git switch -q topic; h move-commits --onto main --base main
proj gen-stale-head; echo a>a; ci -m a; cl core-lib '- New features, patch: beta adds.
' >lib/CHANGELOG.md; ci -m "beta, not regenerated"; echo b>b; ci -m b; h move-commits HEAD --after HEAD~2 --base main
h move-commits HEAD~2 --after HEAD~1 --base main
proj gen-wip-broken; printf '\nSee `design@core-mock@nothing-here`.\n' >>README.md; ci -m "WIP dangling citation"; echo b>b; ci -m b; git switch -q main; echo u>u; ci -m u; git switch -q topic;  h move-commits --onto main --base main
proj gen-wip-toml; echo 'x = [' >>knowledge-architect.toml; ci -m "WIP broken manifest"; git revert -n HEAD; git commit -qm "repair"; git switch -q main; echo u>u; ci -m u; git switch -q topic;  h move-commits --onto main --base main; h squash-scattered HEAD HEAD~1 --base main
