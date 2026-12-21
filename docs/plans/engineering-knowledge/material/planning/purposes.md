**Verdict:** I found no blocking defect. F1 is worth repairing before commit because it sits in the exact case the trial example is meant to teach. F2 and F3 are smaller. F4 is a wording risk.

## Findings

### F1. The model note can release work on an unresolved replay failure
**Demonstrated gap in the example, moderate.** `methods/plan.md:44-61`, bundle source `plan.md`

I resumed the work from the quoted note, with braking settled and landing still open.
- **The failure is never stated.** The note says "check whether replay divergence comes from sampling", but not that replay diverged, in which version or under what input. The surrounding prose only says to check replay "if the game promises" it. A reader can't tell an observed failure from a precaution.
- **The checks are tied to the wrong choice.** Controller input and the divergence check come "before choosing the curve". The next paragraph lets the owner settle braking and a contributor work independently "if they know which interactions with landing to check". Neither open question is carried into that condition.

**Consequence:** a contributor could build on braking that may itself cause the divergence and has only been tried on a keyboard. "Keep the replay invariant" and "explain what later changes must preserve" reduce the risk. They don't say the invariant may already be broken.

**What would settle it:** state whether divergence was observed, and which open questions block braking and which block only the curve.

### F2. The handoff leaves conversion of unambiguous records undecided
**Credible risk, low to moderate.** `methods/plan.md:81-84`

I followed the branch where the unique-target premise fails while the owner is away. Returning to design and leaving disputed links alone is clear, and agrees with Design's advice to pause dependent work. "Testing unambiguous cases" allows two readings:
- Only test them, and convert nothing until the owner returns.
- Convert and commit them, since only disputed links are frozen.

A record containing both kinds of link makes the difference matter, because converting it could leave it partly migrated. The working notes are more specific: "stop conversion of those records" (`planning.md:111`). The chapter narrows this from records to links without saying what happens to the containing record.

### F3. The working notes no longer distinguish settled material from proposals
**Demonstrated, low.** `docs/plans/engineering-knowledge/planning.md`

- The edit removes "Working proposals" from the opening. Sections 2–4 are still open, but only "Next consider" hints at that. "The proposals add ways to choose" survives much later, at line 232.
- "Where to put the choice" (116-123) still proposes putting this teaching in *Decide how to carry it out*. The chapter now puts it in a new section before that. A later editor could move or duplicate it.
- Lines 10-12 still pose the question of recognising readiness for a different undertaking, directly above the entry that addresses it.

This falls short of the chapter's own advice to "replace the tentative proposal with the decision".

### F4. The new opening gives weaker cues for starting a plan
**Wording risk, low.** `methods/plan.md:5-16`

The old text named three recognisable occasions: a decision that must survive an interruption, several people acting on it, and a change that is hard to evaluate as a whole. The new trigger is "someone needs an account they can return to". The table describes what a plan provides, not when the need arises. A lone contributor with a hard-to-evaluate change must infer the occasion from "Evaluation". The heading question and the AGENTS.md catalogue entry partly compensate.

## What held up

- **Partial settlement:** the chapter clearly allows one choice to be settled while another stays open, and does not impose a plan-wide status.
- **Handoff with an agreed policy:** if the agreement was to report ambiguity, the implementer can proceed, test the diagnostic and knows that a repairer must be named.
- **Handoff with a failed premise:** the reader is told to return to design and is not invited to pick the first match.
- **Authority:** the examples read as guidance. I found no new blanket obligation and no conflict with Design's readiness table or Implement's failed-premise rule.
- **Design record:** `plan-lifetime` explains why detail varies by use, and why a single status or a second execution document would mislead. It matches the chapter and survives retirement of the plan. It doesn't cover the F1 distinction.
- **Publication:** the published chapter matches its source apart from maintenance comments, link forms and command substitution. At about 11 KB it is well below the size that prompts a split. `git diff --cached --check` is clean.

## Coverage limits

- This was a desk exercise by one reader. It shows what the text permits, not how often agents would misread it.
- I saw the diff before trying the cases, so this is not a cold reading.
- I did not consult the owner's Q1139–1142 exchange. The claim that those questions "settled" the purposes, and the attribution of both examples, remain unchecked.
- I did not run `cargo klarch check`, generation, tests or gates, so citation validity is not mechanically confirmed.
- I did not review the older plan sections, linked reports or other handbook chapters for defects of their own.
- I made no edits, paid calls or network requests.
