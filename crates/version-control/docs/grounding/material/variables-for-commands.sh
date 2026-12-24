#!/bin/bash
# variables-for-commands.sh <new directory>: which GIT_ variables a command gets from Git, in the main worktree and in
# a linked one. The findings are `grounding@version-control@variables-git-sets-for-commands`.
set -u
for name in $(env | sed -n 's/^\(GIT_[A-Z0-9_]*\)=.*/\1/p'); do unset "$name"; done
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
mkdir -p "$1"; cd "$1"; D=$PWD
git --version
printf '#!/bin/sh\nenv | sed -n "s/^\\(GIT_[A-Z_]*\\)=.*/\\1/p" | grep -v CONFIG_ | sort | tr "\\n" " " > "%s/seen"\n' "$D" > show; chmod +x show
git init -q -b main main; git init -q --bare host.git; cd main
git config user.name t; git config user.email t@example.invalid; git remote add origin ../host.git
git commit -q --allow-empty -m one; git commit -q --allow-empty -m two; git commit -q --allow-empty -m three
git worktree add -q -b side ../linked
cp ../show .git/hooks/pre-commit; cp ../show .git/hooks/pre-push
say() { printf '%-9s %-14s %s\n' "$1" "$2" "$(cat "$D/seen")"; rm "$D/seen"; }
for where in main linked; do
    cd "$D/$where"
    git rebase -q -f -x "$D/show" HEAD~1 2>/dev/null; say $where 'rebase -x'
    git bisect start HEAD HEAD~2 > /dev/null 2>&1; git bisect run "$D/show" > /dev/null 2>&1 || :; git bisect reset > /dev/null 2>/dev/null; say $where 'bisect run'
    git commit -q --allow-empty -m four; say $where pre-commit
    git push -q origin HEAD 2>/dev/null; say $where pre-push
done
