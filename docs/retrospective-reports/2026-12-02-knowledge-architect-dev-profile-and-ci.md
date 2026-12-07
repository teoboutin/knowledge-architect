# 2026-12-02-knowledge-architect-dev-profile-and-ci

- **Received file**: 2026-12-02-knowledge-architect-dev-profile-and-ci.md, the project file of a retrospective of this repository.
- **Version used**: "Main at the session's start: 8e8773cc (v0.11.0), branch main, tree clean. Work on three branches: deps-at-opt-level-1, ci-on-ready-pull-requests, platforms-judges-the-code-alone.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@xtask@ci-differs-by-flags`: constrains, respect.
  - `design@xtask@only-the-run-a-merge-waits-for-requires-rebased` (seed): constrains, respect.
  - `design@knowledge-architect@release-platform-check`: constrains, respect.
  - `design@knowledge-architect@other-systems-on-each-pull-request` (seed): constrains, respect.
  - `issue@check@no-checked-form-cites-a-point-inside-a-section`: touches, respect.
  - `design@model@section-homes-carry-slugs`: constrains, respect.
  - `design@agent-skills@local-file-machine-facts` (seed): constrains, respect.
  - `design@agent-skills@committed-text-names-the-local-file`: constrains, respect.
  - `design@agent-skills@review-judges-additions`: constrains, respect.
  - `design@agent-skills@met-outside-the-task-outcomes` (seed): conflicts, check-reversal.
  - `issue@agent-skills@a-retrospective-that-runs-may-miss-an-item-kept-for-it`: closes, close-with-the-work.
  - `rejected@agent-skills@finding-reported-not-recorded`: constrains, respect.
  - `issue@agent-skills@patching-an-installed-skill`: touches, respect.
  - `design@agent-skills@installed-fix-goes-upstream` (seed): constrains, respect.
  - `design@knowledge-architect@workflow-findings-stay-here` (seed): constrains, respect.

## platforms-require-rebased: the non-blocking platforms workflow passed `--require-rebased`

Members: 2026-12-02-knowledge-architect-dev-profile-and-ci P2.

- **a. What it says.** At v0.11.0, the branch on CI for ready pull requests had the workflow of
  Windows and macOS pass `--require-rebased`, only to keep its command equal to that of the
  workflow that blocks a merge. Its macOS job started 42 seconds after the pull request's merge and
  failed at the gate `rebased`, with no verdict on the code. The read after the merge, which that
  branch introduced, found it, and the next branch repaired it. The file says this is no defect of
  the review or of the record, attributes that judgement to the owner and the session, and asks for
  no change.
- **b. Whether it still applies.** No: repaired. The commit 7eaeb148, "[knowledge-architect, gates,
  xtask] The workflow of Windows and macOS judges the code alone, and leaves the rebase to the
  required job", on main, removed the flag: line 11 of
  `path@knowledge-architect@.github/workflows/platforms.yml` on main reads "The run judges the code
  on these systems alone, and passes no `--require-rebased`".
- **c. Whether it is already recorded.** Yes:
  `design@xtask@only-the-run-a-merge-waits-for-requires-rebased`, respect: "The run on Windows and
  macOS passes none: its workflow blocks no merge". The other verdicts, respect:
  `design@xtask@ci-differs-by-flags`, `design@knowledge-architect@release-platform-check` and
  `design@knowledge-architect@other-systems-on-each-pull-request`.
- **h. The proposal.** No change: already repaired by 7eaeb148 and recorded in
  `design@xtask@only-the-run-a-merge-waits-for-requires-rebased`.

Default: no change, already repaired.
Outcome: decided by the session: no change, already repaired by 7eaeb148. Ground: platforms.yml on main passes no `--require-rebased`, and `design@xtask@only-the-run-a-merge-waits-for-requires-rebased` records why; the file asks for no change.

## release-steps-cited-by-number: the release skill's steps are cited by number, so a step cannot be inserted

Members: 2026-12-02-knowledge-architect-dev-profile-and-ci P3.

- **a. What it says.** At v0.11.0, the re-check of the workspace's opt-level and the release gate's
  failure case had to open an existing step of `skill@klarch-release` ("First, …"), because "step
  9", "steps 2 and 4 to 8" and "step 11" are cited from other texts. The file calls it a structure
  the work did not need and proposes citing the steps by section or by the step's name. Adds no
  instruction.
- **b. Whether it still applies.** Yes, inside the skill. On main, the numbered citations of
  `path@agent-config@skills/klarch-release/SKILL.md` are its own, at lines 24, 50,
  61 and 62 ("step" and "3" across the line break), 101, 128, 134, 137, 140, 153, 176, 219, 222 and
  225, such as "each of steps 2 and 4 to 8 whose
  result the repair changes runs again on the head" at line 128; the same citations stood at
  v0.11.0. The file says an issue cites them too; a search of the tree on main, across line
  breaks, for "step 9", "step 11" and "steps 2 and 4" outside that file finds none, so the text
  that cites the steps today is the skill itself.
- **c. Whether it is already recorded.** Yes:
  `issue@check@no-checked-form-cites-a-point-inside-a-section`, touches, respect: "A citation of a
  numbered point is a pointer `cargo klarch show` does not list and `check` does not judge, so
  renumbering a list or moving a test silently falsifies every citation of it", whose closing
  discussion chooses among a checked form for a point, a heading with a slug for each point, and
  citations kept in words. `design@model@section-homes-carry-slugs`, respect: "A section slug names
  a section apart from its position".
- **d. Its kind.** A defect of the project's own text, a structure, which the recorded issue
  holds for the installed text and the project's alike.
- **h. The proposal.** Add the release skill as an instance of
  `issue@check@no-checked-form-cites-a-point-inside-a-section`, as the edits file of this subject
  writes: the choice of form for every such citation is that entry's discussion, and the release
  skill's steps follow the form it chooses.

Default: open an issue, the instance added to `issue@check@no-checked-form-cites-a-point-inside-a-section`.
Outcome: decided by the session: open an issue, the instance added to `issue@check@no-checked-form-cites-a-point-inside-a-section`. Ground: that entry holds the gap of a citation of a numbered point and the choice of its form, and a citation by step name in one skill alone would decide that choice for one text ahead of the discussion.

## local-file-stale-commands: the machine-local instruction file held text the root `CLAUDE.md` no longer supported

Members: 2026-12-02-knowledge-architect-dev-profile-and-ci P4.

- **a. What it says.** At v0.11.0, the machine-local instruction file of this repository held text
  that the root `CLAUDE.md` of the branch had made stale; the owner asked the session to repair it,
  and it was repaired in the session. The file proposes nothing further. Its content is not
  restated here, per `design@agent-skills@committed-text-names-the-local-file`: committed text names
  the file alone.
- **b. Whether it still applies.** No: repaired in the session, on the owner's machine. The file
  is no commit's, so no commit holds the repair; a search of the file on that machine on the day of
  this analysis finds none of the text the received file names.
- **c. Whether it is already recorded.** It is decided:
  `design@agent-skills@local-file-machine-facts`, respect: "What enters is a fact of that machine
  that the project's sessions there need and that no commit of the project can make false"; a
  restatement of the project's procedure is no such fact, so the stale text was outside what the
  file admits. The other verdicts, respect:
  `design@agent-skills@committed-text-names-the-local-file` and
  `design@agent-skills@review-judges-additions`.
- **h. The proposal.** No change: already repaired in the session, in the file, which
  `primer@met-outside-the-task` routes a fix of that file to.

Default: no change, already repaired.
Outcome: decided by the session: no change, already repaired in the machine-local file during the session. Ground: a fix of the machine-local instruction file is made in that file, in place, per `primer@met-outside-the-task`, and `design@agent-skills@local-file-machine-facts` already excludes a restatement of the project's procedure from it.

## met-outside-installed-text-routing: items of the installed text kept for the retrospective, against this repository's routing

Members: 2026-12-02-knowledge-architect-dev-profile-and-ci P5, 2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow W5, 2026-12-06-knowledge-architect-history-slice-1 P2.

- **a. What it says.** Two sessions of this repository routed an item met outside the task, whose
  fix lay in the installed text or in the checker, to the retrospective:
  - at v0.11.0, the session on the dev profile and CI first routed one item, the design skill's path
    trigger, to the retrospective, as `primer@met-outside-the-task` says, then corrected it to an
    issue entry, as `instructions@repository-skills` says. W5 and P5 are the two sides of that
    interaction; the workflow side names the primer's sentence, the project side says its root text
    settles it and asks for nothing;
  - at v0.11.0-182-g62bdf2a9, the session on the history milestone's first slice gave three items
    the outcome "kept for the retrospective": one the transcript reviewer caught before the merge,
    which then became an issue entry; two that reached the merge with no issue entry, the CI wait
    loop and the transcript reader's unrecognised attachment types, each now a finding of that
    session's retrospective files, P1 of its project file and C1 of its workflow file. The file
    calls it a lapse of a clear instruction and proposes no change: the root's sentence says "never
    the workflow's file", and a third statement would restate it.
- **b. Whether it still applies.** The two texts stand as the files quote them. The primer's
  sentence is at lines 252 and 253 of `path@agent-skills@content/PRIMER.md` on main: an item whose
  fix lies in the installed text or in the checker "goes to the workflow's file of
  `skill@knowledge-architect-retrospective`". The root's supersession is at lines 205 and 206 of
  the root `CLAUDE.md` on main, lines 182 and 183 at v0.11.0: "**So is an item met outside the task
  whose fix lies in the installed text or in the checker**: here both are this project's own, so it
  takes the rows of `primer@met-outside-the-task`, never the workflow's file".
- **c. Whether it is already recorded.** Yes, and one question entry is answered.
  `issue@agent-skills@patching-an-installed-skill`, touches, respect: its section "What bears on it"
  collects the same misses, "Four sessions in eleven days, each routing by the primer's paragraph at
  a turn's closing section while the supersession sits in the root's section on skills", and says
  "The shape decided here settles where it goes".
  `issue@agent-skills@a-retrospective-that-runs-may-miss-an-item-kept-for-it`, closes,
  close-with-the-work: it closes on "one whose session kept items and whose file carries them all,
  which answers the question for that text", and the history slice's session kept three items for
  the retrospective, whose two files carry all three, one as the issue entry it opened, the others
  as P1 and C1. The other verdicts: `design@agent-skills@met-outside-the-task-outcomes`, conflicts,
  check-reversal, for a fix that changed the route, which no outcome here proposes;
  `rejected@agent-skills@finding-reported-not-recorded`,
  `design@agent-skills@installed-fix-goes-upstream` and
  `design@knowledge-architect@workflow-findings-stay-here`, respect.
- **d. Its kind.** A lapse of a clear instruction of the root, in the same moment as the instances
  the patching entry collects: the root's supersession read at one moment and needed at another, a
  turn's closing section.
- **e. Its scope.** This repository's root `CLAUDE.md` and the installed primer's paragraph; where a
  supersession is documented is the shape the patching entry's discussion decides.
- **f. A better fix.** The rivals the patching entry lists stand: a row of the root's knowledge
  table, the sentence moved to a section of the root named for the moment, and no change. The
  history slice's own rival, a third statement in the root, restates the root's sentence. Two more
  instances add to the recurrence that entry's discussion weighs, which is the evidence the lapse
  rule asks for a move of where the instruction is delivered.
- **g. Its route.** An issue only: the instances added to the patching entry, and the question
  entry closed in the commit that writes this analysis.
- **h. The proposal.** Add the two sessions as instances of
  `issue@agent-skills@patching-an-installed-skill`, and delete
  `issue@agent-skills@a-retrospective-that-runs-may-miss-an-item-kept-for-it`, its question answered
  by the history slice's files, as the edits file of this subject writes.

Default: open an issue, two instances added to `issue@agent-skills@patching-an-installed-skill`, and `issue@agent-skills@a-retrospective-that-runs-may-miss-an-item-kept-for-it` closed on its own closing condition.
Outcome: decided by the session: open an issue, two instances added to `issue@agent-skills@patching-an-installed-skill`, and `issue@agent-skills@a-retrospective-that-runs-may-miss-an-item-kept-for-it` closed. Ground: the patching entry collects these misses for the discussion that decides where a supersession is documented, and the question entry's closing condition, a session that kept items whose file carries them all, is met by the history slice's two files.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## ci-wait-and-merge-predicate-by-hand: the root's CI wait and platforms read fail on states the merge meets

Members in this file: P1. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-per-crate-changelogs.
