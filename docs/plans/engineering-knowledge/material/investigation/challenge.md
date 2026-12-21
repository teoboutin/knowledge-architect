I found no functional defects. There are two findings to fix before you rely on the text, plus three minor ones. I ran no tests or gates.

## Findings

**1. The durable rationale cites evidence that doesn't support an independent start.**
`crates/knowledge/methodology/docs/design/investigation-and-review.md:69-73`
- **The claim:** the passage says to let the reader choose starting points independently, then supports that with the historical title scan.
- **What the trial did:** the proposal for that trial gave the agent "only the draft, the seeds and the titles". See `df9ea6de2:docs/plans/specs/scoped-record-search/transcripts/1.txt`, line 702. Line 960 repeats that both readers hold "the draft, the seeds, and the title of every head". The actual dispatch prompt isn't in the lines I read.
- **What that means:** the 27 of 38 result apparently came from a reader who saw the original selection. It supports a second broad pass over titles, but says nothing about withholding the first list.
- **Why it matters:** withholding the list is the main change from the old role. A later maintainer would think it had been tested. The cited grounding (`workflow-experience.md:119`) doesn't mention the seeds either, so following the citation won't expose the problem.
- **Possible repair:** say the trial reader had the seeds, and present withholding as reasoning about anchoring. Add the condition to the grounding too.

**2. The plan-stage shortcut conflicts with the independence it is meant to provide.**
`bundle/investigate.md:407-409`, `bundle/plan.md:65-69` and the design account's closing sentence
- **The conflict:** the first bullet says to let the reader form a view before seeing the first search or its conclusions. The closing paragraph then lets someone already reading the plan do the challenge, if they have context and freedom to explore.
- **Where it fails:** a good migration plan lists the consumers it found. A cold reader starts from that list, which the new table row warns "can reproduce the same omissions". Freedom to explore doesn't undo having read it.
- **Likely result:** a session finalising a plan could count its cold reading as the independent challenge. `roles/cold.md` doesn't mention the technique, so the reader wouldn't know they were expected to do it.
- **Possible repair:** have the caller ask that reader the question explicitly, with the proposed change, before they open the plan's consumer list. Otherwise, call the result a weaker check.

## Minor points
- **Lost purpose:** the old brief also asked what could safely be skipped, and the v0.12.0 version returned "seeds in doubt". The new technique only looks for omissions. Neither the rationale nor the plan says that narrowing an inflated selection was dropped on purpose. The rest carries over: counterexamples, vocabulary, callers, lead versus established effect, and uncertain coverage (through the searcher brief).
- **Weak test:** `upgrade.rs`, `upgrading_preserves_the_scope_of_a_selection_challenge` discards the successful result. It would still pass if the addition went to the wrong page or lost its qualifier. Check the target and text in the output.
- **Changelog wording:** both entries say to direct additions to `roles/searcher`. That is the new format's target. In the legacy file the value must be `searcher`, and `roles/searcher` would fail to parse. The upgrade error gives the right value.

## What held up
- **Legacy additions:** refusing is safer than silently widening the text to every investigator. The error names the addition, file and fix. It is raised while the plan is being built, before any files are written. Only the first affected addition is reported per run.
- **Already converted projects:** an addition still targeting `roles/seed-reviewer` fails with an "unknown target" error, so it isn't dropped silently.
- **Leftover references:** those I found are historical, legacy parsing or fingerprints. None sends a current reader to the removed role.
- **Generated files:** the `design`, `plan` and `investigate` pages match their bundle sources. The citations I followed have matching headings.
- **Use during design:** the prompt comes while alternatives are open and gives a recognisable trigger. The linked section has enough of an example to act on.

## Limits
I didn't check the plan's Q1062–1064 attribution against the owner conversation. I also didn't try the technique with a real worker.
