# Historical review: deciding whether guidance belongs, and what warrants a requirement or a repair

Subject: branch `engineering-knowledge` at baseline 5903869bc. The working tree carries
uncommitted edits to `author.md`, `review.md` and two changelogs. I read those files from
`git show HEAD:` and did not assess the edits. Several findings below may already be
addressed there. Check them against the edits before relying on this report.

Question: which protections did the v0.12.0 admission standard and its predecessors provide?
Which ones does the planned replacement of the clause-level act test and the real-use
prerequisite risk losing? Does the historical standard favour compulsory orders?

## Summary

1. **The historical standard did not favour compulsory orders by intent.** Its core evidence
   and most of its rules argued against scripted rules and imposed structure. There is a
   narrower and plausible mechanism. The act-naming test, applied per clause, deleted leads
   and orientation, which left the surviving text more bare and imperative. A stronger rival
   explanation for the "everything written binds" character also predates the need test. The
   text had two forces only, instruction or silence ("Room to judge", 2026-10-06). It also had
   an unconditional repair of any instruction that could be read two ways. A crude lexical lead
   shows no shift toward compulsory wording across the need test's introduction.
2. **The most consequential current gap concerns requirements.** At baseline, the shipped
   author method tells an author when to make an action essential. It gives no shipped
   counterweight, such as cost, exceptions or what following the requirement could break.
   Those counterweights exist only in local principles and in an unshipped design subject.
   Knowledge-architect sessions receive them. Adopters do not. This is the masking pattern
   that `design@knowledge@learning-from-our-own-use` warns about.
3. **The baseline review method looks for missing help and never for unneeded text.** Argument
   a15 of the Oct-13 spec recorded the same asymmetry: "An unneeded statement is followable,
   so it is never reported, and it never leaves." Only the audit reference still asks what can
   disappear.
4. **The lapse problem is live. Its recorded remedy is obsolete and was already shown to be
   insufficient.**
   - At least five open issues still justify their route by the "lapse rule" of an admission
     standard that no longer exists.
   - The claim-check issue records that a restatement at the point of use did not stop the
     lapse. Nine of the ten later sessions still reported it.
   - At baseline, no shipped text tells an author what to do after a missed clear instruction.
5. **The founding evidence against adding predicted conformance rules survives only in history.**
   That evidence came from designing-together: 34 edits produced 10 interaction defects, and a
   rule for an abandoned discussion was written and reverted in one session.
6. **The real-use prerequisite is an obsolete remedy.** The owner had already decoupled it
   from the goal on 2026-12-17. It also produced a documented conflict between two reviewer
   roles. The problem it addressed has partial current answers:
   - rule growth through predicted conformance rules;
   - repairs that interact with one another.

## How the standard arose

| Date / commit | Event | What it protected against |
| --- | --- | --- |
| 2026-10-02, 403ea0a6d | `additions-need-real-use` and `capability-over-conformance` are recorded from the designing-together intake. | Two problems. First, rules written for one interaction: "34 edits produced 10 interaction defects, nearly all between rules that scripted one exchange". Second, a rule for an abandoned discussion "argued, approved, written and reverted in one session, because its case was already covered". |
| 2026-10-06, 9433d9cef | Primer "Room to judge": "Where the installed text is silent, judge … Room to judge is never room to act against an instruction." | Retrospectives kept producing findings "that ask to narrow the instructions" (owner's words). |
| 2026-10-13, ad641a4be → ca41ed0b2 | One admission standard, the need test and the clause unit; the real-use rule is widened to a project's own text. | Two problems. First, a thaum root line about an upstream issue that went stale and served no act (a1, a10). Second, the verdict on an addition depended on which actor met it first (a2). |
| 2026-10-13, 1fb77ccdc | The census deleted about 180 statements or clauses. Total wording went from 74,895 to 72,641 words. | Leads, emphasis, narration and duplicates |
| 2026-10-25 | The standard becomes four fragments hosted by every judging actor (3c2d2f74a). | Divergence between actors |
| 2026-12-17, 9aba7914c | The owner rewords `goal@the-workflow-improves-through-real-use`. The installed rule is now said to apply "more broadly than the goal requires". | Records that a sound argument can justify a change without a prior incident. |
| 2026-12-17, caf69475b | `design@methodology@instruction-admission` and `evidence-scope` are written. Executable `configuration.txt` keeps a per-statement act test with relaxed evidence: "A prediction alone warrants investigation. A missed clear instruction alone earns no duplicate reminder." | Carries the old questions over, without the real-use gate |
| 2026-12-19, 39c5f07ec / 5f883f650 | Handbook editions replace the guidance files. `configuration.txt` is deleted. | No section of the shipped handbook takes over "Decide whether to change instructions". |
| 2026-12-20, ed4d02f30 / 5903869bc | The author method gains responsibilities, actionability and presentation. The plan parks the need test. | — |

### A point about authority

The owner's original question (O1) asked about information need: "does an agent following the
workflow need this information to carry its work properly?" The act-based form, "name the act
of an agent that would differ", was the assistant's operationalisation (a3).

The new need and contribution questions are therefore closer to O1 than the old test was.
However, the owner then chose aggressive stripping:

- O5: "stripping things that are not fully necessary … I'd accept a bit of variation";
- O6 approved the resulting standard.

The present plan does not mention that ruling. The replacement departs from it deliberately,
because the owner is driving the change. Record the departure where the old argument is
retired, so that a later reader does not revive the O5 reasoning as if it were unanswered.

## Does favouring compulsory orders follow from the historical standard?

### Evidence that it does not follow, at least by intent

- **`capability-over-conformance` / `capabilities-not-structure` (v0.12.0)** set the following
  priorities:
  - "A capability gap … filling it is worth text."
  - "A conformance gap … worth text only where the default behaviour is systematically wrong."
  - "When both readings fit, the capability form is written."
  - "the installed text imposes no structure the work does not need".
- **The real-use rule** blocked conformance rules that reviews and audits predicted. Its
  founding incident was an unnecessary rule.
- **Documented removals of orders made under the standard:**
  - `dispatch-fixed-only-on-a-step-property` allows a fixed dispatch only on a property of the
    step; any other dispatch is "the session's to judge".
  - `step-is-no-commit` removed a sequence mapping.
  - 9433d9cef: "a decision made by judgement where no instruction covers it is no finding".
- **`goal@only-needed-instructions` (v0.12.0):** "it is not a text that gains an instruction
  for each edge case or lapse found".
- **Lexical lead.** Over the primer and installed skills I counted *never/must/always*
  against *may/can/consider/might*:

  | Revision | Words | never/must/always | may/can/consider/might |
  | --- | ---: | ---: | ---: |
  | 403ea0a6d (before the real-use rule) | 24,681 | 95 | 78 |
  | 1fb77ccdc^ (before the census) | 45,621 | 135 | 115 |
  | 1fb77ccdc (after the census) | 44,094 | 132 | 108 |
  | v0.12.0 | 71,400 | 184 | 146 |

  The ratio stays at about 1.2–1.3. Compulsory markers per thousand words fall from 3.8 to
  2.6. Treat this only as a lead. The house style expressed obligations in the indicative
  ("is repaired", "goes", "leaves"), and these words do not capture it.

### Mechanisms that plausibly push toward bare orders

1. **Per-clause act test → explanations removed and orders kept.** A statement survived only
   by naming an act. Reasons were admitted only "where the act needs it, not beside every
   instruction" (`statement-names-an-act`). Examples and definitions survived only by serving
   an instruction.

   Census deletions in 1fb77ccdc show applicability and orientation being removed:
   - "Test 3 matters most in a project that implements a specification or leans on a tool's
     behaviour." This told the reader where the test applies.
   - "A design home can be wrong, and it still prevails over the code until the divergence
     closes." This explained the reason behind an authority rule.
   - "That is not a lesser home."
   - "Each of these is conditional on the work. In other skills, more axes are added".

   The history establishes the deletions. It does not show that readers then misapplied the
   remaining orders. The plan states the same limit.
2. **Two forces only.** "Room to judge" placed discretion in silence. Any written statement
   therefore read as binding. There was no "guidance you may set aside" level until
   ed4d02f30 and b587c252d in December. This predates the need test and is the stronger
   explanation for the character of the corpus.
3. **Unconditional repair of two readings.** `no-two-installed-instructions-contradict` said
   that an instruction "read two ways is repaired, even where every act it allows is
   acceptable". The admission evidence also listed "an instruction whose words allow two acts"
   as a defect provable by reading. Both push toward determinate wording.
   - The grounding note preserves evidence that the rule found real defects. At pass 5, 14 of
     15 two-readings findings were confirmed.
   - The baseline review method has now narrowed it: "Distinguish an ambiguity about the
     obligation from two legitimate ways of meeting it."
   - That reversal has no design reasoning at HEAD. Neither the head nor
     `rejected@agent-skills@two-readings-left-to-judgement` was carried forward. The rejected
     entry is cited only in `workflow-experience.md` and in an open issue.
4. **Growth came through channels the standard admitted freely.** Defects provable by reading,
   decisions and new skills all bypassed the real-use gate. The corpus grew from about 25k
   words on Oct 2 to about 71k at v0.12.0 under that gate. The real-use gate limited one
   channel only.

### Rival explanations for the compulsory style, apart from the admission standard

- The working-prose rules: plain, short and direct sentences. A qualitative argument had to
  be replaced by "its checkable form".
- The decision culture. "An edit that changes what an agent is told to do is a decision." An
  owner ruling therefore tended to arrive as a binding instruction tied to a recorded decision.
- `goal@agents-get-a-complete-workflow` asked that an agent "needs no instruction from outside".
  That goal pushes toward coverage.
- Harness mechanics. "Begin the description with MUST" was used for skill triggering.

### Counterexample showing what compulsory orders achieve

The claim-check rule is the strongest real-use evidence:
`issue@methodology@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`.

- The rule was compulsory and explicit: "Before each commit, list every factual claim …"
- It was reported lapsed in 11 of 12, then 21 of 23, workflow files.
- After a restatement at the commit step, nine of the ten later sessions still lapsed.

So neither firmer wording nor relocation produced compliance. Any argument that the new method
should favour requirements needs to meet this case. The same issue argues the converse too: a
requirement can stay valuable when it is followed unreliably, because review caught each lapse
except one.

### Verdict on the question

"Favouring compulsory orders" does not follow from the historical standard as designed. At
most, the act test reinforced a bare imperative register by deleting framing. The binary
force model and the unconditional two-readings repair are better explanations, and both are
independent of the clause unit and of real use.

The risk is now on the other side. The shipped baseline teaches authors when to elevate an
action to a requirement. It does not ship the counterweights. See finding 1.

## Findings

### 1. The shipped author method lacks the counterweight to making an action compulsory

This is a risk, not a demonstrated defect. Consequential.

**What the baseline ships.**
- `author.md` HEAD, "What must the reader do?": "If the action itself matters, make it an
  essential responsibility and explain why."
- The baseline bundle does not mention cost, exceptions, recurring burden or what following
  the requirement could break. A grep for these terms across every bundle source found no such
  passage in author, review or introduction.

**Where the counterweights live instead.**
- `principle@responsibilities-and-techniques`: "Before making a technique compulsory, consider
  the cost and exceptions … Demand stronger reasons as recurring cost or restrictions on
  judgement increase."
- `design@methodology@instruction-admission`. No shipped text cites it, and only the plan does.
- `.knowledge-architect/guide.md` routes local sessions to `design@methodology@evidence-scope`.

**Who is affected.** Adopters writing additions or worker briefs, and audits or retrospectives
in adopting projects that propose instructions. Knowledge-architect sessions do not show the
gap, because they read the principles. Evidence from this repository therefore cannot reveal
it (`principle:additional-local-choice`).

**What was lost.** The v0.12.0 counterweights were capability over conformance, conformance
only where systematically wrong, structure only where needed, and net growth reported to the
owner. `configuration.txt` kept them until 2026-12-19. No shipped text carried them after it
was deleted.

### 2. Review finds gaps and never excess

Risk. Moderate.

- **What the baseline review asks.** Every question in `review.md` HEAD, "Examining a passage",
  looks for missing help: an invented step, the observation that tells whether the action
  worked, a faithful reader who still misses the responsibility. None asks whether a passage
  is needed or what it costs on each delivery.
- **The historical argument.** a13 and a15 (ad641a4be) built the agent-text review axis because
  "An unneeded statement is followable, so it is never reported, and it never leaves". The
  argument also held that diff review is the cheap place to stop growth (a12, owner: "it will
  avoid the large cost of audits").
- **What still covers it.** Only `audit.md` covers removal ("What can safely disappear?").
  Retrospective reports cover it partly ("Where did following the method faithfully obstruct
  useful work?").
- **The problem still needs a response.** A ratchet toward more text is the mechanism that the
  `convergence-count-scope` evidence documents. In that audit, 30 of 38 findings in one pass
  concerned words written on the audit branch.
- **The remedy is obsolete.** A per-statement census and the L9 lens are not needed. A single
  review question about contribution and cost would restore the symmetry.

### 3. Inherited issues still route through the retired lapse rule

Demonstrated stale knowledge. Moderate.

The following issues say "Under the lapse rule of skill knowledge-architect-agent-configuration
/ admission-standard, a lapse that recurs at one point of delivery is repaired by moving where
the instruction is delivered":

- `the-claim-check-of-a-commit-message-…`
- `verify-before-relying-lapses-recur-beyond-the-claim-check`
- `a-command-chained-after-a-failing-check-recurs`
- `orchestration@review-briefs-recur-against-the-review-invariants`
- `agents@a-subagent-hung-on-a-command-reading-stdin-…`

`where-knowledge-goes-slips-recur-…` also cites the standard.

- **Why this misleads.** A session resuming any of these issues meets an authority that no
  delivered text holds. The issue frames moving the delivery as the expected repair. Its own
  evidence (9 of 10 after restatement) undercuts that remedy.
- **The problem still needs a response.** Recurrent lapses of clear, valuable instructions are
  real. Their candidate responses are tools, such as a line printed by `check --staged` or by
  `commits`, or a hook. They are neither more text nor stronger wording.
- **At baseline, no shipped text** tells an author what to make of a missed instruction.
  `configuration.txt` said "A missed clear instruction alone earns no duplicate reminder." The
  retrospective reference says "Try removing a requirement, improving discovery, offering an
  example or automating mechanical work", which is close but sits in another activity.
- The plan already names this ("Revisit inherited issue arguments about repeated lapses"). I
  confirm the scope is at least six issues across three components.

### 4. Founding evidence against predicted conformance rules is no longer in the record

Knowledge loss. Moderate.

- **What is missing at HEAD.** Two facts appear in no current file: the designing-together
  count of 34 edits and 10 interaction defects, and the abandoned-discussion rule written and
  reverted in one session. A grep for "34 edits", "interaction defects" and "reverted in one
  session" finds nothing outside history. The words "conformance" and "systematically" are
  likewise absent from current design, principles and handbook sources.
- **Why it matters.** The new approach rightly admits "Prevent a possible failure" from a
  reasoned argument. These cases are the main empirical warning about that channel: rules
  scripted for single interactions produce new defects among themselves.
- **What survives.** `convergence-count-scope` keeps the audit analogue: "Adding a
  qualification at each site can make the combined instructions harder to follow".
  `judge-failures-in-context` keeps "An unaddressed hypothetical alone does not establish a
  defect".
- **What is still missing.** The capability-versus-conformance distinction is the plan's
  "parked" gap taxonomy. It is the one place where the old standard said which kind of
  addition earns text. Keep it, with its evidence and its limits: it came from one skill, and
  the v0.12.0 head itself says "The evidence behind it comes from one skill".
- `workflow-experience.md` would be a natural home for these counts.

### 5. The real-use prerequisite: an obsolete remedy with a documented role conflict

**Why it is obsolete.**
- The owner decoupled it from the goal on 2026-12-17 (9aba7914c): "A change can have a sound
  argument without a prior session directly demonstrating the need for it."
- It caused a conflict between two reviewer roles. The issue
  `whether-a-step-a-recorded-decision-adds-is-an-instruction-about-how-an-agent-behaves`
  records the case (at caf69475b, deleted at 25ec38900). For one release step:
  - the agent-text reviewer judged the step outside the rule;
  - the design-conformance reviewer judged it inside the rule and reported a missing exception.
- `instruction-admission` resolved this by applying one test to recorded steps too. Its
  version-check example survives in `authoring-occasion`. This is a protection preserved.

**What still needs a response.**
- Keep predicted behaviour apart from observed behaviour. `evidence-scope` and
  `evidence-for-methods` cover this, but only locally (finding 1).
- Retain a scope bound against findings about owner behaviour outside the intended conditions.
  This was the job of the expectation sets.
  - Shipped: `review.md`'s "Could it happen in the intended environment?" covers part of it.
  - Local only: the owner-unanswered-question example in `judge-failures-in-context`.
  - The founding incident, a rule for an abandoned discussion, is the case to test.

### 6. Clause unit and leads

This confirms the plan's lead and adds one qualification.

- **Confirmed.** The census deleted leads that carried applicability and authority (the
  examples above). The v0.12.0 test explicitly admitted definitions and examples that serve an
  instruction, so their losses were smaller than the losses of leads and second reasons.
- **Qualification.** The census changed little: about 3% of words. Most of the v0.12.0 volume
  and register predates it or grew outside it. The clause unit is therefore a weak explanation
  for corpus-wide effects. It is a good explanation for local loss of framing.
- Under the new approach, the real cost to avoid is the census procedure itself: two agents
  per part plus six editors. Do not keep a per-passage assessment. Baseline 5903869bc does not
  yet contain the criteria; the parked section of the plan covers them.

### 7. Smaller observations

- **Divergence between actors (a2).** This is mostly preserved.
  - The index description of `author` names "changes arising from audits or retrospectives".
  - `review.md` gives reviewers the author method.
  - `audit.md` and `retrospective.md` do not themselves point to the author method when a
    proposal concerns instructions. A managed worker given only a role could miss it.
- **Record check before editing instructions.** This is preserved by the introduction: "Read
  the investigation, design and recording methods … before any change, including
  documentation edits".
- **Local versus shared conflict.** This is preserved and strengthened. Examples are
  `configured-workflow`, the restored "cannot silently remove a duty", the `authoring.md`
  rules for additions, and the introduction's precedence of essential responsibilities.
  Additions still appear after the shared text. The plan already tracks that timing question.
- **Net growth reported to the owner.** No shipped text carries this.
  - `convergence-count-scope` argues that counting misses the distinction that matters, and
    asks instead to "Discuss substantial changes to what contributors must do with the owner".
  - That instruction is design-level only. The introduction's "Report consequential choices"
    covers it in general terms.
  - This is an acceptable replacement if authors recognise a new duty as consequential.

## Problems that persist, and remedies that are obsolete

| Problem | Still needs a response? | Historical remedy | Status of the remedy |
| --- | --- | --- | --- |
| Rules for one interaction interact; repairs breed findings | Yes | Real-use gate; capability over conformance; root-cause repair; net growth to owner | Real-use gate: obsolete (owner, 9aba7914c). The other three survive only locally or in design, apart from the audit's "Trace recurring problems". |
| Unneeded text never leaves | Yes, for review | Need test at clause level, L9 lens, agent-text reviewer | The per-clause census is obsolete. Review lacks any question about contribution. |
| Stale or out-of-place statements (thaum upstream line) | Yes | Need test "suspect" bullet | No shipped text at baseline |
| Clear instructions lapse | Yes; strongly evidenced | Lapse rule: no text, move the delivery | The remedy is insufficient per its own evidence. Six or more issues still cite it. Tools are the open candidates. |
| Actors give divergent verdicts | Partly | One standard in four fragments | Mostly preserved through the index and review. Weak for role-only workers. |
| Prediction treated as observation | Yes | Real-use rule | Preserved in `evidence-scope` and `evidence-for-methods`, both local only |
| Hypothetical owner behaviour drives rules | Yes | Expectation sets | Partly preserved: shipped review question, local principle |
| Ambiguous instruction | Yes | Repair even when both readings are acceptable | Narrowed in review. The reasoning is unrecorded. |
| Duplicates within loaded text | Low | Duplicate rule | Obsolete in form. Covered by economy of delivery. |

## Coverage and uncertainty

**What I examined.**
- v0.12.0: the `agent-configuration` SKILL, all four admission fragments, `expectation-sets`,
  `how-installed-text-changes.md` (`behaviour-additions-need-real-use`,
  `synthetic-evidence-not-built`, `capabilities-not-structure`,
  `no-two-installed-instructions-contradict`, `statement-names-an-act`,
  `change-shaped-at-the-scale-of-its-texts`, `admission-rules-home`), the primer's "Room to
  judge" and "Working prose", and `docs/goals/workflow.md`.
- The spec at ad641a4be (threads and arguments a1–a24), the census commit 1fb77ccdc and a
  sample of its deleted lines, and 403ea0a6d, 9433d9cef and 9aba7914c.
- `caf69475b`'s `design.md` and its plan excerpt, `configuration.txt` at 0f0fe26db, and the
  deletions at 39c5f07ec and 5f883f650.
- At baseline:
  - every bundle source by grep, plus a full read of `author.md`, `authoring.md`,
    `introduction.md`, `audit.md`, `retrospective.md` and the instructions section of
    `review.md`;
  - `instruction-delivery.md`, `methodological-knowledge.md`, the principles under "Shaping the
    methodology" plus `recover-the-problem`, `judge-failures-in-context` and
    `preserve-uncertainty`;
  - `workflow-experience.md`, the plan `authoring.md` and the relevant part of `recording.md`;
  - open issues found by grep for admission, lapse rule, need test and real use.

**What I did not examine.**
- Session transcripts and the journal. Owner words are quoted from the spec's extraction, not
  from the source transcript.
- The thaum and designing-together repositories themselves.
- Most v0.12.0 skills beyond the admission sections, and the agent-text reviewer and
  workflow-auditor definitions.
- The uncommitted edits in the working tree.

**Uncertainties.**
- The lexical counts are crude. They cannot capture obligations stated in the indicative.
- Whether stripped leads caused any misapplication is unknown.
- The claim-check figures are counts of retrospective files that report the lapse. They are
  not rates over all sessions.
- Finding 1 is a structural risk inferred from what is shipped. I did not observe an adopter
  writing a requirement.
- I did not verify whether the deleted designing-together counts survive in some file outside
  the repository.
