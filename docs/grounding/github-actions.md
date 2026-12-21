# GitHub Actions and rulesets: what this repository's CI decisions lean on

Findings established outside this project, in GitHub's documentation, on how a workflow is started,
how a job's check is reported, and which checks a branch ruleset counts.
Recheck each finding at the source it names before a decision relies on it.
The source is the repository github/docs, read with
`gh api repos/github/docs/contents/<path>?ref=<commit>` at the commit 25e3666845c5 of its main
branch, on 2026-12-02. A page is named by its path in that repository, under the name `docs`.

## When GitHub schedules or skips a run `subject:workflow-triggers`

### What starts a workflow on a pull request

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
  occurred in 60 days." and "Notifications for scheduled workflows are sent to the user who last
  modified the cron syntax in the workflow file." This last sentence was read at the commit
  2acea33b3562, on 2026-12-14.
- **A concurrency group is shared across the repository.**
  `path@elsewhere@docs/data/reusables/actions/actions-group-concurrency.md`: "if another job or workflow using the same
  concurrency group in the repository is in progress, the queued job or workflow will be
  `pending`".
- **A pull request that conflicts with its base starts no `pull_request` workflow.**
  `path@elsewhere@docs/content/actions/reference/workflows-and-actions/events-that-trigger-workflows.md`,
  section `pull_request`: "Workflows will not run on `pull_request` activity if the pull request has
  a merge conflict. The merge conflict must be resolved first."

## Which results can satisfy a merge requirement `subject:required-checks`

### Which checks a ruleset counts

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

## What determines the shell and its failure behaviour `subject:step-shell`

### How a step's shell runs

- **An explicit `bash` adds `pipefail` and drops the profile.** `path@elsewhere@docs/content/actions/reference/workflows-and-actions/workflow-syntax.md`:
  "When `shell: bash` is specified, `-o pipefail` is also applied to enforce early exit from
  pipelines that generate a non-zero exit status." The table of supported shells,
  `path@elsewhere@docs/data/reusables/actions/supported-shells.md`, gives the command of an unspecified shell on Linux
  as `bash -e {0}`, and of `bash` as `bash --noprofile --norc -eo pipefail {0}`.

## Which runs can reuse a build cache `subject:cache-reuse`

### How a build cache is scoped and keyed

The first two findings are read in `path@elsewhere@docs/content/actions/reference/workflows-and-actions/dependency-caching.md`
at the commit 2acea33b3562 of github/docs, on 2026-12-14; the others in the README of
Swatinem/rust-cache at the commit 6323deb102c3 that the workflows pin,
`path@elsewhere@rust-cache/README.md`, read the same day with
`gh api repos/Swatinem/rust-cache/contents/README.md?ref=<commit>`.

- **A pull request's run restores the caches of its own ref, of its base branch and of the default
  branch, and the cache it saves serves no other pull request and not main.** Section "Restrictions for accessing
  a cache": "Workflow runs can restore caches created in either the current branch or the default
  branch (usually `main`). If a workflow run is triggered for a pull request, it can also restore
  caches created in the base branch", and "When a cache is created by a workflow run triggered on a
  pull request, the cache is created for the merge ref (`refs/pull/.../merge`). Because of this, the
  cache will have a limited scope and can only be restored by re-runs of the pull request. It cannot
  be restored by the base branch or other pull requests targeting that base branch." The page
  says "re-runs"; measured here, a later push to the same pull request restores it too: run
  47883197270, at a new head of the pull request of the branch scratch-standalone-workspace, its
  first attempt, restored with "full match: true" the cache that run 47875879133 saved at the
  previous head, every run of a pull request having the same merge ref.
- **A cache nobody reads for 7 days is evicted, and a repository holds 10 GB by default.** Section
  "Usage limits and eviction policy": "{% data variables.product.github %} will remove any cache
  entries that have not been accessed in over 7 days." and "By default, the limit is 10 GB per
  repository".
- **The action keys a cache by the job's id unless a shared key replaces it.** "This cache is
  automatically keyed by: the github `job_id` (if `add-job-id-key` is `"true"`), the rustc release /
  host / hash (for all installed toolchains when available)", and, by default, "a hash of all `Cargo.lock` / `Cargo.toml` files found anywhere in
  the repository", of the toolchain files and of the Cargo configuration files at the root,
  and of compiler variables; the input `shared-key` is "A cache key that is used instead of the
  automatic `job`-based key, and is stable over multiple jobs."
- **It caches the dependencies alone, and restores an older `Cargo.lock`'s cache.** It caches
  "`~/.cargo`" and "`./target` (build artifacts of dependencies)"; "the workspace crates themselves
  are not cached", the input `cache-workspace-crates` defaulting to `"false"`; and "The action will
  try to restore from a previous `Cargo.lock` version as well, so lockfile updates should only
  re-build changed dependencies."
- **A failed job saves no cache, by default.** The input `cache-on-failure`: "Determines if the
  cache should be saved even when the workflow has failed." with "default: "false"".
- **Many caches of pull requests can evict the default branch's.** `path@elsewhere@docs/content/actions/how-tos/manage-workflow-runs/manage-caches.md`,
  at the same commit of github/docs, section "Force deleting cache entries": "If caches limited to a
  specific branch are using a lot of storage quota, it may cause caches from the `default` branch to
  be created and deleted at a high frequency.", and it shows a workflow that, "once a pull request
  is closed", deletes the caches of `refs/pull/<number>/merge` with `gh cache list` and
  `gh cache delete`, under `permissions: actions: write`.

