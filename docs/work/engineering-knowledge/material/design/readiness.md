# Independent review · Readiness in Design and the start of Planning

**Scope:** `git diff --cached` against HEAD `5ab281c02`, read as an instructions review.

**Verdict:** The direction is sound. The table asks about readiness for a specific next step, and the local-variable contrast stops people listing every ordinary freedom. I found no broken responsibility that blocks the change. Findings 1 and 2 are worth resolving before the text settles, because both can change what a contributor does during an autonomous handoff.

## Findings

### 1. The text leaves unclear whether an autonomous start waits for the owner's understanding
**Credible risk, most consequential.** `methods/design.md:553-556`

The passage says an implementer "may be ready while the owner still needs to see" how an algorithm handles uncertain readings. The Autonomous implementation row (line 543) doesn't mention owner understanding. This allows two readings:

- **Start now:** the row is satisfied, and the walkthrough can happen alongside the work.
- **Walk through first:** the owner's chance to influence the choice closes once unattended work builds on it.

The essential responsibility at lines 19-21 and "while the owner can still influence the choice" favour the second reading. However, "separately" and "be ready" invite the first. During iteration the two readings cost little. When the owner is about to leave, the first produces the outcome this chapter warns about, where an explanation arrives after the chance to shape the result.

The text could say that work depending on that choice waits for the walkthrough, unless the owner has delegated it. Independent work can continue.

### 2. An open choice needs a reason and a method, but nobody is named to decide it
**Credible risk.** `methods/design.md:546-547`

The new sentence asks why a choice can wait and how to settle it. The passage at lines 333-335 instead says to settle consequential differences with the owner "or agree who will decide them". A contributor using only the readiness section could leave this note:

> Storage format open. It can wait until the reader exists. Settle it by benchmarking both.

That meets the new test. An unattended implementer could then run the benchmark and choose the format, even if the owner had reserved that choice. The row's "reasons to return to the owner" helps only if the author notices that this choice is one of them. Adding "who will settle it" would join the two passages. The same omission appears in the design record and in the plan note for Q1135–1138.

### 3. The link from Planning doesn't lead a reader to the readiness section
**Demonstrated navigation gap, minor.** `methods/plan.md:50`

"Start with what the design is ready for" links to the top of a chapter of more than 570 lines. The relevant heading is "When can the discussion end?", which doesn't mention readiness. Someone resuming a plan has to search for it or may skip it. Naming the section in the sentence would be enough.

### 4. The trial row doesn't ask what observation would answer the question
**Credible risk, minor.** `methods/design.md:541`

I tried the movement example from `planning.md`. "Learn whether earlier braking feels better, keep replay intact, stop after one route" fills the row. It doesn't say what to compare or who judges the result, so the trial can finish without settling anything. The working note at `docs/plans/engineering-knowledge/design.md:303-304` asks for "an observation to seek". The investigation row comes close with "what different answers would change", but a reader planning a trial may not combine the two rows.

### 5. "In addition" depends on the row above it
**Wording, minor.** `methods/design.md:544`

The last row relies on the reader having read the Autonomous row. Because "several rows can apply together", someone combining it with the trial row can't tell what it adds to. "Everything for autonomous implementation, plus…" would remove the doubt.

### 6. The plan README still sends readers to a readiness question
**Demonstrated defect in the notes.** `docs/plans/engineering-knowledge/README.md:47`

The table lists Design D3 as "How do we know enough to proceed?". The same README now says readiness is covered and directs the reader to Planning P1. In `design.md:410`, D3 actually asks about recurring summaries. That mismatch predates this change, but settling readiness makes the row misleading.

### 7. An earlier proposal now appears under a settled heading
**Attribution risk, minor.** `docs/plans/engineering-knowledge/design.md:294-308`

The paragraph beginning "Judge readiness against the next undertaking" was under "Still to discuss". It now sits under "Q1135–1138 · Readiness", after the agreed summary, with nothing to distinguish them. A later reader could take it all as the owner's agreement. Its trial criterion also differs from the published row: "only an observation to seek and a limit on the cost", with no mention of what must remain intact. Merge what was agreed, or mark the rest as the earlier proposal.

## What held up

| Case tried | Result |
| --- | --- |
| Start a trial | A contributor can set its purpose, protected behaviour and limit. Finding 4 is the remaining gap. |
| Hand over autonomous work | The row matches the closing advice on preparing a plan. Findings 1 and 2 affect the boundary with the owner. |
| Deliberate opening or missing decision | The reason-to-wait test separates them, and the display and variable examples show both sides. |
| End without further work | Corrections, deferrals and leaving things alone remain valid endings. |
| Begin Planning | Describing the next action to the person taking it is usable, and leads naturally into the dependency table. |

- **Design record:** The addition to `plan-lifetime` explains why open choices need reasons and why ordinary freedoms don't. Its citation of `fork-choice-in-weak-form` supports the point about owner participation.
- **Record wording:** "Trying the next undertaking" could be read as carrying it out. Planning's "try describing the next action" is clearer.
- **Published copies:** Both chapters match their sources after removing maintenance comments and substituting links and commands.
- **Heading repair:** The duplicated heading in `planning.md` is correctly fixed.

## Coverage limits

- I read the staged Design and Planning chapters in full, along with the authoring method. I read the relevant parts of the instructions role, repository guide, design records and working notes.
- I had no access to the Q1135–1138 exchange. I can't confirm that the notes reflect what the owner agreed, and finding 7 concerns only how they read.
- The walkthroughs were my own reasoning. No worker was observed using the text, so findings 1, 2 and 4 are plausible misreadings, not observed failures.
- I saw the diff and the author's notes before trying the cases, so this wasn't a cold reading.
- As instructed, I ran no gates, `cargo klarch check` or generator, and made no edits. Citation resolution by the checker is unverified.
