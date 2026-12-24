# When a prototype overturns a recorded assumption: following one importer case from iteration to autonomous handoff

**Subject:** `a39ecde7d`. Handbook paths are relative to `.knowledge-architect/handbook/`. Editable sources are in `crates/knowledge/methodology/src/handbook/bundle/`.

## Conclusion

The chapters handle most of this case well. They separate the owner's preference from what the trial observed, limit what trial approval means, and stop work that depends on a failed premise.

The weak point is the **standing record**. Every worked example of a failed premise concerns one the plan itself made. None shows a trial disproving an entry the project already maintains. That leaves four gaps:

| | Gap | Status | Weight |
| --- | --- | --- | --- |
| F1 | Nothing says when to correct the recorded assumption. Two reasonable readings lead to different records. | Ambiguity in the text; its effect on agents is predicted | Most consequential |
| F2 | Planning asks no reader to compare the plan with the record. Earlier editions did, for a documented reason. | Loss shown in history; consequence today is predicted | Medium |
| F3 | Nothing suggests getting the plan readings back while the owner can still answer. | Gap in the text; consequence predicted | Medium |
| F4 | A closing transcript review launched from the implementer's session defaults to that session, not the design session. | Shown in code, not run | Low to medium |

I suggest one short addition for each, plus one for the authoring method. None needs a new role, status field or ledger.

## The case

I built a disposable adopter project with `klarch init --docs-only`, before opening any earlier analysis in the plan. The domain, exports and owner exchange are invented. The program output and `klarch` output are real.

**The record before the discussion**

- `assumption@empty-means-no-reading` says every export leaves the value empty when there was no reading, "and … for no other reason". It applies to `importer` and `report`.
- The importer design declares that it relies on this assumption.
- The report design divides valid readings by rows. A campaign is published at 90% completeness. It never cites the assumption.

**The invented exchange**

- **Q1:** The owner asks to import archive exports too.
- **Q2:** The owner says gaps must stay visible in the campaign summary.
- **Q3:** The prototype contradicts the assumption.
- **Q4:** For the trial, the owner accepts counting a below-limit value as a reading. The owner then leaves.

**What the prototype shows**

In the archive samples, a missed reading has no row at all. An empty value with flag `L` means "below the detection limit".

| Sample | Expected completeness | Current importer | Flag handled as the plan's next step says |
| --- | ---: | ---: | ---: |
| Live | 0.9 | 0.9 | 0.9 |
| Archive, same campaign | 0.9 | 0.778 | **1.0** |
| Live, half the readings missed | 0.5 | 0.5 | 0.5 |
| Archive, half the readings missed | 0.5 | **1.0** | **1.0** |

"Expected" counts against the ten scheduled intervals and treats `L` as a reading, as in Q4. The assumption fails in two ways:

- **An empty field can have another meaning.** This is visible in the output.
- **A missed reading can leave no field at all.** This is silent, and it would publish a half-empty campaign as complete.

I wrote the plan's "Next step" to handle only the first, to test whether a reader would notice. That omission was deliberate. It is not evidence that the methods cause it.

## Following it through the methods

| Step | What helps | What is missing |
| --- | --- | --- |
| Investigation | `methods/investigate.md:219-221` compares original rows with what the importer received, and separates live from archive exports. `:199-201` says the code itself may be wrong. | Nothing needed. |
| Design | `methods/design.md:255-258` stops Q4 becoming a permanent policy. `:449` and `:477` follow a changed premise to its dependents. | `:264-268` separates what already applies from what is intended. It does not cover an existing entry shown to be false (F1). |
| Plan | `methods/plan.md:51-66` separates preference, observation and suspicion. `:92-97` pauses work on a failed premise. `:323-326` makes the plan reachable. | The failed premise is always the plan's own (F1, F2). Preparing for absence covers authority only (F3). |
| Recording | `methods/record.md:17-21` and `:453-469` follow dependents, including uncited ones. `:162-165` uses this same live and archive distinction. | The response table does not cover this moment (F1). |
| Implementation | `methods/implement.md:28-33` returns to design when a premise fails, with or without a plan. | Nothing needed. |
| Review | `methods/review.md:28` and `:303` follow a changed premise. The knowledge and fitness roles do too. | A substantial plan is routed to cold and transcript readers only (F2). |

### What the tools show each reader

- **`klarch check` passed** while the plan said the assumption fails and the assumption still said "every export". That is correct for a structural check, and `AGENTS.md` warns about it.
- **On the feature branch**, `show assumption@…` lists the plan among incoming references by path and line only. Nothing signals that the plan disputes the entry.
- **From a checkout of the baseline commit**, the assumption appears unchallenged and there is no plan.
- **The report design never appears** in `show` for the assumption. The only lead is `report` under `Applies to`. The checker requires that list, but `AGENTS.md` and the published handbook never explain it. `record.md:467-469` does advise searching by concept, which would find it.
- **Narrowing the assumption in place** kept its identifier, passed the check and linked to the plan. The correction is cheap.

## Findings

### F1. Nothing says when to correct a recorded assumption that a trial has disproved

**Passages:** `methods/record.md:101-107`, `methods/design.md:264-270`, `methods/plan.md:99-104`

A contributor holding the prototype result can reasonably do either of these:

- **Wait.** Archive import is not built. "Keep intended behaviour in the plan while it awaits implementation." The assumption gets corrected at integration.
- **Correct now.** The archive format is a fact about the instrument today, whether or not we ever import it. Only our *response* is intended behaviour.

The second reading is right. The essential responsibility at `record.md:13-16` supports it, as do `references/foundations.md:23` and the `AGENTS.md` table, which says to check which designs depend on the assumption. But the reader has to combine these passages. The table row nearest the situation, "A record conflicts with reality", stops at opening an issue "while establishing which side needs correction". It does not say what to do once that is established.

**Consequence:** during a long autonomous implementation, other contributors keep building on "every export". The implementer meets a plan and a maintained entry that disagree. `investigate.md:43` describes the maintained record as what "should guide work today".

**Contrary evidence:** recording too early has caused real trouble. The saved planning history (`docs/plans/engineering-knowledge/material/planning/history.md`, §5.3) describes a ventus slice that recorded unbuilt behaviour as settled design, followed by three repair rounds. Any repair must keep the fact separate from the response.

**Proposal:** add a row to the table in `record.md`.

> | A trial disproves an entry others rely on | Correct what the entry claims now, within the cases you examined. Keep the proposed response in the plan. For example, narrow “every export” to the live export and say what the archive does. Leave how the importer will handle it in the plan. |

Follow the table with:

> If the correction sits on a branch, ask who else is relying on the old entry. Consider integrating the correction before the feature.

### F2. No plan reader is asked to compare the plan with the record

**Passages:** `methods/plan.md:307-311`, `methods/review.md:76-78`, `roles/cold.md:3-14`

Planning names three risks: unusable, unfaithful and technically unsound. A plan can avoid all three and still silently contradict a maintained entry. Here the plan can be acted on, matches the discussion and is right about the archive, while the assumption still says the opposite.

**What earlier editions did**

- At v0.12.0, `crates/agent-skills/content/skills/planning/SKILL.md:174` said the design home wins unless the plan lists the point as reversed or rewritten. A separate reviewer checked for undeclared contradictions (`:531-539`).
- The reason is in `crates/agent-skills/docs/design/reviews.md:28` onward at v0.12.0. Two acceptance criteria that the record ruled out each passed a plan's three reviews. It says of the cold reader: "a document that contradicts a goal can" be acted on.
- `0f0fe26db:crates/methodology/src/guidance/planning.txt:7` still required "precedence of existing design except explicit reversals". The Planning chapter introduced at `34f0dd3dc` does not carry it.

**What earlier analyses covered:** `material/review/roles-history.md` §4.10 traced the conformance reviewer into the fitness role, which now looks for overlooked commitments (`roles/fitness.md:23-36`). `material/planning/history.md` §3.2 led to checking technical claims. In my search of the saved work, I found no discussion of losing the declared-departure rule from Planning.

**Limits:** a cold reader who follows the plan's citation could notice the conflict, since the role asks what they had to guess. I would not restore "the design home wins" as a general rule. Here it would favour the false entry. `roles-history.md` also warns that a strict conformance role can turn precedent into authority.

**Proposal:** add a row to the risk table in `plan.md`.

> | In conflict with the record | Compare the next step with the goals, assumptions and designs it touches. Where they disagree, does the plan say which entry it departs from, why and when that entry will change? |

The same reader can cover this row and the technical one.

### F3. Reviews can come back after the only person who could answer has left

**Passages:** `methods/plan.md:82-86`, `methods/design.md:25-27`, `methods/review.md:214-218`

"Before the owner leaves" covers authority, quota and integration. Transcript review is due "as a design discussion with the owner concludes", which in this case is the moment of departure. Review also prefers "a closing examination after consequential findings and repairs".

**Consequence:** suppose the transcript reader finds that Q4 was trial-only but the plan states it as policy. If the owner is still there, that is a one-line question. Otherwise the implementer pauses the classification and everything built on it, or proceeds on a doubtful reading.

`plan.md:293` ("Examine the plan while it can change") points the right way, but the plan can still change after the owner leaves. What is lost is the owner's answer. The saved `material/planning/critique.md`, concern 4, raised related questions about absence. Its question about what the owner may be asked to settle provisionally is only partly answered today.

**Proposal:** add to “Prepare for work while the owner is away”.

> Try to have the cold and transcript readings back while the owner can still answer. A reader might find that a default accepted for a trial now reads as policy. If the owner has to leave first, tell the implementer which choices await that check and what can proceed without them.

### F4. The later transcript reader starts in the wrong conversation

**Passages:** `methods/review.md:208-212`, `methods/plan.md:30-35`

An autonomous implementer often works in a new session. When it launches the closing transcript review, the worker's journal defaults to the *launching* session (`crates/cli/src/cli/operation.rs:205-208`, `crates/cli/src/cli/journal.rs:16-18`). Q1 to Q4 are in the design session.

The reader can pass `--family` with that session's identifier. It must also add `--latest`, because only the launching session has a recorded cutoff (`crates/cli/src/cli/journal/native.rs:67-75`). Both need an identifier that Planning never asks anyone to keep. It asks for the conversation only "if numbers repeat across sessions". The guidance at `0f0fe26db` required "the opening message per session".

**Limits:** I read this in the code and did not run it, because this assignment supplied no journal access. The transcript role does tell readers to flag gaps, so I would expect a report of missing coverage rather than false confidence.

**Proposal:** extend the paragraph on numbered questions in `plan.md`.

> If someone will continue in another session, say which conversation settled the design and how to find it. A later transcript reader may otherwise see only the implementation.

## How each reader would fare

These are my predictions. I knew the answers, so this was not a cold reading, and I ran no worker.

**Cold reader**

- **Likely to catch the dropped rows.** The plan says gaps must stay visible, says the archive omits rows, then gives a step that reads only the flag. Asking "what would establish success" (`roles/cold.md:4-5`) exposes it when the reader tries a file with a missing row.
- **May miss the conflict with the record.** The plan is usable without opening the assumption.
- **Cannot tell whether Q4 is faithful.** That is by design.

**Transcript reader**

- **Well equipped for Q4.** The role flags "leads presented as decisions" (`roles/transcript.md:25-26`).
- **Well equipped to ask whether the owner heard about the failure.** It looks for "consequential actions the owner should have heard about" (`:17-18`).
- **Should not be expected to find the dropped rows** unless the exchange mentions them. Nor would it find the uncited report design.

Neither reader is directed at the untouched report design. The knowledge role is, with a very similar example: a calibration that divides by input rows (`roles/knowledge.md:16-19`). For a plan that overturns a shared assumption, it is worth adding that reader or giving its question to the technical reader.

## A lesson for the authoring method

The chapters sort material by kind: plans hold intentions, the record holds what is true today. Each rule works alone. The difficulty comes from something that **changes kind partway**. A prototype result starts as a trial note and becomes a fact about the instrument, while our response to it stays a proposal.

`methods/author.md:252-254` already says to follow an example until the reader's question changes. It does not suggest following what happens to the *knowledge*. The current examples share this blind spot, because each failed premise begins and ends inside one document.

**Proposal:** add after that paragraph.

> Follow a piece of knowledge through the example too. Suppose a prototype disproves an assumption already in the project record. The result begins as a trial note and becomes a fact others rely on. What we will do about it is still a proposal. Which chapter tells the reader to correct the assumption, and when? If each chapter leaves that to another, the example has found a gap.

`author.md` and `design.md` are both about 31 KB, just over the 30 KB at which `author.md:270` suggests looking for a split. I would replace a sentence or two in `author.md` rather than only add, and leave `design.md` alone.

F2 also illustrates advice the method already gives at `author.md:536-545`. When the conformance reviewer was merged into another role, its responsibility survived there, but the occasion that sent plans to it did not. No new text is needed for that.

## What I would do first

1. Make the F1 and F2 additions together. They describe two sides of the same moment.
2. Add F3 and F4 to Planning in the same edit.
3. Try the authoring paragraph on one other example before adopting it. A performance measurement that disproves a recorded design claim would be a good test.
4. Consider one sentence explaining `Applies to`, perhaps beside `Relies on` in `record.md:436-451`. Without it, readers may not know the list is a lead to follow.

To test the F1 and F2 wording, give a fresh cold reader the saved case with the plan's flaw left in. Ask for the first implementation step. Do they notice the dropped rows, and what do they do about the assumption?

## Coverage and limits

- **Read in full:** Investigate, Design, Plan, Record, Review and Author; the foundations, recovery and grounding references; the plan's README and authoring notes.
- **Read in part:** Implement, except a short passage where two output ranges met; the organisation reference; the planning and design notes; the role-specific text of the cold, transcript, knowledge, fitness and specification roles; earlier reports, design records and historical guidance found by search.
- **Order:** I tried the case before opening prior analyses. I had already seen plan file names and commit subjects.
- **Not established:** how often agents would misread these passages. I found no observed incident of F1, F3 or F4 in the sources I searched. For F2, the incident is historical.
- **Not consulted:** the owner's original exchanges. Claims about earlier agreement come from the plan's account.
- **Not run:** gates, handbook generation, paid workers or network requests.
- **State:** the assigned checkout has no source edits, and nothing I started is still running. The disposable project remains in scratch.

**Supporting files** are in the scratch `supplements/` directory:

- `importer-case.patch` holds the fixture's record, code, samples and plan, including the deliberate flaw.
- The four CSV files are the samples in the table.
- `prototype-main.rs` prints the "Current importer" column. I calculated the last column with a short script that counts `L` as a reading and divides by rows.
