---
kind: deferred
---
# The review-cost counts that retrospectives report are not compared across branches yet

## Summary

Keep cross-branch review cost counts. Current retrospective asks for them and local intake records them.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The retrospective asks, for each branch merged in its session, for three counts: the review
rounds, the commits that repaired a review's findings, and the owner's corrections of drift, per
decision “review-cost-counts”. This entry holds the series, the figures taken before the
question included, until a comparison across branches shows whether the workflow lowers the cost of a
change.

## Details

### What

The counts reach this repository in the answers of received workflow files, and
skill “klarch-retrospective-intake” adds each branch's counts to the series in `## Supplement`. No comparison has been made, so
whether the workflow lowers the cost of a change, which `goal@agents-get-a-complete-workflow` asks,
and whether the dispatches of decision “review-cadence” are too many, has no
measurement.

### Why it matters

Until the counts are compared across branches, whether the workflow lowers the review rounds, the
repairs and the corrections that cost the efficiency `goal@agents-get-a-complete-workflow` is there
to raise is not known, and a proposal to add or cut workflow text, which decision “capabilities-not-structure”
weighs, is argued from intuition. The compared counts are also the evidence
`goal@the-workflow-improves-through-real-use` names: real sessions as the test
of the workflow. The count of drift corrections would also measure the supervision
`goal@agents-work-without-drift` saves.

### Trigger

The decision on a proposal to add or cut workflow text, or to change when a review runs, that
argues from review cost, where the decision turns on that cost; or the owner's request for the
comparison. The discussion or the intake that decides such a proposal runs the comparison over the
series in `## Supplement`, and this entry closes with it. A proposal that arrives and is sent to another
discussion, or that loses on a fact no count bears on, is no occasion.

### Occasions judged none

Each was judged against the series as it stood then: the first after the counts of the intake of
twenty files, 2026-11-14 to 2026-11-25; the second and the third after the decision-record rounds
of fifteen pull requests, and before the counts of the intake of seventy-nine files, 2026-11-26 to
2026-12-07.

An occasion met and judged none: the work that made the record search read a selection, with the
seed review as new workflow text, met the trigger's wording, since it adds workflow text and its
decision weighs the rework of a miss a review catches. It was judged no occasion:
decision “search-reads-a-selection” turns on the owner's ranking of that rework
below the cost of reading the whole record at every search, a cost the owner knew, and not on a
measured review cost, so the comparison was not run.

A second occasion met and judged none: the milestone on review rounds, which cut workflow text to
lower the decision-record rounds per branch, met the trigger's wording. It was judged no occasion:
no shape of that milestone turned on whether the workflow
lowers the cost of a change across branches; its shapes turned on where re-review findings land,
measured within branches, and the cost it addressed is the one the owner reported.

A third occasion met and judged none: the work that shaped every change to agent-facing text at
the scale of the texts it touches, and had the agent-facing-text reviewer read each touched text
whole, met the trigger's wording, since it adds workflow text and its rival is cheaper to review.
It loses on a fact no count bears on, which the trigger names as no occasion: a duplicate inside one
text and an instruction away from its moment are made by a statement and the text around it, which
a diff does not show, per decision “reviewer-reads-touched-texts-whole”; so the
comparison was not run.

## Supplement

### The series

The series, with the figures and the reports that preceded the question:

The evaluation of the project's direction that first asked for the counts measured, over this repository's history since the checker was
split from thaum, that a third of the commits were `[review]` commits and that the project's
record about itself took more churn than its Rust. Those figures are in no file, and the window
was four days, so they separate no bootstrap from a steady state; that is what the counts are
for. Re-take them with `git log --format=%s` over the range, counting subjects that open with
`[review]`.

Two sessions reported their review cost without the counts, as impressions the counts would test:

- the owner-authority milestone, one design discussion and five pull requests: 37 review agents;
  13 of the 30 commit subjects from the milestone document's commit, "The owner-authority
  milestone: a question goes to the authority that answers it, and the owner rules at a fork", to
  the last commit of its last slice, "[review] Repairs from the transcript review of slice 4: the
  review skill's label sentence, and the owner's report kept with its hedges", open with
  `[review]`. Three extra rounds were each forced by a repair that touched a head before the
  transcript review could run. Its retrospective proposes measuring before letting the
  decision-record review of a head repair run in the transcript review's batch.
- a slice in thaum, on knowledge-architect 0.6.0: one finding of the decision-record axis cost
  three reviews of that axis, through decision “existing-heads-on-touch”, a split
  touching a second head that was then found bundled.

Two retrospectives of this repository carried the counts, unasked, analysed at the intake of
2026-10-24:

- the intake of thirteen files of 2026-10-19: 4 review dispatches, one of seven axes, two of the
  decision-record axis on repairs that added heads, one transcript review; 1 appended `[review]`
  commit, with later repairs folded into it; 0 corrections of drift by the owner. Each repair that
  added a head brought the decision-record axis back, and each pass found real defects.
- the spec on defined ids: 3 dispatches, one of seven axes, a re-review of two axes after a repair
  split a head, the transcript review; 3 appended `[review]` commits; 0 corrections of drift.
- in part, the branch that built `klarch init`: a review before the merge on eight axes, the
  transcript review alone and last, three follow-up reviews of repairs made after it, and a CI
  failure fixed after the pull request was marked ready.

Two more sessions reported the cost of the decision-record re-review of a repair, analysed at the
intake of forty files, in W5 of 2026-11-02-knowledge-architect-development-and-components-klarch-workflow,
in the commit "[intake] The analyses of forty received retrospective files, three outcomes for the
owner":

- the development milestone, third and fourth slices: in the third, the first repair commit
  widened a head's rule, the session ran the transcript review next, and found the missed
  decision-record review only on re-reading the skill; that review, out of order, found three firm
  defects. In the fourth slice it ran in order and found five;
- a slice in thaum, 2026-11-02: a split of a head was read as adding heads, by
  decision “only-a-head-changing-repair-is-reviewed-again”, whose trigger is a heading
  whose slug appears, and sent to the decision-record axis twice more: three passes of that axis
  before the transcript review.

The counts of the 26 workflow files of the intake of 47 files, 2026-11-07 to 2026-11-14, one line
per branch merged, as each file gives them. A file whose version precedes v0.9.0-385, where the
retrospective first asked for the three counts, gives what it reported unasked, and a count it did
not give is marked "not given":

- 2026-11-07-knowledge-architect-intake-forty-files-klarch-workflow: 4 rounds (nine axes; five on the repairs; the decision-record axis alone on the second repairs; the transcript axis alone); repair commits not given; owner corrections not given.
- 2026-11-07-knowledge-architect-transcript-unrecognised-lines-klarch-workflow: 2 rounds (ten axes; the transcript axis alone); 3 repair commits; owner corrections not given.
- 2026-11-08-knowledge-architect-quick-fixes-klarch-workflow: 2 rounds (nine axes in parallel; the transcript axis alone and last); repair commits not given; owner corrections not given.
- 2026-11-10-knowledge-architect-record-search-verdicts-klarch-workflow: ten axes, two goals rounds, two decision-record re-reviews and the transcript review last, 5 or 6 rounds, since the file does not say whether the first goals round ran among the ten axes; repair commits not given; owner corrections not given.
- 2026-11-11-knowledge-architect-goals-first-slice-klarch-workflow: 4 rounds (an early review on four axes; ten axes before the merge; the decision-record axis alone on the repairs; the transcript axis), beside three rounds of the review of the whole goal set inside the work; one repair commit of about 40 heads and entries, with 8 decision-record findings folded into it; owner corrections not given.
- 2026-11-11-knowledge-architect-goals-second-slice-klarch-workflow: fourteen axes, the transcript axis among them, and two decision-record re-reviews of repairs, one of them after the transcript axis; the number of rounds not given; repair commits not given; owner corrections not given.
- 2026-11-11-knowledge-architect-issue-triage-klarch-workflow: 7 rounds (eleven axes at once; the goals axis; four rounds of the decision-record axis on the repairs; the transcript axis last); repair commits not given; owner corrections not given.
- 2026-11-11-knowledge-architect-primer-import-first-line-klarch-workflow: 3 rounds (nine axes; a re-review; the transcript review); repair commits not given; owner corrections not given.
- 2026-11-11-knowledge-architect-searcher-check-reviewer-reports-klarch-workflow: 3 rounds (ten axes; the eight axes a head-changing repair owed; the transcript reviewer alone and last); repair commits not given; owner corrections not given.
- 2026-11-11-thaum-split-oversized-modules-klarch-workflow: 2 rounds (ten axes; the transcript axis last and alone); repair commits not given; owner corrections not given.
- 2026-11-12-knowledge-architect-dispatch-judgement-klarch-workflow: 3 rounds (the spec's review on seven axes; seven axes before the merge; the transcript axis last); repair commits not given; owner corrections not given.
- 2026-11-12-knowledge-architect-finding-repairs-klarch-workflow: 5 rounds (twelve reviewers at once; three single decision-record reviews; the transcript review); 36 commits after the reviewed range, none folded, the file not saying how many repaired a finding; 0 owner corrections.
- 2026-11-12-knowledge-architect-new-crate-placeholder-klarch-workflow: "four rounds", listed as eight axes, two decision-record re-reviews, a transcript review, and a final round of the decision-record and agent-text axes, so 4 or 5 rounds; repair commits not given; owner corrections not given.
- 2026-11-12-knowledge-architect-release-0-10-0-klarch-workflow: 4 rounds (changelog, standing state and self-consistency at once; the transcript reviewer; a reading of 48 commits; a reading for arguments from a future breaking cost); 3 repair commits; 0 owner corrections.
- 2026-11-12-knowledge-architect-retrospective-standing-questions-klarch-workflow: 3 rounds (seven axes; three axes on the repairs that added a head; the transcript review); 2 repair commits, the second round's repairs folded into the first; 0 owner corrections.
- 2026-11-12-knowledge-architect-transcript-reader-gaps-klarch-workflow: 6 rounds (ten axes; four decision-record rounds on the repairs, with 6, 3, 4 and 3 findings; the transcript axis last); repair commits not given; owner corrections not given.
- 2026-11-12-knowledge-architect-value-checks-while-parsing-klarch-workflow: 2 rounds (nine axes; the transcript axis alone); 1 repair commit; owner corrections not given.
- 2026-11-12-thaum-triggers-design-klarch-workflow: 2 rounds (nine axes in parallel; the transcript axis alone), beside four design-conformance readers dispatched at the grounding; repair commits not given; owner corrections not given.
- 2026-11-13-knowledge-architect-plan-directories-slice-1-klarch-workflow: 5 rounds (the work's first review in two dispatches; eleven axes before the merge; the transcript axis; two axes on the commits of the owner's rulings taken after it); 8 repair commits; 0 owner corrections.
- 2026-11-13-knowledge-architect-split-guidelines-plan-directories-klarch-workflow: 2 rounds (nine axes; the transcript axis alone), the goal reviewer's three draft-mode dispatches counted under goal-setting; 2 repair commits; 0 owner corrections.
- 2026-11-13-thaum-long-draw-klarch-workflow: 3 rounds (12 axes; a second decision-record review; the transcript review); 4 repair commits, and 1 history edit of messages; 0 owner corrections.
- 2026-11-13-thaum-pin-move-0-10-klarch-workflow: 3 rounds (ten axes; two axes again on the repairs; the transcript axis last), beside six rounds of the goal review inside the work; 12 repair commits, three message repairs folded; 0 owner corrections of drift, the owner correcting the session five times on its own drafts. The file's summary says twelve axes and its count line ten.
- 2026-11-14-knowledge-architect-component-arguments-slice-klarch-workflow: 4 rounds (nine axes; a second pass of two axes; the transcript axis; the standing-state read of the milestone's deletion); 6 repair commits, beside three fixes of older defects; 0 owner corrections.
- 2026-11-14-knowledge-architect-conformance-before-harvest-slice-klarch-workflow: 4 rounds (three axes on the work; seven axes before the merge; the decision-record review of its repair; the transcript review); 4 repair commits, plus two rewords of earlier messages; 0 owner corrections.
- 2026-11-14-knowledge-architect-planned-splits-slice-klarch-workflow: 5 rounds (four reviewers on the work; nine before the merge; two decision-record reviews of repairs; the transcript review); 5 repair commits, beside two fixes of items met outside the task; 0 owner corrections, the owner ruling three questions.
- 2026-11-14-thaum-casting-process-design-klarch-workflow: 2 rounds (nine axes; the transcript axis alone and last); 3 repair commits, plus one amend of the plan commit's message folded into it and one commit recording the owner's answer to a corrected premise; 0 owner corrections.

The counts of the 11 workflow files of the intake of twenty files, 2026-11-14 to 2026-11-25, one
line per branch merged, 12 lines, as each file gives them:

- 2026-11-14-thaum-announced-store-slice-klarch-workflow: 4 rounds (13 axes; decision record and rules again; decision record and agent-facing text; transcript alone); 17 repair commits, plus 5 earlier messages and 1 earlier tree repaired by history edits; 0 owner corrections. Each decision-record re-review found real defects in the previous repairs (8, then 5).
- 2026-11-15-knowledge-architect-intake-forty-seven-files-klarch-workflow: 4 rounds (ten axes; a decision-record re-review; a second one; the transcript axis), and one verification of every outcome before the analyses left; repair commits: round 1 nine plus four rewords, round 2 folded into two commits with rewords, round 3 folded plus the rulings' commit, the transcript round one; 0 owner corrections.
- 2026-11-15-thaum-cast-permissions-klarch-workflow: 4 rounds (13 axes; two decision-record passes over repairs that split or added heads; the transcript axis alone); 4 repair commits, a commit amended three times counted once, plus two history edits of earlier messages; 0 owner corrections, the owner ruling nine questions.
- 2026-11-16-knowledge-architect-committed-transcripts-klarch-workflow: 4 rounds (the spec's plan reviews; eleven axes before the merge; the decision-record re-review of the head-moving repairs; the transcript review), beside seven goal-reviewer rounds; repair commits 2, 6, 1 and 1 by round, plus one history reword pass in each of the last two rounds; 1 owner correction of drift, the path.
- 2026-11-16-knowledge-architect-doc-gate-and-lints-klarch-workflow: the spec's review, 1 dispatch of eight axes plus one head auditor, 1 repair commit; the review before the merge, 3 rounds (ten axes; the decision-record axis on the repairs; the transcript axis alone), 16, 2 and 2 repair commits, plus 1 commit recording an owner's ruling put during the review; 0 owner corrections.
- 2026-11-16-knowledge-architect-mutation-survivors-klarch-workflow: 4 dispatches (eleven axes, dispatched twice because of a restart; the decision record alone; the transcript alone); 9, 1 and 1 repair commits, plus rewords of 4, 0 and 1 existing messages, round two's amend aside; 0 owner corrections.
- 2026-11-16-knowledge-architect-record-search-workflow-klarch-workflow: the plan review, 8 axes with an auditor; 4 development-checkpoint dispatches; 6 dispatches of auditor checks of created heads; the review before the merge, 10 axes; a decision-record re-review; the transcript review last; repair commits one per plan-review round, one per checkpoint and one for the harvest's folded checks, then, after the review before the merge, four commits, a reversal, a re-review repair and a transcript-review repair, plus four history rewords; 0 owner corrections.
- 2026-11-22-knowledge-architect-owner-rulings-and-title-rules-klarch-workflow, first branch: 6 rounds (plan reviews, the touched-heads drafter, its verifier, the review before the merge, its decision-record re-review, the last transcript review); 6 repair commits; 0 owner corrections.
- 2026-11-22-knowledge-architect-owner-rulings-and-title-rules-klarch-workflow, second branch: 7 rounds (plan reviews, the implementer's auditors counted once, the review before the merge, the decision-record re-review of its repairs, the auditors of the repairs counted once, a second decision-record re-review, the last transcript review); 8 repair commits; 0 owner corrections.
- 2026-11-25-knowledge-architect-intake-items-divided-klarch-workflow: 2 rounds (six axes; the transcript axis alone); 1 repair commit, plus three rewords; 0 owner corrections.
- 2026-11-25-knowledge-architect-tmp-cleanup-klarch-workflow: 5 rounds (nine axes; decision recording and routing; decision recording; transcript; fidelity); 12 repair commits; 0 owner corrections of drift, the owner correcting the session's reading of the owner's own words three times.
- 2026-11-25-knowledge-architect-windows-and-macos-gates-klarch-workflow: 5 rounds (the spec's seven axes; the adversarial axis, three reviewers; the review before the merge, ten; the second on the repairs, two; the transcript axis); 12 repair commits, one of them a note met outside the task; 0 owner corrections of drift, the owner correcting five things of the session's own.

The decision-record rounds of fifteen pull requests of this repository, counted for the milestone
on review rounds and re-taken at the harvest of its first slice by reading each pull request's
commits on the main branch: the first review before the merge that ran the decision-record axis
counts 1, and each later commit whose subject names a re-review of the record or its repair adds 1;
in brackets, the count that adds a round recorded inside another commit's body or a checkpoint or
plan-document review that ran the axis. The milestone's averages, 2.0 and 3.4, match neither count
whole. Repair commits and the owner's corrections were not counted.

- #61, 2026-11-11: 2 rounds.
- #64, 2026-11-12: 1 [2, a review of the plan document].
- #66, 2026-11-12: 1 [2, a round recorded in the repair commit's body].
- #71, 2026-11-14: 3.
- #72, 2026-11-14: 2.
- #103, 2026-12-05: 2 [3, a round recorded in a commit's body].
- #104, 2026-12-05: 2.
- #106, 2026-12-05: 4.
- #108, 2026-12-05: 5, or 6 by the branch's own numbering, which skips a round no commit records.
- #111, 2026-12-05: 2.
- #113, 2026-12-06: 1 [2, a review of the plan document].
- #114, 2026-12-06: 6.
- #115, 2026-12-06: 3.
- #117, 2026-12-06: 3 [5, the checkpoint review of the slice's work in two rounds]; 4 [6] by the
  branch's own numbering.
- #118, 2026-12-06: 2.

Averages: before 2026-11-15, 1.8 [2.2]; 2026-12-05 and 2026-12-06, 3.0 [3.4].

The counts of 46 of the 47 workflow files of the intake of seventy-nine files, the one left giving none, 2026-11-26 to 2026-12-07, one line per branch merged, 57 lines, as each file gives them. Eight of these branches are also among the fifteen pull requests above, counted there by decision-record rounds alone: thread-decisions-at-closure (#103), the cut grounds of a Component (#104), local-instruction-file (#106), permanent-worktree-slots (#108), goal-case-answer-by-layer (#111), the two branches of consumer-interface-and-thread-slug (#113 and #115) and history-slice-1 (#114).

- 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow: 5 rounds (twelve axes; three decision-record re-reviews, each owed by a repair that split or created a head; the transcript axis alone); about 17 repair commits, plus eight messages reworded across two history edits and three amends; 0 owner corrections. Each re-review found real defects in the previous round's repairs.
- 2026-11-26-knowledge-architect-intake-twenty-files-klarch-workflow: 2 rounds (eight axes; the transcript axis alone); 13 repair commits, 11 for the first round and 2 for the second, the reword counted once; 0 owner corrections.
- 2026-11-26-knowledge-architect-per-crate-changelogs-klarch-workflow: 2 rounds (seven axes; the transcript axis); 3 repair commits, one of them repairing the session's own wrong outcome; 0 owner corrections.
- 2026-11-26-thaum-casting-announced-costs-slice-klarch-workflow: 4 rounds (the review of the work, four reviewers; ten axes before the merge; a decision-record re-review of repairs that split heads; the transcript review alone); about 29 repair commits, counted from the repairers' reports, plus 12 messages reworded by two history edits; 0 owner corrections.
- 2026-11-26-thaum-casting-modes-slice-klarch-workflow: "five dispatches", listed as the checkpoint review, ten axes before the merge, the re-review of repairs that split heads and the transcript review, beside two goal-review rounds on a draft then dropped; about 9 repair commits, plus three history edits of messages; 0 owner corrections.
- 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow: 4 rounds (eleven axes; a decision-record re-review of the repairs; a second one of that round's repair; the transcript axis alone); 9 repair commits, one folded fixup counted once; 0 owner corrections.
- 2026-11-27-knowledge-architect-changelog-checks-slice-klarch-workflow: 3 rounds (13 reviewers; the decision-record re-review and the replacement of a lost adversarial reviewer; the transcript axis); 13 repair commits; 0 owner corrections, the owner ruling six defaults.
- 2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow: 7 dispatches (two batches of every axis; the transcript axis; two adversarial batches on later repair commits, at the owner's request; two decision-record re-reviews); 10 repair commits; 0 owner corrections. The file's summary says five review rounds and its count line seven dispatches.
- 2026-11-27-thaum-cost-parts-klarch-workflow: 4 rounds (14 reviewers; a decision-record re-review of repairs that added and split heads; a second one of the next repairs and the deletion; the transcript review alone); 21 repair commits, 18, 1, 1 and 1 by round, plus four items carried in the deletion commit and three message-only history edits; 0 owner corrections, three owner interventions changing what was done. Each decision-record round found critical defects (two, then one).
- 2026-11-29-knowledge-architect-per-crate-changelogs-conversion-klarch-workflow: 4 rounds (eleven axes; three axes on the repairs; one axis on one repair; the transcript axis alone); about 15 repair commits; 0 owner corrections.
- 2026-11-30-knowledge-architect-retrospective-slips-klarch-workflow: 4 rounds (two plan reviews; the review before the merge; the transcript review last); 10 repair commits, a history edit of two messages counted as one; 1 owner correction, a question sent to the owner that the planning skill gives the session.
- 2026-11-30-knowledge-architect-transcript-redact-klarch-workflow: 5 rounds (the spec on six axes; eleven axes before the merge; two decision-record re-reviews; the transcript review); 22 repair commits, plus one repairing a failure CI met on Windows; 0 owner corrections.
- 2026-12-01-knowledge-architect-release-0-11-0-klarch-workflow: 3 rounds; 7 repair commits, one fold counted once; 0 owner corrections.
- 2026-12-01-knowledge-architect-version-lockstep-kept-klarch-workflow: 2 rounds (seven axes; the transcript axis alone); 2 repair commits, plus one reword of an earlier message and one amend recording the owner's rulings; 0 owner corrections.
- 2026-12-01-knowledge-architect-what-becomes-an-ask-klarch-workflow: 4 rounds; 4 repair commits, plus three message rewords, the two goal commits being rulings; 0 owner corrections of drift, the owner correcting one piece of work that departed from an instruction.
- 2026-12-01-thaum-invariant-checks-klarch-workflow, the plan branch: 3 rounds (seven axes; the transcript axis; the routing axis on the repairs); 3 repair commits; 0 owner corrections.
- 2026-12-01-thaum-invariant-checks-klarch-workflow, the slice branch: 5 rounds (seven code axes at the checkpoint; eight axes before the merge; two decision-record reviews of repairs that added or split heads; the transcript axis); about 19 repair commits; 0 owner corrections. Each decision-record round found real defects in heads the previous repair wrote.
- 2026-12-01-ventus-pin-move-0-11-klarch-workflow: 2 rounds (six axes; the transcript axis alone); 2 repair commits, one of them for an older defect a reviewer met, plus an amend of the pin commit's message; 0 owner corrections.
- 2026-12-01-ventus-protocol-slice-1-klarch-workflow: 5 rounds (the review of the work; the review before the merge; two decision-record passes on repairs; the transcript review); 9 repair commits; 0 owner corrections.
- 2026-12-01-ventus-protocol-slice-2-klarch-workflow: 4 rounds (the code review on six axes; ten axes before the merge; a second decision-record round; the transcript axis); 7 repair commits; 0 owner corrections.
- 2026-12-01-ventus-setup-to-protocol-design-klarch-workflow, the setup branch: 1 round; 1 repair commit; 0 owner corrections.
- 2026-12-01-ventus-setup-to-protocol-design-klarch-workflow, the roadmap branch: 2 rounds (the axes; the transcript reviewer alone); 2 repair commits; 1 owner correction, of a scope the session had widened past the owner's word.
- 2026-12-01-ventus-setup-to-protocol-design-klarch-workflow, the protocol milestone's branch: 5 rounds (seven axes; seven axes again after the changes that followed convergence; goals and decision record; the same two again; the transcript reviewer alone), beside three draft-mode rounds of the goal reviewer; 7 repair commits; 0 owner corrections.
- 2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow, the dev-profile branch: 4 rounds (seven axes; two decision passes; the transcript axis); 5 repair folds or rewords plus 1 appended commit; 0 owner corrections.
- 2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow, the CI branch: the plan review on seven axes, the review before the merge on eleven, two decision passes, the transcript axis and a goal review, the number of rounds not given as a figure; about 9 repair commits or history edits; 0 owner corrections.
- 2026-12-02-knowledge-architect-dev-profile-and-ci-klarch-workflow, the platforms fix: 4 rounds (eight axes; two decision passes; the transcript axis); 4 folds or rewords plus 2 appended issue commits; 0 owner corrections.
- 2026-12-02-thaum-invariant-checks-slice-2-klarch-workflow: 4 rounds (the checkpoint, four reviewers; eleven axes before the merge; the decision-record re-review; the transcript review); 11 repair commits, a history edit of four messages counted inside its repair; 0 owner corrections.
- 2026-12-02-thaum-pin-move-0-11-0-klarch-workflow: 2 rounds (nine axes; the transcript axis); 1 repair commit, plus two history edits of messages; 0 owner corrections.
- 2026-12-04-knowledge-architect-scoped-record-search-klarch-workflow, the spec branch: 2 rounds (seven axes; the transcript axis alone); about 6 repair commits; 0 owner corrections.
- 2026-12-04-knowledge-architect-scoped-record-search-klarch-workflow, the work branch: "5 dispatches before the transcript axis", listed as four (checkpoints after steps 1, 2 and 3 on eight, six and seven axes; nine axes before the merge), then the transcript axis alone; about 22 repair commits; 0 owner corrections.
- 2026-12-04-ventus-backend-protocol-slice-3-klarch-workflow: 4 rounds (an adversarial review at the code checkpoint; nine axes before the merge; a decision-record re-review; the transcript axis alone); 4 repair commits, one per round, and one history edit of a message counted as one; 0 owner corrections.
- 2026-12-04-ventus-backend-protocol-slice-4-klarch-workflow: 4 rounds (13 axes; four axes on the repairs; one axis on the second repairs; the transcript axis alone); 19 repair commits; 0 owner corrections.
- 2026-12-04-ventus-shared-service-rescope-klarch-workflow: 3 rounds (a plan review on four axes; nine axes before the merge; the transcript review last), beside eight goal-reviewer runs in draft mode; 3 repair commits, plus three history edits of messages; 1 owner correction, a goal default written in place of the owner's answer.
- 2026-12-05-knowledge-architect-component-cut-grounds-klarch-workflow: 3 rounds (seven axes; two axes; the transcript axis); 2 repair commits, plus a third that opens an issue the last round met and carries that round's record, and three history edits of messages; 0 owner corrections.
- 2026-12-05-knowledge-architect-goal-case-answer-by-layer-klarch-workflow: 3 rounds (six axes; two axes on the repairs; the transcript axis alone); 2 repair commits, plus three history edits of messages; 0 owner corrections.
- 2026-12-05-knowledge-architect-history-milestone-plan-klarch-workflow: 4 rounds (three plan review rounds; the transcript review); 4 appended repair commits, one per round, and 1 folded into the milestone commit, beside three record repairs and two fixes of older defects in commits of their own after round 1, one of the record repairs dropped as empty at the rebase; 0 owner corrections.
- 2026-12-05-knowledge-architect-known-item-no-finding-klarch-workflow: 3 rounds (six axes; a decision-record re-review of a repair that added a head member; the transcript axis alone); 2 repair commits; 0 owner corrections.
- 2026-12-05-knowledge-architect-local-instruction-file-klarch-workflow: 5 rounds (nine axes; three decision-record re-reviews; the transcript review); 7 repair commits, a folded fixup counted with its commit; 1 owner correction, an anchored reference to an ignored file that a design head of the model already made resolve.
- 2026-12-05-knowledge-architect-one-bounded-path-klarch-workflow: 4 rounds (a plan review on six axes; a design-conformance re-read; nine axes before the merge; the transcript axis alone), the file giving them by phase with no total; 4 repair commits of the review before the merge, three for the nine axes and one for the transcript axis, the plan reviews' repairs not given; 0 owner corrections.
- 2026-12-05-knowledge-architect-permanent-worktree-slots-klarch-workflow: 6 rounds (13 axes; the decision record with fidelity of relocation; three decision-record re-reviews; the transcript reviewer alone), the merged record counting seven since it counts a record search among them; 27 repair commits, none folded; 0 owner corrections, the owner correcting one fact.
- 2026-12-05-knowledge-architect-six-issue-fixes-klarch-workflow: 4 rounds (nine reviewers; two decision-record re-reviews; the transcript reviewer); 7 repair commits, plus message rewords; 0 owner corrections.
- 2026-12-05-knowledge-architect-split-reach-rule-klarch-workflow: 3 rounds (seven axes; a re-review on two axes; the transcript axis); 4 repair commits, one of them a fix of an older comment and one a folded reword counted as one; 0 owner corrections.
- 2026-12-05-knowledge-architect-thread-decisions-at-closure-klarch-workflow: 4 rounds (seven axes; the decision-record axis twice again; the transcript axis alone); 2 repair commits, besides message rewords; 0 owner corrections.
- 2026-12-05-knowledge-architect-worktree-pool-spec-klarch-workflow: 2 rounds (eight axes; the transcript axis alone); 3 repair commits, one per round plus one applying the owner's answers, with one reword by history edit; 0 owner corrections.
- 2026-12-05-ventus-backend-protocol-slice-5-klarch-workflow: 4 rounds (11 axes; 7 axes; a decision-record re-review; the transcript review alone); 6 repair commits, the folded rewords counted inside them; 0 owner corrections.
- 2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow, the milestone document's branch: 3 rounds (seven axes with the design-record auditor; seven axes before the merge; the transcript axis alone), plus 2 independent verifications of repair accounts; 7 appended repair commits, plus 3 rewords of earlier messages; 0 owner corrections.
- 2026-12-06-knowledge-architect-consumer-interface-and-thread-slug-klarch-workflow, the branch that removed a head: 4 rounds (eight axes; the decision-record axis with a verifier of the repairer's claims; the decision-record axis again; the transcript axis alone); 5 appended repair commits, plus 3 rewords of earlier messages; 0 owner corrections. Each decision-record pass found real defects (4, then 2).
- 2026-12-06-knowledge-architect-four-small-issues-klarch-workflow: 6 rounds (every axis; routing and decision record on its repairs; three decision-record re-reviews, each of the previous repair; the transcript axis); 12 repair commits; 0 owner corrections.
- 2026-12-06-knowledge-architect-history-slice-1-klarch-workflow: 11 rounds (three development checkpoints; eleven axes before the merge; an adversarial check of the first repair pass; five decision-record re-reviews; the transcript review), the design audit's agents not counted; 34 repair commits, plus seven messages repaired by history reword and one folded fixup; 0 owner corrections of drift from a design head, 1 of the installed procedure, a review planned before the harvest.
- 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow: 3 rounds (eight axes; a decision-record re-review; the transcript axis); 3 repair commits, plus two rewords of earlier messages; 0 owner corrections.
- 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow, the milestone's plan branch: 5 rounds (plan reviews; two re-reads; the review before the merge; the transcript review); 5 repair commits; 0 owner corrections.
- 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow, slice 1: 3 rounds (the review before the merge; a re-review of its repairs; the transcript review); 3 repair commits; 0 owner corrections.
- 2026-12-06-knowledge-architect-review-rounds-milestone-klarch-workflow, slice 2: 2 rounds (eight axes; the transcript review); 2 repair commits, plus two rewords; 0 owner corrections.
- 2026-12-06-knowledge-architect-scout-units-klarch-workflow: 2 rounds (seven axes; the transcript axis alone); 1 repair commit, amended twice, counted once; 0 owner corrections.
- 2026-12-07-knowledge-architect-feature-worktree-entry-by-cd-klarch-workflow, the spec and implementation of feature worktrees: about 5 rounds (the plan review; the review before the merge; a re-review; a decision-record re-review; the transcript review), read from commit subjects; 5 repair commits; 0 owner corrections.
- 2026-12-07-knowledge-architect-feature-worktree-entry-by-cd-klarch-workflow, the fix of the test on every system: 2 rounds; 2 repair commits; 0 owner corrections.
- 2026-12-07-knowledge-architect-feature-worktree-entry-by-cd-klarch-workflow, the move by `cd`: 2 rounds (nine axes; the transcript review); 3 repair commits; 0 owner corrections.
