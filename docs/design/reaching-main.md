# knowledge-architect design: How work reaches main

## 4. How work reaches main

### A branch is pushed from its first commit `##git-flow`

Work reaches main through a branch, since the ruleset of
`design@knowledge-architect@main-is-guarded-by-a-ruleset` requires a pull request and refuses a
direct push, and the branch is pushed to origin from its first commit, whatever the work's size or
kind. A history edit of the branch then drops no pushed commit, which is the loss
`design@knowledge-architect@no-operation-loses-content` names for a commit no other reference holds:
origin's branch holds the last pushed head until the edited branch is force-pushed over it. The
nearest rival, a branch pushed only once its work is ready, keeps every commit of the work in one
checkout until then, where a history edit or the loss of the checkout loses them. The branch has no pull request until its work is ready, per
`design@knowledge-architect@ci-skips-a-draft`. A scratch worktree made only for temporary testing
holds no work in this sense, per `design@knowledge-architect@scratch-worktree-outside-git-rules`.

### A branch is rebased on main before its review `##rebased-before-review`

The ruleset of `design@knowledge-architect@main-is-guarded-by-a-ruleset` merges a branch only once it
is up to date with main, so that the tree CI judged is the tree main receives, and the same holds of
the review: rebased before it, the branch the review reads is the tree that lands. The nearest
rival, a rebase at the merge alone, has the review read a tree that does not land, and every line
the rebase then changes is read again, as a repair, as the root `CLAUDE.md`'s merge predicate says
of a rebase after the review; rebased first, only main's moves after the review give such lines.

### A GitHub ruleset with no bypass guards main `##main-is-guarded-by-a-ruleset`

A GitHub ruleset on main, with no bypass, the owner included, requires a pull request, the status
check of CI on a branch up to date with main, and a linear history, and blocks force pushes and
deletion. The linear history is a condition of `goal@serves-one-kind-of-project`: a target
project's main branch has a linear history, with no merge commit, and this repository is one. The
rules are checked by GitHub, not by a session's discipline, with one gap: a job skipped while the
pull request was a draft counts as passing, which
`design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head` answers. The strict
check makes the tree CI judged the tree main receives, which is
what matters; a rebase-and-merge button alone, with no ruleset, leaves CI meaningless where the
history was not already linear.

### The merge reads the draft flag and waits for a successful run of CI on the head, not for the exit code of `gh pr checks` `##the-merge-waits-for-a-successful-run-on-the-head`

CI skips a draft, per `design@knowledge-architect@ci-skips-a-draft`, and a job that `if:` skips
reports `skipped`, which GitHub counts as passing. So right after a pull request is marked ready,
the only run on its head can be the one skipped while it was a draft, and `gh pr checks` then exits
0, as the commit "Every item of a review report gets an outcome, a head is read against its
approval, the merge predicate asks for a successful run, and a commit's subject is outside the gap
head" records it observed. The merge reads the draft flag itself and asks `gh run list` for a run
on the head whose conclusion is success, as the merge predicate of `instructions@git-workflow`
does.

### A pull request reaches main by GitHub's rebase merge, the only method enabled `##rebase-merge-alone`

The rebase merge gives main the branch's commits with the same trees and messages, so each commit
the per-commit check judged, and its message, a document of the project, reach main as they were,
except a commit that changes no file, which it drops, per
`design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`. A squash folds them
into one, and a merge commit breaks the linear history of `goal@serves-one-kind-of-project`, which
the ruleset of `design@knowledge-architect@main-is-guarded-by-a-ruleset` requires. A fast-forward
pushed from a checkout is a direct push, which that ruleset refuses, and GitHub offers no fast-forward merge
method.

### One job gathers the verdicts of the systems into the one status check the ruleset requires `##one-required-context`

In `path@knowledge-architect@.github/workflows/ci.yml` the job `gates` runs in a matrix over the
systems of `design@knowledge-architect@platforms-served`, and the job `check` needs it and passes when
its result is `success` alone, which a matrix that was cancelled or skipped is not. The ruleset of
`design@knowledge-architect@main-is-guarded-by-a-ruleset` requires the context `check`. Off a draft,
`check` runs on `always()`: GitHub skips a job that needs a job that failed, unless its condition makes
it continue, as its workflow syntax says of `jobs.<job_id>.needs`, and it counts a skipped job as
passing, per `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`. So without
`always()` a system that fails leaves the required context passing. A test of
`path@xtask@tests/workflows.rs` reads the workflow for each of these conditions.

The nearest rival, one required context per system, puts the list of systems in a setting of GitHub,
which the owner changes in step with the workflow. The pull request that changes the list reports none
of the contexts required before it that it removes, so the old setting refuses it.

### The gates block a merge on each system they run on, whatever time a system's job takes `##blocking-jobs`

Each system of `design@knowledge-architect@platforms-served` is part of the status check that a ready
pull request needs, per `design@knowledge-architect@one-required-context`, so a gate that fails on
Windows or macOS alone blocks the merge. `goal@every-target-project-can-adopt-it` has each target
project adopt what knowledge-architect provides and move to a version of it when it chooses, and no
condition of a target project excludes a platform, as
`design@knowledge-architect@platforms-served` reads the goals. So a state of main that fails on one
system is one a target project on that system cannot take. The nearest rival, a run on main after the
merge, lets such a state reach main. A job of the pull request's run that the ruleset does not require is
guarded by the merge predicate alone, which a session runs, per
`design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`.

A job that blocks only while it ends within a fixed time is that rival for a slower job. The jobs run in parallel, so
a merge waits for the slowest alone, and the suite grows with the project, so a fixed time would come
to exclude a system with no change in what it finds. The time limit in the workflow stops a job that
hangs.

### CI does not check a draft pull request `##ci-skips-a-draft`

The CI jobs run only on a pull request marked ready. A session runs every gate of
`design@xtask@gates-list-primary-home` before the merge, `cargo x gates --require-rebased`, so the
gates themselves are not given up; what is given up is a failure only CI's machines show, found
after the review rather than during it. With the three systems of
`design@knowledge-architect@platforms-served` such a failure is more frequent, since a session runs on
one of them; on Linux, the gate of that list that runs clippy for Windows reports the compile errors and
the lints of Windows, and leaves the failures of tests.

The nearest rival, CI on every push of a draft, run
without `--require-rebased` since that gate fails a draft each time main moves until the branch's
last rebase, finds such a failure during the review. It loses to what its runs judge: a branch is
pushed from its first commit on, per `design@knowledge-architect@git-flow`, and several times while its
work is under way, so a run judges a state in the middle of the work, whose verdict has little value,
and each run is one more thing an agent watches. It also costs a run per draft push and a change of
the CI file, of the gate-list head and of the procedures of `instructions@git-workflow` that read
the draft flag. A skipped run reads as passing.

### No operation can lose content in a checkout that holds work, and the branch's own history is edited only with a clean tree `##no-operation-loses-content`

No operation can lose content, committed or not. Content is lost in two forms: an operation after
which uncommitted content is held by neither the working tree, git's index nor a commit, as
`git reset -- <path>` does to staged content that differs from the path's working-tree content, and
a history edit that drops a commit no other reference holds. With a clean tree, editing the
branch's own history is an ordinary move, bounded by verifying that nothing was lost. The one
exception is finishing a rebase whose conflicts the tree now resolves, by `git rebase --continue` or by a commit of the staged
resolution before it, per `design@knowledge-architect@a-stopped-rebase-keeps-its-message`: it resumes a history edit begun with a clean tree, and the uncommitted
content it meets is the resolution, which the replayed commit records.

The rule binds a checkout that holds work, and a scratch worktree is outside it, per
`design@knowledge-architect@scratch-worktree-outside-git-rules`.

### A rebase stopped on a conflict finishes its commit with that commit's own message, kept verbatim `##a-stopped-rebase-keeps-its-message`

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

### A scratch worktree made only for temporary testing is outside every Git rule `##scratch-worktree-outside-git-rules`

A worktree made only for temporary testing, such as the one an adversarial reviewer runs its
mutations in, is outside every rule that the root
`CLAUDE.md` restates in `instructions@git-workflow`, whichever head is its home: it holds a copy of
work committed or kept elsewhere, records nothing durable, and is removed once the test is done, so
no operation in it can lose content and nothing in it reaches the main branch. The scope is the
owner's: the owner ruled that the Git rules do not apply in a scratch worktree, which is meant for
temporary testing and not for durable work, over a second exception in the rule on losing content
that admitted only the revert of a mutation by `git checkout -- <path>`. The case that the rule of
`design@knowledge-architect@no-operation-loses-content` alone would refuse is several mutations
reverted in one worktree, whose rival, one worktree per mutation, keeps the rule's letter at the
cost of a full build per mutation.

### A commit is pushed only after the commits check passed on it `##push-after-the-commits-check`

A commit is pushed only after `commits` has passed on it, since a failing message on the remote
branch is what a later fetch or review reads. The push runs in a command of its own, or behind
`&&` on the bare check: after `;`, or after a pipe in a shell without `pipefail`, the shell runs it
whatever the check found. This repository's harness settings set the option, per
`design@agent-skills@harness-shell-fails-on-a-pipe`, and the rule stands for `;` and for a shell
started elsewhere.

### No text cites the SHA of a commit of its own branch `##no-branch-sha-is-cited`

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

### A record carried by a commit message rides on a commit that changes a file `##a-record-rides-on-a-commit-that-changes-a-file`

**A commit that changes no file does not reach main.** GitHub's rebase merge drops it: a pull
request of eight commits, two of them made with `--allow-empty` to record the owner's rulings, gave
main the other six. A pull request holding an empty commit re-takes it:
`gh api repos/teoboutin/knowledge-architect/pulls/<n>/commits --jq length` against the commits main
received. So a record carried by a message alone rides on a commit that changes a file.
