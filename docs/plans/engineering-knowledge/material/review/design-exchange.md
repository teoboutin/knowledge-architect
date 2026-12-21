# Transcript review: Design discussion Q1112–1138

**Verdict:** The owner's agreements reached the Design method substantially intact, and I found no invented approval or lost ruling. The gaps are in what the owner was told about review and repairs. Nothing here needs a design decision reopened.

## Findings

### 1. "Independent review … passed after corrections" overstates the review (moderate, wording demonstrated)
- **Where:** L86666, reporting `6c7be307b`: "Independent review, the checker and all 24 focused tests passed after corrections."
- **Evidence:** The saved report, `material/design/readiness.md`, reviews the staged draft before the corrections. At 15:12:48Z the agent said it *would* make two of them. The commit is stamped 15:13:12Z, 24 seconds later. I found no second reading in the conversation or the saved reports.
- **Consequence:** An owner could believe an independent reader had accepted the final wording. Only the checker and tests can have run on it. The corrections were substantive: who decides an open choice, and when work must wait for the owner's understanding.
- **Why it matters here:** The project's own record (`investigation-and-review.md`, "A repair can invalidate confidence") reports that 99 of 129 follow-up findings in one sample concerned text written in the preceding repair.
- **Wider pattern:** The other Design commits also have reports on drafts only. Their messages mostly say accurately that review "caught" or "prompted" something. `design.md` says so explicitly only for Q1121–1124, although the plan README gives a general warning.
- **Uncertainty:** Tool events are omitted from my view, so an unreported second reading is possible. The launch records would settle it. Direct verification may have been enough, but the message should have said that.

### 2. Two safeguards lost in drafts were repaired without a clear account to the owner (low to moderate)

| Safeguard dropped from the draft | Reviewer's label | What the owner heard |
| --- | --- | --- |
| "Obtain a ruling or explicit delegation" for reserved choices (`participation.md`, finding 1) | Demonstrated loss | L85902 mentions only the flaw in the plotting example |
| "Settle those choices before delegation" (`technical-understanding.md`, finding 1) | Demonstrated loss | L86243 mentions only the restored distinction about agreed interfaces |

- **Current state:** Both are restored in the published method, so no text defect remains.
- **Consequence:** These safeguards protect the owner's authority. The owner missed evidence that rewriting an agreed table can silently weaken one. That is the failure this undertaking studies.
- **Where it survives:** The first loss is noted in `design.md` under Q1112–1116, and the second more briefly under Q1121–1124.

### 3. A rule about objecting after a ruling was added without telling the owner (low to moderate, visibility)
- **Where:** `methods/design.md`, "Give each proposal a fair hearing": "When the owner has ruled, apply that decision within its scope. Bring back a new technical objection if it changes what the owner could reasonably expect."
- **Origin:** It answers finding 3 of the participation review. The reviewer cited existing design and earlier plan text in support, so it has grounds.
- **Gap:** Q1113 asked only about developing the owner's proposals. No owner-facing message in the range mentions this limit.
- **Consequence:** It sets when an agent should challenge a decision, which affects the owner directly. Different agents could also read "reasonably expect" differently.
- **What would settle it:** Show the owner the two sentences. I am not claiming they are wrong.

### 4. The promised look at chapter size has no reported outcome (low, follow-up at risk)
- **Where:** At L86595 the agent said Design was about 30 KB, the size at which the authoring guidance suggests looking for a split. It said it would look at which examples belong in Planning.
- **Evidence:** L86666 gives no result, and I found none in later conversation or the plan. The chapter was 29,941 bytes at `6c7be307b` and is 30,345 now. It was 19,955 at `23f0dbcb8`, the first commit of this discussion.
- **Consequence:** 30 KB is a prompt to investigate, not a limit. But Design is read before every change, and a truncated read is a known risk. A one-line conclusion would close this.

### 5. The working document still lists settled questions as open (low, demonstrated)
- **Where:** `docs/plans/engineering-knowledge/design.md`, "Questions for a later round".
- **D3** asks what needs a recurring summary, which Q1131 settled. **D2** asks when naming a distinction helps, which Q1117–1120 largely settled. Neither carries a note.
- **Related:** "A conversation to try in the handbook" still has the designer say "I'd keep the plot change". That is the reply the review found misleading. The correction appears only in a later section.
- **Consequence:** Someone resuming from this page could reopen settled questions or copy the superseded dialogue.

### 6. The reason for avoiding question forms is missing from the method (opportunity)
- **Agreed:** Q1116 included the point that structured forms present a decision as a selection among options the agent has already established.
- **Result:** The method says only "in ordinary conversation". The reason is in `participation.md`, under "Keep the exchange open".
- **Why consider it:** Short question forms caused the original failure before Q623. An agent with a form tool may not recognise the warning.

## A later correction that changes the picture
The messages in this range say "independent review" or "Claude" without explaining how reviews were launched. The owner asked at L87831. At L87869 and L87936 the agent disclosed that:
- all 16 reviews were direct launches, with none through `klarch operation`
- two used only a task-specific prompt, including the vocabulary review for Q1117–1120
- direct launches left reviewers to retrieve their own role, with a risk of truncated reads

The owner then chose managed reviews of committed work (Q1172–1174). I treat this as corrected. Anyone citing the earlier messages as evidence should read them with it.

## What held up

| Challenge | Result |
| --- | --- |
| Did short agreements become broader claims? | No. The plan's summaries match the questions and replies. Most reviewers said they could not check this because they had no transcript. |
| Were the owner's own additions kept? | Yes: question numbers as informal anchors, autonomous handoff, familiar multi-word terms, and overlapping Input, Outcome and Model roles. |
| Was the partial disagreement on Q1118 respected? | Yes. The specific examples stayed out of the vocabulary section. |
| Was the owner's placement complaint resolved? | Yes, on the second attempt. L86382 openly admits the first fix missed the section's scope. |
| Are the historical examples sourced? | Yes. I checked the Ventus, worktree-pool and three premortem cases at their cited revisions. |
| Was the interface distinction presented as new? | At first, at L86018. L86229 and L86243 corrected this by crediting the earlier planning skill. |
| Were commits pushed as claimed? | `6c7be307b`, the last of the seven, is in the local `origin/engineering-knowledge` reference. I did not contact the remote. |

One small qualification concerns the agent-configuration premortem at L86443. The owner heard that it reopened an approved choice. They did not hear that their earlier approval said the problem affected only this project. The plan notes this.

"All 24 focused tests passed" appears in nearly every report. Passing tests cannot show that agents will follow the guidance, and the messages do not claim they do.

## Limits and assignment difficulties
- **Coverage:** I read every owner and agent message from L85714 to L87974, except for a short stretch around L87488–87630. I searched that stretch for key terms only.
- **Range boundary:** The assignment ends at L86665, but the completion report for Q1135–1138 is L86666. Finding 1 depends on it. Future ranges should include the closing report.
- **Journal gap:** `./journal list --kind worker` shows none of the direct reviews in this range. I relied on the reports saved with the plan and could not check the original prompts, exact drafts or launch times.
- **Tool events:** The transcript helper reports them as omitted without listing call IDs, so I could not inspect them with `--tool`.
- **Display:** The record cannot show what the owner actually saw or read.
- **Checks not run:** I ran no gates, tests or `cargo klarch check`, and made no edits to the checkout.
