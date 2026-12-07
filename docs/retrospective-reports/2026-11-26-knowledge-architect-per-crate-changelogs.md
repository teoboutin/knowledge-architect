# 2026-11-26-knowledge-architect-per-crate-changelogs

- **Received file**: 2026-11-26-knowledge-architect-per-crate-changelogs.md, the project file of a retrospective of this repository.
- **Version used**: "- **knowledge-architect:** built from source, at `v0.10.0-339-g27afc4a6`." / "- **The project's main commit at the start:** `27afc4a6`." / "- **Branch:** `plan-per-crate-changelogs`." / "- **Tree:** clean at the start.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit` (pull-in): trigger-met, rule-before-work.
  - `design@agent-skills@harness-shell-fails-on-a-pipe`: constrains, respect.
  - `issue@agent-skills@a-command-chained-after-a-failing-check-recurs` (seed): touches, respect.
  - `design@agent-skills@caught-slips-named-by-instruction`: constrains, respect.
  - `design@agent-skills@caught-slip-is-no-finding` (seed): constrains, respect.
  - `rejected@check@verdict-only-output`: constrains, respect.
  - `rejected@check@check-refusing-a-pipe`: constrains, respect.
  - `design@knowledge-architect@git-flow` (seed): constrains, respect.
  - `design@knowledge-architect@push-after-the-commits-check` (seed): constrains, respect.
  - `design@knowledge-architect@received-caught-slips-tallied` (seed): constrains, respect.
  - `goal@only-needed-instructions`: constrains, respect.
  - `design@knowledge-architect@watch-the-head-run` (seed): conflicts, check-reversal.
  - `design@knowledge-architect@post-merge-platform-read` (seed): conflicts, check-reversal.
  - `goal@tasks-a-tool-does-better-are-the-tool-s`: constrains, respect.
  - `design@xtask@a-local-task-is-the-maintenance-tool-s` (seed): constrains, respect.
  - `issue@xtask@the-merge-predicate-has-no-command` (pull-in): touches, respect.
  - `issue@agent-skills@the-branch-and-merge-procedures-are-not-yet-a-fixed-part-of-the-workflow`: touches, respect.
  - `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head` (seed): constrains, respect.
  - `rejected@knowledge-architect@ci-skips-a-draft` (pull-in): constrains, respect.
  - `design@knowledge-architect@xtask-crate`: constrains, respect.

## push-rule-slips: two slips of the push rule of the root's `## Git` point 1

Members: 2026-11-26-knowledge-architect-per-crate-changelogs O1,
2026-11-27-knowledge-architect-changelog-checks-slice P2

- **a. What it says.** Two project files of this repository report a slip of
  `instructions@git-workflow` point 1, each calling it a lapse of a clear instruction and proposing
  nothing. In the plan of the per-crate changelogs, the session pushed the branch and opened its
  draft only once it held seven commits, after its whole review, against "Once it holds a first
  commit, the branch is pushed and a draft pull request is opened for it"; nothing was lost. In
  slice 3 of the same milestone, the session chained the push behind `tail -1` of the redirected
  output of a `commits` check that had failed, against "A commit is pushed only after
  `cargo klarch commits` has passed on it: in a command of its own, or behind `&&` on the bare
  check"; the push went to a draft pull request. That file notes that `cargo x gates` already
  refuses a pipe and that the push is the session's own act.
- **b. Whether it still applies.** Both instructions stand. At `v0.10.0-339-g27afc4a6`,
  `path@knowledge-architect@CLAUDE.md` point 1 read "Once it holds a first commit, the branch is
  pushed and a **draft** pull request is opened for it"; commit 350e0698, `v0.11.0-10-g350e0698`,
  changed it to "Once it holds a first commit, the branch is pushed, `git push -u origin <branch>`,
  and has no pull request until its work is ready, at point 4", so the push at the first commit
  stays. The push rule reads at `v0.10.0-401-gedf879ce` as on the main branch: "**A commit is pushed
  only after `cargo klarch commits` has passed on it**: in a command of its own, or behind `&&` on
  the bare check. A push after `;`, or after a check whose output went through a pipe in a shell
  without `pipefail`, runs whatever the check found."
- **c. Whether it is already recorded.** The second slip is the act
  `issue@agent-skills@a-command-chained-after-a-failing-check-recurs` (touches, respect) collects:
  "Sessions keep joining the check and the commit or the push in one command whose separator runs
  the second whatever the check found", under a re-entry point shared with
  `issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`.
  The verdicts give besides `design@knowledge-architect@push-after-the-commits-check` and
  `design@knowledge-architect@git-flow` (constrains, respect), which state the two rules;
  `design@agent-skills@harness-shell-fails-on-a-pipe` (constrains, respect), whose `pipefail` does
  not stop a chain on a redirected output; `rejected@check@check-refusing-a-pipe` and
  `rejected@check@verdict-only-output` (constrains, respect), the fixes that cannot stop this chain;
  and `goal@only-needed-instructions` (constrains, respect). The verdict `trigger-met` on the
  claim-check entry, filed against this subject and two others, is a standing entry's re-entry that
  the section of `commit-message-check-before-commit` in this intake takes.
- **d. Its kind.** Two lapses of clear instructions, as both files say. The first was caught by
  nothing before the merge and is reported by the retrospective; the second is one more instance of
  a recurrence the entry above already weighs.
- **e. Its scope.** This repository's root, `knowledge-architect`; the delivery of the push rule is
  the root's, per the entry above.
- **f. A better fix.** No text fix for either: a lapse is repaired by no added text, per
  `skill@knowledge-architect-retrospective-intake@admission-rules`, and the recurrence of the
  chained push is weighed, with its candidate deliveries, in the entry that collects it. The first
  slip is seen once, and its row would count for nothing in
  `issue@agent-skills@caught-slips-are-tallied-by-instruction`, both because nothing caught it
  before the merge and because commit 350e0698 rewrote point 1 after the file's version.
- **g. Its route.** The second slip to the existing entry; the first to nothing.
- **h. The proposal.** Open an issue for the second slip, added as an instance of
  `issue@agent-skills@a-command-chained-after-a-failing-check-recurs`, as
  `skill@klarch-retrospective-intake@received-analysis` sends a slip whose act an issue already
  collects; no change for the first, a lapse seen once. The exact text is in the intake's drafts of
  edits, under this subject's id.

Default: open an issue, the chained push added as an instance; no change for the late push.
Outcome: decided by the session: open an issue, the chained push added to `issue@agent-skills@a-command-chained-after-a-failing-check-recurs`; no change for the late push, a lapse seen once. Ground: the entry collects that act and weighs its delivery, per `skill@klarch-retrospective-intake@received-analysis`; a lapse seen once is repaired by no text, per `skill@knowledge-architect-retrospective-intake@admission-rules`.

## ci-wait-and-merge-predicate-by-hand: the root's CI wait and platforms read fail on states the merge meets

Members: 2026-11-26-knowledge-architect-per-crate-changelogs O3,
2026-12-01-knowledge-architect-what-becomes-an-ask-klarch-workflow S-script-or-hand,
2026-12-02-knowledge-architect-dev-profile-and-ci P1,
2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow S-tool-set-up,
2026-12-05-knowledge-architect-goal-case-answer-by-layer P1,
2026-12-05-knowledge-architect-goal-case-answer-by-layer-klarch-workflow S-scripted,
2026-12-05-knowledge-architect-goal-case-answer-by-layer-klarch-workflow S-tools,
2026-12-06-knowledge-architect-history-slice-1 P1,
2026-12-07-knowledge-architect-feature-worktree-entry-by-cd P1,
2026-12-07-knowledge-architect-feature-worktree-entry-by-cd-klarch-workflow S-hand-tasks

- **a. What it says.** Ten items of nine files report the CI wait and the merge predicate of the
  root's `instructions@git-workflow` points 4 and 5 run by hand, and five failures of the commands
  as written or of loops sessions wrote for them:
  - a first wait for CI found only the run skipped while the pull request was a draft (the plan of
    the per-crate changelogs; the session on what becomes an ask, whose loop "returned on a run
    skipped while the pull request was a draft");
  - the run list filtered by commit, `gh run list --workflow ci.yml --commit <head>`, returned
    nothing for 12 minutes after the run existed, and for more than 25 on the next push (the session
    on the dev profile and CI, P1, which reports it repaired before its merge);
  - point 5's read of the run of `platforms.yml` "once it has finished" has no wait, and two loops
    written for it exited while the Windows job was `IN_PROGRESS` (the goal-case session, P1, which
    proposes a background command that waits until every `platforms` check is `COMPLETED`, its test
    computed in the query with no pipe);
  - the watch of point 4 polled for 22 minutes on a pull request that conflicted with main, on which
    GitHub starts no run ("Workflows will not run on `pull_request` activity if the pull request has
    a merge conflict", GitHub's documentation of the events that trigger workflows), until the owner
    noticed (the first history slice, P1, which proposes that
    the loop exit non-zero on `mergeable` reading `CONFLICTING`, and that the head record the
    condition);
  - `gh run watch` exited non-zero on "failed to get run: HTTP 502: Server Error" while the run was
    in progress, which reads as a failed CI (the feature worktree's entry by `cd`, P1, which
    proposes one sentence: a watch that ends on an error of `gh` gives no verdict, and is run again
    while the check runs).

  The standing answers add that the sessions wrote these loops themselves, that the owner ruled not
  to take in "now" a generic wait through the pull request's check rollup (the dev profile and CI
  session), and that the version used "ships nothing on CI waits" (the goal-case session).
- **b. Whether it still applies.** Two failures are repaired; three stand.
  - The draft's skipped run: at `v0.10.0-339-g27afc4a6` point 1 opened a draft pull request at the
    first commit; commit 350e0698, `v0.11.0-10-g350e0698`, opens the pull request "not as a draft",
    once the work is ready, so no draft run precedes the watch.
  - The lagging run list: commit 0f21e906, `v0.11.0-26-g0f21e906`, "The watch and the merge
    predicate read the pull request's check `check`, since the run list filtered by commit lags
    behind the run", on the branch of the file that reports it.
  - The conflict and the HTTP error: at `v0.11.0-182-g62bdf2a9`, at `v0.11.0-385-gb10326fb` and on
    the main branch, `path@knowledge-architect@CLAUDE.md` point 4 gives the same command, whose loop
    ends only once the check exists and whose watch's exit is the command's:
    `until id=$(gh pr view --json headRefOid,statusCheckRollup -q "...") && [ -n "$id" ]; do sleep 10; done; gh run watch "$id" --exit-status`,
    the elided query unchanged.
  - The platforms wait: on the main branch point 5 reads "**After the merge, read the run of
    `platforms.yml` on the pull request's last head, once it has finished** [...] The command reads
    the checks of the merged pull request's last head itself", then gives a command that reads the
    checks once and does not wait.
- **c. Whether it is already recorded.** `issue@xtask@the-merge-predicate-has-no-command` (touches,
  respect) holds the merge predicate and the wait, three earlier sessions' waits on CI, two of which
  stopped on a skipped or an in-progress run, and the lead of a `cargo x ci-watch`; it names neither the
  conflict, nor the HTTP error, nor the platforms wait. The verdicts give
  `design@knowledge-architect@watch-the-head-run` and
  `design@knowledge-architect@post-merge-platform-read` (conflicts, check-reversal): the proposals
  add exit conditions and a wait to the watch and the read these heads state. The reversal check:
  the first head decides which run is watched and with what, "follows that check's run with
  `gh run watch <run id> --exit-status`, the run id read from the check's address", and the second
  that the session reads the run's conclusion after a merge; an exit on a conflict, a retry on an
  error of `gh` and a wait before the read keep both decisions, and add a member the first head's
  argument does not weigh, the states in which the watch gives no verdict. The verdicts give besides
  `design@knowledge-architect@the-merge-waits-for-a-successful-run-on-the-head` (constrains,
  respect), so any wait reads the rollup's check on the head;
  `rejected@knowledge-architect@ci-skips-a-draft` (constrains, respect), the draft run's defect, not
  brought back; and `design@xtask@a-local-task-is-the-maintenance-tool-s` (constrains, respect),
  which places a command for these procedures in the maintenance tool.
- **d. Its kind.** Defects of the text: the watch is wrong on two states the branch meets, a
  conflict that point 3 expects and an HTTP error of GitHub's API, and the platforms read is missing
  the wait its own words ask for. The repaired two are already repaired.
- **e. Its scope.** This repository's root, `knowledge-architect`, and its head on the watch; no
  goal is threatened. The fix adds a member to `design@knowledge-architect@watch-the-head-run`, so
  its sentence in the head goes through `skill@knowledge-architect-design` on its bounded path.
- **f. A better fix.** One fix for the three standing failures: the commands of points 4 and 5 carry
  the exits and the wait, so no session writes its own loop. The nearest rival is the issue's lead,
  a `cargo x ci-watch` holding the same conditions in Rust, with tests; the fact that decides for
  now is that the commands of the root fail on three measured states today, while the command waits
  for its own branch and its design, which the issue keeps; the edits do not prevent it, and the
  command, once built, replaces them. The second rival, the feature worktree's sentence alone, adds
  an instruction a session applies by hand where the command can apply it.
- **g. Its route.** A text edit of the root, under `skill@knowledge-architect-agent-configuration`,
  with the head's added sentence on the bounded path of `skill@knowledge-architect-design`; and the
  three failures added as instances of `issue@xtask@the-merge-predicate-has-no-command`.
- **h. The proposal.** Handle now: the watch of point 4 exits 3 with a line naming the cause while
  the pull request reads `CONFLICTING`, and runs `gh run watch` again while a watch ends non-zero on
  a run that is not completed; point 5 gives a background command that waits until every `platforms`
  check of the pull request is `COMPLETED`, then prints them; the head on the watch states the two
  states in which a watch gives no verdict. 0 instructions added, 0 removed: each edit is a command
  that delivers an instruction the point already states. Add the three failures as instances of
  `issue@xtask@the-merge-predicate-has-no-command`. The exact edits are in the intake's drafts of
  edits, under this subject's id.

Default: handle now, the commands of points 4 and 5 and the head's sentence, with three instances added to the issue.
Outcome: decided by the session: handle now. Ground: the commands of `instructions@git-workflow` points 4 and 5 fail on a conflicting pull request, on an HTTP error of `gh` and on a platforms run still in progress, each measured by a session; the edits keep the decisions of `design@knowledge-architect@watch-the-head-run` and `design@knowledge-architect@post-merge-platform-read`, and the command `issue@xtask@the-merge-predicate-has-no-command` holds stays open.

## reword-has-no-command: rewording an older commit's message is carried by a hand-written script

Members in this file: O2. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## no-interaction-found: interaction sections that report none

Members in this file: I. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## no-finding-on-project-instructions: no finding on this repository's own instructions

Members in this file: O4. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-intake-twenty-files.
