# Owner discussion about the first three areas of project knowledge

Operation `e3eefcdab51d6f7ac84856f9b87c3d8f`, 2026-12-21. The reports as the worker manager kept them, saved before its removal.

Claude at 6acc25bba, compared with 2c19d2c31.

# Review of Q1297–1309 and the owner's reply on model structure, through 6acc25bb

**The agreed changes largely landed, and I found no reversed decision.** Two omissions matter most:
- The owner's diagnosis of the grounding documents went unanswered.
- The path-repair example reached the owner, and then the record, without its known limits.

I read this exchange in full (L94414 to L95607). My transcript cutoff leaves three agent messages after the owner's last reply, so the final report on Q1304–1309 may still be coming.

## Findings

### 1. The owner's first explanation for missing reliance has no response or follow-up
**Omission, medium.** At L95550 the owner gave three causes:
- The grounding documents are "probably not up to the new standards of records".
- The recording method covers reliance too thinly.
- Reviewers are barely directed at it.

The last two were addressed in `record.md` and `roles/knowledge.md`. The agent's three replies (L95551, L95577, L95607) never mention the first. I found no trace of it in the plan or open issues.

**Why it matters:** a reliance declaration surfaces a finding's title and its marked `tag:applicability` headings. I count 37 grounding subject headings but only 5 applicability tags, in four files. Not every subject needs one, but where a real limit is unmarked, declaring reliance shows only the title. Adding declarations alone would not deliver the benefit the owner approved.

**Related:** Q1307 also agreed to look for similar cases "throughout migration". Three declarations now exist. The plan at the tip does not record that commitment.

**To settle it:** add both follow-ups to the plan, or tell the owner why the first cause was set aside.

### 2. The path-repair example lost the correction that limits it
**Misleading by omission, medium.** L95174 gave the owner 179 findings, 110 single matches and 81 exact repairs. It then presented the "two meanings" result as the most interesting discovery. The table mentions "corrections" but not what they were.

The source is `git show 361ac17d8^:docs/plans/specs/path-quickfixes/deliberation.md`, arguments 18–20:
- Seven apparent wrong bindings were corrected to **four**.
- All four were in this repository. Thaum had none among its 42 one-candidate findings.
- The owner then said the argument was "less strong" if this happens only here, and that he wanted to avoid catering to this project's needs in checker design.

The accounts-history report had the correction and its scope, but did not mention that reaction. The owner approved Q1300 and Q1303 without being reminded of either.

`design@knowledge@preserving-understanding` ("What survives when work stops?") now says "Some authors meant… Others meant…", with no frequency, scope or source. The plan does warn readers to check argument 18, but the plan will retire.

**Why it matters:** someone proposing a similar repair could take this as a general hazard and never learn that the owner had discounted it. The logical point still holds, since a unique match does not prove intent. The same source also records one ambiguous Thaum span, refused only because it had two candidates.

### 3. The new review duty covers only part of "the structural capabilities of the model"
**Partial fulfilment, low to medium.** The new section in `roles/knowledge.md` meets the "not too little and not too much" request. It names principles, reliance, splits and titles.

It does not name:
- operating assumptions
- missing applicability headings on the finding itself, which is the gap in finding 1
- `tag:warning` and `tag:alternative`
- areas, or the choice of register

The general instruction to check against the recording method does cover these. However, the owner's concern was that this is "very easy to overlook" without strong direction.

**Reach:** the duty exists only in the knowledge role. `review.md` lets a session choose a general reader, and neither `general.md` nor the Knowledge integrity row in `review.md` mentions structure. A small record change can therefore skip the check. Whether that is acceptable is the owner's choice, and he has not been told of the limit.

### 4. Part of the splitting evidence agreed in Q1304 is only in working material
**Low.** The owner agreed to add "the historical evidence about splitting". `design-subjects` keeps the seven disputes and the Git file-walk split. The 99 of 129 figure survives in `independent-scrutiny.md`.

I found "27 of 34 splits concerned entries the same branch had just written" only in the saved investigation and Git history. It is the figure most directly about splitting. `design-subjects` also sends readers to `grounding@methodology@workflow-probes` for "the review measurements", where only the disputes appear.

### 5. The deferred question about discovering custom registers is no longer marked as deferred
**Low.** L95541 told the owner this would be examined separately under "Finding an explanation". At the tip:
- The plan's "Custom collections" note raises the question but does not assign it to that area.
- `custom-registers` already gives an answer: a question in the project introduction, plus the investigation guidance.

That answer describes current practice, so it is not a contradiction. A later contributor could still think the question is settled.

### 6. The plan at the tip describes completed work as pending
**Expected to be in progress, by your note.** Check these when the working notes are committed:
- `recording.md` still says the reliance trial "was reverted" and to "consider keeping" it.
- It still says to "decide whether to recover" the worktree findings.
- It has no record that Q1304–1309 were agreed.
- The plan README still stops at Q1294–1299.

## Claims that held up

| Claim or agreement | Result |
| --- | --- |
| "All nine other existing subjects retained their contents" | Confirmed by comparing subject text at 5c33ea513 and 27299c5d8. |
| 60 design lines cite grounding, none declares reliance | Reproduced at 27299c5d8. The tip has three declarations. |
| The transcript investigator found the omission independently | Supported. Its assignment did not mention reliance and predates the agent's announcement. |
| Declared reliance surfaces the applicability limits | All three lookups show the finding and its applicability heading. |
| The updated brief is in use | The knowledge reviewer's recorded prompt contains the new section. |
| Q1297–1299 | Both Foundations subjects exist, and the delivery question is in the plan. |
| Q1301–1302 | The comparison subject covers tentative remedies and mixed authority. |
| Q1305, Q1308, Q1309 | The agreed distinctions, solver example, Thaum case and register defaults are present. |
| Q1306 | Recovered worktree findings match the v0.12.0 source, including the uncertain run and the one-run trials. |

## Knowledge at risk
The recovered worktree account leaves out several results from the original. These include subagent working directories resetting between calls, `EnterWorktree` blocking access to scratch and reviewer slots, and skills staying tied to the launch directory.

The owner agreed to recover the "still-useful" findings, but nothing says why these were left out. They could matter to worker isolation in Harnesses. The new page gives the `git show` command but, apart from saying subagents were examined separately, does not say these results are there.

## Coverage and limits
- `cargo klarch check` passed at the tip. I did not run the test suite, so the reported 1,929 passing tests are unverified.
- I did not re-verify the closed plan-layout issue or the reproduced link defect.
- I compared the new brief with the old decision-record reviewer's main file, not every fragment it included.
- Absence claims rest on text searches of the tip.
- I did not read the two concurrent reviewers' results.
- I made no project edits, and nothing I started is still running.
