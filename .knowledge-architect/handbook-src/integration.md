## Prepare against origin/main

Bring the branch up to date as the Git section of .knowledge-architect/guide.md describes.

Count its commits with `git rev-list --count origin/main..HEAD`. GitHub refuses a rebase
merge of more than 100. If you come near that, group the commits that belong together, leave room
for repairs, and check that plans and reports from the middle of the branch survive.

Run `cargo --locked x gates --merge-ready` in the feature worktree and resolve the failures before
asking for a review. Run it again after repairs.

## Review and open a pull request

- Check that someone independent answered each question the branch raises, as the
  essential responsibilities above require. Launch a reviewer for any gap.
- Verify findings against their sources. Check repairs and any new risks they introduce.
%% See `design@knowledge-architect@owner-reservations`.
- Wait if the owner asked to examine the result first or if the contribution
  still needs a decision reserved to the owner or reopened with them.
- What an open design discussion is about waits for the owner, and so does a consequential choice
  that came up while you worked alone.
- If they left another suggestion unanswered and the choice is within your
  discretion, decide it on its merits, and ask once more if it matters. If
  merging would reach users at once or be costly to undo, wait for the answer.
  Tell the owner what you decided and why, and that they have not answered. Never
  present silence as approval.
- Once the branch is ready and those conditions are met, proceed through
  the merge without asking again. Publication requires separate authority.

Give the branch its shape first, as described above. A rewrite after the pull request is open costs another run of CI.

Open the pull request with `gh pr create --title <title> --body <body>`, or `--fill`. This starts CI, and so
does every later push. The body is a good place to say
[where the owner should look first](#show-the-owner-where-to-look-first), and `--fill` takes it from the commits. If the branch touches paths, processes or line endings, you can open it before the
review ends. Windows runs only there and often finds that kind of defect.

%% See `design@knowledge-architect@when-ci-runs-and-which-result-counts`.
After opening it and after each push, wait for the check of the commit you pushed. Run this as one
background command, so that you are called when it ends.

```sh
cargo x ci-watch
```

| Exit | Meaning |
| --- | --- |
| 0 | The check passed. |
| 1 | It failed, or was cancelled. Read its log. If you did not touch what failed, see `design@knowledge-architect@blocking-jobs`. |
| 3 | The branch conflicts with main. Bring it up to date. |
| 4 | There is no pull request, or no result in time. Did you push your commit? |

Other ways to ask mislead. The latest run of the branch can belong to the commit before,
`gh run list --commit` can miss a run for minutes, and `gh run view --exit-status` exits 0 for a
cancelled run.

## Merge through GitHub after CI passes on the current head

```sh
git fetch origin main
git merge-base --is-ancestor origin/main HEAD    # exit 1: main moved, bring the branch up to date
gh pr merge --rebase --match-head-commit "$(git rev-parse HEAD)"
```

GitHub refuses the merge unless the check passed and the branch contains main. The last option
also refuses it when GitHub has another commit than you. Do not wait for Windows.
If moving the branch changed a line you wrote, look at it again as you would a repair.

%% See `design@knowledge-architect@publish-after-merge`.
A merge publishes nothing.

## Confirm the result and retire the branch

Keep cleanup separate from the merge so the feature worktree stays
available until the outcome is known. Use `gh pr view <number> --json
state,headRefOid,mergeCommit` to confirm MERGED for the reviewed head.
Return to the clean principal checkout on main. Fetch with
`git fetch origin main` and fast-forward with `git merge --ff-only origin/main`.
Confirm main contains the reported merge commit.

Check the feature worktree for local files worth keeping, ignored ones
included (`git status --ignored`), since Git deletes those without a word. Remove it
with `git worktree remove <path>` only when clean. Retire only branches
still pointing at the confirmed head and no longer needed. For the
published feature branch use `git push origin --delete <branch>`.
GitHub rewrites commit identities during a rebase merge, so Git may
refuse ordinary local deletion. After verifying the merged head against
the local feature branch, use `git branch -d <branch>`, or `git branch -D <branch>`
if the rewritten identities prevent deletion.

%% See `design@knowledge-architect@blocking-jobs`.
Then read the result on Windows. Run this in the background too. It exits with the codes above.

```sh
cargo x ci-watch --windows <number>
```

If it failed, repair the code or the test on a new branch while you remember the change, or
open an issue. It does not stop other merges. It stops the next release.

If the merge added a published crate, or removed one that has only its placeholder on crates.io,
tell the owner. They publish or delete the placeholder, as `path@agent-config@release.md` describes.
