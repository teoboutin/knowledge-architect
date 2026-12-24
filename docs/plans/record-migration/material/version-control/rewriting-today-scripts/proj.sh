proj() { new $1; cp -r $W/crates/testing/tests/projects/core/. .; sed -i "s/checker-version = \"fixture\"/checker-version = \"$V\"/; s|components = \[\]|components = [{ path = \"lib\", description = \"Test lib records\" }]|" knowledge-architect.toml
printf '\n[changelog]\nassembled = "ALL-CHANGES.md"\ncategories = ["Migration", "New features"]\n' >>knowledge-architect.toml
mkdir -p lib/docs/design lib/docs/open-issues; echo '# lib

The library.' >lib/README.md; printf '# lib — design\n\nNo decision recorded yet.\n' >lib/docs/design/README.md; printf '# Open issues — lib\n\nNothing outstanding.\n' >lib/docs/open-issues/README.md
printf '[package]\nname = "core-root"\nversion.workspace = true\n\n[workspace]\nmembers = ["lib"]\n\n[workspace.package]\nversion = "0.1.0"\n' >Cargo.toml
printf '[package]\nname = "core-lib"\nversion.workspace = true\ninclude = ["/src/**", "/CHANGELOG.md"]\n' >lib/Cargo.toml
cl core-root '- Migration, minor: the root moves.
' >CHANGELOG.md; cl core-lib '' >lib/CHANGELOG.md; g base; git switch -qc topic; }
g() { git add -A; $K generate >$S/exp/g 2>&1 || { echo "generate failed"; cat $S/exp/g; }; git add -A; git commit -qm "$1"; }
W=/home/teo/dev/knowledge-architect/.git/klarch/worktrees/5; V=$(cd $W; $K --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1)
cl() { printf '# Changelog of %s\n\nThis file holds the entries of this crate only. The changelog of the whole project is ALL-CHANGES.md in its repository.\n\nCategories, in order: Migration, New features.\n\n## Next release\n\n%s' "$1" "$2"; }
