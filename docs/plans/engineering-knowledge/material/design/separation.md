**Read-only review of the staged diff against HEAD d633111e9: no blocking defect.** The method is usable, and it carries Q1126 faithfully. Fix finding 1 before relying on the architecture example; finding 2 has the same cause. The rest are small.

## Findings

### 1. The example's outcomes don't clearly place its own second log (demonstrated gap, medium)
`references/architecture.md:18-27, 59-62`

I worked through the two logs as a developer:
- **Log A:** start, reply, clean exit. This is Delivered.
- **Log B:** start, progress, clean exit. The rule calls "conflicting or incomplete evidence" unresolved. Log B is neither: if the log is complete, it establishes that no answer came.

The table offers only Delivered or Unresolved, so two developers could differ. One files B under Unresolved, the other adds a "finished without a reply" outcome.

**Consequence:** B and a truncated log share a row, and the comparison is told to "Defer" both. Further evidence could settle the truncated log, but not B. `methods/design.md:396-398` uses this kind of outcome to decide whether to retry, where the difference matters most. An attempt that may still be running risks a duplicate paid launch; one that finished without answering does not.

The edit also deletes the old Model row's "Distinguish an unknown outcome from a confirmed failure". The effects example still separates "failed" from "can no longer be established", but only for launches.

**Possible repair:** add a third outcome, or say that this caller deliberately merges the cases and that a retry decision would need them apart.

### 2. "Unresolved with observations" makes callers reconstruct the decision (credible risk, medium)
`references/architecture.md:62, 75-76`

The command must "Explain the gap", and the reader is asked whether the result shows why two final replies block the comparison. As sketched, the result carries only observations. The renderer would have to count replies or notice a missing exit again.

That conflicts with the Outcome question at `methods/design.md:392` ("without reconstructing the decision") and with keeping such judgements in Logic. A developer may notice at the "Try" step, but the text offers no answer.

**Possible repair:** have Unresolved carry a reason alongside the evidence.

### 3. The redesign silently drops incremental output (risk, low to medium)
`references/architecture.md:11-13, 45-47`

The original command "prints each reply as it arrives". The sketch reads everything, assesses it, then displays. For a live log, the user loses progress until the end. The example neither says this is acceptable nor shows progress display continuing beside the final assessment. Saying the log is already complete would also settle it.

### 4. Plan navigation is stale (demonstrated, low)
- `docs/plans/engineering-knowledge/README.md:46` still starts Design at D2, separating decision from effect, with "Applying architectural techniques" as later discussion. The updated text above it says that is covered and coherence comes next.
- `docs/plans/engineering-knowledge/design.md:372-373` still lists the same question for a later round.
- `docs/plans/engineering-knowledge/design.md:197` says "Use Model, Input, Logic and Render", omitting Outcome. The new Q1125–1128 section gives Outcome equal prominence.

### 5. The Q1126 clarification has lost its attribution (low)
`docs/plans/engineering-knowledge/design.md:222` states "One value can play several roles" without saying the owner supplied it. Nearby sections do attribute owner contributions. The reasoning in `participation.md:213-220` is sound, but a later editor can't tell that it reflects an owner correction.

### 6. Wording (low)
- **`methods/design.md:409-411`** promises a design testable "without starting a worker". The routine only reads a log, so it never needed a worker. The gain shown is testing "without opening a file".
- **`references/architecture.md:100-101`** says that reading the log and writing a report "already separate effects from the delivery decision". Those are the effects; the sketch is what separates them.

### 7. Placement of the design subject (opportunity)
`##separating-responsibilities` sits under "Design discussion with the owner", in the area "Who decides and who verifies". Its question is about software structure. Handbook source comments lead maintainers to it, but someone browsing the design map would get little hint.

## Challenges the work withstood
- **Q1126:** both chapters present the names as roles relative to an operation. The delivery value is explicitly an outcome, a model and an input at once, and the text warns against a type per name. The architecture introduction still disclaims any crate or directory structure.
- **Nearby simple case:** a direct read can suffice, a trivial selection can stay inline, and Action/Backend/Event is reserved for decisions that depend on an interaction. The advice doesn't force machinery.
- **End of Design:** ending the discussion now has its own level-two heading, so it no longer reads as part of choosing iteration or handoff. That choice is also no longer nested under "Keep the discussion coherent". The old stopping conditions survive, and the short-trial advice sits with the choice it informs.
- **Record:** it explains the problem, the cost of extra types and the limits of simulated events. It claims no observed benefit, and the plan leaves practical value open in an issue that exists.
- **Publication:** the published Design chapter differs from its source only in maintenance comments and resolved links. The architecture chapter differs only in comments.

## Coverage limits
- I had your summary of Q1126 but not the transcript, so I couldn't check the other Q1125–1128 attributions.
- I saw the diff before trying the example, so this was not a cold first reading.
- I worked the example on paper and implemented nothing.
- I ran no gates, `cargo klarch check` or generation. I confirmed the new citations' targets by reading files, not with the checker.
- I read the recording method only in part, and did not review the unchanged architecture examples in depth.
