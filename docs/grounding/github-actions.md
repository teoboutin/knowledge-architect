# GitHub Actions and rulesets: what this repository's CI decisions lean on

Findings established outside this project, in GitHub's documentation, on how a workflow is started,
how a job's check is reported, and which checks a branch ruleset counts. The heads that lean on
them cite this file. Each is read again at the source it names before a decision relies on it. The
source is the repository github/docs, read with
`gh api repos/github/docs/contents/<path>?ref=<commit>` at the commit 25e3666845c5 of its main
branch, on 2026-12-02. A page is named by its path in that repository, under the name `docs`.

## What starts a workflow on a pull request

- **`pull_request` starts a workflow on three activity types by default.**
  `path@elsewhere@docs/content/actions/reference/workflows-and-actions/events-that-trigger-workflows.md`,
  section `pull_request`: "By default, a workflow only runs when a `pull_request` event's activity
  type is `opened`, `synchronize`, or `reopened`."
- **`on.pull_request` has no filter on the draft state.** `path@elsewhere@docs/content/actions/reference/workflows-and-actions/workflow-syntax.md`
  documents, for `pull_request`, the filters `on.<event_name>.types`,
  `on.<pull_request|pull_request_target>.<branches|branches-ignore>` and
  `on.<push|pull_request|pull_request_target>.<paths|paths-ignore>`, and no other; the page holds
  no filter on the draft state.
- **A scheduled workflow runs on the default branch alone, and is turned off when the repository is
  idle.** `path@elsewhere@docs/content/actions/reference/workflows-and-actions/events-that-trigger-workflows.md`,
  section `schedule`: "Scheduled workflows will only run on the default branch." and "In a public
  repository, scheduled workflows are automatically disabled when no repository activity has
  occurred in 60 days."
- **A concurrency group is shared across the repository.**
  `path@elsewhere@docs/data/reusables/actions/actions-group-concurrency.md`: "if another job or workflow using the same
  concurrency group in the repository is in progress, the queued job or workflow will be
  `pending`".
- **A pull request that conflicts with its base starts no `pull_request` workflow.**
  `path@elsewhere@docs/content/actions/reference/workflows-and-actions/events-that-trigger-workflows.md`,
  section `pull_request`: "Workflows will not run on `pull_request` activity if the pull request has
  a merge conflict. The merge conflict must be resolved first."

## Which checks a ruleset counts

- **A required check is matched by its name alone.**
  `path@elsewhere@docs/content/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/troubleshooting-rules.md`,
  section "Troubleshooting required status checks": "Required status checks do not take workflow,
  matrix, or event trigger types into account."
- **A job skipped by a condition reports success.**
  `path@elsewhere@docs/data/reusables/actions/workflows/skipped-job-status-checks-passing.md`, shown on
  `path@elsewhere@docs/content/actions/how-tos/write-workflows/choose-when-workflows-run/control-jobs-with-conditions.md`:
  "A job that is skipped will report its status as "Success". It will not prevent a pull request from
  merging, even if it is a required check." The page
  `path@elsewhere@docs/content/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks.md`,
  section "Handling skipped but required checks", gives the same as a table row, "A job is skipped
  by a conditional | The job reports "Success"", and another row: a workflow skipped by path
  filtering, branch filtering or a commit message leaves its checks "in a "Pending" state" that
  blocks merging; it names no filter by activity type.
- **A run started by `workflow_dispatch` satisfies no required check of a ruleset.** The same
  troubleshooting page, section "Checks from some workflow jobs are not evaluated": "if a workflow is
  triggered by `workflow_dispatch` on a pull request's head branch, checks reported by its jobs do
  not appear in the pull request's checks section. Even if the checks pass for the head commit, they
  do not satisfy a required status check in a branch ruleset."
- **A required check reads the latest check suite of each workflow.** The same troubleshooting page,
  section "Check runs created with `GITHUB_TOKEN` stay "Expected"", which the commit 1e2b8ffbfe of
  github/docs added on 2026-11-27: "required status checks only evaluate the latest check suite for
  each workflow. If the check run is attached to an older workflow run, and the same workflow has a
  newer run on the commit, the check run doesn't count toward the requirement." The section is about
  check runs a workflow creates through the REST API with the `GITHUB_TOKEN`. The reading
  `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head` takes is the
  sentence's general clause: a workflow's latest run on a commit is the check suite the requirement
  reads, so an earlier run of the same workflow on that commit is no verdict. That reading is this
  project's, not the page's.

## How a step's shell runs

- **An explicit `bash` adds `pipefail` and drops the profile.** `path@elsewhere@docs/content/actions/reference/workflows-and-actions/workflow-syntax.md`:
  "When `shell: bash` is specified, `-o pipefail` is also applied to enforce early exit from
  pipelines that generate a non-zero exit status." The table of supported shells,
  `path@elsewhere@docs/data/reusables/actions/supported-shells.md`, gives the command of an unspecified shell on Linux
  as `bash -e {0}`, and of `bash` as `bash --noprofile --norc -eo pipefail {0}`.
