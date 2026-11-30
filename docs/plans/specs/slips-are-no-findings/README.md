# A slip caught before the merge is no finding of a retrospective, and its standing question on the primer leaves

## Status and audience

This spec plans the work of one branch, named after it, which changes the installed
retrospective skill, the agent-skills design home, three issue entries and one `rejected` entry of
agent-skills, and the agent-skills changelog. It leaves when its work lands, in a commit of its own
after the review before the merge. Where it and a design home disagree on a point that "What is
already decided" does not list as reversed or rewritten, the design home wins. Every name it uses
is defined in it or exists in the tree. Where the owner's word is awaited,
`skill@knowledge-architect-planning@working-a-slice` says what waits.

It is written for a session that did not see the discussion. The discussion is one session, which
begins at the owner's message "I want to discuss something about the retrospective skill.". Its
rounds, each named by the opening words of the owner's message:

1. "I want to discuss something about the retrospective skill."
2. "primer-question-removed agreed, and I agree it is not enough by itself."
3. "claim-check-measure: I agree on dropping the after-count."
4. "For slip-is-no-finding, S2 is more in line with what I expected."
5. "agreed on the table and the plan, proceed with that.", the owner's word on the last
   checkpoint table, where the discussion ends.

A task notification between rounds 3 and 4, the return of the record search, is no message of the
owner and no round. The session's checkpoint table in its reply to round 4 names round 5 for the
owner's pick of S2 and rounds 1 and 5 for #primer-question-removed; the pick and the head split
were given in round 4, and the agreement to remove the question in round 2, as the items of this
spec cite them.

The threads and the arguments are in [deliberation](deliberation.md); the record search's
generated lines in [the discussion's search](search/discussion-1.txt); the transcript in
[the transcript](transcripts/1.txt).

## How the work is done

Per `skill@knowledge-architect-planning@working-a-slice`, "The work of a spec". Every edit of
installed text follows `path@agent-skills@CLAUDE.md`, "Editing an installed skill or agent", read
whole before the first edit. No step changes Rust source.

## Names

- **the retrospective skill**: `path@agent-skills@content/skills/retrospective/SKILL.md`, the
  source of `skill@knowledge-architect-retrospective`.
- **the primer question**: the standing question of the retrospective skill, lines 96-97: "Did this
  session, or one of its subagents, act as if a rule of the primer were absent? For each: the rule,
  who acted, and what they did."
- **the read-back**: the retrospective skill's sentence at line 57, "Then read back over the
  session: the instructions that were followed, where they were followed with difficulty, where
  they were not followed, and what the owner corrected.", followed by the defect kinds of
  `path@agent-skills@fragments/retrospective-defect-kinds.md`, whose kind **wrong** reads "when
  following it produced a defect or a correction".
- **the transcript-reviewer paragraph**: the retrospective skill's paragraph from line 150, "A
  ruling of the owner recorded a little relaxed, or firmer than its hedges, …", which says such a
  ruling caught by the transcript reviewer before the merge is no finding, a goal that rules out
  what the owner has not ruled out knowingly is one, and "A misstated ruling that changed what was
  built, or reached the main branch, is one."
- **the backticks question**: the standing question of lines 99-104, which says "One written bare
  is also a finding on the project, in the project's file."
- **the mechanical-task question**: the standing question of lines 105-108, which says "Each is also
  a finding on the checker, in the workflow's file."
- **slip**: a failure to follow an instruction that exists and is clear, which the review of the
  session's own work, or a check run on it, reported before the merge. The word is that of
  `design@agent-skills@slip-is-no-firing`, which says it of a tripwire's clause.
- **the slip rule**: the paragraph #slip-is-no-finding adds to the retrospective skill, "Decided
  design" below.
- **the yielding clause**: the slip rule's last clause, "and so is a case this section or a
  standing question names as one".
- **the claim-check issue**:
  `issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`.
- **the chained-command issue**: `issue@agent-skills@a-command-chained-after-a-failing-check-recurs`.
- **the attribution-slips issue**:
  `issue@agent-skills@attribution-slips-are-not-counted-against-the-regime-of-committed-transcripts`.
- **the touched-head issue**:
  `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`.
- **an after-count**: a closing condition or a trigger that counts lapses, or slips, reported in
  the retrospective files of a later batch or release, to compare with an earlier count.
- **the watch head**: `design@agent-skills@premortem-as-watch-points`, in
  `path@agent-skills@docs/design/retrospective.md`, from line 35.

## What the work is

What exists today, each read at main `38c93f34`:

- The retrospective skill, section "What it examines", asks the primer question among its standing
  questions. Its answers are the main source of the lapses the intake reads. The session counted
  them in round 1, over the workflow files of the owner's archived and pending retrospectives: 46
  files answer it, 46 report at least one lapse, 44 name a catch by a review, the session or the
  checker, and none reports the primer missing from a context
  (`argument@slips-are-no-findings@arg-2`). The files are outside the tree; the count is the
  session's measurement in the discussion.
- The watch head states, among the decisions the standing questions watch, "the primer's delivery
  by an import line in `design@check@primer-import-line`", and has a paragraph on the primer
  question: it "asks about behaviour, on the owner's direction that it ask a session directly what
  it observed of the behaviour, with no edit of the subagent briefs", and four received
  retrospectives answered that it could not be observed for subagents. The head bundles one
  decision per standing question, and the lint clause, each older than this branch; `cargo klarch
  show design@agent-skills@premortem-as-watch-points` lists 13 citing sites.
- The read-back and the kind **wrong** let a session report a lapse as a finding with an id, beside
  the standing answers.
- The transcript-reviewer paragraph, the backticks question and the mechanical-task question each
  name a case that is a finding, though a review or a check of the session's own work may have
  caught it.
- The claim-check issue and the chained-command issue each end their "What would close it" with an
  after-count: "Then the retrospectives of a release show whether the count falls." and "Then the
  retrospectives that follow show whether the count falls.". Their evidence was counted from the
  answers to the primer question.
- The attribution-slips issue, kind `deferred`, counts at its trigger the slips "each caught before
  the merge" against the attribution rules in the workflow files of the next release's
  retrospectives, against a baseline of at least 24 slips in 13 of 23 files.
  `rejected@agent-skills@owner-words-verbatim-in-plan-items` keeps its doubt on that count: "this is
  the candidate if the count rises".

Outside the work:

- the other standing questions: the owner did not take up the session's question of round 1 on
  whether they also mostly return slips (`argument@slips-are-no-findings@arg-7`); the slip rule
  applies to their answers where they report a slip;
- the delivery decisions the claim-check issue and the chained-command issue wait for: their
  discussion, under `skill@knowledge-architect-design`, stays open;
- a change to the rule on touched heads: the touched-head issue stays open, its discussion not held
  here, on the owner's word of round 4.

## What is already decided

Rests on, not argued again: `goal@the-workflow-improves-through-real-use`,
`goal@only-needed-instructions`, `goal@agents-work-without-drift`,
`design@agent-skills@slip-is-no-firing` (the model of the slip rule),
`design@agent-skills@ruling-read-by-its-direction` and
`design@agent-skills@misstated-ruling-rated-by-what-it-changes` (respected by the yielding clause),
`design@check@primer-import-line` (unchanged; no question watches it any longer),
`rejected@agent-skills@head-rules-in-decision-recording` (it records the doubt that another
provider may not load the primer), `design@agent-skills@existing-heads-on-touch`,
`design@agent-skills@one-decision-per-head`, `design@agent-skills@pre-harvest-conformance`,
`design@agent-skills@shipped-text-line-comments`, `design@agent-skills@shared-text-fragment`,
`design@knowledge-architect@changelog-entries`, `design@knowledge-architect@versioning-policy`,
`design@knowledge-architect@entry-owning-component`.

Reversed or rewritten by the steps, with every text the change repairs and the step that judges or
updates it. The texts are those `cargo klarch show` lists for each entry, and those a grep returns
of "rule of the primer were absent", "primer question", "count falls" and
"attribution-slips-are-not" over the docs directory of every crate, docs/ at the root and the
source of the installed text, run at `38c93f34`:

| entry | texts it repairs | step |
| --- | --- | --- |
| the watch head: split, one decision per head, a relocation that adds and removes no decision | the 13 citing sites `cargo klarch show` lists, each re-pointed to the head that carries what it cites: the retrospective skill's `%%` comments at lines 109, 119 and 130; `path@agent-skills@docs/design/components.md` line 53, `path@agent-skills@docs/design/development.md` line 45, `path@agent-skills@docs/design/dispatching.md` lines 80 and 163, `path@agent-skills@docs/design/retrospective.md` lines 157 and 234; the issues `issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts` line 46, `issue@agent-skills@a-tripwire-on-agent-behaviour-fires-where-this-project-cannot-see` line 34, `issue@agent-skills@audit-axes-beyond-the-design-record` line 93 and `issue@agent-skills@patching-an-installed-skill` line 65. None of them names the primer question; each was read at `38c93f34` | 1 |
| the same: the decision to ask the primer question leaves, with its member ("the primer's delivery by an import line in `design@check@primer-import-line`") and its paragraph on the subagent issue | the head the split of step 1 produced for it; the primer question, lines 96-97 of the retrospective skill; the grep's other hits, retrospective.md lines 38 and 85, are the watch head itself | 2 |
| the claim-check issue: its after-count dropped | its "What would close it", last sentence. Its six citing sites cite it for its mechanism, not its count, and need no change: the development skill's `%%` comment at line 46, `path@agent-skills@docs/design/project-configuration.md` line 427, the chained-command issue lines 91 and 95, `issue@agent-skills@a-deferred-trigger-brings-unrelated-work-into-a-design-at-a-bad-moment` line 48, `register@agent-skills@rejected` line 198 | 3 |
| the chained-command issue: its after-count dropped | its "What would close it", last sentence. Its one citing site, the claim-check issue line 122, cites it for its mechanism | 3 |
| the attribution-slips issue: closed | the entry deleted; its one citing site, `rejected@agent-skills@owner-words-verbatim-in-plan-items`, rewritten in the same step; the generated index of the issue register | 3 |
| `rejected@agent-skills@owner-words-verbatim-in-plan-items`: the condition its doubt is reopened on | its last sentence, which cites the attribution-slips issue and "this is the candidate if the count rises". Its three citing sites, `path@agent-skills@docs/design/owner-and-intent.md` line 306 and `path@agent-skills@docs/design/plan-documents.md` lines 334 and 553, cite it as the rival that lost, and need no change | 3 |

Touched by the harvest without reversing or rewriting their decisions, from the same search: of
the heads that cite each entry above, and those the grep returns in the design home of every
Component, the harvest changes the text of none but the watch head, which step 1 brings to the
rules on heads, on the owner's word of round 4. The heads that step 1 creates out of it are each
judged alone by `agent@knowledge-architect-design-record-auditor` briefed to check, before the
step's commit, as `skill@knowledge-architect-planning@cutting-steps-and-slices` says.

Entries of the record search whose outcome changed something, as the session's reply to the
search, between rounds 3 and 4, states them:

- `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`,
  `trigger-met`: removing the primer question's member touches the watch head, which bundles
  decisions older than the branch. Step 1 splits it, and the issue stays open with this branch
  added as an instance, on the owner's word of round 4 (#primer-question-removed).
- `design@agent-skills@premortem-as-watch-points`, `conflicts`: rewritten, as the table above says
  (#primer-question-removed).
- `design@agent-skills@ruling-read-by-its-direction` and
  `design@agent-skills@misstated-ruling-rated-by-what-it-changes`, `conflicts`: the slip rule as
  drafted would refuse the findings the transcript-reviewer paragraph keeps, a goal worded stricter
  than the ruling and a misstated ruling that changed what was built; the yielding clause keeps them
  (#slip-is-no-finding).
- `issue@agent-skills@pointers-written-bare-to-clear-a-finding-reach-no-check`, `touches`: the
  backticks question says a pointer written bare is also a finding on the project, which the
  drafted rule would contradict for a pointer caught before the merge; the yielding clause keeps it,
  and the mechanical-task question's "Each is also a finding on the checker" with it
  (#slip-is-no-finding).
- `issue@agent-skills@attribution-slips-are-not-counted-against-the-regime-of-committed-transcripts`,
  `worsens`, and `rejected@agent-skills@owner-words-verbatim-in-plan-items`, `constrains` with a
  question for the owner: the issue is a live case of an after-count, which defeats the owner's
  premise of round 3, and the slip rule stops the slips it counts from being reported. The issue
  closes and the rejected entry's doubt gets a new condition (#claim-check-measure).
- `issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
  and `issue@agent-skills@a-command-chained-after-a-failing-check-recurs`, `touches`: their
  after-counts are dropped (#claim-check-measure).
- `issue@agent-skills@the-repairs-the-re-review-rule-exempts-held-every-record-defect-of-one-review`,
  `worsens`: answered with no change. The defect it waits for comes from following a rule, the kind
  **wrong**, not from failing to follow one, so it is no slip.
- The changelog heads, `design@knowledge-architect@changelog-entries`,
  `design@knowledge-architect@versioning-policy` and
  `design@knowledge-architect@entry-owning-component`, `constrains`: one entry in the agent-skills
  crate's `Next release`, category Workflow, class patch; the issue rewrites need none (step 4).
- A searcher wrote that `design@agent-skills@record-searched-before-the-work` holds a before and
  after comparison of thaum's reviews, against the owner's premise of round 3; the session read the
  head, found none, and dropped the claim as unsupported.

The other verdicts: [the discussion's search](search/discussion-1.txt).

## Criteria

### What real use shows unclear, missing or wrong still reaches this repository `##real-use-findings-reach-upstream`

Binding, from `goal@the-workflow-improves-through-real-use`. Met by #slip-is-no-finding: every
finding of those kinds stays one, and so does a slip that reached the main branch. The reading of
the goal this takes is in the item of #slip-is-no-finding in "Decided design".

### No standing question that no decision needs `##no-unneeded-standing-question`

Binding, from `goal@only-needed-instructions`. Met by #primer-question-removed, with a net count
of 0 instructions: the slip rule added, the primer question removed.

### The volume each intake reads goes down `##intake-volume-falls`

Weighed, the owner's aim of round 1. Met by #slip-is-no-finding in its shape S2, subject to the
first cause of the premortem.

### The claim-check issue and the chained-command issue keep a closing condition they can reach `##issues-keep-a-reachable-closure`

Binding, from the two open issues, whose after-counts the removal of the primer question and the
slip rule take away. Met by #claim-check-measure.

### A text that names a case as a finding keeps it one `##named-findings-stay-findings`

Binding, from `design@agent-skills@ruling-read-by-its-direction`,
`design@agent-skills@misstated-ruling-rated-by-what-it-changes`, the backticks question and the
mechanical-task question. Met by the yielding clause of #slip-is-no-finding.

## New names, in one place

No name in code. The text names:

```
the slip rule                 crates/agent-skills/content/skills/retrospective/SKILL.md, section "What it examines", step 2
the heads of the watch head's split, slugs chosen at step 1
                              crates/agent-skills/docs/design/retrospective.md, step 1
```

The heads the split creates take their slugs at step 1, by
`skill@knowledge-architect-decision-recording@head-shape`; this spec names none of them by slug.

## Decided design

### #primer-question-removed

The primer question is deleted from the retrospective skill. In the watch head, as step 1 leaves it
split, the decision to ask it leaves: its member, "the primer's delivery by an import line in
`design@check@primer-import-line`", and its paragraph on the subagent issue, from "The primer
question asks about behaviour" to the reading of the closed issue.

The watch head is split in a step of its own before the harvest, one decision per head, under
`design@agent-skills@existing-heads-on-touch`, every citing site re-pointed; the split relocates,
and adds and removes no decision. This branch is added as an instance to the touched-head issue,
which stays open.

Argument: the decision the question watched no longer needs watching. Since the question was
reworded, every answer cites rules of the primer, which shows the primer was delivered, and none
reports a primer missing from a context; a session without the primer would fail where the owner
sees it, with no references and no registers (`argument@slips-are-no-findings@arg-2`,
`argument@slips-are-no-findings@arg-4`). Its answers return lapses: 44 of the 46 files name a
catch by a review, the session or the checker.

Nearest rival: keeping the question. Defeated by the count of its answers: 46 of 46 report a lapse,
none a missing primer. The other rival, the question rewritten back to "Was the primer present?",
is defeated by the issue closed earlier, which found that form could not be answered for
subagents, as the watch head records.

The rival for the split, opening the touched-head issue's discussion first, would widen this
work's scope: the owner took the split, the session's default, in round 4.

### #slip-is-no-finding

The retrospective skill's section "What it examines", after the paragraph that includes the
defect-kinds fragment and outside that fragment, gains this paragraph, the text the session showed
in its reply to round 4:

> **A slip is no finding.** A slip is a failure to follow an instruction that exists and is clear,
> which the review of the session's own work, or a check run on it, reported before the merge. A
> slip that reached the main branch is a finding, and so is a case this section or a standing
> question names as one.

Conditions:

- no cause exception: a slip caught before the merge is no finding, whatever cause in the text the
  session names (shape S2);
- the yielding clause: the cases the transcript-reviewer paragraph, the backticks question and the
  mechanical-task question name as findings stay findings;
- the transcript-reviewer paragraph stays as it is, not absorbed into the slip rule;
- a `%%` comment above the rule records its model, `design@agent-skills@slip-is-no-firing`, and its
  cost: a delivery defect of a new instruction, an instruction read at one moment and needed at
  another, whose slips are caught before the merge, no longer reaches this repository through a
  retrospective file;
- the rule is in the retrospective skill, not in
  `path@agent-skills@fragments/retrospective-defect-kinds.md`, which the intake also hosts.

The net count of instructions with #primer-question-removed: one added, one removed.

Argument: watching lapses reports only those a review caught, a biased sample of little use, at a
volume each intake pays for (`argument@slips-are-no-findings@arg-1`). The intake already rules a
lapse "no change", and the one lapse that justifies a change of text is a recurrence at one point
of delivery (`argument@slips-are-no-findings@arg-6`); the two known cases, the claim-check issue and
the chained-command issue, already hold their evidence. Removing the primer question alone would let
the lapses move into the read-back's findings (`argument@slips-are-no-findings@arg-5`), which the
owner agreed in round 2.

Reading of the goal: `goal@the-workflow-improves-through-real-use` asks that what real use shows
"unclear, missing or wrong" reach this repository; the work reads a slip of a clear instruction,
caught before the merge, as none of these three, against the rival reading that every lapse real
use shows must reach it. On that reading S1 and S2 differ on no goal and no recorded decision
(`argument@slips-are-no-findings@arg-14`).

Nearest rival: S1, the shape the session drafted in round 1, which kept a caught slip as a finding
where the session names its cause in the text, "an instruction read at one moment and needed at
another". Defeated by the fact that the cause exception admits nearly every lapse of a rule of the
primer, since the primer is always read at the start; the largest family, the claim check, is
reported in 21 of the 23 workflow files of one intake (`argument@slips-are-no-findings@arg-14`).
S2 over S1: the owner ranked the volume each intake reads above the evidence a caught slip brings
of an instruction delivered at the wrong moment, which no goal ranks, and argued in round 4 that
there is little point, in the owner's opinion, in watching slips caught before the merge
(`argument@slips-are-no-findings@arg-17`).

### #claim-check-measure

Three after-counts are dropped:

- the claim-check issue's "What would close it" ends with the delivery decision: the discussion
  picks a delivery at the commit, or rules that none is worth its cost, with no later count;
- the chained-command issue's the same: the discussion picks a delivery at the commit and at the
  push, or rules that none is worth its cost, with no later count;
- the attribution-slips issue closes, since its count can no longer be taken;
- `rejected@agent-skills@owner-words-verbatim-in-plan-items` keeps its doubt, and is reopened on a
  misstated ruling that reaches the main branch or changes what was built, the cases the
  transcript-reviewer paragraph still reports and the issue's baseline counts as its major slips.

After the closure, the evidence of a failed delivery arrives as the slip rule admits it: a slip
that reached the main branch.

Argument: the after-counts counted lapses in the answers to the primer question, and the slip rule
stops a caught lapse from being reported at all, so none of them can be taken
(`argument@slips-are-no-findings@arg-9`). The owner argued in round 3 that such counts are too hard
to put in place and that, in the owner's opinion, the volume of consumers would never give
statistically meaningful data (`argument@slips-are-no-findings@arg-11`). The owner's other premise,
that the project never worked by such methods, is false: the attribution-slips issue is a live
case, as the record search found and the session told the owner
(`argument@slips-are-no-findings@arg-13`). The ruling stands on the volume argument, which that
fact does not touch. The extension to the attribution-slips issue rests on the session's reading of
the owner's argument of round 4, that slips caught before the merge are not worth watching, which
is what that issue counts (`argument@slips-are-no-findings@arg-18`); the owner approved the
checkpoint table that stated that reading in round 5.

Nearest rival: (b), an after-count from the repair commits of
`design@agent-skills@review-cost-counts`. Defeated by the fact that it counts every kind of repair,
not false claims, so a fall in it could not be attributed to a new delivery
(`argument@slips-are-no-findings@arg-10`).

## Mapping tables

None: the work maps no existing thing onto a new one.

## Losing alternatives

- **Keeping the primer question**, under #primer-question-removed: lost on the count of its
  answers, 46 of 46 reporting a lapse and none a missing primer.
- **The primer question rewritten back to "Was the primer present?"**, under
  #primer-question-removed: lost on the closed issue that found it could not be answered for
  subagents.
- **Opening the touched-head issue's discussion before this work**, under
  #primer-question-removed: lost on the owner's word of round 4, the split taken as a step of this
  work.
- **Removing the primer question alone, with no slip rule**, under #slip-is-no-finding: lost on the
  read-back and the kind **wrong**, through which the same lapses would reach the intake as
  findings; the owner agreed in round 2 that removal alone is not enough.
- **S1, a caught slip kept as a finding where the session names its cause in the text**, under
  #slip-is-no-finding: lost on the fact that the cause admits nearly every lapse of a rule of the
  primer, and on the owner's pick of S2 in round 4.
- **The slip rule absorbing the transcript-reviewer paragraph**, under #slip-is-no-finding: lost on
  the fact that the paragraph admits two findings a caught slip would not be, a goal that rules out
  what the owner did not and a misstated ruling that changed what was built, so the merge would
  drop or restate them (`argument@slips-are-no-findings@arg-12`).
- **(b), an after-count from the repair commits**, under #claim-check-measure: lost on its counting
  every kind of repair.
- **Keeping the claim-check issue's evidence channel through the cause exception**, the session's
  candidate 2 of round 1, under #claim-check-measure: lost with S1.
- **Keeping the attribution-slips count, by exempting slips against the attribution rules from the
  slip rule**, a reading a searcher put to the session, under #claim-check-measure: lost on the
  owner's argument of round 4 that caught slips are not worth watching, and on the volume argument
  of round 3.

## Readings

None: the work reads no external specification.

## Premortem

From the session's reply to round 4, the design assumed shipped and failed:

| cause | thread | verdict |
| --- | --- | --- |
| Sessions keep reporting caught slips as W findings through the read-back or the kind **wrong**, so the volume does not fall | #slip-is-no-finding | dropped as a tripwire: the owner would see it at the next intake, and the standard's paragraph on a doubt lets a cause the owner sees anyway be dropped |
| A new instruction delivered at the wrong moment no longer reaches this repository, since its slips are caught and not reported | #slip-is-no-finding | no tripwire: its evidence lands nowhere tripwires are read, condition 2 of the standard; converted into the `%%` comment of the slip rule, as the accepted cost of S2 |
| Another harness does not load the primer, and with the question gone nobody notices | #primer-question-removed | dropped: such a session would fail where its owner sees it; `rejected@agent-skills@head-rules-in-decision-recording` already records the doubt about other providers |
| Removing the question leaves the watch head, or the head its split produced, disagreeing with the skill | #primer-question-removed | a claim of step 2: after the change, the heads and the skill name the same standing questions, checked by reading both |

## Acceptance criteria

None: no check of this work meets conditions 1, 3 and 4 of the tripwire standard, as the session's
reply to round 4 found; each is visible to the owner or a claim of a step.

## Implementation sequence

1. **The watch head split.** Builds: the watch head split under
   `design@agent-skills@existing-heads-on-touch`, one decision per head, per
   `skill@knowledge-architect-decision-recording@head-shape`, read whole: one head per standing
   question's decision and one for the lint clause, or the cut the rules on heads give; every citing
   site of the table of "What is already decided", row 1, re-pointed to the head that carries what
   it cites, the skill's `%%` comments included, then `cargo klarch install-agent-skills`; a paragraph
   added to the touched-head issue's instances naming this branch by its spec, the decisions the
   head bundled and the sites re-pointed. Claims: every sentence of the watch head as it stands at
   `38c93f34` is in exactly one head after the split, and no head says more, checked by reading the
   old text against the new heads, sentence by sentence; every site `cargo klarch show` listed
   names a head that carries what the site cites, each read; each head the split creates passes the
   rules on heads, judged alone by `agent@knowledge-architect-design-record-auditor` briefed to
   check, before the step's commit; `cargo klarch check` passes. Fails alone on: a citing site that
   names a head not carrying what it cites.
2. **The retrospective skill.** Builds: the primer question deleted; the slip rule, with its
   `%%` comment, as "Decided design" gives it; in the head step 1 produced for the primer question,
   the decision to ask it removed, as "Decided design" #primer-question-removed gives it;
   `cargo klarch install-agent-skills`. Claims: no text of `path@agent-skills@content/`, of
   `path@agent-skills@fragments/` or of the installed copies under `.claude`, the worktrees
   excluded, still holds "rule of the primer were absent", a search matched across a line break;
   the heads and the skill name the same standing questions, checked by reading both (premortem
   cause 4); the slip rule's text is the text of "Decided design"; `cargo klarch check` passes, the
   installed copies equal to the shipped text. Fails alone on: a head that still names the primer
   question, or a standing question the heads and the skill do not share.
3. **The record.** Builds: the two issues' "What would close it" rewritten without the after-count,
   as "Decided design" #claim-check-measure gives them; the attribution-slips issue deleted, its
   reason in the commit message, as `skill@knowledge-architect-issue-tracking` says of a closing;
   the last sentence of `rejected@agent-skills@owner-words-verbatim-in-plan-items` rewritten to its
   new condition; `cargo klarch check --fix`, which writes the issue index. Claims: no text of the
   tree but this spec cites the attribution-slips issue, `cargo klarch check` reporting none
   dangling; a search for "count falls" over the issue registers returns nothing. Fails alone on: a
   closing condition that still counts lapses.
4. **The changelog and the harvest.** Builds: one entry in the `Next release` section of
   `path@agent-skills@CHANGELOG.md`, category Workflow, class patch, written after reading
   `design@knowledge-architect@changelog-entries`, `design@knowledge-architect@entry-owning-component`
   and `design@knowledge-architect@versioning-policy` whole, then `cargo klarch index`; the harvest
   of the table "Harvest". Claims: `cargo klarch check` passes; each harvest row is done or named
   in the commit with the test it fails. Fails alone on: the review before the merge, on its
   decision-record axis.

Then the review before the merge, and the deletion of this spec in a commit of its own.

## Order rationale

- 1 before 2: the step that removes a decision from a head writes into heads that already conform,
  per `design@agent-skills@pre-harvest-conformance`.
- 2 before 3: the attribution-slips count can no longer be taken once the slip rule ships, which is
  the reason step 3 closes the issue.
- 3 before 4: the changelog entry and the harvest record what steps 2 and 3 built.

## Defaults awaiting the owner

None. Each default the discussion put to the owner was ruled in it:

- the split of the watch head in a step before the harvest, the touched-head issue kept open, ruled
  by the owner in round 4;
- the closure of the attribution-slips issue and the new condition of
  `rejected@agent-skills@owner-words-verbatim-in-plan-items`, put to the owner in the reply to the
  search, then held in the checkpoint table on the session's reading of the owner's argument of
  round 4, which the owner approved in round 5;
- the session's default S1, against which the owner picked S2 in round 4.

## Harvest

| thread | home |
| --- | --- |
| #primer-question-removed | the retrospective skill, at step 2; in `register@agent-skills@design`, the head step 1 produced for the primer question loses that decision at step 2; the reversed decision is judged for `register@agent-skills@rejected` by the recording tests of `skill@knowledge-architect-decision-recording`, with the rival of the question rewritten back to "Was the primer present?" judged by the tests for a losing alternative |
| #slip-is-no-finding | the slip rule and its `%%` comment, in the retrospective skill, at step 2; whether the decision earns a head of its own in `path@agent-skills@docs/design/retrospective.md` is judged by the entry tests of `primer@design-heads`, the rule being stated by one text; S1 and the absorption of the transcript-reviewer paragraph are judged by the tests for a losing alternative, for `register@agent-skills@rejected` |
| #claim-check-measure | the two issues, the closed issue and the `rejected` entry, at step 3; no head, since the decision changes issue entries and the condition of a `rejected` entry; (b) judged by the tests for a losing alternative |
| the premortem | each cause as its verdict says: no tripwire is written |

## Later consequences

- The discussion of the claim-check issue and of the chained-command issue, when its re-entry point
  is met, closes them on a delivery decision alone; a delivery that fails shows as a slip that
  reached the main branch, reported by a retrospective under the slip rule.
- A new instruction delivered at the wrong moment, whose slips are caught before the merge, reaches
  this repository only once one of its slips reaches the main branch, or through what the owner
  sees while driving sessions: the cost the slip rule's `%%` comment records.
- The touched-head issue keeps its open discussion, with one more instance.
