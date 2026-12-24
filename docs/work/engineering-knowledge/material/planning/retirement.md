# Independent review: plan retirement guidance (staged diff against HEAD `76cca40da`)

**Assessment:** the direction is sound, and the new text handles both trial cases better than the paragraph it replaces. I found no blocking defect. I would repair findings 1 and 2 before committing. The rest are smaller.

## Published method (`.knowledge-architect/handbook/methods/plan.md`)

**1. "Final account" has two plausible readings. (Ambiguity, medium)**
- **Where:** line 400, "Correct the final account of consequential agreements before removing the plan… Preserve that progression."
- **Two readings:** one contributor corrects the plan's last revision, which then survives only in Git. Another writes the progression into the maintained design. Line 382 uses "maintained account" for the design, which suggests "final account" means something else, but the text never says what.
- **Consequence:** the first reader may leave the reason for manual migration only in history. The second may put a chronology into the record, against "Current reality only" in `.knowledge-architect/guide.md:26`.
- **Evidence of intent:** `planning.md` section 3 separates the two. It corrects the plan's account of the agreement and keeps the reason for the choice "with the maintained solution". That distinction did not reach the published text. The design subject's "A final account can explain the change of direction" has the same gap.

**2. An abandoned plan can leave transitional machinery with no prompt to reconsider it. (Credible risk, medium)**
- **Trial:** a plan is dropped after the dual-format reader ships but before the writer switches.
- **What works:** the questions recover the decision, the failed trial and the leads.
- **What is missed:** "Behaviour people can rely on" invites recording the dual reader as an established result. Nobody is asked whether it still has a purpose.
- **Why nearby text falls short:** lines 263–267 cover a plan that retires before its transition ends, but they assume the remaining work will continue. Here the condition for removing the reader will never occur.

**3. The instruction to move missing knowledge is now only implied. (Weakened responsibility, low to medium)**
- **Removed:** "Move lasting reasons and established findings to maintained homes."
- **Now:** compare the maintained account with the results and "Correct discrepancies".
- **Trial:** a survey rules out the work, and its evidence exists only in `material/`. There may be no maintained account to compare. The opening questions reveal the absence, but no sentence says what to do about it. The link to recording helps a reader who follows it.

**4. Dependent work on other branches is easy to miss. (Credible risk, low to medium)**
- **Trial:** a plan being revised in another feature worktree expects the complete query. Incoming references in this checkout will not show it.
- **Earlier coverage:** v0.12.0 also assigned the check to whoever rebased the citing plan. "Alert anyone relying on them" (line 345) now appears only under resuming work.
- **Mitigation:** the handoff questions may catch the problem later.

**5. Deletion logistics sit under the wrong heading. (Low)**
- Lines 407–416 cover remaining reviews, squashing and reference repair, but fall under "What would a later reader understand?". Someone scanning for when it is safe to delete could skip them.

## Design subject (`##retiring-plans`)

**6. It reverses an earlier choice without giving that choice's main reason. (Lost reasoning, medium)**
- **Earlier reason:** at v0.12.0, `crates/agent-skills/docs/design/plan-documents.md:879-881` explains why the retiring session changed nothing itself. Doing so "would redesign the citing plan at a time chosen by another plan's landing", rather than where the owner rules on it.
- **What the new subject says:** it mentions only the mandatory issue and its cost.
- **Consequence:** the published wording is suitably limited, since it asks to "explain what else needs examination". A later editor working from "Correct a known mismatch directly" could widen it into redesigning someone else's plan.

**7. The ventus evidence has no locator in the lasting record. (Low)**
- The design says "Two ventus retrospectives" without naming them. The dates and item numbers appear only in `planning.md`, which will itself retire.
- The reports are `2026-12-01-ventus-protocol-slice-1` W4 and `2026-12-04-ventus-backend-protocol-slice-3` W3.

## Working notes

**8. Agreement and proposal are blurred in `planning.md` section 3. (Low)**
- The Q1159–1162 heading now covers the older paragraphs too, including the roadmap advice. A reader cannot tell which of them the owner endorsed.

**9. Some notes are stale or dropped. (Low)**
- The README's Planning row still offers "What must survive retirement?" as the question to try first, although the text above it says retirement is covered.
- The deleted P3 also asked what evidence would justify extra work at retirement. I found no explicit answer or statement that it was dropped.

## What withstood challenge

- **Undermined dependent plan:** the query example leads to the right action. It exposes the false premise, revises the dependent plan and reserves an issue for a real decision.
- **A real plan:** I mentally retired `history-commands`. An open issue cites its `#arg-51` as holding a ruling. The closing check on "the questions those readers had" exposes that a link repair alone would lose it.
- **Evidence:** both ventus reports support the claim that review caught the premature records before merge. In the second, the faulty plan row had already reached main. The owner's observation about plans invalidating each other is supported by `crates/knowledge/model/docs/design/plan-documents.md:37-39`.
- **Burden:** I found no unnecessary procedure. Dropping the routine issue is justified, and nothing requires a ledger or form.
- **Publication:** the retirement and "Maintain direction" text matches its source, apart from the maintenance comment and link forms.

## Coverage limits

- I read the full diff, planning method, authoring method, recording method, repository guide and instructions role. I read the review method only as far as search hits, and read the historical investigation and critique in part.
- I had no transcript of Q1159–1162, so I did not check fidelity to the owner's answers.
- I saw the diff before trying the cases, so this is not a test of cold discovery.
- The trials were reasoning exercises. I ran no gates, `cargo klarch check` or citation resolution, and made no edits, network requests or paid calls. `git diff --cached --check` was clean.
