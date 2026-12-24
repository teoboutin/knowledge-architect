I found no defect that makes the staged change unsafe to use, but there are three consequential problems and one lesser risk. The published texts match their sources. The line numbers below refer to the staged tree.

## Findings

### 1. The timing advice sits where a contributor arrives after the moment it describes
**Demonstrated from the delivered text. How often it matters is unknown.**

- **Passage:** `.knowledge-architect/handbook/methods/review.md:10` teaches the reader to seek scrutiny while a choice is still cheap to change. Its own example is choosing one representation before building several importers.
- **Case:** a contributor makes that choice during design, with no written plan. Nothing they have read sends them to Review:
  - `AGENTS.md:196` names integration as the only occasion for independent review.
  - The catalogue entry at `AGENTS.md:245` applies when "arranging or carrying out" a review, so the reader must already have decided to have one.
  - `design.md` never mentions review. Its "independent challenge" at line 86 points to Investigate and concerns missed consumers.
  - `implement.md:116` raises review only once checks can run.
- **Partial cover:** `plan.md` does say to use independent judgement while direction can change, so work with a plan gets the cue.
- **Consequence:** the new design text says contributors may wait "if the only visible occasion for review is integration" (`investigation-and-review.md:455`). For work without a plan, that is still what they see.
- **Intent:** the plan asked for the explanation "in Review" and defers mergeable steps to planning. It doesn't mention this missing cue, so it may be an accepted interim state. If so, the plan should say so.

### 2. Specification review was meant to widen, but its route narrowed
**Demonstrated mismatch with the stated intent.**

- **Before:** Review offered the role "for a specification", and the role worked from "the applicable specification".
- **Now:** `review.md:57` offers it "for a standard or published algorithm". The role opening lists only a standard, a subset of one, or an algorithm from a paper.
- **Intent:** the plan says the role "*extends* to technical descriptions and scientific papers" (`docs/plans/engineering-knowledge/review.md:495`).
- **Case:** a project implements a vendor's instrument format description or its own written protocol. Neither is clearly a standard or a published algorithm. A dispatcher could reasonably conclude the role doesn't apply and lose the reading made before seeing the code.
- **Uncertainty:** "It might promise" can be read as giving examples, and the role's techniques would still work. The harm is mainly in choosing the reader.

### 3. The durable design record drops the evidence for the timing advice
**Knowledge at risk.**

- **Plan:** `planning.md:291` records that the owner *observed* review tied to integration encouraging more mergeable slices, just to get earlier feedback.
- **Design record:** `investigation-and-review.md:455` presents this only as something that "may" or "can" happen, with no source.
- **Consequence:** once the plan is retired, a maintainer can't tell this came from experience. They could treat the section as speculative and remove it, or restore review-driven slicing. Neighbouring subjects do keep owner observations and their limits.

### 4. The specification role doesn't say how to learn the scope without reading the interpretation
**Credible risk, lower consequence.**

- **Passage:** the reader must first establish what the project claims, including any subset or adaptation. They must then derive expectations before reading the project's "detailed interpretation".
- **Case:** the subset is stated only in the design subject that also explains the chosen reading. Opening it exposes the answer. Skipping it means deriving requirements the project never accepted.
- **Gap:** the role names no way out, such as asking the caller for the scope. Review's bullet doesn't tell the dispatcher to supply the claimed relationship, version and scope. Its general advice to provide "constraints and primary sources" partly covers this.
- **What would settle it:** a trial on a project whose departures are recorded only beside their interpretation.

## Challenges the change withstood

- **Checks before review:** removing "the implementer should run normal checks first" from the opening loses nothing. The duty remains in Review's timing section, `implement.md:116` and Contribute. Contribute limits its strict version to *final* review, so early review doesn't conflict with it.
- **Early review replacing final review:** Review and Contribute both still require coverage of the integrated result.
- **Fitness:** the old concerns survive, including excluded cases, doubtful goals and owner rulings. An earlier decision isn't treated as binding merely because it exists.
- **Architecture:** the old questions survive. The warning about hypothetical requirements is balanced by concrete sources of change and by the cost of scattering a responsibility. "Opportunity issue" matches an issue kind in the recording method.
- **Scientific soundness:** the role, Review and the design record agree that fidelity to a paper doesn't establish that its mathematics is sound.
- **Changelog:** the existing "Complete refactor" entry under `Next release` plausibly covers this change.

## Coverage limits

- I read the full staged diff, the three roles, Review, Contribute, Author, Design, Plan, the architecture reference and the whole changed design file. I read only the parts of Implement, Recording and the two plan documents that bear on this change.
- I used the three roles by applying their techniques to this change. I didn't run them on a real code change, standard or paper, so I can't say whether they improve reviews.
- I compared published files with their sources, but saw no actual worker prompt or runtime instructions.
- I ran no gates or `klarch check`, so citation validity is unchecked. I also didn't verify the plan's claims about thaum or v0.12.0.
- I read the diff, including the design rationale, before the full role texts. My reading of the roles was therefore not a fresh one. I opened Q1100–1104 only after forming findings 1, 2 and 4. Finding 3 came from that comparison.
