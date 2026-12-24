I found recorded evidence for all four areas: splitting, titling, grouping of alternatives, and references. Some of it is judged by an agent or reported by the owner rather than counted, and I mark that below. "Return risk" lines are my own hypotheses, and none is measured.

**1. Splitting decisions**
- **Problem:** decisions bundled into one entry were found only over several passes. Old `one-decision-per-head` (`old/crates/agent-skills/docs/design/design-skill-and-heads.md:363`) cites thaum and ventus retrospectives (reported).
- **Rivals:** `head-split-by-different-nearest-rivals` led to seven disputes across PRs 106, 114, 117 and 118 (recorded). `head-split-by-independent-reversal` split a rule from its own exception, found by four audits (`old/.../rejected.md:203,212`).
- **Now:** `##partition-by-argument` (`now/crates/methodology/docs/design.md:290`) records the owner's observation that forced splits caused repeated text and too many citations.
- **Can retire:** the disputes. They came from a binding classification rule, so the old workflow caused them.
- **Return risk:** with judgement only (`record.md:68-71`), bundles may again surface pass by pass.

**2. Subject size**
- **Recorded:** thaum's state-model subject held 55,103 words against a 40,000-word bound at edd2cb5d (`##subject-split-standard`, old `what-earns-a-record.md:494`).
- **Rivals:** `design-listing-cut-in-groups-of-sixty` and `subject-groups-bounded-at-sixty` (old `rejected.md:465,471`). The owner reported that cutting by quantity makes agents read a subject only in part.
- **Open doubt (hypothesis):** whether one agent reliably reads a large subject. The old record says that bound is the candidate if missed entries are reported. Now: "split very large subjects along reader questions" (`now/.../design.md:460`).

**3. Titles**
- **Recorded, but agent-judged:** 27 of 189 entry titles stated today's instances instead of the rule (eee5176f). Each new instance then forced a rewrite with slug and tripwire renames (`##title-states-the-rule`).
- **Recorded:** under `title-tests-of-reach-and-full-scope`, two titles reached 51 and 54 words at c811787e.
- **Now:** "A useful title lets readers anticipate the answer" (`record.md:64`). The misleading-title test is gone.
- **Can retire:** most of the rename cost. "Keep a slug through a reversal" (`record.md:111`) changes that condition.
- **Return risk:** titles wider than their argument. Old `tripwire@agent-skills@misleading-title-found-on-main` watched for this, and nothing in now/ watches it.

**4. Grouping rejected alternatives**
- **Old problem (reported):** rejected alternatives were missed and came back at plan review (`##rejected-citation-direction`, `what-earns-a-record.md:425`).
- **Now (`design.md:300`):** alternatives are explained with the choice, and the separate rejected file is gone. In a 29-search inventory, neighbouring alternatives took about 5% of words and drove 3 action verdicts out of 985 alternatives. The record itself says this measures one selection method only.
- **Can retire:** the orphan check and the rule on which direction citations run. Both existed only because of the separate rejected file.
- **Open doubt:** `every-losing-thread-recorded` (`middle/.../rejected.md:11`): the owner called the filter "a little imperfect".

**5. References**
- **Old:** `##a-reference-claims-a-revisit` (`documents-point.md:5`), plus a three-part `##plain-text-exceptions`.
- **Now:** `##purpose-of-structure-and-citations` and `##one-home-for-a-claim` (`now/docs/principles.md:189,209`). Plain-text exceptions are narrowed to spellings kept as evidence (`design.md:320`).
- **Recorded:** two sessions bent an owner quotation to pass the checker (`grounding/workflow-experience.md:129`). The checker caused this, so it can retire.
- **Recorded:** about ten texts restated one skill, with nine inconsistencies (eee5176f, `directive-hand-copied-wherever-delivered`).
- **Return risk:** hand-written restatements drifting again. Only judgement under `one-home-for-a-claim` guards against it.
