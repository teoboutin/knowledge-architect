# The threads and arguments of the spec on CI for ready pull requests

The rounds are those of the spec's section "Status and audience". The threads and the arguments of
the dev profile's opt-level, which the same discussion settled, are in the commit message of the
opt-level branch, and are not repeated here. An argument the session gave in its reply to round
<n> is of round <n>.

## Threads

### No draft pull request: CI runs on a pull request opened when the work is ready `##ci-trigger-shape`

Proposed by the owner in round 1, as a trigger whose condition reads whether the pull request is
marked ready, to simplify the agents' watch of CI and to remove the skipped runs. The session's reply
to round 1 read GitHub's documentation over that assumption, found no such condition, and put three
shapes, T, N and K, its default N. The owner proposed W in round 2. Final state: approved, shape N.
Arguments: `argument@ci-on-ready-pull-requests@arg-1`, `argument@ci-on-ready-pull-requests@arg-2`,
`argument@ci-on-ready-pull-requests@arg-3`, `argument@ci-on-ready-pull-requests@arg-4`,
`argument@ci-on-ready-pull-requests@arg-6`, `argument@ci-on-ready-pull-requests@arg-7`,
`argument@ci-on-ready-pull-requests@arg-8`, `argument@ci-on-ready-pull-requests@arg-9`,
`argument@ci-on-ready-pull-requests@arg-11`, `argument@ci-on-ready-pull-requests@arg-12`,
`argument@ci-on-ready-pull-requests@arg-16`, `argument@ci-on-ready-pull-requests@arg-22`,
`argument@ci-on-ready-pull-requests@arg-29`. Shape: Decided design, "No draft pull request: CI runs
on a pull request opened when the work is ready". The owner reported in round 2 having little need
of the draft pull requests and never looking at them, which removes T's one gain; the owner agreed
to N in round 3, a word held until the second record search ran and closed with no entry defeating
it, in the session's reply to round 6; the owner agreed to the checkpoint table in rounds 9 and 10.
T, W and K: "Losing alternatives".

### Each pull request runs the three systems, and Linux alone blocks its merge `##platform-check-scope`

The question was raised by the owner in round 2, with the proposal P; the session named the thread
in its reply to round 2 and proposed M there, after the count of the history. Final state: approved,
shape M. Arguments: `argument@ci-on-ready-pull-requests@arg-10`,
`argument@ci-on-ready-pull-requests@arg-13`, `argument@ci-on-ready-pull-requests@arg-14`,
`argument@ci-on-ready-pull-requests@arg-15`, `argument@ci-on-ready-pull-requests@arg-16`,
`argument@ci-on-ready-pull-requests@arg-17`, `argument@ci-on-ready-pull-requests@arg-18`,
`argument@ci-on-ready-pull-requests@arg-19`, `argument@ci-on-ready-pull-requests@arg-20`,
`argument@ci-on-ready-pull-requests@arg-21`, `argument@ci-on-ready-pull-requests@arg-23`,
`argument@ci-on-ready-pull-requests@arg-26`, `argument@ci-on-ready-pull-requests@arg-32`,
`argument@ci-on-ready-pull-requests@arg-35`, `argument@ci-on-ready-pull-requests@arg-37`. Shape:
Decided design, "Each pull request runs the three systems, and Linux alone blocks its merge". The
owner reported in round 3 that the only target project that uses main is knowledge-architect
itself, developed on Linux alone, which the owner can guarantee as its owner and only contributor as
of now; that report defeats the premise of `design@knowledge-architect@blocking-jobs`. M over P is
the session's ranking, which the owner approved in round 3 by agreeing to "N+M": the session ranked
a defect found on the pull request that caused it, with no schedule and no judgement of when to
dispatch a run, above the runner minutes P saves, which no goal ranks. M over today's shape is the
owner's ranking, which the owner made first, in round 2, reporting that the checks of the other
systems slowed the merges a little bit and mattered only at a release: the owner ranked the merge's
wait above finding a defect only Windows or macOS shows before the merge rather than just after it,
which no goal ranks. The word was held until the second record
search ran, and closed in the session's reply to round 6; the owner agreed to the checkpoint table in
rounds 9 and 10.

### Two workflows: `ci.yml`, required, Linux alone; `platforms.yml`, not required `##ci-workflow-split`

Proposed by the session in its reply to round 6, from the second record search's verdict on
`design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head`. Final state:
approved. Arguments: `argument@ci-on-ready-pull-requests@arg-30`,
`argument@ci-on-ready-pull-requests@arg-31`, `argument@ci-on-ready-pull-requests@arg-40`,
`argument@ci-on-ready-pull-requests@arg-42`. Shape: Decided design, "Two workflows: `ci.yml`,
required, Linux alone; `platforms.yml`, not required". The owner agreed to it in round 9, "the new
points and final table", and to the checkpoint table that followed, with its premortem, in round 10.
Its condition that the context is still reported as `check` is the premortem's first cause.

### A release waits for the gates on the three systems, on the commit its tag names `##release-platform-check`

Named by the session in its reply to round 2, where it said a release requires a passing run on the
three systems under P and M alike; the owner asked in round 3 how that check becomes required, and
the session proposed R1 in its reply to round 3, against R2. Final state: approved, shape R1.
Arguments: `argument@ci-on-ready-pull-requests@arg-20`, `argument@ci-on-ready-pull-requests@arg-24`,
`argument@ci-on-ready-pull-requests@arg-25`, `argument@ci-on-ready-pull-requests@arg-32`,
`argument@ci-on-ready-pull-requests@arg-34`, `argument@ci-on-ready-pull-requests@arg-35`. Shape:
Decided design, "A release waits for the gates on the three systems, on the commit its tag names".
The owner agreed to it in round 4, "agreed on all new points here", a word held until the second
record search ran, and closed in the session's reply to round 6; the owner agreed to the checkpoint
table in rounds 9 and 10. After round 10, during the plan reviews, the owner ruled D1 at its default:
the release gate is not taken in for the shipped text.

### The session reads the two other systems after the merge `##post-merge-platform-read`

Proposed by the session in its reply to round 3, as what M still needs. Final state: approved.
Arguments: `argument@ci-on-ready-pull-requests@arg-21`, `argument@ci-on-ready-pull-requests@arg-27`,
`argument@ci-on-ready-pull-requests@arg-33`. Shape: Decided design, "The session reads the two other
systems after the merge". The owner agreed to it in round 4; the second record search moved its home
out of `design@knowledge-architect@git-flow`, to the reversed `design@knowledge-architect@blocking-jobs`
in the session's reply to round 6; the owner agreed to the checkpoint table in rounds 9 and 10. The
plan reviews found that it loses to another nearest rival than M, no read with the release gate
alone, so the harvest gives it a head of its own, by the test of one decision per head.

### A session waits for CI by watching the run of the head commit `##watch-the-head-run`

Proposed by the session in its reply to round 2, from the owner's report of round 2 on the watches
that fail. Final state: approved. Arguments: `argument@ci-on-ready-pull-requests@arg-8`,
`argument@ci-on-ready-pull-requests@arg-12`, `argument@ci-on-ready-pull-requests@arg-16`,
`argument@ci-on-ready-pull-requests@arg-30`. Shape: Decided design, "A session waits for CI by
watching the run of the head commit". The owner agreed to it in round 3, "the other items", a word
held until the second record search ran and closed in the session's reply to round 6, on the run of
`ci.yml` once #ci-workflow-split was taken; the owner agreed to the checkpoint table in rounds 9 and
10. After round 10, during the plan reviews, the owner ruled D1 and D2 at their defaults: the watch is
not taken in for the shipped text, and no tool does it now; the owner asked that a shape that keeps the
watch from ending on the wrong run be recorded in
`issue@xtask@the-reword-the-fold-and-the-merge-predicate-have-no-command`, not built in this work.

### The CI workflow the setup skill shows takes N and `--ci`, on Linux alone `##shipped-ci-trigger`

Proposed by the session in its reply to round 1, as the shipped snippet following the shape that
wins. In its reply to round 9 the session put Q1 to the owner, from
`the-ci-workflow-a-project-is-shown-runs-on-linux-and-without-ci`, with a default.
Final state: approved, Q1's default. Arguments: `argument@ci-on-ready-pull-requests@arg-5`,
`argument@ci-on-ready-pull-requests@arg-28`, `argument@ci-on-ready-pull-requests@arg-42`,
`argument@ci-on-ready-pull-requests@arg-43`. Shape: Decided design, "The CI workflow the setup skill
shows takes N and `--ci`, on Linux alone". The owner ruled Q1 in round 10: the default.

### The tests that read the workflow files have a module of their own `##workflow-test-home`

Proposed by the session in its reply to round 9, from the report of
`agent@knowledge-architect-code-split-scout` on the draft of this work. Final state: argued, one
shape standing: its rival, the tests staying in `path@xtask@src/gates.rs`, is out on the scout's
signal that the module's parts change apart. Arguments: `argument@ci-on-ready-pull-requests@arg-41`.
Shape: Decided design, "The tests that read the workflow files have a module of their own". It was
in the checkpoint the owner agreed to in round 10.

## Arguments

### The owner asks that CI on branches be fixed, with a trigger that reads readiness `##arg-1`

Round 1, the owner. Bears on `thread@ci-on-ready-pull-requests@ci-trigger-shape`. The owner
reported that an issue records that the skip of drafts could be simplified by a trigger whose
condition reads whether the pull request is marked ready; that this would simplify the agents'
watch of the checks and reduce the skipped runs, which mostly pollute the history of the actions; and
asked that it be bundled as a small change.

### GitHub's `pull_request` has no filter on the draft state, so T alone starts no run on a draft push, and none after `##arg-2`

Round 1, the session, from GitHub's documentation read by an agent. Bears on
`thread@ci-on-ready-pull-requests@ci-trigger-shape`. "The GitHub documentation contradicts
something you assumed about CI: `pull_request` has no trigger-level filter on the draft state." The
filters are `types`, `branches`, `branches-ignore`, `paths` and `paths-ignore`, and no
workflow-level `if:` is documented. So `types: [ready_for_review]` alone is the only shape that
starts no run on a draft push; it then starts no run on a push to a ready pull request, and a
required check that never reports "will remain in a 'Pending' state". Every push after marking
ready would need `gh pr ready --undo && gh pr ready`, which "makes watching the pull request harder
for an agent, not easier". At the plan review, the code-claims reviewer found that the quoted
sentence is stated for a workflow skipped by branch filtering, path filtering or a commit message, not
by an activity type, so T's blocking rests on a ruleset holding a context no run reports, which only
a run on GitHub settles.

### No recorded argument explains the draft pull request at the first commit `##arg-3`

Round 1, the session. Bears on `thread@ci-on-ready-pull-requests@ci-trigger-shape`. A search of the
design homes, `rejected.md` and the root `CLAUDE.md` for "draft" found no argument for opening the
draft pull request at the first commit. "T adds a manual step after every push to a ready pull
request. N adds none, and the only thing it removes is a pull request that CI already ignores."

### Whether the owner uses the draft pull request decides T against N `##arg-4`

Round 1, the session. Bears on `thread@ci-on-ready-pull-requests@ci-trigger-shape`. "Do you use the
draft pull request while the work is under way? ... If you do, N loses that view and T is the shape
that keeps it."

### The shipped snippet has the same draft-skip shape, and follows the shape that wins `##arg-5`

Round 1, the session. Bears on `thread@ci-on-ready-pull-requests@shipped-ci-trigger`. "The shipped
`ci.yml` snippet has the same draft-skip shape as ours." The snippet and the setup skill's line
follow whichever shape wins, under `goal@generic-tools-and-procedures-are-shipped`.

### The first record search judges the trigger a fork, and lists the heads N changes `##arg-6`

Round 1, the session, from the first record search. Bears on
`thread@ci-on-ready-pull-requests@ci-trigger-shape`. "The searchers judged it a fork, as I did. N, T
and K each meet every binding constraint, and no fact ranks them." Under N, `design@knowledge-architect@git-flow` and
`rejected@knowledge-architect@ci-skips-a-draft` (its successor `design@knowledge-architect@ci-trigger-shape`) change their statements, `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head` drops
its read of the draft flag, `design@knowledge-architect@main-is-guarded-by-a-ruleset` loses its gap, and
`design@xtask@gates-list-primary-home`'s "on every push to a ready pull request" stays true under N
and becomes false under T. `the-git-flow-head-bundles-unargued-statements`
names "a pull request opened only when the work is ready" as the draft bullet's rival, which is N.

### The owner proposes W: a run when marked ready, and runs started by hand `##arg-7`

Round 2, the owner. Bears on `thread@ci-on-ready-pull-requests@ci-trigger-shape`. The owner
proposed a shape the session had not put: no trigger on push, one trigger on marked ready and one
`workflow_dispatch`, further runs started by hand by the agent, by a clear method.

### The owner reports that agents watch the previous run, which was skipped `##arg-8`

Round 2, the owner. Bears on `thread@ci-on-ready-pull-requests@watch-the-head-run` and
`thread@ci-on-ready-pull-requests@ci-trigger-shape`. The owner reported that on every pull request
and session, agents fail to watch the run in progress, because their watch command catches the
previous run, which was skipped and reports a pass, or something that looks like one, as far as the
owner knows.

### The owner reports no use of the draft pull requests `##arg-9`

Round 2, the owner. Bears on `thread@ci-on-ready-pull-requests@ci-trigger-shape`. The owner
reported having little need of the draft pull request and never looking at one.

### The owner argues the other systems matter at a release, and proposes P `##arg-10`

Round 2, the owner. Bears on `thread@ci-on-ready-pull-requests@platform-check-scope`. The owner
reported that CI's length on Windows, and a recent lag in finding a macOS runner, slow the merges a little;
argued that those checks are not needed on every merge and matter at release time; and proposed not
running them on every pull request, keeping a weekly job on main, running them near a release,
relying on clippy for Windows on Linux to catch most problems in advance, and occasional smoke
tests by `workflow_dispatch` on a branch whose change is likely to be sensitive to the platform.

### W rests on an unverified premise, and loses once the required run is short `##arg-11`

Round 2, the session. Bears on `thread@ci-on-ready-pull-requests@ci-trigger-shape`. W stops CI on
every push, and until a run is started by hand the required `check` stays pending. The issue
`a-ci-run-skipped-on-a-draft-reads-as-passing` says the documentation rules out a run started by
`workflow_dispatch` satisfying a required check; "If that holds, W cannot merge at all." And "W
exists to avoid paying for expensive runs. If the per-pull-request run becomes Linux only, about 3.5
minutes, nothing is left to avoid, and N wins." The issue's reading was right, as the plan review
found: see `argument@ci-on-ready-pull-requests@arg-16`.

### The watch fails for two causes, and a watch keyed on the head answers the second `##arg-12`

Round 2, the session. Bears on `thread@ci-on-ready-pull-requests@watch-the-head-run` and
`thread@ci-on-ready-pull-requests@ci-trigger-shape`. "1. Two runs share one head. Marking a draft
ready after a push leaves the push's skipped run and the ready run on the same head, and a watch can
take the skipped one, which reads as a pass. N removes this cause: with no draft, nothing is
skipped. 2. A watch started right after a push can catch the previous head's run, because the new
run is not created yet. Every shape has this race. Its fix is a watch keyed on the head SHA, which
`## Git` would name." At the plan review, the code-claims reviewer found that a skipped run reads
as a pass to `gh pr checks` and to a watch without `--exit-status`, while
`gh run watch <id> --exit-status` exits non-zero on any conclusion but `success`.

### P reverses `design@knowledge-architect@blocking-jobs`, whose premise looks false `##arg-13`

Round 2, the session. Bears on `thread@ci-on-ready-pull-requests@platform-check-scope`. The head
argues "a state of main that fails on one system is one a target project on that system cannot
take". "A target project takes a published version: `goal@every-target-project-can-adopt-it` says
'moves to a new version', and a version is published from main by the release procedure. No project
takes main itself; I searched the goals, the design homes and the READMEs. If the release requires a
passing three-system run, no target project ever receives a state that fails on its system." The
head's nearest rival, a check after the merge, then loses only what it costs to find the failure
later.

### Cross clippy reports compile errors and lints, not test failures `##arg-14`

Round 2, the session. Bears on `thread@ci-on-ready-pull-requests@platform-check-scope`. "Cross
clippy reports Windows compile errors and lints, and no test failures, as `platforms-served` already
says. A Windows test failure, such as a path with `\`, line endings, or a file still open when it is
deleted, gets through." The history count decides how many of each kind CI caught; cross clippy
exists since 2026-11-25. The heads that state the limit are `rejected@knowledge-architect@ci-skips-a-draft` (its successor `design@knowledge-architect@ci-trigger-shape`)
and `design@gates@cross-clippy-gate`, not `design@knowledge-architect@platforms-served`, as the plan
review found.

### Linux CI on each pull request mostly repeats the session's own gates `##arg-15`

Round 2, the session. Bears on `thread@ci-on-ready-pull-requests@platform-check-scope`. "Linux CI on
each pull request mostly repeats the session's own `cargo x gates --require-rebased`. It still guards
against a session that skipped the gates, and the ruleset needs something to require."

### GitHub's documentation, as the discussion's agent read it, is silent on a dispatched run and a required check, and confirms three other points `##arg-16`

Round 2, the session, from GitHub's documentation read by an agent. Bears on
`thread@ci-on-ready-pull-requests@ci-trigger-shape`, `thread@ci-on-ready-pull-requests@platform-check-scope`
and `thread@ci-on-ready-pull-requests@watch-the-head-run`. The agent reported that the documentation
neither rules out nor confirms that a run started by `workflow_dispatch` satisfies a ruleset's
required check, so the session held that the issue's claim had no quotation behind it, and that only a
trial on a pull request would settle it. It confirmed that a scheduled workflow runs only on the
latest commit of the default branch, and is disabled after 60 days with no activity in a public
repository; that `gh workflow run` returns the URL of the run it created "if available"; and it did
not say which run `gh run watch` with no run id picks.

**Corrected at the plan review.** The code-claims reviewer read the documentation's source,
`github/docs`, whose page on troubleshooting required status checks says that if a workflow is
triggered by `workflow_dispatch` on a pull request's head branch, "Even if the checks pass for the
head commit, they do not satisfy a required status check in a branch ruleset". The issue was right,
and W could not merge at all. It also found that `gh run watch` with no run id refuses in a
non-interactive shell, "run ID required when not running interactively".

### The history: one defect in 18 runs that only Windows showed, and the merge's wait `##arg-17`

Round 2, the session, from the count of an agent, checked against its job data. Bears on
`thread@ci-on-ready-pull-requests@platform-check-scope`. Over the 18 runs with the three systems,
2026-11-25 to 2026-12-01: one failure on Windows or macOS while Linux passed, run 46517048652 on
Windows; no failure on those systems that Linux showed too; one macOS job with no runner, which held
a merge, 22.7 minutes from the run's creation to the passing `check` of its second attempt, the re-run
itself taking 7.4 minutes, as the plan review measured; from a run's creation to the merge check, a median of 11.3
minutes (6.2 to 16.6) with the three systems, against 4.0 (2.4 to 5.2) over the last 30 runs with
Linux alone.

### The one failure was a real defect, which cross clippy could not catch `##arg-18`

Round 2, the session. Bears on `thread@ci-on-ready-pull-requests@platform-check-scope`. A test of
`transcript show --redact` failed on Windows: the command quoted a Windows path with `{:?}`, which
doubles every backslash, so `--redact` missed the home directory and the home path leaked
unredacted. Cross clippy had run in the same run and passed. The fix is the commit "[transcript,
testing] The refusal messages of `show` quote the text they looked for between plain quotes, so
`--redact` reads a Windows path as it was given", whose test now fails on Linux too if the defect comes back. "So in
one week, 1 pull request out of 18 had a defect that only a Windows test run showed."

### Under P such a defect is found later, and never published `##arg-19`

Round 2, the session. Bears on `thread@ci-on-ready-pull-requests@platform-check-scope`. Under P the
defect would have merged and been found at the next weekly run or at the release, and would never
have reached a published version: "That is the argument against the premise of `design@knowledge-architect@blocking-jobs`, and
the history does not change it. What it changes is the cost of finding the failure later. Someone
has to trace it back to its pull request among a week of merges, and fix it after the context of the
work is gone."

### M: three systems on each pull request, Linux alone required; a release requires the three `##arg-20`

Round 2, the session. Bears on `thread@ci-on-ready-pull-requests@platform-check-scope` and
`thread@ci-on-ready-pull-requests@release-platform-check`. The session put M beside today's shape
and P: under M a Windows or macOS defect is found "on the pull request that caused it, usually just
after its merge; fixed by the session that still holds the work", and no runner shortage blocks the
merge. "A release requires a passing three-system run on the commit it tags under P and M alike.
That is a step of `skill@klarch-release`, or a job of the release workflow before your approval."

### The session recommends M, and puts the weighing to the owner `##arg-21`

Round 2, the session. Bears on `thread@ci-on-ready-pull-requests@platform-check-scope` and
`thread@ci-on-ready-pull-requests@post-merge-platform-read`. M keeps the attribution; the merge no
longer waits for Windows or for a macOS runner; it costs runner minutes, which GitHub's runners give
a public repository at no charge; against P it needs no weekly schedule and no judgement of when to
dispatch; against today's shape it lets a defect reach main for as long as it takes to fix, which the session
put at about 2 hours in the case above, runs 46517048652 then 46519727902, and no published version
carries it. The figure was the session's error: at the plan review, the run's Windows failure was
reported at 21:40:21 UTC and the fix's run passed at 21:56:01, about 16 minutes apart.
"The choice between M, P and today weighs merge time against how a defect is found. No goal ranks
those, so it is your call." Under M, the merge predicate still has to say that a failure on a system
that is not required is fixed before the next merge, or noted as an issue. The decided shape,
`argument@ci-on-ready-pull-requests@arg-27`, is a fix branch or an issue entry, with no wait on the
next merge.

### Under M, W's reason is gone, and N removes the skipped runs `##arg-22`

Round 2, the session. Bears on `thread@ci-on-ready-pull-requests@ci-trigger-shape`. "Once the
required check is Linux only and takes about 4 minutes, W's reason to start runs by hand is gone. N
remains ... N removes the skipped runs, which are 776 of the 883 runs in the history. The watch keyed
on the head SHA still covers the race right after a push."

### The owner reports that only this project uses main, developed on Linux alone `##arg-23`

Round 3, the owner. Bears on `thread@ci-on-ready-pull-requests@platform-check-scope`. The owner
reported that the only target project that uses main is knowledge-architect itself, and that its
development happens only on Linux systems, which the owner can guarantee as its owner and, for now,
its only contributor.

### R1: the release workflow runs the gates on the three systems at the tag `##arg-24`

Round 3, the session. Bears on `thread@ci-on-ready-pull-requests@release-platform-check`. GitHub
enforces the check itself in the release workflow: the gates run on the exact commit the tag names,
and `publish` waits for them, so "a tag whose tree fails on Windows or macOS never reaches your
approval". `gates.yml` is a reusable workflow taking the list of systems, so the step and its flags
stay in one file, as `design@xtask@gates-list-primary-home` asks. "A rebase merge gives main new SHAs,
so a pull request's run never checked the commit main ends up holding. R1 checks the tagged commit
itself." Its cost: one three-system run per release, about 10 to 15 minutes before the approval,
longer if no macOS runner is free.

### R2 can be skipped, and has no run to find `##arg-25`

Round 3, the session. Bears on `thread@ci-on-ready-pull-requests@release-platform-check`. "It loses
to R1 on two counts. A session can skip it, which R1 does not allow. And no run would exist on main's
new SHA unless the step started one, which is R1's run made by hand."

### The owner's report makes `design@knowledge-architect@blocking-jobs`' premise false here `##arg-26`

Round 3, the session. Bears on `thread@ci-on-ready-pull-requests@platform-check-scope`. The owner's
report makes false the premise that a state of main failing on one system is one a target project on
that system cannot take; "The new head will record it as your report: a fact only you hold, open to
challenge." M stands, and with R1 a release blocks on the two other systems.

### Under M nothing makes anyone read the systems that do not block `##arg-27`

Round 3, the session. Bears on `thread@ci-on-ready-pull-requests@post-merge-platform-read`. Under M
the Windows and macOS jobs can finish after the merge, and nothing makes anyone look at them. The
default: `## Git` point 5 gains one line, the session reads their conclusions once they finish, and
a failure gets a fix branch or an issue entry. "Since R1 blocks the release on such a failure, a
missed one costs a delayed release, not a defect published."

### The shipped text holds no release part to follow `##arg-28`

Round 3, the session. Bears on `thread@ci-on-ready-pull-requests@shipped-ci-trigger`. "The shipped
`release` part does not exist; target projects release their own way."

### T and K fall on the owner's report, and W on M `##arg-29`

Round 3, the session. Bears on `thread@ci-on-ready-pull-requests@ci-trigger-shape`. T and K are out
on the owner's report that the draft pull requests go unread and the owner's agreement to N; W is
out since under M the required check is Linux alone, about 4 minutes, so no expensive run is left to
start by hand.

### With one workflow, the merge would still wait for the three systems `##arg-30`

Round 6, the session, from the second record search. Bears on
`thread@ci-on-ready-pull-requests@ci-workflow-split` and
`thread@ci-on-ready-pull-requests@watch-the-head-run`. "The merge predicate asks `gh run list` for a
run of the head whose *conclusion* is success. A run's conclusion covers every job, Windows and macOS
included. `gh run watch --exit-status` does the same. So with one workflow, either the predicate and
the watch would have to read the `check` job inside the run, or the merge waits about 11 minutes
again."

### Two workflows keep the predicate's sentence and the watch as they are `##arg-31`

Round 6, the session. Bears on `thread@ci-on-ready-pull-requests@ci-workflow-split`. With `ci.yml`
required and Linux alone, and `platforms.yml` for the two other systems, the merge predicate keeps
its sentence, a successful run of `ci.yml` on the head, and the watch keeps
`gh run watch <id> --exit-status`, each meaning the Linux verdict exactly; the job that gathered the
systems, with its `always()`, is no longer needed. Its rival, one workflow with the predicate and the
watch reading the job `check` through `gh run view --json jobs`, loses: "every place that reads CI
would need a job-level query, and `gh run watch --exit-status` could not be used as it is." The cost:
two workflows on each push, and a history that shows a `platforms` run failing while the merge is
allowed, "that is M as you ruled it".

### Two more heads say CI blocks a merge on each system `##arg-32`

Round 6, the session, from the second record search. Bears on
`thread@ci-on-ready-pull-requests@platform-check-scope` and
`thread@ci-on-ready-pull-requests@release-platform-check`. `design@knowledge-architect@platforms-served`,
its first sentence and its rival paragraph, and `design@knowledge-architect@publish-after-merge`,
"after review and CI have judged exactly what it publishes", are rewritten with the work; "R1 makes this truer
than before: the run is on the tagged tree."

### The read after the merge has its home in the reversed `design@knowledge-architect@blocking-jobs` `##arg-33`

Round 6, the session, from the second record search. Bears on
`thread@ci-on-ready-pull-requests@post-merge-platform-read`. "`## Git` takes `design@knowledge-architect@git-flow` as the home
of its points, and this rule is not argued there. It goes into the rewritten `design@knowledge-architect@blocking-jobs` head
instead. Its new title, roughly: 'Linux alone blocks a merge; the other systems are read after it,
and block a release'." At the plan review, that title was found to bundle three decisions with
different nearest rivals; the harvest titles the reversed head by what blocks a merge alone, keeps the
release gate in `design@knowledge-architect@publish-after-merge` alone, and gives the read a head of
its own.

### `gates.yml` on a tag takes its ref and its flags as inputs `##arg-34`

Round 6, the session, from the second record search. Bears on
`thread@ci-on-ready-pull-requests@release-platform-check`. On a tag, `gates.yml` "cannot reuse
`ci.yml`'s checkout ref, which is empty outside a pull request. It also must not pass
`--require-rebased`, which judges a branch, not a tag. It takes the ref and the flags as inputs."

### P, R2 and today's shape are candidates for `rejected` entries `##arg-35`

Round 6, the session. Bears on `thread@ci-on-ready-pull-requests@platform-check-scope` and
`thread@ci-on-ready-pull-requests@release-platform-check`. Each is a candidate for an entry of
`rejected`; the decision-recording skill judges which pass its filter when the work lands.

### This work takes the full path, as one spec `##arg-36`

Round 6, the session. Bears on no thread: on the plan document itself. The design skill keeps the
deliberation in a commit message only when the change was under way before the discussion opened;
neither piece of work was. The opt-level branch, already built on the in-change path, is left as it
is, since "a spec added and deleted inside a branch that is already built would add a committed
transcript and nothing a later reader of the record uses"; the CI branch takes the full path, one
spec, since it is one branch and one pull request. In round 8 the owner disputed the ground of that
test, `argument@ci-on-ready-pull-requests@arg-38`, and in round 9 agreed to the outcome, one spec for
this branch.

### `design@knowledge-architect@blocking-jobs`' goal is read as the adoption of a published version `##arg-37`

Round 6, the session. Bears on `thread@ci-on-ready-pull-requests@platform-check-scope`. In the
rewritten `design@knowledge-architect@blocking-jobs` head, `goal@every-target-project-can-adopt-it` is read as the adoption of a
published version, "moves to a new version"; the rival reading, that a target project takes main, is
defeated by the goal's words and by the owner's report that only this project uses main.

### The owner holds that the size and the scope of a change should choose the design skill's path `##arg-38`

Round 8, the owner. Bears on no thread of this work: on
`issue@agent-skills@sessions-misread-which-course-a-design-discussion-takes`. The owner agreed to
keep the opt-level branch on the in-change path, and reported the view that the trigger conditions
and the name of the two paths are not very right, in the owner's view: the choice is more about the size and the scope of the
change.

### The owner's point is a design question of this project, recorded as an issue `##arg-39`

Round 8, the session. Bears on no thread of this work. The skill is this project's own text, so the
point is a design question here rather than an item of a retrospective's file; the session's default
was an issue of kind `design` in `agent-skills` recording the owner's report, naming this
discussion's two branches as its instance, landing in the CI branch's first commit. Ground: the root
`CLAUDE.md` routes an item whose fix lies in the installed text by `primer@met-outside-the-task`,
since that text is this project's own.

### The required context must keep its name `##arg-40`

Round 9, the session, the premortem's first cause. Bears on
`thread@ci-on-ready-pull-requests@ci-workflow-split`. "When `ci.yml`'s job `check` calls `gates.yml`,
GitHub reports the check under a composed name, which I recall as `check / <called job>`; GitHub's
documentation has not confirmed it. The ruleset still waits for `check`, so every pull request stays
pending." It becomes a claim of the step: the job named `check` in `ci.yml` runs the gates step
itself rather than through `gates.yml`, or the composed name is verified on the branch's own pull
request and the ruleset changed on the owner's word. At the plan review, the
code-claims reviewer found the name documented: "The name format is `<job name> / <reusable job
name>`", and "Required status checks do not take workflow, matrix, or event trigger types into
account".

### The workflow test is a second subject of `gates.rs`, which the work pushes further `##arg-41`

Round 9, the session, from the code-split scout's report. Bears on
`thread@ci-on-ready-pull-requests@workflow-test-home`. `path@xtask@src/gates.rs`'s subject is the gate
list; its tests also read `ci.yml` against three root heads, and the `x` alias against a head of
`agent-skills`. In the history, the workflow test changed in commits that touched nothing else of the
module, 24135519 and 08392a4e; at the plan review, 08392a4e was found to also rewrite the doc comment
of `gates()`. The work rewrites that test wholly, to read `ci.yml`, `platforms.yml`
and `gates.yml`, and testing `release.yml` adds a third subject. Against a split: the two subjects are
partly read together, and the file is 223 lines. "The work rewrites that code anyway, so the move
costs only the module."

### Texts the draft missed `##arg-42`

Round 9, the session, from the code-split scout's report. Bears on
`thread@ci-on-ready-pull-requests@ci-workflow-split` and
`thread@ci-on-ready-pull-requests@shipped-ci-trigger`. `path@testing@tests/scaffold.rs` parses the
shipped snippet and requires one `run:` line holding `x gates`;
`design@knowledge-architect@one-required-context` loses its `always()` argument with the gathering job;
`issue@knowledge-architect@a-pull-request-s-first-ci-run-starts-with-no-cache` describes the
three-system matrix; `skill@klarch-release` mentions the draft pull request.

### Q1: the shipped snippet takes N and `--ci`, and stays on Linux alone `##arg-43`

Round 9, the session. Bears on `thread@ci-on-ready-pull-requests@shipped-ci-trigger`. The issue on
the CI workflow a project is shown asks the owner whether it runs three systems and whether it passes
`--ci`. The default: N and `--ci`, which `design@gates@ci-flag-for-ci-only-requirements` argues and
which costs a project whose tests read no variable nothing; Linux alone, the reason in a `%%` comment
beside the skill's block: "which systems a project serves, and how it releases, are the project's
own. This repository's M rests on your report that only this project uses main, which says nothing of
a target project." The rival, shipping M, "loses on scope: the snippet would have to assume a release
workflow the project may not have."
