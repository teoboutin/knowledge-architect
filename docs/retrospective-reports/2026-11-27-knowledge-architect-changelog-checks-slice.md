# 2026-11-27-knowledge-architect-changelog-checks-slice

- **Received file**: 2026-11-27-knowledge-architect-changelog-checks-slice.md, the project file of a retrospective of this repository.
- **Version used**: "**The checker**: built from source. Main was at `v0.10.0-401-gedf879ce` when the work began." / "**The project**: main at `edf879ce`, branch `changelog-checks`, clean tree when the work began.".
- **Analysed against**: main at `v0.11.0-412-g5c7aed39`.
- **The search's verdicts on the sections this file holds**:

  - `design@agent-skills@transcript-review-last-before-merge`: conflicts, check-reversal.
  - `design@agent-skills@only-a-head-changing-repair-is-reviewed-again` (seed): conflicts, check-reversal.
  - `design@agent-skills@review-timing`: constrains, respect.
  - `design@agent-skills@code-shape-axis`: constrains, respect.
  - `issue@agent-skills@a-repair-of-the-last-transcript-review-can-make-another-axis-owed`: touches, respect.
  - `issue@agent-skills@the-repairs-the-re-review-rule-exempts-held-every-record-defect-of-one-review` (pull-in): touches, none.
  - `goal@agents-work-without-drift`: constrains, respect.
  - `goal@the-workflow-leads-to-better-code`: constrains, respect.

## code-repair-not-re-reviewed: a review repair that changes code is read by no code axis again

Members: 2026-11-27-knowledge-architect-changelog-checks-slice I-W1,
2026-11-27-knowledge-architect-changelog-checks-slice-klarch-workflow W1,
2026-11-27-knowledge-architect-changelog-command-slice P1,
2026-11-27-knowledge-architect-changelog-command-slice I-re-review,
2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow W1,
2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow S-tool-set-up,
2026-11-27-thaum-cost-parts-klarch-workflow W4.

- **a. What it says.** Three sessions, two of this repository and one of another project, report
  that a repair of a review before the merge that adds or changes code behaviour owes no code axis
  again. The blamed sentence, in `skill@knowledge-architect-review@what-review-leaves`: "Any other
  repair, a rewording or an argument, a mention or a reference added inside an existing head
  included, and a title brought to what its head's body already argues, is reviewed by no axis
  again". In the changelog-checks slice, a fresh adversarial reviewer, run only because the first
  was lost, found in repaired or moved code a writer that silently dropped a crate's entries and ten
  mutations no test caught. In the changelog-command slice, the owner directed in the first message
  that such a repair get the code axes again, adversarial at least; the first repair commit then
  held five new failures from accepted inputs and eight surviving mutations, the second two failures
  and four survivors. In the other project, six commits repaired four behaviour defects and five
  more changed a hot path after the transcript review at the owner's ruling, read by no code
  reviewer; no defect is known in them. The proposals: a repair that changes what code does, or a
  test of it, is reviewed again by the code axes the development skill names, adversarial at least,
  scoped to the repair commits (+1 instruction, one narrowed); thaum W4 adds a change made after the
  review at the owner's ruling. The project side, changelog-command P1, proposes one sentence in the
  root `CLAUDE.md`, point 4 of `instructions@git-workflow`, only if the installed rule does not
  change; changelog-checks I-W1 states that no project-side change is needed if it does.
- **b. Whether it still applies.** At `v0.10.0-424-g863ad964`, the version of the changelog-command
  files, `path@agent-skills@content/skills/review/SKILL.md` ends its paragraph on re-reviews, in its
  section on what a review leaves, with "Any other repair, a rewording or an argument, a mention or
  a reference added inside an existing head included, and a title brought to what its head's body
  already argues, is reviewed by no axis again; one made before the last transcript review is still
  read by it." `v0.10.0` and `v0.10.0-401-gedf879ce` hold the same sentence. On main, the same file,
  the paragraph that opens "A repair that adds, removes or reverses a design head", holds it
  unchanged, and its clause "and by any other axis whose condition it meets" applies to a
  head-changing repair alone. The development skill's step 6, in
  `path@agent-skills@content/skills/development/SKILL.md`, sends the review "at any checkpoint where
  a coherent piece works" and then "A repair the review asks for lands as
  `skill@knowledge-architect-review@what-review-leaves` says", so the two texts meet at the repair.
  It still applies.
- **c. Whether it is already recorded.** The head
  `design@agent-skills@only-a-head-changing-repair-is-reviewed-again` decides it: "Any other repair
  is reviewed by no axis again: a rewording, and an argument, a mention or a reference added inside
  an existing head, included." The search's verdict is `check-reversal`, on that head and on
  `design@agent-skills@transcript-review-last-before-merge`. The head's argument against the rivals
  is a judged trigger ("whether a rewording makes one is a judgement") and "The rival that sends
  every axis again at every repair lost on the same cost". Neither covers a trigger read from the
  diff, a repair commit that changes the code, sent to the code axes alone, so the proposal has not
  argued and lost.
  `issue@agent-skills@a-repair-of-the-last-transcript-review-can-make-another-axis-owed` holds the
  review's end after the last transcript review, thaum W4's second half, for goals, heads and unread
  entries, and names no code axis; the verdict is `respect`, so its shapes are weighed together with
  this one.
  `issue@agent-skills@the-repairs-the-re-review-rule-exempts-held-every-record-defect-of-one-review`
  is the record-side twin; the code defects here are not the second record instance it waits for. No
  entry records the code side.
- **d. Its kind.** A defect of the text: missing. The instruction that exists exempts the repair, so
  a session that follows it merges behaviour no code reviewer read; the evidence is real use, three
  sessions, with the defects the re-reviews found counted above. Its cause is two homes for one
  moment: the development skill's checkpoint and the review skill's re-review rule both speak of a
  repair of code.
- **e. Its scope.** The installed review skill, owned by `agent-skills`; it serves
  `goal@the-workflow-leads-to-better-code`, and `goal@agents-work-without-drift` constrains any end
  of the review rounds. The fix reverses the title of
  `design@agent-skills@only-a-head-changing-repair-is-reviewed-again`, and contradicts the sentence
  of `design@agent-skills@transcript-review-last-before-merge` that a repair commit adding, removing
  or reversing no head "is reviewed by no axis again, so the review ends", so it goes through
  `skill@knowledge-architect-decision-recording@reversal-check` and a design discussion.
- **f. A better fix.** The nearest rival is the project-side sentence of changelog-command P1, which
  fixes this repository alone while the defect is in the installed text every project meets, as the
  other project's W4 shows; the deciding fact is that the cause is in the installed text. Another
  rival, the gates alone, lost in the reported sessions: every gate passed the defects the
  re-reviews found. The shape a discussion would weigh is the files' own: a repair commit that
  changes a source file of the code is reviewed again by the adversarial axis, and by the code-shape
  axis where its condition holds, scoped to the repair commits, its trigger read from the diff. What
  it costs is a review round per repair commit that touches code, which the head's argument on cost
  weighs, and whether a change made after the review at the owner's ruling is a repair or work of
  its own is a question of `design@agent-skills@review-timing`.
- **g. Its route.** A decision: `skill@knowledge-architect-design`, on a branch of its own, since it
  reverses a head's title; an issue now.
- **h. The proposal.** Open a `design` issue in `agent-skills` holding the three instances, the
  shape and the head it would reverse, as the edit file says. No project-side sentence meanwhile: it
  would be a second home for the moment the issue's discussion decides.

Default: open an issue.
Outcome: decided by the session: open an issue. Ground: the fix reverses the title of `design@agent-skills@only-a-head-changing-repair-is-reviewed-again`, whose recorded reasons do not cover a trigger read from the diff, so it needs a design discussion, per `skill@knowledge-architect-retrospective-intake@what-to-establish` item g.

## reword-has-no-command: rewording an older commit's message is carried by a hand-written script

Members in this file: P1. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-citation-free-slice.

## push-rule-slips: two slips of the push rule of the root's `## Git` point 1

Members in this file: P2. The cluster is analysed in the analysis of 2026-11-26-knowledge-architect-per-crate-changelogs.
