. "$(dirname "$0")/lib.sh"
q() { h "$@" | grep -vE '^(undo|clean up|backup|base:|range:)'; }
new head-on-tag; echo a>a; ci -m a; echo b>b; ci -m b; git tag t; git symbolic-ref HEAD refs/tags/t; git status | head -2; echo m>$S/exp/m; q reword HEAD --message-file $S/exp/m --base HEAD~1
new detached; echo a>a; ci -m a; echo b>b; ci -m b; git checkout -q --detach; q reword HEAD --message-file $S/exp/m --base HEAD~1
new index-var; echo a>a; ci -m a; echo b>b; ci -m b; echo c>c; ci -m c; cp .git/index ../idx; GIT_INDEX_FILE=$S/exp/idx q reword HEAD --message-file $S/exp/m --base HEAD~1; GIT_INDEX_FILE=$S/exp/idx q backups
new global-ignore; echo a>a; ci -m a; echo b>b; ci -m b; echo c>c; ci -m c; touch .b.swp; printf '*.swp\n' >$S/exp/gi; printf "[core]\n\texcludesFile = $S/exp/gi\n" >$S/exp/gc; GIT_CONFIG_GLOBAL=$S/exp/gc git status --short; echo "(git status: clean above)"; GIT_CONFIG_GLOBAL=$S/exp/gc q move-commits HEAD --after HEAD~2 --base HEAD~2
new signed; echo a>a; ci -m a; echo b>b; ci -m b; echo c>c; ci -m c; C=$(git cat-file commit HEAD | sed '/^committer/a gpgsig -----BEGIN SSH SIGNATURE-----\n abc\n -----END SSH SIGNATURE-----' | git hash-object -t commit -w --stdin); git reset -q $C; q reword HEAD~1 --message-file $S/exp/m --base HEAD~2 --apply
new shallow-src; for i in 1 2 3 4 5; do echo $i>f; ci -m $i; done; git switch -qc topic; echo t>t; ci -m t; git switch -q main; echo 6 >f; ci -m 6; cd ..; rm -rf shallow; git clone -q --depth 1 --no-single-branch "file://$PWD/shallow-src" shallow; cd shallow; git switch -q topic; q move-commits --onto origin/main --base origin/main
new replace; echo a>a; ci -m a; echo b>b; ci -m b; echo c>c; ci -m c; git replace --graft HEAD HEAD~2; git log --oneline | cat;  q reword HEAD --message-file $S/exp/m --base HEAD~2
new large; echo a>a; ci -m a; git switch -qc t; head -c 700000 /dev/zero >big; ci -m big; git mv big b2; ci -m mv; q list-large-paths --base main; q list-large-paths --base main --min-bytes 1M
new subdir; mkdir s; echo a>s/a; ci -m a; echo b>s/b; ci -m b; cd s; echo hi >m; q reword HEAD --message-file m --base HEAD~1 --apply
cd $S/exp; mkdir -p norepo; cd norepo; q backups; new bare; cd $S/exp; rm -rf bare; git init -q --bare bare; cd bare; q backups
new fr; echo a>a; ci -m a; cd $S/exp/norepo; LC_ALL=fr_FR.UTF-8 LANGUAGE=fr git status; LC_ALL=fr_FR.UTF-8 LANGUAGE=fr q backups
new user-merge-config; printf 'a\nb\nc\n' >f; ci -m base; git switch -qc topic; printf 'a\nB\nc\n' >f; ci -m B; git switch -q main; git mv f g; ci -m mv; git switch -q topic; git config merge.renames false; q move-commits --onto main --base main; git config --unset merge.renames
new reorder-rename; seq 40 >f; ci -m base; git switch -qc topic; git mv f g; ci -m "rename f"; sed -i 's/^20$/X/' g; ci -m "edit g"; q move-commits HEAD --after main --base main
git switch -qc r; printf '#!/bin/sh\nsed -n "2p;1p;3,\\$p" "$1" >"$1.n"; mv "$1.n" "$1"\n' >$S/exp/ed; chmod +x $S/exp/ed; GIT_SEQUENCE_EDITOR=$S/exp/ed git rebase -q -i main; echo "git rebase -i exit $?"; git log --format=%s | tr '\n' ' '
