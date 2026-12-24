. "$(dirname "$0")/lib.sh"
cmp() { # rebase with git on a copy, then klarch
 git branch -q copy; git -c advice.skippedCherryPicks=false rebase -q main copy >/dev/null 2>$S/exp/err; r=$?; echo "git rebase exit $r; $(git log --format=%s main..HEAD | tr '\n' ' ')"; [ $r = 0 ] || { head -3 $S/exp/err; git rebase --abort; }; git switch -q topic
 h move-commits --onto main --base main; }
new renamed-upstream; mkdir d; printf 'l%s\n' $(seq 30) >d/f; ci -m base; git switch -qc topic; sed -i 's/^l3$/L3/' d/f; ci -m three; git switch -q main; mkdir e; git mv d/f e/f; ci -m moved; git switch -q topic; cmp
new dir-renamed-newfile; mkdir d; printf 'l%s\n' $(seq 30) >d/f; seq 50 >d/g; ci -m base; git switch -qc topic; echo new >d/new; ci -m addnew; git switch -q main; git mv d e; ci -m moved; git switch -q topic; cmp
new partly-upstream; printf 'l%s\n' $(seq 30) >f; ci -m base; git switch -qc topic; sed -i 's/^l3$/L3/;s/^l20$/L20/' f; ci -m both; git switch -q main; sed -i 's/^l3$/L3/' f; ci -m cherry; git switch -q topic; cmp
new wholly-upstream; printf 'l%s\n' $(seq 30) >f; ci -m base; git switch -qc topic; sed -i 's/^l3$/L3/' f; ci -m three; echo k>k; ci -m k; git switch -q main; sed -i 's/^l3$/L3/' f; ci -m cherry; git switch -q topic; cmp
new slider; printf 'fn a() {\n    x();\n}\n\nfn b() {\n    y();\n}\n' >f; ci -m base; git switch -qc topic; printf 'fn a() {\n    x();\n}\n\nfn n() {\n    z();\n}\n\nfn b() {\n    y();\n}\n' >f; ci -m addfn; git switch -q main; printf 'fn a() {\n    x();\n}\n\nfn b() {\n    y2();\n}\n\nfn tail() {\n}\n' >f; ci -m up; git switch -q topic; cmp
new binary; head -c 3000 /dev/urandom >b; ci -m base; git switch -qc topic; head -c 3000 /dev/urandom >b; ci -m bin; git switch -q main; echo u>u; ci -m up; git switch -q topic; cmp
new mode; echo x>x; ci -m base; git switch -qc topic; chmod +x x; ci -m mode; git switch -q main; echo u>u; ci -m up; git switch -q topic; cmp
new merge-in-range; echo x>x; ci -m base; git switch -qc topic; echo a>a; ci -m a; git switch -q main; echo u>u; ci -m up; git switch -q topic; git merge -q -m "Merge main" main; echo b>b; ci -m b; git switch -q main; echo v>v; ci -m up2; git switch -q topic; cmp
new behind; echo x>x; ci -m base; git switch -qc topic; git switch -q main; echo u>u; ci -m up; git switch -q topic; cmp; h move-commits --onto main --base main --apply; git log --oneline | cat
new stacked; echo x>x; ci -m base; git switch -qc a; echo 1>a1; ci -m a1; echo 2>a2; ci -m a2; git switch -qc b; echo b>b; ci -m b1; git switch -q main; git merge -q --squash a; git commit -qm "squashed a"; git switch -q b
h move-commits --onto main --base main; h move-commits --onto main --base a
