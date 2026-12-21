# Review: knowledge carried through the new methods (`908e494ee`..`8923585a9`)

**The new design subjects are sound, and I found no blocking defect.** A later contributor could recover most problems and reasons behind the changed methods. The one repair that matters is finding 1: the lasting record explains why we stopped auditing plans, but not what those audits caught.

`cargo klarch check` passes. It reports 1,168 entities, 5,369 references and no findings.

## Findings

### 1. The record keeps the cost of plan audits and omits their results
*Demonstrated loss, medium*

- **Location:** `planning-and-implementation.md:168-175` (`##plan-handoff`) and `grounding/workflow-experience.md:131-148`.
- **What the record says:** the new subject says a repeated audit "wastes effort on settled questions and can delay scrutiny". It cites no evidence. The grounding holds only the cost, such as 44 search agents where about 15 would do.
- **What the audits found:**
  - thaum `500bcb3a`: replacing an ordered list with a set would have changed who receives priority next. The code reads the last element.
  - `7c1002ab0`: 19 numbered answers. The saved history report classifies 11 of them as corrections to a technical shape or interface.
  - `13bbd7041`: a mapping table was no longer complete after a commit on main added two functions.
- **Already flagged:** `material/planning/history.md` §3.1 says "The evidence is lopsided". `planning.md:331-333` cites two of the three commits. Neither the design nor the grounding took this up.
- **Consequence:** once the plan retires, someone trimming the handoff guidance finds only reasons to trim it. The priority case is the best argument for asking what the next step depends on, because the plan itself instructs the wrong change.
- **Limits:** nobody measured how many of these gaps ordinary work would have caught. The evidence supports checking premises, not restoring the per-slice audit.
- **Possible repair:** add a short grounding entry with these cases and that limit, cited from `##plan-handoff`.

### 2. The branch-strategy subject reports the trial's benefit but not its review cost
*Partial loss, low to medium*

- **Location:** `##execution-boundaries`, lines 194-200, and `plan.md`, "How should we organise the contributions?".
- **Evidence:** the cited issue, `when-should-a-refactor-share-one-branch`, also reports:
  - an integration diff above 7.5 million bytes;
  - more work left to reconcile at the end;
  - stale references found only in a final reading.

  It asks a later trial for "a plan for dividing final coverage before the range becomes expensive".
- **What shipped:** the method weighs delay to other work and late conflicts. It asks for review of each integration, including the interaction between reader and writer. It never suggests planning how to divide the final review. That advice remains in `planning.md`, "Give temporary discrepancies an end".
- **Case:** a contributor picks one long branch, reviews parts along the way, and finds the final range too large for one reader.
- **Related risk:** the only maintained home for this evidence is an open question that the new subject largely answers. Closing the issue would leave a dangling citation the checker reports, but someone must still move the observations.

### 3. One figure is not at the source cited for it
*Demonstrated citation defect, low*

- **Location:** `##repair-decisions`, lines 278-281.
- **Evidence:** the text attributes "eleven findings" to the changelog command retrospective, archived at `1c59b37d8^`.
  - The archived file for that retrospective only points to the changelog checks analysis.
  - That analysis confirms the five new failures and the dropped crate entries, but does not mention eleven findings.
- **Where the figure is:** `v0.12.0:crates/agent-skills/docs/open-issues/a-review-repair-that-changes-code-is-read-by-no-code-axis-again.md:40`.
- **Also inaccurate:** "Both reports are archived" overstates it. Those files are intake analyses of the received reports.
- **Consequence:** the claim is true, but a maintainer checking it would conclude it is unsupported.

### 4. Several historical claims can be located only through the plan
*Demonstrated gap, low individually*

| Subject | What is missing | Where to find it |
| --- | --- | --- |
| `##retiring-plans` | Path and revision for the two ventus reports. Dates and item numbers are given. | `docs/retrospective-reports` at `1c59b37d8^` |
| `##technical-understanding` | Path and revision for the worktree pool report | Same directory and revision |
| `##unfinished-behaviour` | Revision of "the old development skill" | `v0.12.0:crates/agent-skills/content/skills/development/SKILL.md:291-301` |
| `##plan-handoff` | Revision of "earlier execution guidance" | `0f0fe26db:crates/methodology/src/guidance/execution.txt` |
| `##plan-lifetime` | Any way back to the converter example once this plan retires | The recording documents in this plan |

Someone opening one subject with `cargo klarch show` cannot tell where to look, because `docs/retrospective-reports` no longer exists in the tree. Neighbouring subjects do give the location. An earlier review raised the ventus case (`material/planning/retirement.md`, item 7), and the repair added dates but no path.

## What withstood challenge

- **Historical claims:** apart from finding 3, each source I opened supports its claim:
  - both ventus reports of premature recording, caught before merge;
  - the lost "artifact" vocabulary;
  - the eleven gaps in the worktree pool plan, and the owner's agreement to the remedy;
  - record-search argument 35;
  - premortem row 2 of slips-are-no-findings;
  - thaum's empty-stage principle, including its limits.
- **Stated uncertainty:** `##unfinished-behaviour` admits it has no recorded incident. The premortem and repair subjects disclaim any rate. I found no invented authority.
- **Reversed choice on dependent plans:** `##retiring-plans` keeps the old reason for not redesigning another plan when one retires, and the method respects it.
- **Rewritten Design and Planning chapters:** I compared the removed passages with their replacements. Readiness, convergence, effects as data and the long-branch checks all survive. The slot and lease example is gone, but its technique remains.
- **Documentation edits without Implementation:** a comment-only edit in a `.rs` file no longer leads to the Rust project addition. Recording and the project introduction still point to the file standards, and the plan shows this was considered.
- **Route from method to reason:** every new subject is cited from the handbook source where it applies.
- **Split of `recording.md`:** the headings that disappeared were renamed, moved or marked superseded. I did not compare the prose line by line.

## Coverage and limits

- I read the design diffs in full, and the published Planning and Implementation chapters. I read Design through its diff and closing sections, and Architecture, Recording and Review mainly through their diffs.
- I sampled the saved reports, and used them only after reading the design changes. My reading of findings 1 and 4 is therefore not fully independent of earlier reviewers.
- I did not check statements attributed to the owner against the conversation, except the Ventus vocabulary complaint. Two transcript reviews are assigned that work.
- I checked the archived analyses, not the original retrospective files. I ran no test suite or gates.
- The worker journal through observation 1743 lists no assignment on these method changes. Their earlier reviews are under the plan's `material/` directory.

## Difficulties with the assignment or tools

- `./journal` works only from scratch, while project commands run in the checkout. After changing directory I had to call it by absolute path. Giving that path in the assignment would avoid this.
- Several large outputs were cut to a 2 KB preview. I reread the ranges I relied on.

I made no changes in the checkout and left nothing running.
