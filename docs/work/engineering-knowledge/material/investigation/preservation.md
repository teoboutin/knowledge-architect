# Independent review: saving investigation and review reports with a plan

**Subject:** staged tree `04b1ec1af`, compared with `e8bc47a42`, on `engineering-knowledge`. The working tree changed while I was reading, and I note below where unstaged edits already address a finding.

**Verdict:** the direction is sound, and the teaching appears where a caller would need it. I found no reason to abandon it. Four things need repair before integration. Most are places where this project's own trial does not follow the new guidance.

## Findings to repair

**1. Several reports do not say what they examined, and the plan does not either.**
- **Location:** `docs/plans/engineering-knowledge/investigation.md`, "Reports from this work".
- **Evidence:**
  - The text says to read three late reviews "against the corresponding revisions" but names none.
  - `resources.md` and `verification.md` cite no revision at all.
  - The only hash in `challenge.md` is `df9ea6de2`. That is a source it consulted, and a reader could mistake it for the subject.
  - Their subjects match `984ac37db`, `2fd0d5b86` and `e8bc47a42`. None of these is in `material/revisions.txt`.
  - `first-contact/entry.md`, `model-recovery/layout.md` and `model-recovery/registers.md` also name no revision near the start. The plan calls their subjects only "proposed changes", "early drafts" or "implementation steps".
- **Why it matters:** the new text in `investigate.md` asks for "which revision or draft they saw". These reports cite line numbers in drafts that were later repaired, so a reader checking them against the commit could wrongly conclude the reviewer was mistaken.
- **Repair:** beside each link, name the commit the draft led to and say the report preceded it. Add those commits to the revision list. Where the draft is lost, say so.

**2. Links to defect reports often omit the outcome.**
- **Location:** `model-recovery.md`, "Reports from this work", final paragraphs. The same applies to `resources.md` and `challenge.md` in `investigation.md`.
- **Evidence:**
  - `goal-repairs.md` reports six defects and `directory-retirement.md` reports two. The plan links both without saying what happened next.
  - At least some findings were repaired. The query issue no longer cites the principle that `goal-repairs.md` finding 1 objects to. `workflow-experience.md` now states the seed condition that `challenge.md` finding 1 asked for.
  - The Markdown pair does this well: the finding and its reassessment are linked together.
- **Why it matters:** a later contributor may reopen settled defects, or assume an unresolved one was handled. The general notice that reports "carry no current authority" does not tell them which.
- **Repair:** give each defect report a short outcome: repaired, declined with a reason, or still open with its issue. The guidance has a matching gap. `review.md` mentions linking a reassessment, but most repairs are checked directly and never produce one. Ask there for the outcome as well.

**3. The publication check is easy to miss and has nothing behind it here.**
- **Location:** `methods/investigate.md`, "Keep useful reports with the work"; `methods/plan.md`; `methods/review.md`.
- **Evidence:**
  - Only `investigate.md` says "subject to project publication rules". Someone saving a review by following `review.md` and `plan.md` never sees that condition.
  - `record.md` asks for inspection of a redacted result, but only for journal exports.
  - I found no rule on publishing such material in `guide.md` or `release.md`.
  - Archived reports contain absolute home-directory paths (`design-34-review.md`, `need-composition-past.md`, `exposition-routes-record.md`), a partial session-log path, and quoted or paraphrased owner messages.
- **Why it matters:** retiring the plan deliberately keeps these files in Git history, so a later deletion will not remove them. My pattern search found no email addresses, tokens or keys. The present exposure looks minor, but the practice invites a worse case.
- **Repair:** put one check in `plan.md`, where every route arrives: before committing, look for credentials, private paths, conversation excerpts and undisclosed weaknesses. Mark any redaction. Have the owner decide what this repository may publish.

**4. The staged `plan.md` drops a useful safeguard.**
- **Evidence:** the old text ended "Keep active instructions in the checked documents." The staged version removes it while greatly increasing the amount of unchecked material.
- **Why it matters:** many reports contain imperative repair advice and obsolete procedures. The plan README warns about this, but adopting projects receive only the handbook.
- **Status:** an unstaged edit restores the sentence. Stage it together with the regenerated page. Consider also saying in the handbook that instructions inside saved reports carry no authority.

## Smaller points

- **Undefined snapshot names.** Early reports cite `old/`, `middle/` and `now/`, which the staged plan never defines. An unstaged README table fixes this for first contact and recording. The early model-recovery reports use `HEAD/` instead. Their opening paragraph implies the revision, but the table should state it.
- **The cost is missing from the rationale.** `##search-record-kept-per-occasion` argues well for keeping reports. It does not mention what this trial shows: 76 reports, about 18,000 added lines and 1.5 MB. Ordinary text searches now return obsolete claims alongside current ones, as mine did. Record that cost and what would prompt reconsideration.
- **The benefit is still a prediction.** The rationale says a report "can" help later. I found no recorded case of someone using a saved report from this collection. Say so, and note the first real use or failure.
- **The owner's decision is not recoverable.** The README says Q1068–1071 "cover" this subject, and that is the only mention. State what the owner agreed to and what remains the session's judgement.
- **Squash advice stops short.** `plan.md` sends the reader to `record.md` for retention. That method says to leave reports in the plan, then to "agree on a lasting location" if history is squashed. It gives no example of one. This project uses rebase merges, so the gap affects adopters.

## What held up

- Every report link in the new sections resolves, every archived file is linked, and no two files are identical.
- All 48 listed revisions resolve with matching subjects. The README rightly warns that a matching subject does not prove identical contents.
- Other unresolved short hashes I traced were mostly references to another project or session identifiers. Several reports say so themselves.
- The plan is candid about selective recovery, worker timeouts and missing final confirmation.
- Keeping reports outside the checked record agrees with the existing design in `plan-documents.md`. Requiring conclusions and limits in maintained text protects against treating the archive as the record.
- The cleanup example that `verification.md` criticised has been corrected in the current method.

## Limits

I read the handbook and design changes in full. I read about ten short reports in full and only the openings or selected passages of the others, so misattribution could remain in the long ones. I did not check owner statements against the conversation, confirm the timeout accounts, or trace every reported defect to its outcome. The sensitive-content search was pattern-based and does not replace reading before publication. I ran no gates, tests or project checker, and made no edits.
