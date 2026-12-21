**Verdict:** The direction is sound, and both of your cases can be judged from the text. I found three ambiguities or losses worth settling before you commit, and two smaller concerns. All five come from reading the text. I have not observed an agent misreading it.

## What an agent now owes

| Case | My reading |
| --- | --- |
| **Iterative change** | Seek scrutiny early on consequential choices. Before integration, ensure independent review covers the whole result, including interactions. Earlier readings count where they still hold. |
| **Reviewed change, small repair** | Verify the repair directly and check whether it introduces a new choice. If it doesn't, rely on the earlier review. |

## Findings

### 1. A repair that introduces new behaviour can be cleared by its author
**Credible risk, partly lost guidance.**

- **What was removed:** The old Review method said that for "a substantive change, ask the original reviewer to… reassess".
- **What replaced it:** `methods/review.md:235` says to verify directly "when the judgement is already established" and to examine new choices "on their own merits". It doesn't say who examines them. "The judgement" could mean that the defect was real, or that the repair is sound.
- **Case:** A reviewer demonstrates that an importer accepts duplicates. The author adds a refusal path, and the reproducer now passes. One reader sees the failure removed, examines the refusal personally and integrates. Another seeks independent examination.
- **What limits the risk:** AGENTS.md:200 requires review to cover the result, and line 264 lists "a repair introduces a consequential choice" as a possible gap. A careful reader can recover the duty, but the row they consult at the moment of repair doesn't state it.
- **Comparison with the plan:** Its response table is clearer. For a new refusal, writer or interpretation it says "Seek independent examination of the new behaviour". That sentence did not reach Review.
- **Why it matters:** The design record's own evidence (W2, and 99 of 129 findings) is about defects introduced by repairs. The delivered method doesn't mention that pattern.

### 2. The force of early scrutiny is unclear
**Ambiguous responsibility.**

- **The conflict:** AGENTS.md:196 puts "Seek independent scrutiny while it can still influence consequential choices" under *Essential responsibilities*, which must be fulfilled "whenever [their] conditions apply". The next sentence says work "can benefit" from review. The Design method only says to "consider" independent review before a costly direction.
- **Case:** An agent picks a representation, builds on it and gets a thorough review before integration. One reader sees a missed essential responsibility. Another sees legitimate discretion over timing.
- **Burden:** On the strict reading, each consequential choice in an iterative change may need its own reader, and managed readers need authority for paid launches.
- **Sources:** `design@methodology@review-axes` says "Leave timing to the circumstances". Q1105–1111 supports seeking early examination but doesn't say it became essential. The authoring method's example (`author.md:328`) still names only scrutiny before integration as essential. If the promotion was deliberate, its reason isn't recorded in the places I read.

### 3. Accumulated coverage is relied on, but a later session may not be able to establish it
**Credible risk on iterative work.**

- **The dependency:** Review asks what readers "actually saw", which challenges they tried and what changed since. It also says these questions need no written answers.
- **The gap:** Review only says to keep reports when there is a plan, and then only "normally".
- **Case:** Session A gets a direct reading of the data model on a branch with no plan. Session B finishes the branch. It must either repeat the review or trust a bare claim that one happened.
- **Comparison with the plan:** Just after its response table, the plan covers this. Where coverage is relied on across a handoff, it asks for a short pointer with scope, revision, gaps and later changes. It distinguishes that from a compulsory ledger. Review delivers the "no ledger" half without the handoff half.
- **Limit:** The gap existed before this change. The new wording leans on it more heavily.

## Smaller concerns

- **Disputed findings lost their route.** The old text said to seek another reading "when the first interpretation is itself in doubt". Review now sends questions about a finding back to its original reader. It suggests a fresh reader for overlooked design consequences, and revisiting the standard only after repeated repairs. The plan's row for "Readers disagree on a rule" (compare both readings on a concrete case, then settle the standard) is also absent. This matters because the design record cites seven such disputes.
- **Contribute still reads as if a final review always happens.** Its first essential responsibility refers to "requesting final independent review", and this project's addition says to obtain scrutiny "of the branch before merging". Review says to rely on scrutiny that still covers the result. An agent whose checkpoints already cover everything could reasonably commission another full pass or skip it. Contribute's second responsibility, about coverage, favours skipping.

## What held up

- **Spelling or link repair:** The text doesn't force another review round. The broken-link example separates a local correction from a generator change well.
- **Separately reviewed parts:** AGENTS and Review both catch interactions nobody examined.
- **Minimum before integration:** "Proportionate" in Review could suggest no review for a trivial contribution, but AGENTS still requires review of each one.
- **Evidence:** The 99 of 129 and seven-dispute figures match the milestone README at `b10326fb5^`, and that commit is on main. The record states their limits fairly.
- **Publication:** The published Review page matches its source apart from the expected project addition. The changed catalogue description helps readers find Review before they have decided to commission one.

## Limits

- I saw the diff before the full methods, so this wasn't a cold reading. I opened the plan section last, and used it to confirm findings 1 to 3 and to support the disputed-findings concern.
- I couldn't trace W2 to its original report. That attribution predates this change.
- I ran no gates and did not check the owner conversation, so a ruling on finding 2 may exist there.
