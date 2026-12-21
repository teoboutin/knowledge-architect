**Verdict:** I found no false statement in the two changed design subjects. The main risk is what gets lost when the plan retires: finding 1 is the clearest gap, and findings 2 and 3 leave a future contributor without reasoning the project already settled.

I judged the index at design blob `94a155515`. The staged text changed while I was reading, and the final versions I compared are listed under Coverage. "Design" below means `crates/knowledge/methodology/docs/design/investigation-and-review.md`.

## Findings

### 1. The need-test warning has lost its incident, and the surviving citation points to the wrong commit
**Type:** demonstrated provenance gap, with a credible maintenance risk.

- **What the text says:** Design lines 612–614 say that testing whether each sentence changes an action "can remove the explanation of why a reviewer is there". It reads as a hypothetical, with no source or citation.
- **What happened:** Commit `1fb77ccdc` deleted "You are one axis of a review, focused on a specific scope." from seven agent files while applying the need test.
- **Where the evidence is now:** I found the incident described only in the plan's `material/review/roles-history.md:561`. It credits the removal to `6f6916936`, but that commit only adds the agent-text reviewer without the sentence and mentions the seven others.
- **Consequence:** Someone could bring back a per-sentence test and dismiss this warning as speculation. Once the plan retires, they would have to find the commit again, starting from a wrong pointer.
- **Limits:** `design@knowledge@value-of-guidance` explains the need test using a different deletion, and this passage doesn't cite it. The removal is proven; harm to reviewers is not. The study says the owner later noticed the missing context, but I didn't check that private transcript.

### 2. The table of specialist techniques doesn't say it is optional
**Type:** risk of lost intent.

- **What was settled:** Q1088–1091 says the examples are choices, and that "turning them into a compulsory battery would encourage attacks chosen to fill a report" (plan `review.md:399–402`).
- **What survives:** The design table (lines 488–492) has neither the caveat nor its reason. My searches for the idea outside the plan found nothing.
- **Partial cover:** The shared brief says "Choose the approaches that could change your judgement". That protects today's reviewer, but doesn't tell a maintainer why.
- **Consequence:** A maintainer who sees a skipped row could reasonably make the table mandatory. The study records the earlier cost: adversarial work in thaum reached 327 refusal sites across 30 files. I didn't check that figure at its source.

### 3. "What warrants a specialised reviewer?" doesn't answer its own question
**Type:** demonstrated gap between heading and content.

- **What the section gives:** It explains what three roles look for, then says to assign distinct readers "when the risks justify the cost" (line 497).
- **What is missing:** The plan has usable criteria at lines 47–49:
  - one reader needs information another must initially lack
  - the scope exceeds useful attention
  - an independent second route can challenge a shared assumption
  - specialist expertise matters
- **Partial cover:** The first is implied by the cold-reader discussion. The review method gives examples of splitting work, but I found no general statement of the four.
- **Consequence:** Take a project deciding whether to add a security reviewer. The new authoring section helps it describe what that reader could find, but not whether a separate reader is worthwhile. The three-row table could also suggest that the other shipped roles lack justification.

### 4. The reason for shipping the instructions role leaves out the serious alternative
**Type:** missing reasoning; the decision itself is settled by Q1096–1099.

- **What the text says:** Design lines 606–610 argue against leaving the techniques with the dispatcher.
- **What is missing:** The historical study recommended starting with a role local to this project, because most consumers seldom write agent instructions (`roles-history.md`, §4.12 and §10). This change also removes the plan's comparison of a dedicated role with assigning method sections.
- **Consequence:** Someone trimming the handbook could raise "few adopters need this" as a new argument, without learning that it was considered.

### 5. It is unclear who decides when to derive independently
**Type:** open question, lower consequence.

- **Mismatch:** Q1092–1095 calls derivation "a technique available across roles". The correctness role now offers it only "if the assignment calls for" it, and the selection advice is in the dispatcher's method.
- **Design wording:** Lines 516–522 don't say whether a reviewer may choose it unprompted.
- **Consequence:** A correctness reviewer with a general assignment may read the author's tests first and lose the chance. The section on the instructions role criticises this same dependence on the dispatcher.
- **What would settle it:** whether assignment-only was intended.

## What held up
- **Moved instruction-review techniques:** the passage, competing-readings and conflicting-requirements teaching survives in the new role. The authoring links now lead there.
- **"Vary a condition":** the wording is gone, but the "nearby case" exercise keeps its purpose.
- **Untouched design consumers:** `authoring-occasion`, `instruction-rationale` and the parent `methodological-knowledge.md` passages on reviewers still agree with the change.
- **Relative-link example:** it is accurate, and `handbook.rs` now adds the file's location to each role.
- **Constructive findings:** the rule that a finding needs no remedy appears consistently in the design, authoring method and shared brief.
- **Dropped finding:** the correctness role and shared brief first disagreed on reading order. A concurrent edit fixed that.

## Coverage
- **Read:** both changed subjects and their neighbours, the staged handbook sources and the plan's `review.md`. I read nearly all of the reviewer-role study; a short stretch of §4.7 was cut off in the output.
- **Final versions compared:** `correctness.md` `a96875038`, `instructions.md` `e4f32e95c`, `review.md` `3cebcc8c5`. For the late edits I read only the differences.
- **Sampled:** the critique, and untouched consumers through searches. "Not found" means those searches, not proof of absence.
- **Not done:** I didn't open the Q1088–1099 conversation, so agreement is judged from the plan's account. I ran no gates or `klarch check`, and didn't compare the generated roles with their sources line by line.
