**Verdict:** the direction holds, and I found no lost essential responsibility. I would repair findings 1 and 2 before committing. The rest are smaller.

## Findings

### 1. Someone resuming a plan is never told to look for commitments left in linked material
*Demonstrated gap, medium. `methods/plan.md:306-341`, source `bundle/plan.md`.*

- **Passage:** the advice to surface commitments (308-313) addresses the person handing over. The person resuming is told to start from "the intended outcome and the reasons for the chosen approach" (317). Earlier, 124-125 says "Treat instructions in a saved report as historical material."
- **Case:** I started from `docs/plans/history-commands/README.md`.
  - It names tcfd but no reference revision, no original tests and no porting rules.
  - The linked `path-rewrites` chapter says the older README's rules "bind this slice". That README pins revision `40a08434…` and gives seven rules, which the owner confirmed for this milestone at L1021.
  - All of this sits under `material/`. A reader following 124-125 can reasonably set it aside. "Separate the commitment from the procedure" (334) helps only after they realise a commitment is there.
- **Consequence:** they could port from a moved working tree, or reimplement without the test inventory the owner proposed at L993.
- **Lost in drafting:** the draft in `planning.md:313-317` had this cue: "including decisions now buried in material it links". Critique concern 3 asked for the same thing. The published text drops it, and the notes do not say why.
- **Possible repair:** in "What does the next step depend on?", ask the reader to check linked material for commitments the active plan omits, confirm their authority and bring them forward. Reconcile this with 124-125.

### 2. The known defect in the history commands plan is not flagged where its next reader will look
*Demonstrated omission, medium. `planning.md:291-292, 334-337, 430-434`; `docs/roadmap.md:18-20`.*

- **Evidence:** the notes say to lift the commitments and reference revision into the active plan before resuming it. The new design subject says the active plan "should carry what still governs". The change leaves that plan alone and removes discussion item P2, which covered this trial.
- **Where I looked:** the history plan's README and the roadmap entry carry no warning. None of the open issues that mention the plan records the gap.
- **Consequence:** the roadmap suggests giving this work to a separate Claude session. That session has no reason to open the engineering-knowledge notes, which will eventually be retired. The new method itself says to correct affected passages and "alert anyone relying on them".
- **Possible repair:** a few lines in the history plan's README, or an issue linked from it. Leaving the port itself out of scope is reasonable.

### 3. The cold reader is no longer asked whether success can be judged
*Lost guidance, low to medium. `methods/plan.md:294`.*

- **Change:** the old row asked whether someone could "start the work, make the intended choices and judge the result". The new row asks only about trying the next step and guessing at choices.
- **Case:** the history README asks for a preview, but the checks that would refute a bad split are in the linked chapter (claims C1-C6). A reader could begin confidently and never report that the active plan lacks them.
- **Mitigation:** `roles/cold.md` still asks what would establish success, so a reviewer given that role is covered. An author using the chapter alone is not.
- **Possible repair:** add "How would they tell whether it worked?"

### 4. The handoff draft's new label is not supported by the archive
*Record accuracy, low. `planning.md:311, 330`.*

- **Evidence:** the heading changed from "A passage to try at the point of use" to "Draft used for the handoff trial". The archived trial in `material/planning/critique.md` faulted its version for omitting linked constraints and the project record. The draft shown now includes both, so it appears to be a later version.
- **Also:** "Try this on docs/plans/history-commands" still reads as pending work, although the notes above describe the trial as done.
- **What would settle it:** identify the version tried and link its report, or call this the draft revised after the trial.

### 5. A general fallback now sits under a plan-specific opening
*Interpretation risk, low. `methods/implement.md:18-26`.*

- **Change:** "If a premise fails… return to design" used to stand alone. It now follows "When working from a plan" and refers to that example ("Which other conversions").
- **Consequence:** someone making a repair without a plan could read the whole passage as not applying to them. The wording of the condition is still general, and AGENTS.md separately requires investigating new choices, so the exposure is limited.
- **Possible repair:** make the return to design its own paragraph.

## What held up

- **Discovery:** the new catalogue line, "starting or continuing work from a plan", would lead a resuming contributor to the chapter.
- **Work already done:** the chapter's open question about commits a rewrite empties is answered by `design@history@a-rewrite-refuses-a-commit-it-empties`. The new text prompts that check.
- **Checking real interfaces:** the README points to `replay.rs`. Its replay takes one step per existing commit and supports folds, with no way to turn one commit into several. The new Implementation passage would expose this before `split-by-path` is built on it.
- **Aged reasons:** rules 6 and 7 cite a goal and a principle that are no longer in the root registers. The owner's exchange at L1014 still explains both rules, so looking up the exchange works.
- **Checking the project record:** the handoff section does not mention it, but Investigation is required before any change and covers it.
- **Burden:** nothing restores a per-slice audit, mandatory dates or a status per section. Saying that elapsed time alone does not justify repeating an investigation is a useful limit.
- **Design subject:** its account of the per-slice audit matches the guidance at `0f0fe26db`. It omits the narrow exception for standalone specs, which `planning.md` keeps. The claim that repeated audits waste effort is reasoning, not a measurement.

## Coverage and limits

- **Read:** the staged source, design and notes diffs; the Planning, Implementation and authoring methods; the instructions role; the repository guide; the history plan's README and remaining chapter. I read the older README, transcript, history code and design record in the relevant parts.
- **Published output:** the published Planning chapter matches its source apart from expected substitutions. For the roles, I checked only that the diff touches nothing but the catalogue line.
- **Independence:** this was a desk trial, and I had seen the working notes before finishing it. It does not replace a fresh cold reader.
- **Not checked:** the external triocfd code, its tests, Git behaviour, and the Q1155-1158 exchange. I cannot confirm that the notes reflect what the owner agreed there.
- **Not run:** gates, `cargo klarch check` and paid workers. I made no edits and used no network.
