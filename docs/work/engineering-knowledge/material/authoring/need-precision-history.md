# Historical review: precision, discretion and ambiguous instructions

Baseline `745094b77`. This is an independent historical reading for the increment
"When should different readings lead to a repair?" in
`docs/plans/engineering-knowledge/authoring.md`. The 14/6/4 breakdown and
the C20 example were already known. This report starts from the original
evidence behind them and looks for counterexamples and lost safeguards.

## Coverage and method

What I read, all at the cited commits:

- The agentic-workflow-axis spec: `d804adaca` (the AC4 discussion), `b5417c0d0`
  (the plan re-review) and `3cc5a7905` (D34). I covered arguments a68–a80, the
  threads `repair-needs-a-wrong-act` and `workflow-axis-finding-standard`, the
  premortem rows T7 and causes 1–6 of round 23, and the wrong-act measurement.
- The pass 5 commit `cf7534672`: its message (outcomes per finding and cause)
  and the diffs for K15/C20 and the outcome table.
- `v0.12.0`: `how-installed-text-changes.md#no-two-installed-instructions-contradict`
  and `rejected.md#two-readings-left-to-judgement`. Also the methodology record
  just before the reorganisation `1c50685b4` (`design.md#workflow-axis-lenses`
  and `#workflow-axis-finding-standard`, and the matching rejected entries).
- The primer's "Room to judge" at `9433d9cef`.
- At the baseline: `introduction.md`, `author.md`, `review.md`, `audit.md`,
  `foundations.md`, `design/investigation-and-review.md#independent-judgement`,
  `design/instruction-delivery.md#configured-workflow` and
  `grounding/workflow-experience.md`.
- Real-use retrospectives in `~/Documents/retrospectives`, found by searching
  for "two readings", "ambigu", "left to judgement" and "room to judge". I read
  these in full where they matched:
  - `pending/2026-11-11-thaum-split-oversized-modules.md` (P1, P2)
  - `pending/2026-12-04-ventus-backend-protocol-slice-4.md` (P1)
  - `pending/2026-12-14-thaum-agentic-workflow-audit-klarch-workflow.md` (W1, W7–W18)
  - `archives/2026-11-02-knowledge-architect-component-split-planning-klarch-workflow.md` (W1)
  - `pending/2026-11-03-thaum-engine-driven-halts.md` (P2)

What I could not cover:

- **The pass 5 finding texts.** The report file was never committed (committed
  reports started at pass 6), and the scratch directory `pass5` is gone. Of
  C3, C4, C13, C24 and C25 I know only their cause groups and their outcomes.
  The one exception is C20, whose repair diff shows its wording. I did not mine
  the October session transcripts for the drafts. Grepping found only later
  audits' workflows. The deep claims about individual findings therefore rest
  on C20 alone.
- I did not check whether the intended readings of C3/C13/C24/C25 reached
  durable homes at the spec's harvest (`46a110760`). That check is a cheap,
  useful next step (see L3).
- I sampled the retrospective corpus by keyword and did not read it whole.
  Cases worded differently ("unclear", "read as") could be missing.

## Summary of findings

1. **No recorded case shows two readings that were *intentionally* both
   permitted, in the sense the increment wants to protect.** Every traced case
   is either a missing decision, a decision that did not reach the reader, or a
   genuinely incompatible pair. The single "left to judgement" case in real use
   was justified by coordination: the owner sees either outcome. The category
   "a genuine choice applying a shared standard" is plausible, but its
   historical evidence is thin. (F1, F4)
2. **C20 is weaker support for "no text identified" than the grounding note
   suggests.** The instruction's own stated mechanism covered the wide reading.
   The narrow reading would have had reviewers apply a stale standard. The same
   session observed that kind of staleness in real use. (F2)
3. **The audit's "two readings" class mixed genuinely incompatible directions
   with true ambiguity.** In the thaum audit at v0.12.0, several "two readings"
   findings are plain contradictions inside one text. One is a sequence conflict
   that loses knowledge. A design that relaxes ambiguity handling must not relax
   these along with it. (F3)
4. **Four safeguards attached to the rejected alternative were dropped with it
   at D34.** None needed to exist while every confirmed ambiguity was repaired.
   They become live again if the increment reintroduces discretion. (L1–L4)
5. **Review lesson:** the owner approved "leave to judgement" in round 22 on
   overstated evidence and before the measurement existed. A conformance
   re-review then found the conflict with a goal and put it back to the owner.
   (F5)

## F1. Silence, ambiguity and offered discretion were three different things historically

The primer at `9433d9cef` gave room to judge only for **silence**: "Where the
installed text is silent, judge … Room to judge is never room to act against an
instruction."

In round 21 the owner asked whether that principle meant some findings need no
repair (`3cc5a7905:docs/plans/specs/agentic-workflow-axis.md`, a74). The agent
extended it to **ambiguous** instructions whose readings are both acceptable
(a75: "If both acts are acceptable, the instruction already leaves room to
judge, and a repair removes that room").

D34 reversed this on the goal `agents-get-a-complete-workflow` ("Each
instruction says what it asks plainly enough to follow without guessing what it
means"). The reversal kept the original boundary explicitly. At `v0.12.0`,
`how-installed-text-changes.md#no-two-installed-instructions-contradict` says
that a case no instruction covers "is outside both statements, and is left to
judgement".

The baseline adds a third category: discretion **stated** by the author. The
introduction's table lists guidance as "Choose techniques that suit the work",
and `author.md` lists, as an essential responsibility, "Make the obligation
clear … which actions are essential … and which choices remain open".

This matters for the increment's framing. The old dispute was never "obligation
versus technique". It was "does an unstated ambiguity get repaired?" The
baseline's own essential responsibility arguably preserves D34's force: an
instruction that leaves its reader unsure whether a choice is open has failed
to say "which choices remain open", even if both acts are acceptable. If the
increment lets reviewers accept implicit discretion, it has to reconcile that
with this responsibility. Otherwise authors and reviewers will apply different
standards, which is the very divergence the increment examines.

The baseline already contains a source of the new kind of two readings. Only
`introduction.md` and `author.md` have an "Essential responsibilities" section.
The introduction tells readers to also look for "explicit requirements in the
instructions you receive". An imperative outside such a section can therefore
read as a responsibility or as guidance. Example: `review.md`, "Arrange
independent transcript review after design discussion …". The plan already
flags transcript review. The point here is that the three-way table itself
produces the "required or optional?" disagreement, wherever methods have not
yet been revisited.

## F2. C20 traced: a missing scope that had a real consequence

Pre-repair text (`cf7534672`, `.claude/skills/knowledge-architect-review/SKILL.md`):

> A subagent inherits the session's snapshot of the root `CLAUDE.md`, and runs
> on its agent definition as the harness registered it when the session started,
> so a session that has edited either is briefing from a copy that no longer
> matches disk. … Where the session edited it, tell the subagent to read it from
> disk …

The repair widened "edited" to "once any of them changes on disk, by an edit
or by an install" (F103, "F68 widened").

- **Consequence of the narrow reading.** In this repository, every step that
  changed installed text ran `cargo klarch install-agent-skills` mid-session
  (the spec's implementation sequence). Under the narrow reading, reviewers
  dispatched after an install would run on stale definitions and judge against
  the old standard. The grounding note says this "affected which edition of the
  standard a reviewer might apply". That is not two acceptable techniques. It
  is a gap that defeats the review's purpose.
- **Real-use corroboration.** The same commit added an observation to
  `issue@agent-skills@an-upgrade-re-reads-no-root-restatement`: in the session
  that ran pass 5, the root `CLAUDE.md` delivered to the session and to the
  cross-check agent still held a row the root on disk no longer held. Real
  staleness happened. Nothing shows that a reviewer actually applied a stale
  standard, so this falls short of proven harm.
- **"No text identified" is contestable.** The sentence's own reason (a
  session-start snapshot that no longer matches disk) applies equally to an
  install. The narrow scope sits only in the conclusion's wording. The
  wrong-act measurement looked for *another* instruction, design head or goal
  that ruled an act out. It did not count the instruction's own stated
  mechanism.

  The baseline's `foundations.md` already names the right technique: "Try
  recovering already expressed intent, separating a mechanism …". On that
  technique, C20 may belong with the recoverable-intent cases, and the "two
  cases with no text" may be one. Treat this as uncertain: the mechanism
  sentence is itself scoped to "a session that has edited either".
- **A related data point.** For C23, the measuring agent said "no text states"
  the intended reading. The session, however, had rejected C23 because "the
  release skill's own description covers the review and merge" (`cf7534672`
  message). C23 is excluded from the 6. Still, it shows the "no text" verdict
  was a single agent's judgement and could miss a resolving text.
- **Current relevance.** At the baseline, managed workers take their role from
  the reviewed commit (`review.md`: "Compare editions when guidance itself
  changes"). Tooling has partly absorbed the C20 mechanism for managed workers.
  For harness subagents I found no baseline equivalent. I did not investigate
  whether one is needed now.

## F3. The "two readings" class mixed incompatible directions with ambiguity

`pending/2026-12-14-thaum-agentic-workflow-audit-klarch-workflow.md` is a
consumer audit at v0.12.0, with every finding verified. Several findings filed
under "Two readings" are **genuinely incompatible directions**, not disputes
about interpretation:

- **W14 / F28:** issue-tracking says "Only `defect` carries the cold-reader
  standard", and elsewhere "It binds every issue entry". The project root built
  on the second statement. This is a direct contradiction in one text.
- **W18 / F38:** plan-execution deletes a milestone "the last slice's spec
  with it", while point 7 harvests every slice. Following the first before the
  second loses the knowledge the harvest exists to keep. This is a sequence
  conflict with a durable cost.
- **W9 / F12, F64:** "on the owner's word" reads as an attribution of a
  standing rule or as a per-row wait for the owner. This is an **authority and
  coordination** ambiguity: who must act, and when, not which technique to use.
- **W10 / F13:** whether the review before a merge is a "checkpoint" of the
  adversarial axis. The project's restatement **picked one reading**, so the
  ambiguity had already shaped durable project text. That is a decision that
  failed to reach the reader, fixed in place by a copy.

The v0.12.0 rule handled both halves explicitly. No two instructions meeting at
one moment may leave no move that obeys both. A stated precedence counts as
obeying both. A pair that never meets is not a contradiction. Instructions read
two ways are repaired.

At the baseline the precedence part survives only for an essential
responsibility against everything else (`introduction.md`) and for a project
rule against an outside instruction (`configured-workflow`). I found no
baseline text asking an author or reviewer to look for two *non-essential*
directions that cannot both be followed at one moment. One might argue that
guidance cannot conflict because it is optional. W18 shows otherwise: optional
or not, a reader who follows both orders in the written sequence loses
knowledge. Under the new framing such a pair is neither a choice of technique
nor an obligation dispute. It is a defect in the advice. The increment's
"treat incompatible requirements separately" should state that explicitly.

## F4. Real-use cases sort into the plan's three categories, but unevenly

| Case | Source | Category | Consequence observed |
| --- | --- | --- | --- |
| thaum "800 lines" and "move-only" | `2026-11-11-thaum-split-oversized-modules.md` P1 | Missing decision. "Move-only" named a property with no test that decides it, and no split can satisfy it literally. | 17 integration suites above 800 lines never split. A 902-line module counted as 40 by the measuring command. Owner ruled. A first closed-list repair was too narrow, and three reviewers caught it. |
| ventus "any design work (…)" | `2026-12-04-ventus-backend-protocol-slice-4.md` P1 | Missing decision on scope: listed occasions read as examples or as a closed list. | Three decisions reached `main` without the required prior reading. No review reported it. |
| C3, C13, C24, C25 | `workflow-experience.md`, `3cc5a7905` | Decision that failed to reach the reader (stated only in a temporary spec). | Repaired. All four were on text the same branch had just written. |
| thaum worktree path against the owner's global instruction | thaum split P2 | Genuinely incompatible directions with no precedence stated | The session followed the owner and recorded nothing durable until the transcript reviewer found it. |
| component-split W1 | `archives/2026-11-02-…-component-split-planning-klarch-workflow.md` | Unclear case **left to judgement** | None. The rationale was coordination: it occurs in one repository, where the owner handles both files. |
| thaum halts P2 | `pending/2026-11-03-thaum-engine-driven-halts.md` | Silence, left to judgement | None. Another skill already decides. |

The two real-use ambiguity cases with observed consequences (thaum, ventus)
both concern the *obligation's scope or test*, not the technique. In the ventus
case the reviewers also did not notice. The baseline `review.md` asks reviewers
to "distinguish an ambiguity about the obligation from two legitimate ways of
meeting it". Ventus shows the harder problem: nobody noticed any divergence,
because each reader used only one reading. A criterion that waits for
disagreement between readers would not have fired there. The plan's proposed
test ("Would each reader accept the other's action as permitted?") needs
someone to construct the other reading. The retrospective did that afterwards.

The only accepted "left to judgement" outcome in real use rested on
*coordination*: either act reaches the owner. That is a different ground from
"both techniques satisfy a shared standard", and the increment may want to name
it.

## F5. Responding to unexpected results in review: the D34 sequence

The D34 sequence (`d804adaca`, `b5417c0d0`, `3cc5a7905`), in order:

1. **Round 21.** The proposal to leave ambiguity to judgement cited "Four
   verifier notes said 'may be room to judge', C4, C20, C23 and C24"
   (`d804adaca`, a70 and a75).
2. **Round 22.** The owner approved ("I think that's correct"). The
   measurement of how many findings the test would excuse did not exist yet.
   It was offered in round 21 and taken later.
3. **The plan re-review.** The re-review (`b5417c0d0`) corrected the evidence:
   five findings bore on room to judge, and only C4's verifier note used the
   quoted words. It also ran the measurement: 8 pass and 7 fail.
4. **D34.** The design-conformance re-review found that the approved outcome
   conflicted with a binding goal. The session put the conflict to the owner
   with a default, and the owner reversed the approval (D34, round 25).

Lessons that bear on reviewing unexpected results:

- An owner approval can rest on a paraphrased quotation of evidence.
  Checking quotations against the source changed the argument's weight.
- A measurement taken after approval can change the decision. When a
  reviewer's result contradicts an approved decision, the baseline route
  (`foundations.md`: "explain the consequences and ask the owner which
  commitment to retain or reopen … Keep it in force pending a ruling") is the
  same as the route D34 actually took. That route worked here.
- Earlier records show that independent readers disagree on verdicts even under
  one standard. On the first design-record audit, "two samples showed one entry
  read two ways" (`workflow-experience.md`, "Other audits"). On the
  agentic-workflow axis, L3 findings were found by only one agent of the lens
  (a69). A divergent review result is therefore expected. It is not in itself
  evidence that the standard is wrong.

## Lost safeguards to reconsider if discretion returns

Each of these existed only alongside the rejected "left to judgement" outcome
and went away with it at D34. None is needed while every confirmed ambiguity
is repaired.

- **L1. A real-use tripwire (T7, approved in round 24, never recorded).** It
  fires when a retrospective or intake finding, backed by a real session, blames
  an instruction an audit had left to judgement. If the increment lets a
  reviewer accept "both permitted", there is currently no mechanism that would
  reveal a wrong acceptance. Ventus P1 is exactly the kind of case it would have
  caught.
- **L2. Premortem cause 2 of round 23.** "An instruction that rules one act out
  can almost always be argued". Any test of the form "is either act ruled out?"
  or "would each reader accept the other?" is open to motivated reading. Cause 2
  survived only as the old-text count in convergence. At the baseline
  (`#convergence-count-scope`) that count is prose ("A declining count can
  reflect the scope of the reading").
- **L3. Intent that sits only in a temporary plan.** Four of the six cases were
  readings stated only in the spec. The baseline's `#independent-judgement`
  keeps this as "a reason to look for lost intent before dismissing a
  disagreement". The evidence is narrower than that wording suggests: 9 of 15
  two-readings findings were on text the branch had just written from its own
  spec. The finding concerns *harvest timing* (intent not yet delivered), not
  intent lost over time. Unchecked: whether the harvest at `46a110760` carried
  those readings. If it did not, these are live defects today.
- **L4. Cause 6 of round 23, converted then voided.** In an intake the act ruled
  out may be the one the real session took. A retrospective has a real act
  behind it. Accepting "both permitted" there needs a stricter standard than in
  an audit, which only predicts.

## The counterweight the rejected alternative carried

The case for leaving some ambiguity alone was never refuted. D34 outweighed it.
The cost is real and documented:

- "34 edits produced 10 interaction defects" (`capabilities-not-structure`,
  cited in a76).
- Passes 1–2 repaired at sites, and pass 3 placed about 25 findings in
  interactions among those repairs.
- In goal review round 3, 25 of 28 blocking findings concerned round two's
  edits.
- In thaum, the owner stopped after one pass: "Too expensive by far" (W1).

The thaum "move-only" repair also shows a precision fix that over-tightened: a
closed list too narrow for the branch's own commits. The history supports
"repair the obligation's scope and test". It does not support "repair every
wording a reader could take two ways".

## Uncertainties

- The 6 of 14 figure rests on one agent's classification at `3cc5a7905`. C20,
  and possibly others, are contestable (F2). I did not re-run it, and could not
  without the finding texts.
- Apart from C20, I have not seen the wording of the pass 5 findings. The
  categories I give C4 and the other "spec-only" findings are second-hand.
- Thaum's two-readings findings come from an audit, so they are predictions.
  Only F13's project-side restatement shows the ambiguity shaping durable text.
- The retrospective search was by keyword. Absence of a "both permitted" case is
  weak evidence that such cases are rare. They may simply go unreported, since
  nobody files a retrospective finding when both choices work.
