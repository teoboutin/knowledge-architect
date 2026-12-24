## Prepare for local integration

Local main is the integration point. This procedure is safe only when
concurrent sessions share a principal checkout and its linked worktrees.
Two independent clones could each accept a change without seeing the
other's contribution.

Main is the branch that `base` names under `[project]` in
knowledge-architect.toml. From the feature worktree, check whether your
branch includes its current state with
`git merge-base --is-ancestor {{base}} HEAD`.
Exit 1 means you need to rebase your feature branch onto local main.
Investigate other errors. Resolve conflicts and inspect the combined
result before asking anyone to review it.

On the clean, committed contribution, run the project's checks. With
the standard Rust setup, run the following command.

```sh
cargo --locked x gates --merge-ready
```

Resolve failures and check what [independent scrutiny](handbook:methods/review.md)
the result still needs.
Run the checks again if the candidate changes.

## Integrate one contribution at a time

Another session may have integrated changes during review. Check
ancestry again. If your branch lacks a new contribution, return to
preparation and reassess the combined result.

From the clean principal checkout on main, fast-forward to the verified
revision. Substitute the commit you verified for REVISION.

```sh
git merge --ff-only REVISION
```

If Git refuses, check whether main advanced before you could integrate.
If the project publishes main, push the successful fast-forward to the
agreed destination.

If publication fails, determine what reached the remote before retrying.
Independent changes on the remote call the shared checkout assumption
into question. Coordinate recovery before rewriting shared history.

## Retire the contribution

Confirm integration and any expected publication. Check the feature
worktree for files worth keeping, including ignored files.

From the principal checkout, remove the clean worktree with
`git worktree remove <path>`. Delete the finished local feature branch
with `git branch -d <branch>`. If the project published that feature
branch, retire it on the remote too.
