. "$(dirname "$0")/lib.sh"
new notes; for i in a b c d; do echo $i>$i; ci -m $i; done; git notes add -m n HEAD~2; echo "noted: $(git rev-parse HEAD~2) (b)"; h move-commits HEAD --after HEAD~2 --base HEAD~3 --apply | grep -vE '^(undo|clean|backup)'; echo "note still on the branch's b: $(git notes list | cut -d' ' -f2) in $(git rev-list HEAD | tr '\n' ' ')"
echo m>$S/exp/m; h reword HEAD --message-file $S/exp/m --base HEAD~3 | grep note
new untracked; for i in a b c; do echo $i>$i; ci -m $i; done; echo x>notes.txt; h move-commits HEAD --after HEAD~2 --base HEAD~2 | tail -2
new squash-list; echo a>a; ci -m base; git switch -qc t; echo b>b; ci -m b; echo b2>b; ci -m 'fixup! b'; echo c>c; ci -m c;  h squash-scattered --fixups --base main
