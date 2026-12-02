---
kind: todo
---
# The reword of an older commit, the fold of a repair and the merge predicate have no command of the tool

## Summary

Three procedures of the root `CLAUDE.md`, section `## Git`, need no judgement, take several steps
and come at a recurring moment, and none has a command: the reword of a commit that is not the
newest, the fold of a repair into an earlier commit, and the merge predicate. A session runs each
by hand, step by step. Each is a task this repository's own instructions require, or whose
procedure they fix, so its command is this tool's, per
`design@xtask@a-local-task-is-the-maintenance-tool-s`.

## Details

### What

`path@knowledge-architect@CLAUDE.md`, `instructions@git-workflow`:

- **The reword**, point 2: write a script that reads a message on stdin, run
  `git filter-branch -f --msg-filter '<script>' origin/main..HEAD` with a clean tree, check that
  `git diff <old-head> HEAD` is empty and that `git range-diff` marks with `!` each commit meant to
  change and no other, then delete the backup refs under `refs/original/`. The new wording is
  judgement; the steps around it are not.
- **The fold of a repair**, point 2: `git commit --fixup=<commit>`, then
  `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash --keep-base origin/main` with a clean tree,
  then check that `git diff <old-head> HEAD` is empty and that the branch holds one commit fewer.
  The installed text asks for the fold, per `primer@branch-commits`; this repository fixes its
  procedure.
- **The merge predicate**, point 5: fetch `origin/main`, check that it is an ancestor of HEAD, read
  `headRefOid` with `gh pr view`, check in its `statusCheckRollup` that the check `check` of `ci.yml`
  on the head succeeded, then `gh pr merge --rebase --delete-branch` and `git pull --ff-only`. Its result
  depends on GitHub's state as well as the tree. Right after a push, the head's run does not exist
  yet or is in progress, so the predicate owes a wait: the watch of point 4, a sequence of commands
  with no command of its own, then the `success` test.

`path@xtask@src/` holds the commands `gates`, `skill`, `mutate` and `transcript-kinds`, and none of these.

**A lead for the wait on CI**, under `design@knowledge-architect@watch-the-head-run`, which has a
session watch the run of `ci.yml` on the head commit rather than the latest run: a command
such as `cargo x ci-watch` that resolves `git rev-parse HEAD`, waits for the latest run of `ci.yml`
on that commit to exist, follows it, and exits with its verdict, so that the right command is also
the easiest one to run. The risk it would remove is a session that runs
`gh run watch` with no run id, which a non-interactive shell refuses and an interactive one answers
with a prompt among the runs in progress, or `gh pr checks --watch`, which counts a skipped job as
passing. The owner asked that this be recorded here, not built in the work that wrote the watch.

A further lead for the same wait, met by the decision-record review of that work: `gh run watch
--help` on the owner's machine, 2026-12-02, says that to wait for checks to finish without
polling, `gh event listen` with the event `com.github.pull_request.check_suite.status.changed.v1`
reports each check suite, such as a workflow run, when it completes. Not verified against gh's
documentation, nor run here; a rival of the watch of
`design@knowledge-architect@watch-the-head-run` that the head does not weigh.

Found by the whole-set review of this repository's goals on the branch that brought them to the
goal standard, whose reviewers reported it in every layout round.

A further instance: P2 of the retrospective of the session of the intake deciding by authority,
2026-10-31: four rewords of branch messages in one session, each with a new script and the two
checks.

Further instances, from the retrospective files received at the intake of 2026-11-07:

- the reword by hand, in ten sessions of this repository, 2026-10-31 to 2026-11-07: the intake of
  seventeen files, the narrowing of the goals, the development-and-components milestone, the
  revision of the rules on Components, the revision of the goal standard, the slice that created
  the `model` Component, the slice that renamed a Component, the slice that put the `cli`
  Component on top, the slice that moved the commands out of the checker, and the slice that holds
  the fixtures and the integrated tests. The development-and-components milestone ran the
  procedure five times in two slices, each with a new script. In the narrowing of the goals, two
  rewords ran by `git filter-branch --msg-filter` and a Python script, and the session's count of
  changed commits read `git range-diff` with the wrong pattern: it gave 0 where one commit had
  changed, the failure a command removes;
- the wait on CI, in three sessions: the closing of seven transcript issues, 2026-10-31, whose first
  wait loop stopped on the skipped run; the narrowing of the goals, 2026-11-01, which wrote a polling
  loop twice, the first stopping while a run was in progress; and the session that closed about
  twenty issues before a release, 2026-11-01.

Further instances, from the retrospective files received at the intake of 2026-11-14: the reword
by hand in twelve sessions of this repository, 2026-11-07 to 2026-11-14, eight reporting it as a
finding and four in their answer on scripts. Counts the files give: twelve rewords in four
`filter-branch` passes, and a fifth pass after `git am` stripped the bracketed subject prefixes, in
the intake of forty files; six in the session on the record search's verdicts; four, and three, in
the second slice on goals and the issue triage; three in the session on a new crate's placeholder;
seven runs in the session on the finding repairs, four of them moves of a review's record from one
commit message to another. Two scripts left the branch as it was: one pattern missed a wrapped line (the first slice on
goals), and one script that asserted its pattern failed on the commits lacking it, so that
`filter-branch` stopped and applied nothing (the slice on Components' arguments); each was caught
by the `range-diff` check alone.

A further instance of the fold, from the same intake: 2026-11-11-knowledge-architect-goals-second-slice
P1. A fixup of an early commit conflicted, during the autosquash, with a later commit of the branch
that edited the same lines. The session ran `git rebase --abort` and appended the repair, legal
there since appending left no earlier commit failing. Where the fold is owed, the move is to
resolve the conflict and finish the stopped commit as point 3 of the root `CLAUDE.md` says, per
`design@knowledge-architect@a-stopped-rebase-keeps-its-message`, then run the fold's checks; a
command of the fold states what it does when the autosquash stops.

Further instances, from the retrospective files received at the intake of twenty files, in five
sessions of this repository of 2026-11-15 to 2026-11-25: five rewords through subagents by
`filter-branch --msg-filter` scripts, and two folds by autosquash, one followed by a second,
wrap-only `filter-branch` (the intake of forty-seven files, C3 of its workflow file); four runs, two
by the session for 4 messages and 1 and one by each of two repair agents, each script a list of
literal replacements asserting that each pattern matches once (the branch on mutation survivors,
P2 of its project file and C2 of its workflow file); three runs, scripts of about 10 to 40 lines,
one forced because uncommitted edits barred an amend after `commits` refused a message (the intake
that divided items a to h, C2 of its workflow file); several passes (the branch on the test
leftovers in the temporary directory, its answer on scripts); and about seven runs, one cut short
by an interruption of the owner that showed nothing of what had run, beside a fold of the
harvest's repairs that the harness's permission check refused to the agent before it ran, which
left the repairs as a commit of their own (the gates on Windows and macOS, P1 and P2 of its project
file). That file proposes that the command print what it checked, so that an interrupted run shows
its state.

### Why it matters

Each procedure is run by hand at each reword, each repair folded and each merge, and a step missed
loses a check: a reword whose pattern misses leaves the diff empty all the same, which only the
`range-diff` check shows.

### What would close it

A command of the tool for the merge predicate, and for the reword and the fold until a published
crate ships them, per `issue@knowledge-architect@no-published-command-rewrites-a-branch-s-history`,
when the tool's command calls the published one and keeps only this repository's part. A command
that runs the reword's or the fold's checks without running the history edit itself also closes
this entry for the checks.
