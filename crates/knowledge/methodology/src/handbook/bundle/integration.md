## Prepare to integrate

%% See `design@methodology@procedure-replacement`. Two bases, two meeting points. Following one with the
%% other's commands checks a stale branch or gets a rejected push.
Contributions meet on the branch that `base` names under `[project]` in
knowledge-architect.toml. Here that is `{{base}}`.

| If it is | Contributions meet | Who can share it |
| --- | --- | --- |
| A local branch, such as `main` | In the principal checkout | Only sessions that use this checkout and its linked worktrees. Two clones could each accept a change without seeing the other's. |
| A branch of a remote, such as `origin/main` | On the remote | Every clone that pushes there. Run `git fetch <remote>` before each check below, or you compare with an old state. |

Below, main means the branch that `base` names, and local main the branch
of that name in the principal checkout.

From the feature worktree, check whether your branch includes its current
state with `git merge-base --is-ancestor {{base}} HEAD`.
Exit 1 means you need to rebase your feature branch onto `{{base}}`.
Investigate other errors. Resolve conflicts and inspect the combined
result before asking anyone to review it.

On the clean, committed contribution, run the project's checks. With
the standard Rust setup, run the following command.

```sh
cargo --locked x gates --merge-ready
```

The last line of the report says whether the gates passed, and names what failed. If it is missing, the run was stopped.
The report shows the useful part of a failure. What each gate printed in full is in target/gates/ until the next run.

Read the result before you go on. A command after `;` runs whatever the check
found, so a failed contribution can still be committed or pushed. Use `&&` or a separate call,
and leave the check out of a pipe. `check | tail && git push` can push after a failure.

Resolve failures and check what [independent scrutiny](handbook:methods/review.md)
the result still needs.
Run the checks again if the candidate changes.

## Integrate one contribution at a time

Another session may have integrated changes during review. Check
ancestry again. If your branch lacks a new contribution, return to
preparation and reassess the combined result.

If the base is a local branch that the project also publishes, look for work whose push failed. The commits
that `git fetch origin && git log --oneline origin/main..main` lists are not on the remote, and your push would send them too. Find
out why they are there before you go on.

Substitute the commit you verified for REVISION.

**If the base is a local branch**, fast-forward it from the clean principal
checkout on main. If Git refuses, check whether main advanced before you
could integrate. If the project also publishes main, push the result to the
agreed destination.

```sh
git merge --ff-only REVISION
```

**If the base is a branch of a remote**, push first and update the principal
checkout afterwards. A rejected push then leaves local main as it was. It
usually means that someone else integrated, so return to preparation. For
`origin/main`, run the following from the clean principal checkout on main.

```sh
git push origin REVISION:main && git fetch origin && git merge --ff-only origin/main
```

If only the last step is refused, your contribution has landed. Local main
then holds commits that the remote lacks. Find out whose they are.

If publication fails, determine what reached the remote before retrying.
If the base is local, independent changes on the remote mean that someone
works outside this checkout. Coordinate recovery before rewriting shared
history.

## Retire the contribution

Confirm integration and any expected publication. Check the feature
worktree for files worth keeping, including ignored files.

From the principal checkout, remove the clean worktree with
`git worktree remove <path>`. Delete the finished local feature branch
with `git branch -d <branch>`. If the project published that feature
branch, retire it on the remote too.
