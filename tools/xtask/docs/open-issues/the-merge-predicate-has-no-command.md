---
kind: todo
---
# The merge predicate has no command of the tool

## Summary

The merge predicate of the root `CLAUDE.md`, section `## Git`, needs no judgement, takes several
steps and comes at a recurring moment, and has no command: a session runs it by hand, step by step.
It is a procedure this repository's own instructions fix, so its command is this tool's, per
`design@xtask@a-local-task-is-the-maintenance-tool-s`. The reword of an older commit is
`klarch history reword`, and the fold of a repair is scheduled by `milestone@plans@history-commands`,
as a command of `klarch history`.

## Details

### What

`path@knowledge-architect@CLAUDE.md`, `instructions@git-workflow`, **the merge predicate**, point 5:
fetch `origin/main`, check that it is an ancestor of HEAD, read `headRefOid` with `gh pr view`,
check in its `statusCheckRollup` that the check `check` of `ci.yml` on the head succeeded, then
merge with `gh pr merge`. Its result depends on GitHub's
state as well as the tree. Right after a push, the head's run does not exist yet or is in progress,
so the predicate owes a wait: the watch of point 4, a sequence of commands with no command of its
own, then the `success` test.

`path@xtask@src/` holds the commands `gates`, `skill`, `mutate` and `transcript-kinds`, and none of
these.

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

Instances of the wait on CI, from the retrospective files received at the intake of 2026-11-07, in
three sessions: the closing of seven transcript issues, 2026-10-31, whose first wait loop stopped on
the skipped run; the narrowing of the goals, 2026-11-01, which wrote a polling loop twice, the first
stopping while a run was in progress; and the session that closed about twenty issues before a
release, 2026-11-01.

Three more failures of the commands the root's points 4 and 5 give, from the retrospective files
received at the intake of seventy-nine files, each met by a loop its session wrote: the watch of
point 4 polled for 22 minutes on a pull request that conflicted with main, on which GitHub started
no run (P1 of 2026-12-06-knowledge-architect-history-slice-1); `gh run watch` exited non-zero on
"failed to get run: HTTP 502: Server Error" while the run was in progress, which reads as a failed
CI (P1 of 2026-12-07-knowledge-architect-feature-worktree-entry-by-cd); and point 5's read of the
run of `platforms.yml` has no wait, and two loops written for it exited while the Windows job was
`IN_PROGRESS` (P1 of 2026-12-05-knowledge-architect-goal-case-answer-by-layer). The commands of
the root carry an exit on the conflict, a second watch after an error of `gh`, and a wait before
the platforms read since the intake's branch; a command of the tool would carry the same
conditions with tests.

### Why it matters

The procedure is run by hand at each merge, and a step missed loses a check: a wait that stops on
a skipped or an in-progress run reads a verdict that is not the head's.

### What would close it

A command of the tool for the merge predicate. Where the tool keeps a command of its own for the
reword or the fold once `klarch history` ships them, it calls the published command and keeps only
this repository's part.
