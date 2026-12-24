. "$(dirname "$0")/lib.sh"
P=.knowledge-architect/worktrees/slots; rel() { W release $(last) >/dev/null; }
say J1 git worktree remove --force that cannot delete a directory; repo j1; git worktree add -q --detach w; mkdir -p w/ro; touch w/ro/f; chmod 555 w/ro; git worktree remove --force w; echo "exit $?"; git worktree list | wc -l; ls -A w; chmod 755 w/ro
say J2 git worktree add copies config.worktree and the sparse state; repo j2; git config extensions.worktreeConfig true; git config --worktree a.b c; git worktree add -q --detach w; cat .git/worktrees/w/config.worktree
say J3 git worktree remove of an absent directory; repo j3; git worktree add -q --detach w; rm -rf w; git worktree remove w; echo "exit $?"; git worktree list | wc -l
say J4 check-ignore through a link; repo j4; ln -s /nowhere target; git check-ignore -q target/; echo "exit $?"
say J5 check-ignore with and without slash when absent; rm target; git check-ignore -q target; echo "no slash $?"; git check-ignore -q target/; echo "slash $?"
say J6 git clean -ffdx and a nested worktree, a nested repository, a submodule; repo j6; git worktree add -q --detach w; (cd w; mkdir n; git init -q n; git worktree add -q --detach inner; git clean -ffdx -q -- :/; ls -A); git worktree list | wc -l
