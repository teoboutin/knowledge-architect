# knowledge-architect design: How work reaches main

## A GitHub ruleset with no bypass guards main `subject:main-is-guarded-by-a-ruleset`

A GitHub ruleset on main, with no bypass, the owner included, requires a pull request, the status
check of CI on a branch up to date with main, and a linear history, and blocks force pushes and
deletion. `assumption@linear-development-history` expects changes to reach a project's main branch
in a linear sequence; this repository does not leave that to expectation, and requires a linear
history, with no merge commit. The rules are checked by GitHub, not by a session's discipline. The strict check makes the tree CI
judged the tree main receives, which is what matters; a rebase-and-merge button alone, with no ruleset, leaves CI meaningless where the
history was not already linear.

## The merge waits for the latest run of the required workflow on the head to succeed, not for the exit code of `gh pr checks` `subject:the-merge-waits-for-a-successful-run-on-the-head`

The merge predicate of `path@agent-config@handbook-src/integration.md` checks that GitHub's head of the pull request is
the session's `HEAD`, and reads, in `gh pr view --json statusCheckRollup`, the check named `check`
of the workflow `path@knowledge-architect@.github/workflows/ci.yml` on that head, the context the
ruleset requires, whose conclusion must be `SUCCESS`. GitHub's required status checks read the
latest check suite of each workflow, per `grounding@knowledge-architect@required-checks`, whose reading of that page this
head takes, so the latest run is the one the ruleset reads, and a successful earlier run of a head
run again since is no verdict. A run of `path@knowledge-architect@.github/workflows/platforms.yml`
on the same head is no merge verdict either, per `design@knowledge-architect@one-required-context`.

The rival, `gh run list --workflow ci.yml --commit <head>`, can list no run for minutes after the
run exists: on this repository's pull request 97, the run 46921954172 of `ci.yml` on its head,
created at 2026-12-02T16:03:38Z, was listed by that filter, and by the REST filter on `head_sha`,
only from 16:15:50Z, while `gh run list --workflow ci.yml` with no filter and the pull request's
`statusCheckRollup` listed it and its check `check`; so the predicate answered no successful run on
a head whose run had passed. On the next head of the same pull request, polled every 10 seconds, the
run 46925940930, created at 16:29:13Z, was in the rollup within one poll of its creation, in
the list with no filter 11 seconds later, and in the `--commit` filter not yet at 16:54:18Z. The other rival, the exit code of `gh pr checks`, waits on every check
of the pull request, those of `platforms.yml` included, which block no merge, and counts a job that
a condition skipped as passing, per the same file.

- `relies-on` `design@knowledge-architect@one-required-context`

## A pull request reaches main by GitHub's rebase merge, the only method enabled `subject:rebase-merge-alone`

The rebase merge gives main the branch's commits with the same trees and messages, so each commit
the per-commit check judged, and its message, a document of the project, reach main as they were,
except a commit that changes no file, which it drops, per
`design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`. A squash folds them
into one, and a merge commit breaks the linear history that
`assumption@linear-development-history` expects and the ruleset of
`design@knowledge-architect@main-is-guarded-by-a-ruleset` requires. A fast-forward
pushed from a checkout is a direct push, which that ruleset refuses, and GitHub offers no fast-forward merge
method.

### How much history can travel through one pull request?

[GitHub’s rebase limit](https://docs.github.com/en/repositories/creating-and-managing-repositories/repository-limits#rebase-limits)
is 100 commits per pull request. A long discussion can reach this limit
through frequent checkpoints even when the contribution belongs together.
Splitting at an arbitrary count can expose unfinished transitions on main.
Group related changes while preserving the revisions readers need to recover
investigation evidence. Check the trees at those landmarks as well as the
final tree. A familiar commit title alone cannot establish what survived.

### How can the next task start from what landed?

GitHub advances its branch independently of our principal checkout.
A linked worktree starting from local main can miss changes to code,
records and instructions. Refresh the principal checkout after a merge
and before starting a new task, since someone else may have merged in
the meantime. A rebase before final review would catch up too late to
inform the investigation.

Rewritten commits can prevent Git recognising the feature branch as
merged. Before retiring it, compare its tip with the head GitHub
actually merged and locate the resulting merge revision on main.
The branch name alone cannot tell us whether someone added further
work. Keep these checks with the hosted procedure in
`path@agent-config@handbook-src/integration.md`.

- `relies-on` `design@knowledge-architect@main-is-guarded-by-a-ruleset`

## One job of one workflow, on Linux, reports the one status check the ruleset requires `subject:one-required-context`

In `path@knowledge-architect@.github/workflows/ci.yml` one job, `check`, runs the gates step on
`ubuntu-latest`, and the ruleset of `design@knowledge-architect@main-is-guarded-by-a-ruleset`
requires the context `check`. The job runs the step itself, and calls no reusable workflow: GitHub
reports a job that calls one under a composed name, `<job name> / <called job name>`, as a run of
`path@knowledge-architect@.github/workflows/platforms.yml` reports `gates / gates (windows-latest)`,
so a job `check` calling `path@knowledge-architect@.github/workflows/gates.yml` would report no
context `check`, and every pull request would wait for it. GitHub matches a required check by its
name alone, whatever workflow, matrix or event reports it, per `grounding@knowledge-architect@required-checks`. So no other
workflow names a job `check`, or its job would report the required context. The systems that do not
block a merge run in `platforms.yml`, which the ruleset does not require, per
`design@knowledge-architect@other-systems-on-each-pull-request`. A test of
`path@xtask@tests/workflows.rs` reads the workflows for each of these conditions.

The nearest rival, one required context per system, or a job `check` calling `gates.yml` with the
ruleset set to the composed name, puts what the workflow names in a setting of GitHub, which the owner
changes in step with the workflow. The pull request that changes it reports none of the contexts
required before it that it removes, so the old setting refuses it.

- `relies-on` `design@knowledge-architect@main-is-guarded-by-a-ruleset`

## Linux, the system the project is developed on, alone blocks a merge `subject:blocking-jobs`

The required workflow, `path@knowledge-architect@.github/workflows/ci.yml`, runs the gates on Linux,
and its run is the merge's verdict, per `design@knowledge-architect@one-required-context`; a
failure on Windows or macOS, the other systems of `design@knowledge-architect@platforms-served`,
blocks no merge. Adopters choose when to upgrade under
`design@knowledge-architect@adopter-upgrades`. Require all three systems
at the released revision under `design@knowledge-architect@release-platform-check`.
Someone building an intermediate revision can encounter a defect on a
nonblocking system. The owner develops here on Linux. Reconsider the balance
if contributors start depending on the other systems for regular development.

The cost accepted: a failure that Linux does not show stays on main until a fix lands. One on Windows is
found on the pull request just after the merge, and one on macOS by the weekly run or at a release. Linux alone over every system
blocking, whose premise, that a state of main failing on one system is one a target project on that
system cannot take, does not hold here, since a target project takes a published version, which
passed the gates on the three systems: the owner ranked the merge's
wait, which the owner reported the other systems slowed a little bit, above finding before the merge a defect that Linux does not show, which no
goal ranks. The wait it saves: among the 883 runs of `ci.yml`
from 2026-10-15 to 2026-12-01, from a run's creation to its passing `check`, the 15 of the 18 runs
with the three systems, from 2026-11-25, whose `check` passed at its first attempt took a median of
11.3 minutes, and the last 30 that ran Linux alone a median of 4.0, as the script in the message of
the commit "[plans, knowledge-architect, agent-skills, xtask] A spec: CI runs on a pull request
opened when the work is ready, Linux alone blocks a merge, and a release waits for the three
systems" re-takes.

- `relies-on` `design@knowledge-architect@release-platform-check`

## Which systems does a pull request run on besides Linux? `subject:other-systems-on-each-pull-request`

Agents develop here on Linux, and Linux alone blocks a merge, per
`design@knowledge-architect@blocking-jobs`. A change can still break another
system. Someone has to find out while they remember what they changed.

### Windows runs on each pull request without holding it

`path@knowledge-architect@.github/workflows/platforms.yml` runs the gates on
Windows at the head of each pull request. Whoever merged reads the result afterwards, per
`design@knowledge-architect@post-merge-platform-read`. The run can start after the
merge, so it passes no `--merge-ready`, per
`design@xtask@only-the-run-a-merge-waits-for-passes-merge-ready`.

A weekly run instead would find a failure among a week of merges. Windows does fail
where Linux passes. Its line endings and path spellings have each broken tests.

### macOS runs weekly and before a release

macOS ran here too until 24 December 2026. The owner then found that GitHub "never
has any runner free for these recently", and asked to simplify. We looked at the
last 1,000 workflow runs, from 29 October to 23 December, which held 231 macOS jobs.

- 31 of them waited about a quarter of an hour and never got a machine.
- Two tests failed on macOS alone. One concerned the spelling of a path in what
  `init` prints, the other a file name that macOS refuses. One of the two showed on a
  pull request. The other showed while the gates were first being tried there.

So macOS does find something, too seldom to wait for on each change.

The run of `design@knowledge-architect@weekly-cache-fill-on-main` still covers macOS,
and GitHub tells whoever last edited its schedule when it fails. GitHub turns the
schedule off after 60 days without activity, per
`grounding@knowledge-architect@workflow-triggers`. The release instructions therefore start
a run on the release branch before it merges, since a failure found
after the tag costs more. The release itself runs all three systems again, per
`design@knowledge-architect@release-platform-check`.

Reconsider this if someone starts to develop on macOS, or if failures there become
frequent.

- `relies-on` `design@knowledge-architect@post-merge-platform-read`
- `relies-on` `design@knowledge-architect@one-required-context`
- `relies-on` `design@knowledge-architect@blocking-jobs`

## A weekly run on main saves the build caches that a pull request's first run restores `subject:weekly-cache-fill-on-main`

`path@knowledge-architect@.github/workflows/cache.yml` calls
`path@knowledge-architect@.github/workflows/gates.yml` on Linux, Windows and macOS at main's head,
weekly, on a push to main that changes `rust-toolchain.toml`, and by hand. The cache step of
`path@knowledge-architect@.github/workflows/ci.yml` and of `gates.yml` is one step, with one
`shared-key`. Linux and Windows restore a cache on a pull request. macOS runs here, tests included,
because no pull request runs it, per `design@knowledge-architect@other-systems-on-each-pull-request`.

A pull request's run restores the caches of its own ref, of its base and of main, and the cache it
saves serves the later runs of that pull request alone, per
`grounding@knowledge-architect@cache-reuse`; without a run on main, a pull request's
first run builds every dependency from nothing. The action keys a cache by the job's id unless a
shared key replaces it, and `ci.yml`'s job is `check` where `gates.yml`'s is `gates`, so without one
key the Linux job that blocks a merge restores no cache `cache.yml` saved. A pull request's run
still saves, for its own later runs, which restore it before main's, and the action saves nothing
after a restore that matched the key in full, printing "Cache up-to-date.", as run 47883197270 of
`ci.yml` does: so a pull request saves a cache only where its key differs from main's, a change of
`Cargo.lock`, a manifest or a toolchain, which its later runs then restore. The nearest rival,
a save on main alone, by the action's `save-if`, rebuilds the dependencies such a pull request
changes on each of its later runs, where run 47883197270, at a new head of a pull request, restored
in full the cache run 47875879133 saved at its previous head; and the storage it would spare is a
copy of main's key, which a pull request no longer saves once main holds the cache. When a pull request closes, merged or not,
`path@knowledge-architect@.github/workflows/cache-cleanup.yml` deletes the caches of its merge ref,
which no later run reads, so they do not compete with main's for the storage until their eviction,
as GitHub's guide on managing caches advises against the eviction of the default branch's caches,
per the same file. Without a run on main, every pull request saves its own copy of one key on each
system, which fills the repository's 10 GB, as `gh api repos/{owner}/{repo}/actions/caches` lists. A
run whose gates fail saves nothing, the action's `cache-on-failure` being false, and a failure of a
scheduled run notifies the user who last modified its cron line, per
`grounding@knowledge-architect@workflow-triggers`.

The cache holds the dependencies alone, `cache-workspace-crates` staying false, and its key changes
only with `Cargo.lock`, a manifest, the Cargo configuration, a compiler variable or a toolchain
installed on the runner, the pinned one or the runner image's own, an older `Cargo.lock`'s cache
still restoring. So a run on every merge saves little that a weekly one does not, and the nearest
rival, `ci.yml` and `platforms.yml` started on a push to main as well, loses on that: a key that a
change of `Cargo.lock` or of the runner image moves serves again from the next weekly run, and a
change of the pinned toolchain from the push trigger. Weekly is the eviction of a cache nobody reads
for 7 days. The run calls `gates.yml` rather than a build of its own, since which builds fill the
cache is the gate list's to say, per `design@xtask@gates-list-primary-home`. The run over no run on
main: the owner's pick at that fork, which no goal ranks, the builds a pull request's first run
saves on each system, as the gate times before and after a restore in the commit
"[knowledge-architect, xtask] A weekly run on main saves the build caches that a pull request's
first run restores" measure, above two more workflows, this one and the cleanup, and a notice when
a scheduled run fails, its runner time being free in a public repository.

- `relies-on` `design@xtask@gates-list-primary-home`
- `relies-on` `design@knowledge-architect@other-systems-on-each-pull-request`

## CI checks every push to an open pull request, and a branch has no pull request until its work is ready `subject:ci-trigger-shape`

`path@knowledge-architect@.github/workflows/ci.yml` and
`path@knowledge-architect@.github/workflows/platforms.yml` start on `pull_request` with its default
activity types, `opened`, `synchronize` and `reopened`, per `grounding@knowledge-architect@workflow-triggers`, and hold no
condition on the draft flag. A
branch's pull request is opened once the branch is rebased and its review's repairs are pushed, per
`path@agent-config@handbook-src/integration.md`, so a run judges the work as it reaches main, never a state in the middle
of the work, whose verdict has little value and is one more thing an agent watches. A pull request
opened as a draft is checked like any other. A session runs every gate of
`design@xtask@gates-list-primary-home` before the merge, `cargo --locked x gates --merge-ready`, so what CI
adds is a failure only its machines show.

GitHub's `on.pull_request` has no filter on the draft state: its filters are `types`, `branches`,
`branches-ignore`, `paths` and `paths-ignore`, per `grounding@knowledge-architect@workflow-triggers`. So the nearest rival,
a run started by `types: [ready_for_review]` alone, starts no run on a push to a ready pull request,
and a ruleset that requires a context no run reports leaves the merge blocked until the pull request
is turned back to a draft and marked ready after every push; its one gain, the draft pull request as
a view of the work under way, the owner reported not using. Another rival opens a draft pull request at a branch's first push, and CI skips each run while it is
a draft: among the 883 runs of `ci.yml` from 2026-10-15 to 2026-12-01, 776 were skipped on a draft,
and a skipped job reports `success`, which `gh pr checks` and a watch without `--exit-status` take
for a pass, as the script in the message of the commit "[plans, knowledge-architect, agent-skills,
xtask] A spec: CI runs on a pull request opened when the work is ready, Linux alone blocks a merge,
and a release waits for the three systems" re-takes. Another starts CI when a pull request is
marked ready, and otherwise by hand with `workflow_dispatch`, to save a run on each push: the checks
of a run started by `workflow_dispatch` on a pull request's head branch satisfy no required status
check of a branch ruleset, even where they pass on its head commit, per
`grounding@knowledge-architect@required-checks`, so a pull
request pushed to after it was marked ready could not merge; and what it saves is small once Linux
alone is required, the wait of a run on Linux, which `design@knowledge-architect@blocking-jobs`
measures.

- `relies-on` `design@xtask@gates-list-primary-home`

## A session waits for CI by watching the run of the head commit `subject:watch-the-head-run`

After the pull request is opened, and after each push to it, a session waits until GitHub's head of
the pull request is `git rev-parse HEAD` and the pull request reports the check `check` of
`path@knowledge-architect@.github/workflows/ci.yml` on it, then follows that check's run with
`gh run watch <run id> --exit-status`, the run id read from the check's address, as
`path@agent-config@handbook-src/integration.md` shows; the run of that workflow is the merge's verdict, per
`design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`. Right after a push,
the branch's latest run is the previous head's, so the nearest rival, a watch of the branch's latest
run, follows a run of another commit. The rival lookup of the head's run,
`gh run list --workflow ci.yml --commit <head>`, can list no run for minutes after the run exists, as
that head records of pull request 97, and a watch that waits on it waits for the filter, not for
the run. `gh run watch` with no run id prints "run ID required when not running interactively" and
exits 1 in a shell with no terminal, as `gh run watch </dev/null` shows. A harness used here
refused a foreground `sleep`. In that case run the watch in the background. Two
states give no verdict, and the watch leaves each by its own exit: a pull request that conflicts
with main gets no run, as GitHub's documentation says, read in
`grounding@knowledge-architect@workflow-triggers`, so a wait for the check stops while
`mergeable` reads `CONFLICTING`, where it would otherwise poll with no end; and `gh run watch`
exits 1 on an HTTP error of GitHub's API while the run goes on, as one session saw with an HTTP 502
on pull request 127, so a non-zero exit is a verdict only once the run's status is `completed`, and
the verdict is then the run's own, read with `gh run view --exit-status`, which `gh run view
--help` describes as "Exit with non-zero status if run failed".

- `relies-on` `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`

## After a merge, a session reads the run of the systems that do not block it `subject:post-merge-platform-read`

Once a pull request is merged, the session reads the conclusion of the latest run of
`path@knowledge-architect@.github/workflows/platforms.yml` on its last head, as
`path@agent-config@handbook-src/integration.md` shows. On main, only the runs of
`design@knowledge-architect@weekly-cache-fill-on-main` run Windows, up to a week apart, so
that read is the only one that ties a failure of Windows to the pull request that caused it
before a release. A failure gets a fix branch, which repairs the code or the test
rather than leave the test out on a system, per `design@knowledge-architect@platform-skips`, or an
issue entry. The nearest rival, no read, the release gate of
`design@knowledge-architect@release-platform-check` alone, finds such a failure at the next release,
traced back among every merge since, once the work's context is gone. The release gate stays the
backstop: a failure nobody read delays a release, and no version carries it.

## No operation can lose content in a checkout that holds work `subject:no-operation-loses-content`

No operation can lose content, committed or not. Content is lost in two forms: an operation after
which uncommitted content is held by neither the working tree, git's index nor a commit, as
`git reset -- <path>` does to staged content that differs from the path's working-tree content, and
a history edit that drops a commit no other reference holds. When the branch's own history may be
edited, with uncommitted work in the tree or not, is
`design@knowledge-architect@history-edited-only-with-a-clean-tree`.

The rule binds a checkout that holds work, and a scratch worktree is outside it, per
`design@knowledge-architect@scratch-worktree-outside-git-rules`. A slot of the pool holds no work
by contract: its release relinquishes everything in it, edits and commits made on its detached HEAD
included, per `design@worktree-pool@release-relinquishes-the-slot`, so the pool's reclamation of a
released slot loses no content in this rule's sense. Only verified pool ownership and a release
authorize that disposal; the age or the location of a checkout establishes neither. Work worth
keeping moves to a branch, or into the report or the take's scratch, before the release.

## The branch's own history is edited only with a clean tree, unless the edit changes no tree and checks none out `subject:history-edited-only-with-a-clean-tree`

With a clean tree, editing the branch's own history is an ordinary move, bounded by verifying that
nothing was lost, per `design@knowledge-architect@no-operation-loses-content`. While uncommitted
changes exist in the tree, no history edit runs, with two exceptions:

- finishing a rebase whose conflicts the tree now resolves, by `git rebase --continue` or by a
  commit of the staged resolution before it, per
  `design@knowledge-architect@a-stopped-rebase-keeps-its-message`: it resumes a history edit begun
  with a clean tree, and the uncommitted content it meets is the resolution, which the replayed
  commit records;
- a rewrite that changes no tree and checks none out, `klarch history reword`, whose shape is
  `design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`: every new commit keeps its old commit's tree
  and only the branch ref moves, so the index and the working tree are as valid after it as before.

The history edits that check out trees, a checkout here being any write of a tree's files into the
working tree, include `klarch history move-commits` and
`klarch history squash-scattered`, which bring the working tree to the new tip after the branch
moves and refuse a tree that is not clean, untracked files included, per
`design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`.

The rule has two reasons. A history edit that checks out trees writes over working-tree content no
commit holds. A clean start also separates existing edits from the result of the rewrite.
For an unchanged base, `git diff <old-head> HEAD` verifies equality of final trees.
Point 2 in `path@agent-config@guide.md` checks historical material separately.
A backup can protect the original commits locally while leaving a future contributor
unable to recover a retired plan from the submitted history. See
`design@methodology@execution-boundaries`. The rival, a
dirty tree admitted for every history edit, loses to the first reason. A rewrite that checks out
no tree meets neither reason: it writes over nothing, and the check of the second is made by the
rewrite itself, which verifies that the tree at HEAD is unchanged before it moves the branch. So
both the second exception and the clean-tree rule for every history edit meet every binding
criterion: the first costs one more case in this head, the second has each failing commit message
wait for a clean tree. The exception over the rule with none: the session ranked the immediate
repair of a failing message above one rule with no exception, which no goal ranks.

The rule binds a checkout that holds work, and a scratch worktree is outside it, per
`design@knowledge-architect@scratch-worktree-outside-git-rules`.

- `relies-on` `design@knowledge-architect@no-operation-loses-content`

## A rebase stopped on a conflict finishes its commit with that commit's own message, kept verbatim `subject:a-stopped-rebase-keeps-its-message`

Once the tree resolves the conflict and the resolution is staged, the stopped commit is made with
`git commit -q --cleanup=verbatim -C REBASE_HEAD`, then `git rebase --continue` goes on. Measured
with git 2.53.0, a commit whose message holds a line opening with `## `, rebased over a conflicting
change of the same file:

- a plain `git rebase --continue` passes the message through the editor's cleanup, which deletes
  every line opening with `#`;
- `git -c core.commentChar=';' rebase --continue` keeps the line and appends git's conflict notes;
- `git -c commit.cleanup=verbatim rebase --continue` keeps the line and appends the notes and the
  whole editor template;
- the form above keeps the message byte for byte.

A commit message is a document, per `design@check@a-commit-message-is-a-document`, and
`cargo klarch commits` sees nothing wrong with a shortened one, so only the form keeps the
deliberation it may carry. The script that takes the measurement again is in the message of the
commit "[review] Second decision-record repairs: the git flow head split, a head for the stopped
rebase, and two questions to the owner".

- `relies-on` `design@check@a-commit-message-is-a-document`

## A scratch worktree made only for temporary testing is outside every Git rule `subject:scratch-worktree-outside-git-rules`

A worktree made only for temporary testing, such as the one an adversarial reviewer runs its
mutations in, or a slot of the pool of `klarch worktree` from its `take` to its `release`, is
outside every rule that the project guide restates, whichever head
is its home: it holds a copy of work committed or kept elsewhere, records nothing durable, and is
removed, or reset by the next `take`, once the test is done, so nothing in it reaches the main
branch, and what a test left in it is no work of the project.

The scope covers every Git rule over its rival, an exception in the rule on losing content
that admits only the revert of a mutation by `git checkout -- <path>`. In a worktree a test makes and removes, no operation removes content no other place
holds, the hazard `design@knowledge-architect@no-operation-loses-content` names, and the case that
rule alone would refuse is several mutations reverted in one worktree, whose rival, one worktree per
mutation, keeps the rule's letter at the cost of a full build per mutation.

A slot is within that scope while leased, and its release relinquishes it whole: its next `take`
discards tracked and staged edits, commits made on its detached HEAD, a mutation record, and every
untracked or ignored file but its assigned target directory, as agreed in
`design@worktree-pool@release-relinquishes-the-slot`. An experiment may therefore edit, stage and
commit on the slot's detached HEAD, where the host permits it. Two limits stay: durable work never
goes in a slot, and an experiment writes no shared state of the clone, its refs, branches, stash,
remotes or configuration, which the release does not reclaim and other checkouts read. A feature
worktree is outside that scope, and inside every Git rule: it carries a branch's durable work, per
the feature worktree procedure. Why reusing a released slot gains over skipping or recreating it,
and at what cost, is in `design@worktree-pool@release-relinquishes-the-slot` and
`design@worktree-pool@slot-persistence`.

- `relies-on` `design@knowledge-architect@no-operation-loses-content`
- `relies-on` `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`

## A commit is pushed only after the commits check passed on it `subject:push-after-the-commits-check`

A commit is pushed only after `commits` has passed on it, since a failing message on the remote
branch is what a later fetch or review reads. The push runs in a command of its own, or behind
`&&` on the bare check: after `;`, or after a pipe in a shell without `pipefail`, the shell runs it
whatever the check found. This repository’s Claude Code settings request
`pipefail` through `SHELLOPTS`. Other shells need not inherit that setting,
and it cannot protect a push after `;`.

## No text cites the SHA of a commit of its own branch `subject:no-branch-sha-is-cited`

GitHub's rebase merge gives the branch's commits new SHAs, even when the branch is already up
to date with main. Its documentation says it "always updates the committer information and
creates new commit SHAs". A probe repository with a ruleset identical to this repository's
measured it: an up-to-date pull request of two commits reached main with the same trees, the same
author, a new committer and new SHAs. A new probe re-takes it: merge such a pull request, then
compare `gh api repos/<owner>/<probe>/pulls/1/commits` with `gh api repos/<owner>/<probe>/commits`.
So neither a commit message nor a document cites the SHA of a commit of its own branch: it names
that commit by its subject. `commits` refuses such a citation, per
`design@check@branch-shas-are-refused`, which this repository's manifest turns on.

A SHA that a plan document's committed transcript quotes is a quotation, not a citation. The
transcript records what was said in the discussion, as the session and the tools printed it, and
no reader follows a SHA in it to a commit: the plan document that cites the commit names it by its
subject. Replacing each such SHA by hand would alter the record it exists to keep, and the walk
reads no `.txt` file, so `commits` does not see it, per `design@check@branch-shas-are-refused`.

## A record carried by a commit message rides on a commit that changes a file `subject:a-record-rides-on-a-commit-that-changes-a-file`

**A commit that changes no file does not reach main.** GitHub's rebase merge drops it: a pull
request of eight commits, two of them made with `--allow-empty` to record the owner's rulings, gave
main the other six. A pull request holding an empty commit re-takes it:
`gh api repos/teoboutin/knowledge-architect/pulls/<n>/commits --jq length` against the commits main
received. So a record carried by a message alone rides on a commit that changes a file.
