# Independent record review: precision and discretion (uncommitted changes vs 745094b77)

## Scope and coverage

Read first, as a future contributor and without the discussion:

- `crates/knowledge/docs/design/methodological-knowledge.md`, new `##precision-and-discretion`, in the context of the whole area (especially `##value-of-guidance` and the 745094b77 table of pressures).
- `crates/methodology/docs/design/investigation-and-review.md`, new "What warrants asking for a repair?", read with the 745094b77 subsection before it.
- `crates/methodology/docs/grounding/workflow-experience.md`, new owner-report entry, read against the file's stated conventions.

Then compared with:

- `target/disc-exchange.txt` (the assistant's proposal plus Q853–Q856 and the owner's answer only).
- Delivered methods: `author.md` and `review.md` (installed and bundle copies; they match apart from the `%%` source comments), plus related passages in `author.md` ("What supports the proposal?"), `references/foundations.md`, `implement.md`, `plan.md`, `record.md`.
- Premises: `docs/principles.md` (`responsibilities-and-techniques`, `tools-and-judgement`), `docs/assumptions.md` (`independent-engineering-judgement`), `crates/methodology/docs/design/instruction-delivery.md` (`##instruction-admission`, `##configured-workflow` references), `crates/methodology/docs/grounding/goal-standard.md`.
- Historical evidence: `rejected.md` at 04ff0c3a9 (the commit that the grounding file's convention names) for `spec-plus-detailed-plan`.
- The plan `docs/plans/engineering-knowledge/authoring.md`. It is also modified in the working tree, though the session's initial status snapshot did not show it.

I did not run gates or checks, generate the handbook or verify that slugs resolve. I did not read other reviewers' reports or any part of the session transcript beyond the exchange file. I do not know whether a history export of the discussion is planned.

## Overall judgement

The durable record is mostly faithful and careful. It keeps the owner's experience apart from what that experience proves (the grounding entry and the closing paragraph of `##precision-and-discretion` both decline to claim an improvement). It reframes the assistant's historical assertion ("we made a mistake during the previous refactor…") as a general mechanism and not as an unsupported historical claim. The four-way table and the contradiction remedy follow the exchange closely, and the plan records Q853–Q856 and a lead for design and planning. A successor could understand the distinctions.

A successor would find it harder to **preserve** and to **challenge** them. The record says little about what the earlier workflow achieved and must not be lost. It leaves out the premise the approach depends on, and it gives a single unexamined explanation for the owner's observation. Two existing handbook passages still state the old ambiguity criterion, so readers now get inconsistent standards.

## Findings, most consequential first

### 1. What the earlier workflow protected, and must not regress, has no durable home

The owner gave a two-sided assessment. The old workflow "guaranteed very well that the discussed design was fairly complete at least on the surface aspects, and that the implementation was aligned with the design". The owner called this "much less guaranteed in a bare project (even not at all as soon as the project lasts more than a few days of agentic work)". The loss of flexibility was "bothering" them. The owner's closing belief was that the new shapes give freedom "without compromising on quality and capabilities".

The durable record keeps only half of this:

- `##precision-and-discretion` opens with "A method can keep implementation aligned with the agreed design yet give little help…". That presents alignment only as framing. Its closing sentence ("adapt while preserving what the design achieved") refers to the design of the work, not to the methodology's past strengths.
- The grounding entry records the strength but drops the baseline: alignment degrades in a bare project within days. That comparison is what makes the protection valuable, and it is the counterweight a successor needs before loosening prescriptions further.
- The explicit lead "Keep both concerns in view when recovering design, planning and review" is in the **plan only** (`authoring.md`, "What to preserve when circumstances change"). It will vanish when the plan retires.

**Consequence:** a successor who extends discretion could read the record as one-directional ("compulsion hurt adaptation"). They would have no stated criterion for noticing that alignment or design completeness had regressed. The owner's closing claim is also a hypothesis ("I believe"), and the record does not say which observation would confirm or refute it.

**Suggestion:** say in the design subject that the approach must keep the alignment and completeness gains, and name both observations for real use: adaptation when review uncovers a defect, and alignment kept over multi-day work. Add the bare-project comparison to the grounding entry as the owner's report.

### 2. The approach depends on a stated assumption it does not cite

The closing paragraph of `##precision-and-discretion` says "This approach asks more of the reader's reasoning." The owner made the same point ("expects considerable cognitive reasoning of the reader"). The project already states this premise as `assumption@independent-engineering-judgement` (`docs/assumptions.md`). That assumption covers recognising when an instruction leaves a choice open, and delegating narrower tasks to less capable agents. It also says that if agents repeatedly miss clear instructions, we should "revisit what the methods leave to them".

The new subject neither cites the assumption nor deals with its limit on delegation. A worker brief for a less capable agent is exactly where an author might reasonably choose less discretion (and `author.md` covers worker briefs). Without the link, a successor cannot tell when the premise would fail and the balance should shift, and a challenger cannot find the existing revisit condition. Connecting the two is a durable gap of a few sentences.

### 3. Inconsistent standards: two delivered passages keep the "different decisions" criterion

The settled position (exchange §2, Q853, Q855, the 745094b77 subsection and the new review section) is that different actions are an unreliable sign of ambiguity: readers can act alike while disagreeing about obligations, and act differently with both choices legitimate. Still in force, and unchanged:

- `author.md` "What supports the proposal?": "Repair ambiguous wording | Show two plausible readings and where they lead to different decisions."
- `references/foundations.md` line ~70: "When two readings seem possible, show a concrete case where they lead to different decisions."

An author or foundations editor following these would bring a repair that `review.md` now asks to be grounded differently: show how the difference affects the responsibility or the quality of the decision. An author could also miss the same-action case completely. The design subjects do not say whether these passages are superseded or intentionally scoped differently (for goals, "different decisions" may still be the right test, given `goal-standard.md`'s "two readers moving in different directions"). This is a delivered-method inconsistency with a durable side: the design should say whether the review standard applies to goals and foundations as well, or only to methodology.

### 4. The historically dominant case is barely visible in the delivered review method

The 745094b77 evidence: four of the six disputed cases had an intended reading recorded only in a temporary specification, meaning intent was lost in transmission. The old plan text explicitly separated "a missing decision, a decision that failed to reach the reader, and a genuine choice". The design row "Missing design decision — Establish whether the question was settled elsewhere" covers both, and `author.md` handles it well ("Silence alone cannot establish… investigate whether a decision already exists… help the reader find it in time").

In `review.md`, however, the "Missing design decision" example and action concern only an *undecided* question ("Raise the open question…"). "Ambiguous responsibility" says "Establish what the project requires", which does not tell a reviewer to look for a decision recorded in a design or plan that never reached the text. That is the protection the original rule actually delivered. It survives in the design and in authoring, but a reviewer reading only `review.md` (the role-brief route that `##what-can-be-lost-when-guidance-moves` warns about) may not look for lost intent before treating the case as unsettled. Low cost to fix: name the lost-transmission case in an example or action.

### 5. Definitions of precision differ between design and method

- Design: "Precision concerns how clearly readers can tell what the instruction means."
- `author.md`: "**Precision** tells readers where the boundaries of a choice lie."
- Exchange (accepted in Q854): precision about purpose, why it matters, influencing circumstances, alternatives, their trade-offs and unacceptable consequences.

The method's definition is narrower than both. Taken literally, an instruction precise about the *considerations within* the boundary would not count as "precise", but that is exactly the "Precise / Reader chooses" cell the method's own table illustrates. A successor revising either text would not know which definition governs. Also, in the design, "Restricting that range cannot by itself tell someone how to act" overstates: a prescription restricts the range *and* tells someone how to act. The point the table illustrates is that restriction does not make an instruction *precise* (the vague prescribed example still leaves the reader guessing).

### 6. The precision/discretion axis narrowed from responsibilities to techniques

The exchange's matrix used responsibilities as examples ("Obtain independent review before integration" was precise with little discretion; "Perform all necessary verification" was vague). The design and method tables label the axis "Technique prescribed / left to the reader". Discretion also concerns the scope of a responsibility: whether an outcome is owed in a given case. That is the subject of the "Ambiguous responsibility" row and of the goal-standard parallel. The narrowing is defensible for the authoring example, but the design subject should keep the general claim, because Q854 was accepted as a general property of methodological knowledge.

### 7. Existing internal and external grounding goes unused

The exchange pointed to `goal-standard.md` as an earlier, domain-specific statement of the same distinction ("We had established a similar distinction in one domain without generalising it"). That file contains read sources directly relevant here: ISO/IEC/IEEE 29148 keeps *unambiguous* apart from *appropriate*; i\* goal dependency vs task dependency ("It is up to the participant how to attain that goal"); and commander's intent (purpose and end state, method only to clarify). `##precision-and-discretion` rests purely on reasoning and cites none of it. A successor challenging the concept would not know that outside fields reached the same distinction, or that the project's own goal standard uses an ambiguity criterion that now needs reconciling (see finding 3). Add a pointer.

### 8. The grounding entry breaks its file's sourcing convention and is hard to trace

`workflow-experience.md` says that, unless another source is stated, each item names a file and subject at 04ff0c3a9. The other "Owner reports" items cite `(rejected.md, …)`. The new entry says "In the discussion of precision and discretion" with no date, commit, question numbers or file. It also leaves "the earlier workflow" unidentified (presumably the v0.12.0 skills, given the comparison with "sessions outside knowledge architect"). The plan cites Q853–Q856, but the plan is temporary. No history export exists on this branch (`git log --all -- '.knowledge-architect/history/*'` is empty), even though `record.md` says to "normally preserve the useful exchanges from a substantial design discussion". I cannot tell whether an export is planned. If none is made, the owner's own words, including the hedges in findings 1 and 9, survive only in this one paraphrase.

### 9. Smaller fidelity points in the paraphrase

- "At least on the surface aspects" was the owner's hedge on how complete the old designs were. The grounding turns it into "helped cover the outward behaviour of a design". The plan says "Design discussions covered the intended behaviour thoroughly", which reverses the hedge. Plans are temporary, but the plan currently states the opposite of the owner's qualifier.
- The owner linked the lower reasoning demand of the old skills to "making every thing compulsory". The record rightly does not claim that caused the loss of adaptability. Still, the closing paragraph of the design offers one mechanism (compulsory steps hide the premise for stopping) and no alternatives. Instruction volume competing for attention (`##instruction-admission` already discusses this), rigid treatment of plan detail, or task differences could also explain the observation. A challenger would benefit from seeing these named as rival explanations.

### 10. Missed corroborating history: the earlier report of plan snippets forced into code

`rejected.md` at 04ff0c3a9, `spec-plus-detailed-plan`, records the owner's earlier report that implementers "force such a plan's untested snippets into the code at any cost and copy their comments verbatim". It already appears in the same "Owner reports" list. It is an earlier, independent observation of the same rigidity, and its delivered remedy survives in `implement.md` ("Adapt a mistaken example while preserving intent", "A working example in the plan is illustrative"). `##precision-and-discretion` links to neither. The link would show a successor that the concern has more than one source and that existing protections already respond to it. Both reports are owner accounts without counts, so the link strengthens the case without quantifying it.

## Examples: do they explain the distinctions?

- **Review table (single specialist-review scenario):** good. Holding one scenario fixed lets a reader contrast all four rows. The required/recommended contrast also teaches the same-action case together with the paragraph before it.
- **Author tables:** the vague/precise × author/reader grid works. The oracle example for settled/judged/unresolved is strong: it shows that authority to choose a test settles nothing about a reproducibility commitment, and it ties back to the design. One subtlety is worth keeping: whether equivalence was a means (an oracle) or a commitment (reproducibility) is precisely the unresolved question, and the example handles that correctly.
- **Design `##precision-and-discretion` "careful optimisation can preserve an existing defect":** this is a constructed illustration with no historical source that I found. Placed right after "The owner reported…", it could be read as part of the owner's experience. A word marking it as hypothetical would prevent that.

## Durable gaps versus details properly left in methods or plans

Durable gaps (design or grounding):

- findings 1 and 2 (what to preserve, and the premise and its revisit condition);
- whether the review standard extends to goals and foundations (part of 3);
- general scope of the axis (6);
- outside and internal grounding (7);
- traceability of the owner report (8).

Properly held in methods or plans:

- the specific examples;
- the "keep both concerns in view when recovering design, planning and review" lead (fine in the plan for now, but its underlying commitment should reach design before the plan retires);
- the wording repairs in `author.md` and `foundations.md` (3);
- the lost-transmission example in `review.md` (4).

## Uncertainties

- I did not verify that the new slugs and references resolve, or that generated output matches. That was outside the brief.
- "Earlier workflow = v0.12.0 skills" is my inference.
- Whether `foundations.md`'s "different decisions" was intended to stay as the goal-specific test is unknown. It may be deliberate.
- Whether a history export of the discussion is planned is unknown.
