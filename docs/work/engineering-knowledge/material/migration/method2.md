# Instruction delivery, investigation and review in the Methodology design

This report accompanies five draft files that mirror
crates/knowledge/methodology/docs/design. The baseline is the
knowledge-migration branch at d961b9ec2. The five sources are unchanged from
there to fe1103c10, the revision on which I checked the drafts. Three of them
are identical on `implementation-gaps`. The other two,
delivering-instructions.md and investigation-and-review.md, carry later edits
on knowledge-migration, and the drafts keep them.

Q numbers refer to numbered questions in the owner discussion, which is kept
locally. The substance is restated here. Older paths are written as
`REVISION:path`. **Tried** means I ran it. **Inference** marks my reasoning.

## What the drafts change

| File | Extent |
| --- | --- |
| instruction-delivery/delivering-instructions.md | The opening of `root-introduction` and all of `project-additions` rewritten. New sections in `guidance-selection`, `recognise-design-work`, `method-occasions` and `configured-workflow`. |
| instruction-delivery/writing-and-testing-methods.md | `evidence-scope` rewritten. `instruction-admission` gains a section on examples that outlive a retired rule. Headings added to `authoring-occasion`. |
| investigation-and-review/investigation-and-review.md | Two new sections in `testing-an-answer`, headings where text had none, one duplicated argument replaced by a pointer. |
| investigation-and-review/independent-scrutiny.md | `check-the-account-the-owner-received` rewritten. Two subjects split out. New cases in three others. |
| investigation-and-review/audits-and-retrospective-learning.md | All three subjects rewritten. None had internal headings. |

Every existing subject identifier is kept, so no citation breaks. The drafts
add two identifiers and one implementation gap.

## Do this when integrating

1. Decide on the two splits in independent-scrutiny.md. If you keep them,
   repoint three source comments in
   crates/knowledge/methodology/src/handbook/bundle. The old targets still
   resolve and no longer hold the argument.

   | Comment | Today | Proposed |
   | --- | --- | --- |
   | introduction.md:87 | `design@methodology@review-axes` | `design@methodology@early-scrutiny` |
   | design.md:217 | `design@methodology@review-axes` | `design@methodology@early-scrutiny` |
   | instructions.md:78 | `design@methodology@independent-judgement` | `design@methodology@disputed-instructions` |

2. Confirm the gap on setup, described below.
3. Read the two README introductions against the new subjects. I left them
   alone because the assignment covers leaf files only.

**Tried.** In a disposable clone at fe1103c10 with the drafts copied in,
`cargo klarch check` passes with no findings, as it does without them. No
generated file needed refreshing. I ran no test suite or gates. The drafts
change documentation only.

## Corrections to the current text

### Setup is described as a method and published as a reference

`guidance-selection` said that its distinction makes setup a method. The
catalogue still declares setup under `[[reference]]`
(crates/knowledge/methodology/src/handbook/bundle/methodology.toml:88). The
owner agreed that setup should be a method (Q1036 and Q1037). The draft keeps
the argument and marks the difference with `tag:implementation-gap`. This is
the only gap I added. Audit and retrospective were left to their own
redesigns, so they carry none.

### Repeated advice on checking returned conclusions

`delegating-investigations` ended with its own account of why we stopped
verifying every conclusion. `design@methodology@weighing-investigation-results`
now holds that argument. The draft keeps the local consequence, which is that
a report must show which conclusions rest on evidence and which on
interpretation.

### An audit's falling count was explained by one number

`convergence-count-scope` gave 30 of 38 findings without saying where the rest
came from or why it matters. The grounding holds the full classification
(crates/knowledge/methodology/docs/grounding/workflow-experience.md:196, with
the figures at 200–213 and the counterevidence at 243). The draft uses it and
declares its reliance. It also adds the counterexample. Rechecks of the first
design record audit found old violations that earlier readings had missed, so
few findings on old text do not prove that the old text is sound.

## Lessons from the two-task smoke test

One session made two small related repairs, 102e30b5b and fecf832ea on main.
There was no comparison without the handbook. The accounts are smoke-test.md
and material/migration/smoke-evidence.md and smoke-review.md under
docs/plans/engineering-knowledge. Q1358 to Q1369 discuss them.

| Lesson | Where the draft keeps it |
| --- | --- |
| Titles found by a search did not deliver the text. | `guidance-selection` |
| Following a premise into a neighbouring command found a related defect without enlarging the change. | `delegating-investigations` |
| Git converted the bytes only under its default encoding settings. The observation was right and its scope too wide. | `testing-an-answer` |
| Three success messages described the outer command while the work had failed, crashed or been cancelled. | `testing-an-answer` |
| Refused experiments were labelled as faults the tests missed. | `testing-an-answer` |
| Fixtures let two identities coincide and hid two possible mistakes. | `review-axes` |
| Following the advice given on refusal showed that it was false. | `review-axes` |
| Being asked to derive cases first did not show that it happened. | `review-axes` |
| Reviewers received the owner's messages, which the main session had denied. | `independent-judgement` |
| A required transcript review was neither arranged nor reported missing. | `check-the-account-the-owner-received` |
| Two repaired results reused earlier scrutiny, with the reason given to the owner. | `review-repair-appended-or-folded` |
| Tests copied a mutation record that the instructions no longer request. | `instruction-admission` |
| One real session can raise questions and cannot establish effect. | `evidence-scope` |

**Checked.** At eef159e29 the test file
crates/testing/tests/history_reword.rs holds 20 mutation records. The change
to fecf832ea adds five. The old development skill did require them. The cause
of the copying remains a hypothesis, and the draft says so.

Q1361 on orchestration ownership was parked and is not in the drafts. Q1362 to
Q1365 concern participation and belong with that file.

## Reasons recovered from history

### Why a reader compares the work with the conversation

The owner gave three purposes for transcript review and said that the project
had not recorded them. It should catch something of value that was forgotten,
words or facts that were overstated or invented, and actions the owner should
have known about. They expected a project developed by agents to crumble
without it. The current subject had lost this. The draft restores it with the
recorded cases.

| Case | Source |
| --- | --- |
| One of six reviewers found a decision recorded more narrowly than approved. | `v0.12.0:crates/agent-skills/docs/design/reviews.md`, on the transcript reviewer |
| Two findings were acted on only in part. | commit e60d9a851 |
| Four report items were lost on two branches. | commit de71002d7 |
| The owner approves a direction more often than a wording. | `v0.12.0:crates/agent-skills/docs/design/reviews.md`, `ruling-read-by-its-direction` |

### Why retrospectives became selective

The owner attributed the excess of reports to offers at every merge and a
fixed questionnaire. One intake covered 79 files and produced 19 questions.
They agreed to include techniques that helped (Q580), to retire automatic
escalation and review cost counts (Q588), to separate collection from
investigation (Q590), to keep received reports frozen in a tracked directory
(Q591) and to ask questions that end with their experiment (Q593). The draft
adds what this gives up. The tracked directory holds only its introduction
today.

### Why asking about future findings was rejected

The owner objected that asking whether another review would help reads as an
invitation to guess what the reviewer will find. They accepted looking back at
the scrutiny received, provided no record is required (Q1108 to Q1111). The
existing text already says this and the draft keeps it.

## Suggested consolidation

- `review-axes` and `independent-judgement` each held several independent
  questions. The drafts move early scrutiny and disputed instructions into
  subjects of their own. If you prefer fewer subjects, put them back as
  sections and drop the comment changes.
- `session-carries-its-own-work` overlaps the account of the main session in
  the participation file. The companion report suggests a merger. The drafts
  still cite the current identifier.
- Several identifiers describe rules we have retired. Examples are
  `record-searched-before-the-work`, `search-record-kept-per-occasion`,
  `review-repair-appended-or-folded` and `convergence-count-scope`. Renaming
  them serves only readers of citations. If it is worth doing, do it once for
  the whole component.

## Open questions

1. **Does a short agreement need a transcript review?** The published method
   applied to a proposal answered with one word. The session omitted the
   review and nothing visible was lost. The draft states the duty to report an
   omission and leaves the scale open.
2. **Does the transcript diagnostic still have somewhere to go?** It asks the
   reader to report a gap “in the retrospective”
   (crates/transcript/src/inventory.rs:335). Retrospectives are now optional.
   **Inference.** A reader with none planned may drop the request. Naming the
   owner or an issue as the destination would avoid that. I propose no gap,
   since nobody has agreed a change.
3. **Should four long methods be split?** Author, design, investigate and
   record are 33,076 to 34,765 bytes as published. Our own text treats 30 KB as
   a prompt to consider a split. I found no evidence that a reader missed
   something because of their length.
4. **Should review teach a last look at the original reports?** History shows
   three ways findings vanished. Half of a compound finding was forgotten, a
   side remark was ignored, or one reader left an item to another who had
   finished. The survey is in
   docs/plans/engineering-knowledge/material/review/history.md under “Three
   ways findings disappeared”. Rereading the original reports after repairing
   them is a cheap technique. The current method does not teach it. It could be
   offered as advice without bringing back an outcome for every item.

## Limits

I searched the owner discussion selectively and did not read it whole. The
smoke test claims rest on the two evidence reports, the commits and the test
file. I did not open the session's own transcripts. Counts about old audits
come from records written at the time and I did not recompute them.
