. "$(dirname "$0")/lib.sh"
new reword; seq 9 >f; ci -m base; git switch -qc topic; echo a>a; ci -m one; echo b>b; ci -m "two typo"; echo c>c; ci -m three
echo dirty >>f; echo un >untracked; echo "two, fixed" >$S/exp/m
h reword HEAD~1 --message-file $S/exp/m --base main
h reword HEAD~1 --message-file $S/exp/m --base main --apply
git status --short; git log --oneline --format='%s|%b'; h backups
h reword HEAD~1 --message-file $S/exp/m --base main
h reword HEAD~1 --message-file $S/exp/m
h reword main --message-file $S/exp/m --base main
new reorder; seq 9 >f; ci -m base; git switch -qc topic; for i in a b c d; do echo $i>$i; ci -m $i; done
h move-commits HEAD --after HEAD~2 --base main
h move-commits HEAD --after HEAD~2 --base main --apply; git log --format=%s | tr '\n' ' '; git status --short
new reorder-conflict; echo 1 >f; ci -m base; git switch -qc topic; echo 2 >f; ci -m two; echo 3 >f; ci -m three
h move-commits HEAD --after main --base main
new fixup; printf 'l%s\n' $(seq 20) >f; ci -m base; git switch -qc topic; sed -i 's/^l3$/L3/' f; ci -m "Fix three" -m "body"; sed -i 's/^l15$/L15/' f; ci -m other; sed -i 's/^L3$/L3!/' f; ci -m "fixup! Fix three" -m "a remark in the fixup"
h squash-scattered --fixups --base main
h squash-scattered --fixups --base main --apply; git log --format='%s|%b'; git status --short
h squash-scattered --fixups --base main
new rebase; printf 'l%s\n' $(seq 30) >f; ci -m base; git switch -qc topic; sed -i 's/^l3$/L3/' f; ci -m three; echo n>n; ci -m n; git switch -q main; sed -i 's/^l25$/L25/' f; echo up>up; ci -m upstream; git switch -q topic
h move-commits --onto main
h move-commits --onto main --base main
h move-commits --onto main --base main --apply | tee $S/exp/out; git status --short; git log --format=%s | tr '\n' ' '
echo; u=$(sed -n 's/^undo:   //p' $S/exp/out); eval "$u"; echo "undo exit $?"; git status --short; git log --format=%s | tr '\n' ' '
h move-commits --onto main --base main --apply >/dev/null; h move-commits --onto main --base main
