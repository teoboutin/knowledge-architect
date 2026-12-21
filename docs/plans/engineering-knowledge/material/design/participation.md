## Instructions review: staged design and plan changes against HEAD

**Verdict:** The new structure is a clear improvement for substantive owner suggestions. I'd repair finding 1 before relying on it. Findings 2–4 are credible risks. Finding 5 is an improvement to consider.

### Findings

**1. The instruction to obtain a ruling disappeared (demonstrated loss)**
- **Passage:** HEAD said "Obtain a ruling or explicit delegation where appropriate. Preserve current commitments until the owner changes them." The Authority row (`design.md:42`) now says "Identify commitments and choices the owner must make or delegate. Preserve them until the owner changes them."
- **Problem:** "Preserve" fits an existing commitment. It doesn't fit a choice nobody has made yet. "Them" merges the two.
- **Case:** During autonomous work, someone finds that old published values may need converting, a choice reserved to the owner. The row tells them to recognise it but not to get an answer.
- **What still helps:** The Participation row, the foundations "ruling process" pointer and `plan.md:58` ("awaiting a ruling") imply the action.
- **Record:** The changed subjects and working documents give no reason for removing it.
- **Possible repair:** Restore the action and keep "preserve" for commitments.

**2. The worked dialogue overlooks its own distinction (credible risk)**
- **Passage:** The owner says zero means confirmed no flow, and that a reading can instead be below the detection limit. The designer replies "Then I'd keep the plot change" (`design.md:79-87`).
- **Problem:** Rounding in the plot also draws below-limit readings as zero. A scientist reading the plot could make the same mistake as the laboratory's count.
- **Consequence:** The chapter teaches testing a proposal against a newly found meaning, but its example applies that test only to the export. The owner never comments on the plot either. A reader could take the silence as agreement.
- **Possible repair:** Have the designer ask how the plot should show below-limit readings, or make the plot change explicitly tentative.

**3. An explicit owner ruling can still look open to challenge (credible risk)**
- **Passage:** Two essential responsibilities meet here: "Respect their decisions" and "Develop and challenge proposals from either participant". "Give each proposal a fair hearing" then asks for alternatives and a comparison with the status quo.
- **Case:** The owner says, "I compared both. Use the single-file format."
  - One reader implements it and raises only new evidence.
  - Another believes they still owe a comparison.
- **What still helps:** Lines 49–50 cover existing commitments, but not a ruling just made in conversation.
- **Record:** `structure-the-flow` settles it: "Treat an explicit ruling as a decision within its scope." The removed plan text also allowed discussion of a new technical objection. Neither qualification reaches the handbook reader.
- **Possible repair:** Put both qualifications beside the fair-hearing advice.

**4. Question numbers may not lead back to the exchange (credible risk)**
- **Passage:** Both chapters say numbers provide a way back to the exchange. Neither says to identify the conversation or to keep numbering unique across sessions.
- **Case:** Two sessions on one plan both start at Q1. "Q12–15" is then ambiguous.
- **Evidence here:** This project's numbers run past Q1100, which hides the collision. The plan's README cites ranges without identifying a transcript in the text I searched.
- **Limit on severity:** The instruction to keep conclusions understandable on the page prevents a worse loss.
- **Possible repair:** Suggest naming the conversation when numbers could repeat. No syntax or audit is needed.

**5. Sustained iteration gets less help than a trial or handoff (improvement)**
- **Passage:** "Iterate together" bounds a trial by "what to learn and how far to go". It says little about weeks of successive changes.
- **Missing cue:** `planning.md`, Example A, advises comparing the discussion with the live document and the work, because promising results can "quietly displace the owner's original concern". It also invites scrutiny of coherent changes along the way.
- **What still helps:** `design.md:337` asks which earlier choices have lost their purpose. That is a different question. The review method covers early scrutiny.
- **Status:** `planning.md` explicitly defers handoff needs and readiness. I found no similar note for this cue, so carry it into that work.

### How the three trials went

| Trial | What worked | Where I had to guess |
| --- | --- | --- |
| Substantive owner suggestion | Criteria, a strengthened version of the owner's idea and consequences all come before the choice. | Whether a firm ruling ends the comparison (finding 3) |
| Long iterative work | Live results can shape the next choice, and knowledge is updated along the way. | When to check for drift from the original purpose (finding 5) |
| Autonomous handoff | The plan must give reasons, verification, discretion and reasons to return. The "two competent implementers" test exposes unsettled choices. | How to handle a newly found reserved choice (finding 1) |

### Challenges the change withstood
- **Approval queues:** The Discretion row and "An ordinary correction can need none" protect routine work.
- **Mandatory questionnaire:** "Use the questions that illuminate the choice" keeps the table optional.
- **Handoff as the default:** The text supports both approaches and lets a short trial precede autonomous work.
- **Question-number bureaucracy:** The plan chapter rules out required notation and checking every number.
- **Discretion during a handoff:** Respect for delegation, together with the Visibility row, lets an implementer proceed and explain afterwards.
- **Lost purpose in the new opening:** It now focuses on the owner's understanding, but "What should another contributor inherit?" still serves later contributors.

### Record and working documents
- The design subjects explain the main additions well, especially why approval differs from participation and why iteration can't be the only approach.
- `plan-lifetime` describes handing off a "reviewed plan", while the design chapter says only "Leave a plan". The plan chapter covers proportionate review, so I see a small mismatch rather than a missing safeguard.
- The plan's `design.md` still says the current chapter offers "much less help in conducting the next two turns". The new dialogue and comparison questions make that out of date.

### Coverage and limits
- I read the published design, plan, review, investigate, record, implement and author methods, the instructions role, and the staged diff. I also read the two changed design files and the working documents' Q1112–1116 passages.
- I formed my initial view from the handbook before opening the design subjects and plan. The staged handbook diff and commit subjects were visible from the start.
- The published design and plan pages match their sources, apart from the expected link, comment and command substitutions.
- I did not consult the transcript, so I can't confirm the statements attributed to the owner.
- These were reasoned walkthroughs by one reader. They show what the text permits, not how often agents will misread it.
- I made no edits and ran no gates, paid workers or network calls.
