## Prepare against origin/main

Follow the Git section of .knowledge-architect/guide.md. Fetch origin/main
and bring the branch up to date as described in point 3 before judging readiness.

Check `git rev-list --count origin/main..HEAD`. GitHub allows
at most 100 commits in a rebase merge. If the branch approaches that limit,
prepare the contribution history while preserving the work documents and
revisions readers need. Leave room for review repairs.

Run `cargo --locked x gates --merge-ready` in the feature worktree.
Resolve failures before asking for any further review. Recheck the candidate
after repairs.

## Review and open a pull request

- Ensure independent scrutiny covers the branch before merging. For gaps, ask readers
  directly or use the managed review operation. Choose coverage according to the
  consequences. A single reader checking an issue against its source can be enough.
- Verify findings against their sources. Check repairs and any new risks they introduce.
  Use point 2 of the repository guide to append or fold repairs so each commit passes.
%% See `design@knowledge-architect@owner-reservations`.
- Wait if the owner asked to examine the result first or if the contribution
  still needs a decision reserved to the owner.
- If the owner left a suggestion unanswered and the choice is within your
  discretion, decide it on its merits. Tell the owner what you decided and
  why. Never present silence as approval.
- Once the branch is ready and those conditions are met, proceed through
  the merge without asking again. Publication requires separate authority.
- Once the branch is rebased and the repairs are pushed, open its pull request, not as a draft,
  with its title and body given so that no prompt waits: `gh pr create --fill`, or
  `gh pr create --title <title> --body <body>`, per `design@knowledge-architect@ci-trigger-shape`.
  That starts CI, and every later push to it re-runs it.
- **After the pull request is opened, and after each push to it, wait for CI with the watch of the
  head's run**, never of the branch's latest run, per `design@knowledge-architect@watch-the-head-run`,
  run as one background command, which re-invokes the session when it exits. It reads the run from
  the pull request's check `check` once GitHub's head of the pull request is `HEAD`; it exits 3
  while the pull request conflicts with main, on which GitHub starts no run, and runs the watch
  again while a watch ends on an error of `gh` before its run completes:

```sh
until id=$(gh pr view --json headRefOid,statusCheckRollup -q "select(.headRefOid == \"$(git rev-parse HEAD)\") | .statusCheckRollup[] | select(.workflowName == \"ci\" and .name == \"check\") | .detailsUrl | capture(\"/runs/(?<id>[0-9]+)/\").id") && [ -n "$id" ]; do [ "$(gh pr view --json mergeable -q .mergeable)" != CONFLICTING ] || { echo "the pull request conflicts with main: rebase, per the rebase instructions in the repository guide"; exit 3; }; sleep 10; done; until gh run watch "$id" --exit-status; do [ "$(gh run view "$id" --json status -q .status)" != completed ] || { gh run view "$id" --exit-status > /dev/null; exit; }; sleep 10; done
```

## Merge through GitHub after CI passes on the current head

Main accepts
   no direct push, per `design@knowledge-architect@main-is-guarded-by-a-ruleset`, and takes a rebase
   merge, per `design@knowledge-architect@rebase-merge-alone`: a ruleset requires a pull request whose branch is up to date with main and
   whose CI check passed, and a linear history. The merge predicate:

```sh
git fetch origin main
git merge-base --is-ancestor origin/main HEAD    # still true, or go back to the rebase instructions in the repository guide; a line the
                                                 # branch adds or removes that the rebase changed,
                                                 # as `range-diff` shows, is reviewed as a repair is,
                                                 # under review guidance
gh pr view <branch> --json headRefOid             # equal to `git rev-parse HEAD`
gh pr view <branch> --json statusCheckRollup -q '.statusCheckRollup[] | select(.workflowName == "ci" and .name == "check") | .conclusion'
                                                 # SUCCESS: the check `check` of the latest run of
                                                 # ci.yml on that head
gh pr merge <branch> --rebase
```

## Confirm the result and retire the branch

Keep cleanup separate from the merge so the feature worktree stays
available until the outcome is known. Use `gh pr view <number> --json
state,headRefOid,mergeCommit` to confirm MERGED for the reviewed head.
Return to the clean principal checkout on main. Fetch with
`git fetch origin main` and fast-forward with `git merge --ff-only origin/main`.
Confirm main contains the reported merge commit.

Check the feature worktree for local files worth keeping and remove it
with `git worktree remove <path>` only when clean. Retire only branches
still pointing at the confirmed head and no longer needed. For the
published feature branch use `git push origin --delete <branch>`.
GitHub rewrites commit identities during a rebase merge, so Git may
refuse ordinary local deletion. After verifying the merged head against
the local feature branch, use `git branch -d <branch>`, or `git branch -D <branch>`
if the rewritten identities prevent deletion.

- The check `check` of the pull request's head is read, rather than `gh run list --commit`, which
  can list no run for minutes after the run exists, the exit code of `gh pr checks`, or any run of
  another workflow, per `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`:
  a run of `platforms.yml` is no merge verdict.
- **After the merge, read the run of `platforms.yml` on the pull request's last head, once it has
  finished**, per `design@knowledge-architect@post-merge-platform-read`, read whole. The command,
  run as one background command, reads the checks of the merged pull request's last head itself,
  waits until `platforms.yml` reports a check and each reports `COMPLETED`, its test computed in
  the query with no pipe, then prints them:
  `until n=$(gh pr view <number> --json statusCheckRollup -q '[.statusCheckRollup[] | select(.workflowName == "platforms")] | if length == 0 then 1 else map(select(.status != "COMPLETED")) | length end') && [ "$n" = 0 ]; do sleep 30; done; gh pr view <number> --json statusCheckRollup -q '.statusCheckRollup[] | select(.workflowName == "platforms") | [.name, .status, .conclusion] | @tsv'`.
- A merge to main publishes nothing. A release is a separate procedure, per
  `design@knowledge-architect@publish-after-merge`.
- **A merge that adds a published crate, or removes one whose only version on crates.io is its
  placeholder, is followed by the owner's publish, or deletion, of that placeholder**, as
  the placeholder procedure in `path@agent-config@release.md` says: tell the owner once the merge has landed.
