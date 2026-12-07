# 2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow

- **Received file**: 2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow.md, the workflow file of a retrospective of this repository.
- **Version used**: "knowledge-architect built from its own source, at main commit `v0.11.0-100-gf41dbfb6`; branch `component-cut-ground`; the tree held no uncommitted changes when the work began.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@audit-triggers` (seed): conflicts, check-reversal.
  - `rejected@agent-skills@head-repaired-only-when-touched`: brings-back, new-argument-needed.
  - `design@agent-skills@audit-repairs-the-whole-record`: constrains, respect.
  - `issue@agent-skills@no-audit-pass-reads-only-the-entries-a-rule-change-affects` (pull-in): touches, respect.
  - `design@agent-skills@bounded-path-in-design` (seed): constrains, respect.
  - `design@agent-skills@bounded-path-records-in-the-commit-message`: constrains, respect.
  - `design@agent-skills@bounded-work-found-unbounded-moves-to-the-full-path`: constrains, respect.
  - `design@agent-skills@root-cause-repair`: constrains, respect.
  - `design@agent-skills@shared-text-fragment`: constrains, respect.
  - `design@agent-skills@tripwire-audit-axis`: constrains, respect.
  - `issue@agent-skills@the-material-finding-duty-has-no-head` (pull-in): touches, respect.
  - `issue@agent-skills@the-bounded-path-s-reply-rule-and-its-premortem-kinds-are-not-argued`: touches, none.
  - `issue@agent-skills@agent-skills-heads-owing-an-argument-on-one-branch`: touches, respect.
  - `design@agent-skills@new-or-reshaped-head-needs-design`: conflicts, check-reversal.
  - `design@agent-skills@transcript-reviewer-agent` (seed): conflicts, check-reversal.
  - `design@agent-skills@design-home-write-loads-recording` (seed): constrains, respect.
  - `rejected@agent-skills@admission-standard-in-primer`: constrains, respect.
  - `rejected@agent-skills@head-rules-whole-in-primer`: constrains, respect.
  - `goal@agents-work-without-drift`: constrains, respect.
  - `principle@reviews-judge-by-the-writer-s-criteria`: constrains, respect.

## audit-trigger-pushes-off-bounded-path: the audit trigger pushed a change of a default criterion off the bounded path

Members: 2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow W1.

- **a. What it says.** A bounded-path change replaced a default criterion of a Component. Following
  the audit trigger, "A version that changes the rules an axis applies names the axis's section in
  its Migration entry", the session wrote a Migration entry naming the design-record axis; a
  reviewer then judged the work not bounded, since a pass has each consumer decide how to re-argue
  its heads, and the session moved the work to the full path. The owner argued the class failed
  only on the migration the session chose; the change took a narrow exception to the trigger. The
  file names the cause a rule written for one interaction, the exception repeating it. Proposal:
  replace the installed sentence and the exception by the trigger's own ground, "A version names an
  axis's section in its Migration entry where a project's record must be read under the changed
  rule before the work that next reads that content applies it as it stands" (adds 0, removes 0).
- **b. Whether it still applies.** The case reported no longer arises: the session's own branch
  added the exception, 4f6c1fc4 (`v0.11.0-103`), "[agent-skills] Repair of the re-review of the
  grounds for a Component: the exception stated where its rule is, and the touched heads reason
  over the grounds". At the file's start, `v0.11.0-100`, and at `v0.11.0`, the project-audit
  skill's source, line 47 and the two after, held the trigger alone: "names the axis's section in
  its Migration entry, so a project brings its existing record to the new rules." On main,
  `path@agent-skills@content/skills/project-audit/SKILL.md` lines 47 to 53 add: "Two changes name
  none: a change under which every record that met the old rules still meets the new ones ...; and
  a change to the default criteria of a Component, which the session that weighs a split or a merge
  of a Component applies as they stand." The proposal, a general ground in place of both
  exceptions, still applies.
- **c. Whether it is already recorded.** The trigger and its exceptions are
  `design@agent-skills@audit-triggers` (`conflicts`, `check-reversal`): "A change under which every
  record that met the old rules still meets the new ones names no section ... any other change of
  those rules names it, however rare the case it makes fail, since no other occasion brings an
  adopting project's record to the new rules", and the criteria exception argued in its own
  paragraph. The proposal brings back `rejected@agent-skills@head-repaired-only-when-touched`
  (`brings-back`, `new-argument-needed`): "A repair on touch never reaches a head no change
  touches, so a project's record stays under the old rules after its migration."
  `design@agent-skills@audit-repairs-the-whole-record` (`constrains`) holds the same reason.
  `issue@agent-skills@no-audit-pass-reads-only-the-entries-a-rule-change-affects` (`touches`)
  records the cost of a whole pass.
- **d. Its kind.** At the file's version, a defect of the text, wrong for this case, repaired by
  4f6c1fc4. The proposal is a reversal of the trigger's rule.
- **e. Its scope.** The installed text and `design@agent-skills@audit-triggers`. A fix reverses
  that head's general rule, so it goes through
  `skill@knowledge-architect-decision-recording@reversal-check`.
- **f. A better fix.** The proposed ground does not keep the line the head draws. Every kind of
  recorded content is next read by work that applies the rules as they stand: a head is next read
  when a change touches it, under the head rules of that day. So "before the work that next reads
  that content applies it as it stands" names no change at all, and the rule becomes the repair on
  touch, for every rule, which the rejected entry's reason defeats. The criteria exception differs
  in a fact the general ground does not state: a head's reasoning over the criteria is read only at
  one occasion, a split or a merge, whose own work applies the criteria, while a head's shape is
  read by every session that relies on it. No new argument meets the rejected entry's reason, as
  `new-argument-needed` asks. Rival kept: the head as it stands, one general rule and two argued
  exceptions.
- **g. Its route.** Nothing.
- **h. The proposal.** No change: the case is repaired, and the general ground brings back a
  rejected design with no new argument. Held by the session.

Default: no change.
Outcome: decided by the session: no change, the case already repaired by 4f6c1fc4 and the proposed ground rejected. Ground: the ground reaches every rule, since all content is next read under the rules of the day, which brings back `rejected@agent-skills@head-repaired-only-when-touched` with no argument against its reason; the one exception `design@agent-skills@audit-triggers` admits rests on a fact of its own case.

## material-finding-on-session-choice: a material finding against the bounded class rested on a part the session chose

Members: 2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow W2.

- **a. What it says.** In the same session as the cluster audit-trigger-pushes-off-bounded-path,
  the reviewer's finding against the bounded class rested on the Migration entry, a part the
  session had chosen; the session read "The work moves to the full path, and no choice of the
  owner keeps it on the bounded path" as leaving no other move, and did not ask whether the part
  could be dropped until the owner pointed it out. Proposal: reword the case so that a finding
  against the class first asks whether it rests on a part the session chose that can be dropped (a
  rewording, adds 0).
- **b. Whether it still applies.** The sentence is unchanged since the file's start, `v0.11.0-100`,
  lines 196 to 199 of the design skill's source, and on main,
  `path@agent-skills@content/skills/design/SKILL.md` lines 198 to 201:
  "**Inside bounded work, a decision the work needs, where the work with that decision fails the
  test**: the classification was wrong. Stop, and report it at the top of the turn as a material
  finding against the classification." They entered after `v0.11.0`, with the bounded path, in
  46c1fb9d (`v0.11.0-79`), "[agent-skills] Step 2 of the spec of one bounded path: the design skill
  and the primer take the bounded path, chosen by the test on the scope of the change"; `v0.11.0`
  holds none of them. The case they name is "a decision the work needs".
- **c. Whether it is already recorded.**
  `design@agent-skills@bounded-work-found-unbounded-moves-to-the-full-path` (`constrains`,
  `respect`): "A decision met inside bounded work, that the work needs, where the work with that
  decision fails the test"; `design@agent-skills@bounded-path-in-design` and
  `design@agent-skills@bounded-path-records-in-the-commit-message` (`constrains`, `respect`). Three
  issues are `touches`, and none records this finding:
  `issue@agent-skills@the-material-finding-duty-has-no-head`, whose head a change of the move would
  owe first, and which no outcome here changes;
  `issue@agent-skills@the-bounded-path-s-reply-rule-and-its-premortem-kinds-are-not-argued`, whose
  reply rule kept the work on the bounded path here once the owner's argument removed the part; and
  `issue@agent-skills@agent-skills-heads-owing-an-argument-on-one-branch`, which lists the duty
  among its members.
- **d. Its kind.** No defect of the text. The sentence's condition already carries the proposal:
  a part the work does not need is no "decision the work needs", and the move to the full path does
  not apply to it. The session's Migration entry was needed under the rule of its day, the audit
  trigger as the cluster audit-trigger-pushes-off-bounded-path quotes it; the owner's argument was
  against that rule's reach, and the exception 4f6c1fc4 added removed the need. So the case reduces
  to that cluster, repaired, and the reading the file reports, that no other move existed, was the
  rule's and not the sentence's. Once, in one session.
- **f. A better fix.** The rewording adds a question the condition "a decision the work needs"
  already asks; rival kept: no change.
- **h. The proposal.** No change. Held by the session.

Default: no change.
Outcome: decided by the session: no change. Ground: the sentence names only "a decision the work needs", which excludes a part the session chose and can drop, and the part met here was needed only under the audit trigger, whose exception 4f6c1fc4 added, per `design@agent-skills@audit-triggers`.

## installed-skill-not-loaded-before-writing: heads written into design homes without the decision-recording skill loaded

Members: 2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow its answer on a
project skill missed, 2026-12-05-ventus-backend-protocol-slice-5-klarch-workflow W2,
2026-12-06-knowledge-architect-history-slice-1-klarch-workflow W1.

- **a. What it says.** Three sessions wrote into design homes without loading the skill
  `primer@installed-skills` names for that moment. The grounds for a Component: the
  decision-recording skill before writing into a design home, the agent-configuration skill before
  editing installed text and the issue-tracking skill before opening issues were not loaded, and
  several caught slips are what those skills state. Ventus slice 5 (W2): the main session wrote a
  head and its commit itself after a discussion with the owner, loading neither the
  decision-recording nor the design skill; no record search, no premortem; two reviewers judged the
  head's content and neither reported the skipped procedure; it reached the main branch. Proposal:
  the transcript reviewer checks, for each head a branch creates or contradicts, that
  `skill@knowledge-architect-design` was loaded before the head's text was written (adds 1). The
  history slice (W1): the session wrote into design homes three times and into the principles home
  once without the decision-recording skill, while the agents it briefed loaded it; one head merged
  with no review axis reading it. Proposal: correct the sentence of
  `issue@agent-skills@a-review-repair-writes-heads-unchecked-and-its-re-reviews-chain` that said
  the writers loaded the skill (adds 0).
- **b. Whether it still applies.** The instruction is unchanged, at `v0.11.0` line 569 of the
  primer's source, at the three files' starts, and on main, `path@agent-skills@content/PRIMER.md`
  line 612: "`skill@knowledge-architect-decision-recording`: before writing into a design home; a
  design decision has been made or reversed." `git log -S` of that line over
  `v0.11.0..origin/main` returns no commit. The transcript reviewer's brief on main checks no skill
  load. The issue's premise is repaired: the sentence "which the writers did" is in no file on
  main; 7c6232b5 (`v0.11.0-368`), the harvest of slice 1 of the milestone on review rounds,
  rewrote the entry, which now holds the rule a head is checked against before its commit.
- **c. Whether it is already recorded.** The rule:
  `design@agent-skills@design-home-write-loads-recording` (`constrains`, `respect`), "A session
  loads the decision-recording skill before it writes into a design home, whatever its activity."
  The proposal conflicts with `design@agent-skills@transcript-reviewer-agent` (`check-reversal`),
  whose agent "checks two things", and with `design@agent-skills@new-or-reshaped-head-needs-design`
  (`check-reversal`), whose delivery it widens. `rejected@agent-skills@head-rules-whole-in-primer`
  and `rejected@agent-skills@admission-standard-in-primer` (`constrains`): the head rules whole in
  the primer stay out; the second keeps a doubt that a session editing inside another task does not
  load the skill, and points to
  `issue@agent-config@a-rust-edit-inside-another-task-is-made-without-the-development-skills`,
  which names "the same mechanism at the primer's list of installed skills" for its discussion.
  `principle@reviews-judge-by-the-writer-s-criteria` and `goal@agents-work-without-drift`
  (`constrains`) bound a reviewer criterion. No issue records the delivery of this trigger.
- **d. Its kind.** A lapse of a clear instruction, recurring in three workflow files. The primer's
  line is unchanged since before `v0.11.0`, but the instruction gained a delivery after all three
  files began: e9ba7944 (`v0.11.0-365`), "[agent-skills] Step 8 of slice 1 of the milestone on
  review rounds: the outcome step loads the skill that governs the item", has
  `skill@knowledge-architect-review@what-review-leaves` load the decision-recording skill "for an
  item on a design home" before giving it its outcome, and 7c6232b5 records it in
  `design@agent-skills@design-home-write-loads-recording` as a third delivery. That delivery reaches
  one write of the instances, the history slice's arguments of two heads repaired after a
  decision-record re-review, which counts for nothing as evidence since the change may have repaired
  it. It reaches none of the others: a head written at the end of a discussion with the owner
  (ventus slice 5), a head moved between two homes, a principle given its goals and a head
  recording the owner's ruling (history slice), and the writes of the grounds for a Component,
  whose moment the file does not give. At those moments the delivery is still the primer's list
  and the skill's description, read at the session's start, so under the lapse rule of
  `skill@knowledge-architect-retrospective-intake@admission-rules` the instruction is read at one
  moment and needed at the write inside another task, its delivery moves, and the recurrence in
  three files is its evidence; two of the three reached the main branch.
- **e. Its scope.** The installed text: the primer's delivery of the trigger, or a reviewer's
  brief. `goal@design-is-recorded-with-its-arguments` is threatened: a head written without the
  skill's tests can record a decision with no rival weighed, as
  `design@agent-skills@design-home-write-loads-recording` argues.
- **f. A better fix.** The ventus proposal checks after the fact, at the transcript review, and
  catches what the review would otherwise pass; its nearest rival delivers the instruction at the
  write, already built at the review's outcome step and missing at the other moments named in d,
  which the agent-config issue weighs for Rust edits with three rivals, a scoped
  `CLAUDE.md`, a sentence where the tasks are delivered, and no change. One discussion can serve
  every load of the primer's list made inside another task, which that issue already names. The
  choice changes two heads and is not settled: a design issue.
- **g. Its route.** An issue, kind `design`, in agent-skills, on the delivery of the primer's
  skill loads at a write made inside another task.
- **h. The proposal.** Open the issue
  `issue@agent-skills@a-write-into-a-design-home-is-made-without-the-decision-recording-skill`, with the three
  instances, the rivals and a pointer to the agent-config issue for the shared mechanism. The
  history slice's second proposal: no change, already repaired by 7c6232b5. Held by the session.

Default: open an issue.
Outcome: decided by the session: open an issue, `issue@agent-skills@a-write-into-a-design-home-is-made-without-the-decision-recording-skill`, kind design, in agent-skills; the issue premise no change, already repaired by 7c6232b5. Ground: a lapse at one point of delivery in three files, at moments the delivery e9ba7944 added at the review's outcome step does not reach, moves its delivery, per the lapse rule of `skill@knowledge-architect-retrospective-intake@admission-rules`, and the delivery's shape changes `design@agent-skills@transcript-reviewer-agent` or `design@agent-skills@new-or-reshaped-head-needs-design`, a decision for `skill@knowledge-architect-design`.

## reword-has-no-command: rewording an older commit's message is carried by a hand-written script

Members in this file: C1, S-scripted. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## installed-file-change-answers: the answers on an installed file changed

Members in this file: S-installed-change. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## caught-slips-tally: the answers on caught slips of the received files, tallied by instruction

Members in this file: S-caught-slips. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## references-without-backticks-answers: the answers on a reference written without backticks

Members in this file: S-backticks. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## code-rules-too-strict-answers: the answers on a rule about code, tests or splits too strict

Members in this file: S-rules-strict. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-could-carry-answers: the answers on work an agent could have carried

Members in this file: S-agent-work. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## agent-unfinished-answers: the answers on an agent that came back unfinished

Members in this file: S-unfinished. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## conclusion-wrong-answers: the answers on a returned conclusion that proved wrong

Members in this file: S-wrong-conclusion. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## review-cost-answers: the review-cost counts of every received workflow file

Members in this file: S-review-cost. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## tools-set-up-answers: the generic part of each tool or procedure the sessions set up

Members in this file: S-tools. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow.

## search-misses-later-work: entries that bore on a part of the work added after the record search

Members in this file: S-search-missed. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-intake-twenty-files-klarch-workflow.
