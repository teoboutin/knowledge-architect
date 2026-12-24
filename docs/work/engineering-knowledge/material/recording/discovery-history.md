# Independent review: discovery, establishment and reasons in the uncommitted increment

Subject: working-tree changes on `engineering-knowledge` against `f96622bee`
(handbook `methods/design.md`, `methods/investigate.md`, `methods/record.md`
and their bundle copies). Perspective: knowledge integrity and fitness,
judged against what earlier methodology actually protected and where it
actually failed.

## What I examined

- The full diff, and the three current methods in full (design, investigate,
  record). Bundle copies differ from the handbook copies only by
  `handbook:` links, `{{command}}` and `%%` rationale lines; no content drift.
- The cited rationale: `design@knowledge@preserving-understanding`
  (incl. `principle:preserve-knowledge-for-future-decisions`),
  `design@methodology@recognise-valuable-knowledge`,
  `design@methodology@grounds-for-a-choice`,
  `design@methodology@check-the-account-the-owner-received`.
- Plan: `docs/plans/engineering-knowledge/README.md` and `recording.md`
  (agreed direction, evidence questions, "Investigate before retiring",
  Q860 "What must survive when work proceeds by iteration?").
- v0.12.0: `decision-recording/SKILL.md`, fragments `head-entry-tests`,
  `reversal-check`, `head-ground`, `reading-a-ground`, `attribution`,
  `losing-alternatives`; `owner-and-intent.md`
  `##attribution-keeps-the-hedges-and-is-checked`.
- 0f0fe26db: `guidance/recording.txt`, `guidance/design.txt`, `docs/rejected.md`
  (`##entry-test-for-unbuilt-work`).
- `crates/methodology/docs/grounding/workflow-experience.md` (writing decisions).
- `git log -S` for the journal row's origin (f34e560dc).

Not examined: plan files `authoring.md`, `model-recovery.md` beyond grep;
review, plan and author methods beyond what they say on attribution; the rest
of the v0.12.0 design register; transcripts of the discussion behind this
increment. I ran no gates and no checks (the cited design identifiers resolve
under `cargo klarch show`).

## Historical protections, sorted by whether the problem still exists

| Earlier protection | Failure or risk it addressed | Still a problem today? | Where the current text covers it |
| --- | --- | --- | --- |
| Head entry tests, the "record gate", the "could a reader rebuild it from the files" test for rejected designs, 0f0fe26db "could recover it from required or loaded files or one command" | Too many minor heads | **The tests themselves are abandoned.** They failed: four readers applied "governs future work" to 178 heads and got almost everything or almost nothing (`rejected.md ##entry-test-for-unbuilt-work`). The plan also reports omitted consequential knowledge | Replaced by the principle "Weigh what they could miss and the effort of rediscovery, even if they could reliably reach the same conclusion". See finding 3 |
| Recording at harvest, not when decided (`when-recording-happens`) | A head written before the code reports a defect in code nobody has written | **Yes**, in a different form: a maintained account can still state a promise that nothing implements yet | Record table row "A decision awaits implementation", design "Keep an unimplemented proposal distinguishable…". See finding 5 |
| Argue an unargued approval before recording; approval is no ground; attribute to the source, keeping scope and hedges (`head-ground`, `attribution`, `##attribution-keeps-the-hedges-and-is-checked`; 0f0fe26db "Approval of a default … leaves its grounds and ranking the session's") | Invented or overstated grounds. In one documented incident a paraphrase misstated the owner's request (v0.12.0 owner-and-intent.md:365-369) | **Yes.** `grounds-for-a-choice` and Q860 restate it as a current concern. The forms (weak form, fork tables) are abandoned | Partly. See findings 1 and 2 |
| Reversal check: search for the incumbent statement by wording, repair descriptive texts, `git log -G` | Two homes for one question; descriptive texts missed by slug search (open issue "reversal-repairs-miss-texts-in-several-sessions" at 0f0fe26db) | **Yes** | Adequately covered outside the diff: design "Recover the purpose of an earlier choice", record "Search by concept too … On a change of meaning check the conclusions readers still draw", investigate "earlier names in history" |
| Rejected home with `live`/`void` markers; doubt test | Re-proposal of a defeated design; ruling a design out again on a dead argument | The problem remains. The register is abandoned | Record "Keep the reasoning with the choice … Make its status clear"; design table row "Challenge". Adequate |
| One decision per head; then the split by independent reversal | Bundled choices (retrospectives) and a rule split from its exception (four audits) | The problem remains. The rules are abandoned | Unchanged record text "Keep pieces together when they explain one another". Adequate |
| Migration inventory by decision identifier (tests/port.rs) | The reason for delivery before first use was lost although every identifier survived | **Yes**, the motivating failure of this undertaking | New design paragraph "When the solution changes, recover the difficulty each part addressed … Trace a case through the replacement". Good |
| Record search lines kept for review; bounded-path commit record; tripwires judged at harvest | Process evidence; silent failures | Abandoned practices, except silent-failure watching | Record keeps "If a silent failure would undermine an important premise…". No action needed here |

## Findings

### 1. The author-side instruction to attribute accurately was removed without replacement (important)

The diff deletes from `record.md` "Attribute claims accurately and preserve
uncertainty as knowledge changes hands", together with "A preference, a tie
between adequate solutions or unresolved doubt can be part of that account".
After the change, the only attribution guidance an author receives is
"Check attribution" for exported history (`record.md:193`) and the prose
reference's owner preference (`references/prose.md:83`). Record still asks for
the *kind* of a grounding claim (observed, reported, inferred), but nothing asks an
author writing a maintained subject to keep who held a view and how firmly.

Why it matters today: the problem is current, and it is not an artefact of
the abandoned head forms. `design@methodology@grounds-for-a-choice` says
to "Distinguish an owner preference, an examined tradeoff, a tie and a question
nobody considered". The new design text delivers only part of that list: "If nobody weighed
the alternatives, say so", plus the import example's "simply a preference".
It has nothing on the tie, and nothing on an owner's approval of the session's
proposal standing as the owner's reasoning. The 0f0fe26db guidance covered
that last case explicitly. The one documented incident is a paraphrase that
misstated the owner's request (v0.12.0 `owner-and-intent.md` 365-369). Review
still catches "overstated approval" (`##check-the-account-the-owner-received`),
but only as a check on the account the owner received, after the fact.

Decision it could lead to: a contributor records "agreed with the owner"
for a default the owner merely accepted. A later reader then treats the choice as an owner
preference and does not reopen it on a new argument.

Suggested direction (not prescribed): restore one sentence in design's
"Keep the grounds of a choice clear". It should distinguish an owner's preference, an
approval of someone else's proposal and a tie, and keep the scope and
qualifications of what the owner actually said.

### 2. "If the original reason is unknown, say so" weakened to a remark (important)

Removed: "If the original reason is unknown, say so. Distinguish your present
justification from what anyone decided earlier." Replacement in
`design.md:119-121`: "A convincing reason to keep an existing solution today can
leave its original motivation unknown." This is an observation, not a
direction to record the gap. The plan's agreed direction (`recording.md`
lines 25-30) and `grounds-for-a-choice` both make this the central defence
against invented rationale ("If the original grounds are unknown, explain what
supports the choice today and what remains uncertain"). A reader who has just
found a good present-day reason gets no prompt to write that the original
motivation is unknown. The rationale names exactly this failure: a
plausible new argument implies that someone examined competing options.

### 3. Record's new "what the next contributor can already find" resembles the abandoned files-recoverability test (moderate)

`record.md:34-39` replaces the weighing bullets (consequence of omission,
difficulty of recovery including "Would they suspect it mattered, know where to
look", cost of preservation) with "Look at what the next contributor can
already find. A test may explain the behaviour … A short explanation beside it
may be enough." In isolation this is close to the old gates: v0.12.0
losing-alternatives ("a reader rebuilds an argument whose premises the files
hold, so … needs no entry") and 0f0fe26db ("could recover it from required or
loaded files or one command"). The current principle deliberately reverses
those gates ("even if they could reliably reach the same conclusion"), and
`recognise-valuable-knowledge` explains why: whoever just did the work judges
findability with hindsight. The new record text omits both the qualification
and the hindsight warning.

Counterevidence that lowers the severity: AGENTS.md routes every change through
investigate, design and record together. Design's table rows "Recognition",
"Reuse" and "Orientation" and investigate's opening ("Once you know why something
happened, it can be hard to remember what made it surprising") carry the
correction. The risk therefore falls on a record-led reading, such as a repair during
review that touches only the record. It is not an eligibility test as worded. It can still become one when
read as "if it is findable, skip it". Adding "including whether they would suspect it mattered,
and the cost of repeating the work" would close it.

### 4. Knowledge the owner supplies without correcting anyone has no occasion (moderate)

The diff removes "Notice … what the owner took for granted" from record.
Investigate's occasion table has only "Correction: What did the other person
know that I had missed?". Design mentions owner knowledge only after the owner
corrects you ("When the owner corrects your reading … Sometimes the missing
piece is something the owner knows"). `recognise-valuable-knowledge`
names "assumptions the owner supplied" as a separate thing to look back at. The
historical record treated it as a distinct case too: "a fact only the owner holds … a premise,
attributed as the owner's report" (v0.12.0 `head-ground`). An operating
condition the owner states unprompted ("this runs on shared machines") triggers no
row: nobody was corrected, nothing surprised anyone and no effort was spent. That is the
knowledge `preserving-understanding` says files cannot reveal (the issue
tracker example). One table row, or widening "Correction" to "Owner knowledge",
would cover it.

### 5. Timing of a maintained home is slightly ambiguous across the two methods (low)

Design (`design.md:125-129`) says "Give conclusions that already guide work a
maintained home while the reasons are fresh. Keep an unimplemented proposal
distinguishable…". Record's table says "A decision awaits implementation: keep
intended behaviour in the plan". In iterative work like this branch, an agreed
but unbuilt conclusion "already guides work". The texts can be reconciled, since
the reasons go to a maintained home and the intended behaviour stays in the plan, but neither
says so. The historical failure, a head stating unbuilt intent as fact, belonged to the
abandoned harvest model, but the risk of mistaking a proposal for a property remains (Q860, "Before
retirement"). Also note that "guide future work", used as a purpose in record's table,
is the phrase whose admission reading failed on the 178 heads. Here it selects a home,
not admission, so I judge the risk low.

### 6. Design's opening now sends readers to record for recognition that record no longer teaches (low)

`design.md:6-8`: "Read recording alongside this method so you can recognise
valuable knowledge during the discussion." After this diff, recognition lives
in design's own new section and in investigate. Record's opening now sends the
reader back to those two ("Use investigation … Use design …"). The pointer is
stale and makes the reader go round in a circle.

### 7. The journal's verification caution was dropped (low)

The removed table row "Local journal | Investigate current work | Verify the
observation and its context before reuse" (added in f34e560dc) becomes "A
session's local journal can help recover the details while you work." The note
example still invites tentative leads. Investigate's caution for historical material
covers "saved exchanges" but not one's own notes. This is minor because a note "needs no
disposition", but a note reused as fact is the "early guess passes for a conclusion" failure in
`preserving-understanding`'s table.

## What the increment does well

- Investigate's occasion table and design's contribution table both say
  explicitly that they are examples and need no inventory or labelling. This directly answers the plan's question
  "Can we help readers notice valuable knowledge without a new eligibility
  test?". I found no new admission test in investigate or design.
- "When the solution changes … Trace a case through the replacement before
  retiring the explanation" targets the actual motivating failure (an inventory by
  identifier that lost the reason for delivery before first use).
- "Ask which reason actually mattered while the people who weighed it are
  present" and the cleanup example (a diagnostic log settles one concern
  and leaves the duty to retain untouched) teach well why the original reason matters.
- noticed, established and inherited are kept as separate questions, and
  "keep the observation and the suspected consequence distinct" puts the
  issue guidance on leads into practice at the moment of discovery.
- Record's purpose table matches `preserving-understanding`'s three uses,
  including that a finding can enter the maintained record without a plan.

## Open items outside this diff, noted for the plan

- Q860 "Before retirement" asks for a better occasion than the maintenance
  paragraph for "At completion compare the proposal with what you learned and actually
  built". It is still in `record.md`'s link-maintenance paragraph.
- `recognise-valuable-knowledge` "What independent review adds" (a reviewer's
  reconstruction as evidence of effort) has no delivery yet; it belongs to Stage II.
- The plan says record becomes a shared reference. This increment keeps it as a method that
  points elsewhere. That is consistent with Q860's "independently readable account",
  but findings 3 and 4 show the cost when record is read first.

## Uncertainties

- I did not read the discussion transcript for this increment. The removals in
  findings 1 and 2 may have been deliberate with an owner ruling I have not
  seen. If they were, the ruling should be stated in the methodology record.
- The severity of findings 3 and 4 depends on how often a contributor reads
  record without design. AGENTS.md routing suggests rarely in this project.
  Consumer projects using the shipped catalogue may differ.
- I did not try the wording on a reader; the findings are textual comparison
  against the documented failures, not observed misreadings.
