# Does the Foundations work keep faith with the discussion?

This report compares the owner discussion from L104129 to L105271, covering
Q1395 to Q1417, with the committed changes in fac1c2216..65cb83c5e. It also
examines the goals under the Foundations reviewer role. L numbers locate
messages in the discussion. Messages up to L103726 can be recovered with the
two commands under “Where to recover the discussion” in
docs/plans/engineering-knowledge/README.md. The later exchange was supplied
to me as a local extract and has no committed copy yet.

## Conclusion

The result is faithful in substance. Every answer the owner gave from Q1395
to Q1417 has a matching change, and I found no decision reversed and no
proposal recorded as agreed when it was not. The new goal expresses the
purpose the owner accepted at Q17 and again at Q1409.

Six points deserve attention before integration. Two concern what the owner
was told and one concerns an unsupported account of the owner's own thinking.
None requires withdrawing a decision.

| | Point | Nature |
| --- | --- | --- |
| 1 | The design record says how the participation purpose arose, and the evidence does not | Demonstrated overstatement |
| 2 | A paragraph left the goals introduction without being mentioned | Demonstrated omission, small effect on meaning |
| 3 | Q1409 was put to the owner without the investigator's contrary assessment | Demonstrated omission, decision still stands |
| 4 | The owner was not told that their parked doubt about orchestration lacks a lasting home | Demonstrated omission |
| 5 | The working document has a stale statement and no current next step | Demonstrated defect in the plan |
| 6 | Two source references do not lead to the evidence they support | Demonstrated, minor |

## Findings

### 1. The record supplies a cause the owner never gave

**Where.** The first subject of
crates/knowledge/methodology/docs/design/project-knowledge/setting-and-reviewing-goals.md,
lines 20 to 25, says the owner imagined agents building every requested
feature while the owner understood almost nothing, and that this prompted
them to reconsider why they wanted to participate. Lines 251 to 255 repeat
it and say that question revealed the importance of participation. In
docs/plans/engineering-knowledge/foundations.md, line 183 generalises the
case into a way someone can develop a purpose. The owner heard the same
account at L105069.

**What the evidence shows.** At L32088 the owner reports a realisation they
had during the day. They first explain why supplying missing knowledge
cannot be their real reason. They then give the unwanted success as the
consequence of losing participation. The message does not say what led to
the realisation.

Two of the project's own investigations point the same way. In
docs/plans/engineering-knowledge/material/foundations-investigation/,
elicitation.md says the owner reached the purpose by removing easier
explanations. Under “Gaps and leads”, precursors.md says it could not
establish what the owner was thinking at that moment, calls the owner the
only source and suggests asking them. I found no such question in the recent
exchange.

**Why it matters.** This is the main historical support for the technique
“Imagine a disappointing success” in the Foundations reference. A maintainer
deciding whether to keep that technique would believe we saw it produce a
purpose. We saw it express one clearly. The distinction is the one the same
design subject draws carefully two paragraphs later for Q101.

**What stands.** The owner agreed to the technique at Q1397, and it is
reasonable on its merits. The reference itself makes no historical claim.
Only the account of its origin is too strong.

**What would settle it.** Ask the owner what made the earlier reason feel
insufficient. Without an answer, the record can say that the owner explained
the purpose through this case and that its origin is unknown.

### 2. An introductory paragraph disappeared without being mentioned

**Where.** Commit b4368859e removes a paragraph from docs/goals.md that
followed the table of the two kinds of knowledge. It said the methods help
contributors recognise what future work will need, and that the knowledge
they preserve gives the next contributor better grounds for deciding what to
change, what to keep and what to question.

**What the owner heard.** At L105130 the proposal was to add a goal while
preserving the table as its explanation. At L105179 the owner read the new
goal in full and was told that the table and priorities remained. Neither
message says the paragraph was replaced.

**What changed in meaning.** Most of it moved into
`goal@methods-and-project-knowledge`. The new text says later work can build
on what the project has learned. It no longer says that this knowledge helps
someone question an earlier choice. Suppose a contributor uses a recorded
decision to reject an alternative without examining it. The old paragraph
spoke against that reading and the new goal does not.

The set still protects the idea. `goal@coherence-across-contributions` asks
contributors to revise commitments that no longer serve, and
`goal@preserve-project-knowledge` includes what might warrant
reconsideration. I would therefore treat this as an undisclosed edit with a
small effect. The owner should hear about it and decide whether questioning
belongs in the goal.

**A related inaccuracy.** The subject on reviewing goals as a set, at lines
299 to 302 of the same design file, says we had explained the two kinds of
knowledge in a table and could have left contributors to work out how to use
them together. The removed paragraph already described how each helped the
other. The real reason for the change was that this purpose had no entry a
designer could find or cite. The file gives that reason too, so the
correction is short.

### 3. The owner did not hear the case against the new goal

**What happened.** The alignment investigation, finding 2 of
docs/plans/engineering-knowledge/material/foundations-investigation/alignment.md,
looked at exactly this question. It judged the evidence weak ground for
adding a goal, because the owner had accepted the inventory at L28697 and
read the complete draft at L39392 without one. It recommended putting one
concrete case to the owner. An adopter wants the methods without the
documentation model. Is that a welcome extension or a different product?

Q1409 cited Q17, argued for promotion and asked whether the combination was
still a defining commitment. It mentioned neither the assessment nor the
suggested case.

**Consequence.** The decision stands. The owner answered a clear question
twice, and the split-product example at Q1409 is a good test. The unanswered
part appears as settled design. Lines 305 to 307 of
setting-and-reviewing-goals.md say the goal commits us to offering the
combination and leaves open which parts an adopter uses. That reading is
sensible and agrees with the independent tools group. The owner never
confirmed it, and the goal text does not state it.

**What would settle it.** Tell the owner about the assessment and show them
that interpretation. If they agree, nothing in the goal has to change.

### 4. The owner was not told that their orchestration doubt lacks a lasting home

**What happened.** At L104810 the owner was told that two narrower questions
about the goals deserved later examination. They were not named. One is
presumably the status of the introduction, which came back as Q1409 to
Q1411. The alignment report's first finding is the likely other. It concerns
the owner's doubt about building our own orchestration manager, at L100405,
and the two goals that bear on it. Nothing in the later messages mentions it.

**What is preserved.** The parked question survives in
docs/plans/engineering-knowledge/investigation.md at line 1220, and the
Foundations working document points there. I found no entry for it in the
roadmap or among the issues. The investigator recommended an issue owned by
the orchestration component.

**Consequence.** When the plan retires, a contributor could cite
`former goal compose-agent-and-mechanical-operations` for more investment without
learning that the owner had doubts. The owner knows the doubt itself, having
agreed to park it at L100450. What they have not heard is that the
investigation found its record fragile. Someone should confirm whether this
was the second unnamed question and tell the owner either way.

The longer-term question about the shape of the goal register, raised by the
owner at L105234, has a similar weakness. It lives only in the working
document. The owner was told so at L105261, so this is a reminder for
retirement and no failure of reporting.

### 5. The working document no longer says where the work stands

**Where.** docs/plans/engineering-knowledge/foundations.md.

- Line 26 says our goals remain unchanged. That was true when it was
  written at 6064ea152. Lines 62 to 72 now describe the goal added at
  b4368859e.
- Each earlier checkpoint ended by naming what to examine next. The last of
  these was removed as the discussion advanced. The document now says nothing
  about the independent review promised at L105271, or about giving the owner
  the whole resulting account under Q1415.

**Consequence.** Someone resuming from the plan could take the Foundations
work as finished and move to Audit. They could not tell whether the owner had
read the goals and the revised reference together. The owner said at L104129
that this session would soon be unavailable, which makes a handoff likely.

Two smaller gaps affect the same reader. The macOS check for PR 175 was
cancelled because no runner was available, as the owner heard at L104759 and
L104810. The status section of the parent README reports the local gates and
commit checks and omits this. The exchange behind Q1395 to Q1417 also has no
retrieval route yet. It needs one before integration, since the documents
cite those question numbers.

### 6. Two references stop short of the evidence

- The design subject on forming a purpose cites the cli-on-top analysis, W1,
  at the parent of 2295bd4d1, for the table that exposed a default running
  the wrong way. The analysis mentions a table of every crate but no reversed
  default. That detail is in the issue added by 2295bd4d1, named
  goal-setting-has-no-step-to-discover-an-intent-the-owner-does-not-hold-yet
  under crates/agent-skills/docs/open-issues/. The working document sends the
  reader to the same analysis and mentions the resulting issue without
  locating it.
- Both documents cite arguments 61 and 64 of the goals-at-the-root milestone
  for the decision to drop the extra discussion. Argument 61 is the owner's
  uncertainty and argument 64 is the agent's agreement. The owner's actual
  decision is in the thread goal-discussion-before-the-draft in the same
  file. Following only the cited arguments leaves the reader with a doubt
  where there was a ruling.

## The goals under the Foundations role

I read the complete register, its introduction and group introductions, and
compared them with fac1c2216. The new goal is the only added entry. No
existing goal changed its wording, moved to another group or lost a shared
condition. The priorities paragraph is unchanged and still matches Q61.

| Case I tried | What the wording does |
| --- | --- |
| We ship good methods and good documentation tools that ignore each other | The new goal rules it out, as Q1409 intended. |
| A project uses only the mutation tool | The goal does not reach it. The independent tools introduction still protects this use. |
| A reviewer is asked to work without seeing the existing explanation | Allowed. The goal says a review can build on earlier learning and does not require it each time. |
| We replace the current record format with another way to keep knowledge | Allowed. The goal names no representation. |
| An adopter uses the methods without our documentation model | Unclear from the goal alone. See finding 3. |

The goal has no built-in test of success to game. It overlaps with
`goal@usable-development-methods` and `goal@preserve-project-knowledge`, but
either of those could be met while the two kinds of knowledge failed to help
one another. The overlap therefore leaves a distinct commitment.

The owner saw the exact wording at L105179 and raised no objection while
answering the next questions. They have not explicitly accepted the text.
The whole reading agreed at Q1415 is the natural moment for that.

## How each group of answers was carried out

| Agreement | Result |
| --- | --- |
| Q1395 and Q1396 | Design has a cue for a missing purpose, and Foundations helps explore it. |
| Q1397 to Q1399 | Four techniques appear with their limits and no fixed order. Proposals are kept apart from recovered intent, and trial drafts from wording offered for approval. |
| Q1400 to Q1402 | Distilling and testing reach are separate. Requires, permits and rules out returned as questions with no mandatory block. |
| Q1403 to Q1405 | Commitment, evaluation and solution are distinguished, with both challenges. The reviewer brief asks for no catalogue of cases. |
| Q1406 to Q1408 | Both starting points are taught in either order. The table of old and new purposes is optional and temporary. |
| Q1409 to Q1411 | The goal was added, the priorities stayed in the introduction, and the test for a hidden purpose is taught. |
| Q1412 to Q1414 | Shared qualifications, the lookup gap and the extended reviewer brief are present. |
| Q1415 to Q1417 | Whole reading, four responses to a finding and judging remaining uncertainty are present. No clean round is required. |

At L105186 the owner offered several ways to help agents reach the goals and
asked that they stay open in an issue due before the next release.
`issue@knowledge@goal-context` keeps all of them open, and the roadmap
schedules it before release. The issue leaves out the owner's reason for
preferring a direct file read, which was that command output is truncated
more often. It asks for a comparison of delivery, so the question survives
even though its origin does not.

The revised reference also keeps what the earlier edition protected. I
checked the older questions about disappointment, priorities, boundaries,
operating cost, keeping a disputed goal in force and rereading the project
introduction. Each still has a place.

## Coverage and gaps

I read the recent exchange in full. In the earlier archive I read the
messages around Q17, Q38 to Q42, Q59 to Q63, Q101 and Q102, Q226 to Q231 and
the few others cited above. I did not read the whole archive. I read the
goals, the Foundations reference and role, the changed design subjects, the
issue, the roadmap change and the Foundations working document. Among the
six investigation reports I read the relevant parts of the alignment,
elicitation and precursors reports, and only searched or skipped the others.

I compared the Foundations and Design sources with their published pages,
ignoring link targets and source comments, and they match. I ran no build,
gate or `klarch` command. The claim that a goal lookup omits its group
introduction therefore rests on the session's report. The passing checks
reported to the owner are supported only by two saved checker outputs I saw,
which show no findings. I did not match those outputs to commits or verify
the earlier runs.

The extract contains messages without tool results. It cannot show what the
interface displayed or whether the owner opened the linked documents.
Whether agents will use the new guidance well remains unknown until someone
observes it in real work.
