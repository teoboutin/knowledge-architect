# Contribute

Prepare the change against the branch that will receive it. A conflict
discovered after review can change the very behaviour a reviewer examined.
For [intermediate reviews](../methods/review.md), tell the reader
which parts are ready and what remains open.

A failed check or conflict can leave you choosing between two
different behaviours. For a code repair, use [Implementation](../methods/implement.md)
to examine what the change affects. Reopen [design](../methods/design.md)
when the choice itself needs reconsideration.

## Essential responsibilities

These are mandatory whenever they apply. Only the owner can make an
exception, for the case at hand or as a standing one recorded with its scope.

- Verify the contribution before integration. Run the applicable checks
  before requesting any further review of the integration candidate.
- Confirm that verification covers the result being integrated. If a repair
  or a change to the base affects an earlier conclusion, repeat the
  relevant checks.
- Confirm that someone independent answered each
  [question the work raises](../methods/review.md#which-questions-does-the-work-raise)
  and looked at how the parts fit together, with a reviewer for each question
  unless the change is very small. Work beyond a trivial correction
  needs a reader even if you saw no question. Remember what you settled with
  the owner. The diff does not show it.
  Work added since the review raises its own. Whether a repair or a rebase
  deserves another reading is a matter of judgement.
- Establish what the owner has authorised you to integrate and publish.
  A standing delegation may already answer either question.
- Confirm the outcome before retiring working material. Preserve unrelated
  work and branches that still serve a purpose.

## Prepare a history others can follow

Your **working history** can include frequent checkpoints. Read the
**contribution history** as someone trying to understand why the
changes belong together. Can they follow a refactor separately from
the behaviour change it enables? Keep useful divisions. Where project
rules permit a rewrite, consider regrouping changes that only make
sense together.

`git rebase -i` is hard to use without an editor. `cargo klarch history`
does the usual steps in one call each. `reword` replaces or edits messages,
`squash-scattered` gathers commits or folds fixups, and `move-commits`
changes their order. Each prints its plan first and changes something
only with `--apply`. Before you push, `list-large-paths` shows large files the
branch would leave in the history. Plain Git works too.

Preserve historical work documents through integration. A plan and
its reports can disappear if you combine the commits that introduced
and retired them. Comparing the final trees would miss that loss.

Before giving up the original history, try retrieving those documents
from the proposed history. Follow the pointers given to reviewers and
successors. Update handoffs if the revisions they name will disappear.
If the integration procedure itself squashes commits, arrange for
the documents to survive first. See [retiring a plan](../methods/plan.md).

### Show the owner where to look first

An owner can rarely read a large branch from end to end. Tell them, in the
report or the pull request, which few places deserve their attention and why.
For example, name a choice you made without them, a promise to users that
changed or the part you are least sure of. Say which commits only move or
rename things.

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
- Wait if the owner asked to examine the result first or if the contribution
  still needs a decision reserved to the owner.
- If the owner left a suggestion unanswered and the choice is within your
  discretion, decide it on its merits. Tell the owner what you decided and
  why. Never present silence as approval.
- Once the branch is ready and those conditions are met, proceed through
  the merge without asking again. Publication requires separate authority.

Open the pull request with `gh pr create --title <title> --body <body>`, or `--fill`. This starts CI, and so
does every later push. If the branch touches paths, processes or line endings, you can open it before the
review ends. Windows runs only there and often finds that kind of defect.

After opening it and after each push, wait for the check of the commit you pushed. Run this as one
background command, so that you are called when it ends.

```sh
gh pr view --json number -q .number || exit 4
for try in $(seq 90); do
  read -r head mergeable check < <(gh pr view --json headRefOid,mergeable,statusCheckRollup -q '"\(.headRefOid) \(.mergeable) \([.statusCheckRollup[] | select(.workflowName == "ci" and .name == "check")] | max_by(.startedAt) | if . == null then "NONE" elif .status != "COMPLETED" then "RUNNING" else .conclusion end)"')
  if [ "$head" = "$(git rev-parse HEAD)" ]; then
    case "$check" in
      SUCCESS) echo "check passed on $head"; exit 0 ;;
      NONE) [ "$mergeable" != CONFLICTING ] || [ "$try" -lt 3 ] || { echo "conflict with main, so GitHub starts no run"; exit 3; } ;;
      RUNNING) ;;
      *) echo "check ended with $check on $head"; gh pr checks --required; exit 1 ;;
    esac
  fi
  sleep 30
done
echo "no result for $(git rev-parse HEAD) after 45 minutes. GitHub has ${head:-no answer}, with the check ${check:-unknown}"; exit 4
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

Then read the result on Windows. This waits for it in one background command.

```sh
until n=$(gh pr view <number> --json statusCheckRollup -q '[.statusCheckRollup[] | select(.workflowName == "platforms")] | if length == 0 then 1 else map(select(.status != "COMPLETED")) | length end') && [ "$n" = 0 ]; do sleep 30; done; gh pr view <number> --json statusCheckRollup -q '.statusCheckRollup[] | select(.workflowName == "platforms") | [.name, .status, .conclusion] | @tsv'
```

If it failed, repair the code or the test on a new branch while you remember the change, or
open an issue. It does not stop other merges. It stops the next release.

If the merge added a published crate, or removed one that has only its placeholder on crates.io,
tell the owner. They publish or delete the placeholder, as `path@agent-config@release.md` describes.

## Clear what the work left behind

Temporary material protects you while you work. Left in place, it makes
the next person stop and wonder whether it still matters. Look for what your
own work created.

- **A backup from a history rewrite.** Do this as soon as you have checked the
  rewrite, while the old branch is still there to compare. Check the files and
  the [historical documents](#prepare-a-history-others-can-follow). Then run the
  command the rewrite printed to drop its backup.
- **A backup you missed.** `cargo klarch history backups` lists those of every
  session in this clone. Each name contains its branch. Drop your own by name,
  since an age alone would take other people's too.
- **Slots and temporary branches.** Copy a report worth keeping from its scratch
  directory to a place beside the work it supports. Release the slots once their
  agents have ended. If the release names a program that still works in one, stop
  it promptly if it is yours. The slot is already free for others.
- **Scratch directories.** Delete your own once you have copied what is worth
  keeping. Ask the owner before deleting one that another session made. It can hold
  the only copy of a report.
- **Slots that nobody uses.** Each keeps a build on disk. You may remove free
  ones when space runs short. Look at `cargo klarch worktree list`, then run
  `cargo klarch worktree prune --slots-only --unused-for <days>`. Without
  `--slots-only` it also deletes scratch directories. `--dry-run` lists what
  would go, to show the owner when you ask.
- **Notes and files made for one trial.** Keep what someone would need to repeat
  a finding, with the finding.

Look at what something holds before you delete it. Leave alone what another
session made, and ask before removing anything the owner may want.
