The record gate and entry tests were added mainly to stop over-recording. The current version drops the tests and replaces the gate with a weighing of what a later reader would lose, because both a "record every decision" rule and an "exclude by default" rule failed in practice. There are no counts for omission or for manufactured reasons; the counted evidence is almost all about over-recording.

**Problems addressed (old, v0.12)**
- **The goal:** `old/docs/goals/model.md` (`##only-what-a-developer-needs-is-written`) says every statement "costs every session that reads it". The gate (`old/.claude/knowledge-architect/PRIMER.md` `##record-gate`) asks whether a developer needs it and could not tell it from the files or one command. A reason also needs a *likely* reversal.
- **Over-recording, measured:**
  - A test of "constrains work not yet built", read against 178 heads by four subagents, admitted almost everything or almost nothing depending on reading (`rejected.md` `##entry-test-for-unbuilt-work`).
  - About two in five citations of the owner were approvals of the agent's position, often a batch word (`middle/.../rejected.md` `##head-cites-every-owner-ruling`).
  - Of 37 decision-record findings on per-decision commit lines, 27 needed history edits (`##decision-lined-in-the-commit-that-writes-its-head`).
- **Over-recording, reported only:** the owner reported interfaces gaining heads that may not be warranted (`what-earns-a-record.md` `##entry-test-1-reads-function-and-contract`). Whether heads cost more than they save was never measured (`issue@agent-skills@the-review-cost-counts-are-not-compared-yet`).
- **Omission:** handled only narrowly. Old `##losing-alternatives-filter` kept rejected designs refuted by costly evidence, plus the "doubt test". `##every-losing-thread-recorded` stays `live` because the owner found the filter "still a little imperfect".

**Strongest alternatives**
- A test weighing reading cost against re-derivation cost was rejected: no session can count how often a record is read.
- A test admitting only facts the files lack was rejected: arguments built from goals would be rebuilt, sometimes wrongly.
- Both are in `old/.../what-earns-a-record.md` `##record-gate`.

**Now**
- `now/crates/methodology/docs/design.md` `##record-gate` (same slug, new rule) says "Starting with an instruction to write down each decision invited manufactured arguments. Starting with reasons to exclude material lost arguments that looked obvious to the writer."
- `now/.knowledge-architect/handbook/methods/record.md` weighs three things: what omission would cost, how hard recovery is, and what keeping it costs. It also says "Preserve the actual reasoning… If the original reason is unknown, say so."
- `now/docs/principles.md` adds `##preserve-uncertainty` and `##responsibilities-and-techniques` ("Asking which decisions were made invites an inventory").

**Recorded facts vs hypotheses**
- **Facts:** the counts above, and the 178-head result restated in `now/.../grounding/workflow-experience.md`.
- **Hypotheses:**
  - The claims about manufactured reasons and lost obvious arguments have no counts or citations.
  - The idea that a later reader can't tell which plausible reason actually mattered is argued, not measured.
  - Nothing shows the current weighing reduces either failure.

**What can retire**
- **Caused by the old workflow:**
  - The commit-line rules (`##no-line-for-a-decision-with-a-head`).
  - The site counting in entry test 2, which existed because heads were read in full at every grounding and grade-based searches averaged about 298,000 words.
  - The rule that an owner's intent earns no head of its own, which existed because of batch approvals.
- **Changed conditions:**
  - Test 1 (function and contract) and test 2 (sites) are already gone from `now/`.
  - Old's split between "argued from the files, so no entry" and "costly evidence, so entry" is now `record.md`'s "Preserve costly reusable findings" and "attractive alternative likely to come up again".
  - Old's "the session assumed" wording survives as `##preserve-uncertainty`.
- **Minor cost, could go:** the requirement that a reversal be *likely*. Old admitted it can't be counted, and `now/docs/principles.md` (`##preserve-knowledge-for-future-decisions`) already keeps a decision's reasons "even when it seems unlikely to be challenged".
- **Keep:** recording an alternative refuted by costly evidence, which is the only omission rule backed by evidence, and attribution of approval versus argument, which rests on the two-in-five count.

**Still open:** the "intent recorded nowhere" doubt in `##owner-intent-entry-test` and the imperfect-filter doubt. Nothing in `now/` measures how often reasons are omitted.
