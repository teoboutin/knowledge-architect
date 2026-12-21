# What the triocfd tool's source says, read for the `git` crate

Findings read in the source of the triocfd tool's `history` subcommand, which the history commands
port, at revision 40a08434ea9a5ebc1af93627f734e6ff3dce1d34 of the triocfd repository.

## Where triocfd leaves a stopped rewrite `subject:rebase-interruption`

### How its rebase driver leaves a rewrite

It grounds `design@git@replay-and-fold-answer-one-commit-at-a-time`, on the one advantage a rebase has
over a merge per commit: a run that resumes after a stop.

- **`checkout_branch`**, in
  `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/common/rebase.py`, runs
  `git rebase --abort` where git's `rebase-merge` directory exists, then
  `git checkout --force <branch>`; `restore_branch`, in the same file, calls it.
- **`_apply` of `move-commits`**, in
  `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/gather/move/command.py`, runs the
  rebase on a detached HEAD, and every path after it calls `restore_branch` or `checkout_branch`,
  or `git checkout --force <branch>` after the branch moved; `squash-scattered`, in
  `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/gather/squash/command.py`, imports
  and calls the same two functions. So a stopped rebase is left only where the run is killed.
- **No command resumes a stopped rebase**: `git grep -n 'resume\|--continue'` over
  `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/gather/` and
  `path@elsewhere@triocfd/tools/triocfd-cli/src/triocfd_cli/common/` at that revision returns nothing.
