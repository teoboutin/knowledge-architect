I found five things worth keeping in mind for the redesign. I only read files and changed nothing. "Obs" means I read it in a file; "Inf" means it's my reading of what the files show.

**1. The rule that new behaviour instructions need evidence from real use was loosened, not just shortened.**
- **Obs:** `design@agent-skills@behaviour-additions-need-real-use` and `##synthetic-evidence-not-built` (old/crates/agent-skills/docs/design/how-installed-text-changes.md:43-147) refused published literature and written scenarios as grounds for an edit. A predicted gap became an issue, not an edit.
- **Obs:** Middle and now say the opposite: "Reasoned arguments, primary external sources and direct observations can support a change without a prior incident" (middle/crates/methodology/docs/design.md:165; now/crates/methodology/docs/design.md:130, `##evidence-scope`). Middle configuration.txt:37 adds "A prediction alone warrants investigation." The "real use" limit now covers only judging work quality.
- **Inf:** The old rule mainly stopped instructions from piling up on predictions. That protection now rests only on `##instruction-admission` ("Listing every imaginable mishap defeats economy-of-delivery"). The two old incidents behind the rule are worth keeping as evidence: the search-agent replay the owner ruled out, and the subagent classification test dropped at a design audit (lines 138-143). They seem not to have carried forward.

**2. Counting net added instructions was dropped on purpose, and a counterexample was recorded.**
- **Obs:** Old `##instruction-count-reported-to-the-owner` and `##audit-net-growth` survived into middle (configuration.txt:39). Now `##convergence-count-scope` (design.md:524-526) says "A shorter instruction can also add a duty… Counting new instructions alone misses that distinction."
- **Inf:** The counterexample is sound, but no current text says who notices a new duty, or how. The old count was at least mechanical. That gap needs a replacement before the count is fully let go.

**3. The strongest evidence that survived concerns fixing causes rather than individual findings, but the old list of cause kinds was lost.**
- **Obs:** Old `##root-cause-repair` records that fixing each finding where it appeared turned most findings into new rules. Pass 3 then found about 25 defects in how those rules interacted. `##capabilities-not-structure` records 34 edits producing 10 interaction defects in designing-together. Now keeps the idea in two places:
  - audit.md:15-16: "would following the current writing guidance put it back?"
  - design.md:523: "Adding a qualification at each site…"
- **Lost:** the kinds "instruction away from its moment" and "group split apart". It also dropped `##change-shaped-at-the-scale-of-its-texts`, whose rule was to read whole the section you write into. Its evidence: a repeated "loop runs as long as it needs" sentence passed review because reviewers judged only the changed lines. Now design.md:111 asks only to "trace what the reader receives at the point of action."
- **Worth recovering:** reading the whole section before writing. It is cheap and supported by real use.

**4. A problem the old design solved has come back.**
- **Obs:** Old `##admission-rules-home` kept one home for the standard so writers, reviewers and auditors judged by the same rules. Now design.md:112-113 records: "Restating part of a standard across several methods made them diverge." It also records a release step that reviewers read in opposite ways (design.md:93-96).
- **Inf:** The old machinery for sharing that text (shared fragments with per-reader routing, the outcome table, maintainer comments) can go. The single home it protected should not.

**5. Two old positions were reversed in a way that's easy to miss.**
- **Old wording repairs:** old `##workflow-axis-finding-standard` fixed wording that could be read two ways even when both readings were acceptable. It rested on 6 of the 14 such findings from the fifth pass. Now keeps a qualification only where a reading "would otherwise lead to a materially different act" (design.md:103-104). This brings back `rejected@agent-skills@two-readings-left-to-judgement`, and I couldn't find where now argues for it.
- **Comparing readers:** old `##workflow-axis-lenses` said "no calibration sample". Now audit.md:22-24 allows "Comparing a few common examples across readers."

**Safe to drop:**
- the eleven-lens catalogue and the single workflow-auditor agent;
- the per-skill expectation sets. `principle@judge-failures-in-context` (now/docs/principles.md:68-90) covers them more broadly. Their founding incident, a rule written and reverted within one session, would make a good example there.

**Figure check:** now's "30 of 38 findings" (design.md:518) matches old audit-method.md:94-96. It is a different measure from the "16 of 38" in audit-workflow-axis.md:373, which counts only text written by earlier repairs. Both can be quoted, but not interchangeably.
