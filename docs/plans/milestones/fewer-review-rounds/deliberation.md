# Fewer review rounds: deliberation

The threads and the arguments of the design discussion that produced
`milestone@plans@fewer-review-rounds`. Rounds R1 to R18 are named in the milestone document's
section "Status and audience". The owner's words are attributed, with their round; the verbatim
words are in the discussion's transcript, beside this file. "The reply to Rn" is every message of
the session between Rn and the next round. Every thread lives here, since the milestone document and
both slice specs cite them.

## Threads

### The milestone abandons the orchestration goal with no goal in its place: the session carries most of its work, and subagents stay available for tasks and parallel work `##orchestration-goal`

- **Proposed by** the owner, in R6: the main sessions decide how to repair findings without loading
  the skills that govern the repairs; the owner offered to revert the orchestration part of the
  workflow, or to find better guidance for briefs, and judged the second too costly. The session
  framed the fork in the reply to R6, shape A (abandon the goal `session-orchestrates-the-work`) and
  shape B (keep it, add guidance), with A as its default, and put it to the owner as Q1.
- **Final state**: approved. The owner ruled Q1 in R7: shape A, with no intent to put in its place,
  and with the scope that subagents are not ruled out for tasks or for parallel work, only the advice
  that the main session dispatch the work, `argument@fewer-review-rounds@arg-46`. It stayed
  presumed-settled until the record search, and the owner's word on the checkpoint table in R11
  closed it as approved.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-26`,
  `argument@fewer-review-rounds@arg-39`, `argument@fewer-review-rounds@arg-40`,
  `argument@fewer-review-rounds@arg-41`, `argument@fewer-review-rounds@arg-42`,
  `argument@fewer-review-rounds@arg-43`, `argument@fewer-review-rounds@arg-45`,
  `argument@fewer-review-rounds@arg-46`, `argument@fewer-review-rounds@arg-63`,
  `argument@fewer-review-rounds@arg-68`.
- **Rival weighed**: shape B, keep the goal and add guidance on briefs; it depends on the main
  session's discipline, the failure measured, `argument@fewer-review-rounds@arg-43`.
- **Its shape**: `spec@fewer-review-rounds@session-carries-the-work`, "Decided design".
- **Relations**: `thread@fewer-review-rounds@primer-dispatch-section`,
  `thread@fewer-review-rounds@brief-carries-no-shape` and
  `thread@fewer-review-rounds@fixed-dispatches-kept` follow from it;
  `thread@fewer-review-rounds@global-claude-md` is the owner's own file under the same direction;
  `thread@fewer-review-rounds@repair-brief-passes-the-finding` lost most of its object to it.
  Premortem cause P3 stresses it.

### The step of a review that gives each finding its outcome loads the skill that governs the finding before choosing the outcome `##outcome-step-loads-the-skill`

- **Proposed by** the session, in the reply to R6, as a fix owed under either shape of Q1:
  the decision to split is taken at the step of `skill@knowledge-architect-review@what-review-leaves`
  that gives a finding its outcome, and that step does not load the decision-recording skill.
- **Final state**: approved. The owner agreed in R7, and gave the account of the failure that
  `argument@fewer-review-rounds@arg-45` records; held presumed-settled for the search, closed by the
  owner's word on the table in R11.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-26`,
  `argument@fewer-review-rounds@arg-39`, `argument@fewer-review-rounds@arg-41`,
  `argument@fewer-review-rounds@arg-45`, `argument@fewer-review-rounds@arg-47`,
  `argument@fewer-review-rounds@arg-68`.
- **Its shape**: `spec@fewer-review-rounds@heads-cut-by-act`, "Decided design".
- **Relations**: serves the criterion that decision-record re-review rounds go down; premortem
  cause P2 stresses it with `thread@fewer-review-rounds@finish-check-runs-shape-tests`.

### A brief gives the task and names the skills that govern it; a shape those skills govern is decided by the agent that holds them, never dictated in the brief `##brief-carries-no-shape`

- **Proposed by** the session, in the reply to R7, as what remains of
  `thread@fewer-review-rounds@repair-brief-passes-the-finding` once the session carries its own
  repairs.
- **Final state**: approved. The owner agreed in R8; held presumed-settled for the search, closed by
  the owner's word on the table in R11.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-26`,
  `argument@fewer-review-rounds@arg-31`, `argument@fewer-review-rounds@arg-39`,
  `argument@fewer-review-rounds@arg-48`.
- **Its shape**: `spec@fewer-review-rounds@session-carries-the-work`, "Decided design".
- **Relations**: absorbs `thread@fewer-review-rounds@repair-brief-passes-the-finding`; not the
  guidance of shape B of `thread@fewer-review-rounds@orchestration-goal`, since it adds no
  procedure, only a limit on what a brief decides.

### The primer's section on dispatching shrinks to what independence and verification need, and keeps its rules that do not depend on the goal `##primer-dispatch-section`

- **Proposed by** the session, in the reply to R7, with a sketch of the section: a session carries
  its own work, dispatches where a step of an installed text fixes a dispatch or where a piece runs
  better apart, and a brief names the governing skills. An agent carrying its whole piece, a scratch
  directory per agent dispatched together and one independent verification stay; the five bullets on
  dividing work go.
- **Final state**: approved. The owner agreed in R8; held presumed-settled for the search, closed by
  the owner's word on the table in R11. The search added two entries that bind the section's text,
  `argument@fewer-review-rounds@arg-66`.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-44`,
  `argument@fewer-review-rounds@arg-49`, `argument@fewer-review-rounds@arg-66`.
- **Its shape**: `spec@fewer-review-rounds@session-carries-the-work`, "Decided design".
- **Relations**: follows `thread@fewer-review-rounds@orchestration-goal`; carries the sentence of
  `thread@fewer-review-rounds@brief-carries-no-shape`; its sentence on fixed dispatches depends on
  `thread@fewer-review-rounds@fixed-dispatches-kept`.

### A change owes the rules on design heads only for what it writes, moves or makes false, its older debts opened as issues, except a head a plan's design audit listed, which is conformed first `##touched-head-scope`

- **Proposed by** the owner, in R5: relax the rule on a touched head so that the conformance ask
  applies only to heads found needing a fix as part of planned work, and stop requiring it of every
  session. The session drafted the relaxed rule in the reply to R5: case 2 (a head the plan's list
  missed) goes away, and its placement replaces
  `thread@fewer-review-rounds@touched-heads-fragment`.
- **What changed across rounds**: in the reply to R5 the relaxation also removed the recording of
  older debts, under the session's default A of `thread@fewer-review-rounds@older-debt-recording`.
  In R9 the owner narrowed it: the rule was already bounded right but for one exception, a head
  touched that the plan had not anticipated. In the reply to R9 the session revised it to the
  owner's shape: only case 2 changes, and takes case 3's obligation (owes only what it writes, moves
  or makes false; each older debt opened as an older-debt issue); cases 1 and 3 are unchanged.
- **Final state**: approved. Held presumed-settled for the search after R9, closed by the owner's
  word on the table in R11.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-5`,
  `argument@fewer-review-rounds@arg-20`, `argument@fewer-review-rounds@arg-21`,
  `argument@fewer-review-rounds@arg-24`, `argument@fewer-review-rounds@arg-36`,
  `argument@fewer-review-rounds@arg-57`, `argument@fewer-review-rounds@arg-58`.
- **Its shape**: `spec@fewer-review-rounds@heads-cut-by-act`, "Decided design".
- **Relations**: absorbs `thread@fewer-review-rounds@touched-heads-fragment`; changes the case 2
  bullet of `design@agent-skills@existing-heads-on-touch`, whose rejected rival stays rejected on the
  ground that still holds, that no listing shows the debt, as slice 1's harvest says; closes `a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`;
  `design@agent-skills@pre-harvest-conformance`, which carries case 1, stays.

### An older debt met in a head is opened as an older-debt issue by whoever meets it, as now `##older-debt-recording`

- **Proposed by** the session, in the reply to R5, as a sub-question of the owner's relaxation: who
  opens older-debt issues, if anyone. Three shapes: A, nobody, the design-record audit finds the
  debt; B, the reviewer alone opens one; C, whoever meets the head, as now.
- **What changed across rounds**: the session's default was A, argued in the reply to R5 by testing
  both halves of the recorded reason against it, `argument@fewer-review-rounds@arg-22`. In R9 the
  owner reported that recorded older debts let the owner handle them alone, without a full audit,
  or wait for the audit, by the owner's own choice, `argument@fewer-review-rounds@arg-57`. That report defeated the premise of
  A, and the session's default became C in the reply to R9.
- **Final state**: approved. Held presumed-settled for the search after R9, closed by the owner's
  word on the table in R11.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-22`,
  `argument@fewer-review-rounds@arg-23`, `argument@fewer-review-rounds@arg-24`,
  `argument@fewer-review-rounds@arg-57`, `argument@fewer-review-rounds@arg-58`.
- **Rivals weighed**: A, defeated by `argument@fewer-review-rounds@arg-57`, and B, both in
  `spec@fewer-review-rounds@heads-cut-by-act`, its decision lines and "Losing alternatives".
- **Its shape**: `spec@fewer-review-rounds@heads-cut-by-act`, "Decided design".
- **Relations**: a sub-question of `thread@fewer-review-rounds@touched-head-scope`.

### The rules on heads are split by act into fragments, `head-shape.md` holding only properties of a finished head, each rule going to the fragment whose every host applies it `##head-fragment-split`

- **Proposed by** the owner, in R3: `head-shape.md` describes only shapes, and a `head-writing.md`
  holds the procedure of writing a head, in one place. The session added, in the reply to R3, the
  ordered steps of the procedure and the question of who hosts it, and, in the reply to R4, the
  principle that each rule goes to the fragment whose every host applies it.
- **What changed across rounds**: the procedure's steps lost the step on a touched head in the
  reply to R4, and regained it in the reply to R5 as the scope sentence of
  `thread@fewer-review-rounds@touched-head-scope`; the reply to R9 adds to that step that each older
  debt is opened as an issue.
- **Final state**: argued, on `argument@fewer-review-rounds@arg-19`: the incumbent
  `design@agent-skills@one-home-for-head-rules` already places a rule in a fragment whose every host
  applies it whole, and the present layout breaks it; no rival was argued. Confirmed with the table
  in R11.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-7`,
  `argument@fewer-review-rounds@arg-8`, `argument@fewer-review-rounds@arg-12`,
  `argument@fewer-review-rounds@arg-13`, `argument@fewer-review-rounds@arg-16`,
  `argument@fewer-review-rounds@arg-17`, `argument@fewer-review-rounds@arg-19`,
  `argument@fewer-review-rounds@arg-21`.
- **Its shape**: `spec@fewer-review-rounds@heads-cut-by-act`, "Decided design".
- **Relations**: absorbs `thread@fewer-review-rounds@rule-paragraph-layout`; rewrites
  `design@agent-skills@one-home-for-head-rules`, which says that the decision-recording skill keeps
  the procedures of writing a head; `thread@fewer-review-rounds@one-partition-step` decides its third
  fragment.

### One partition step, giving each statement its nearest rival, grouping the statements and giving each group its entry verdict, is a fragment of its own, `decision-partition.md`, hosted by the design skill, the decision-recording skill, the reviewer and the auditor `##one-partition-step`

- **Proposed by** the session, in the reply to R3: four acts need the same partition, the closure of
  a thread, the writing of a head, the split of a bundle and the reviewer's bundle finding.
- **Final state**: argued, on `argument@fewer-review-rounds@arg-16`: the design skill needs the step
  at a thread's closure and does not host `head-shape.md`, so a fragment of its own is the only shape
  where the four acts read one text; the owner's two files, with the design skill keeping its own
  closure text, leave two texts that state the partition and can drift apart, the failure this
  discussion is about. It was a default with no argued rival at the checkpoint, confirmed with the
  table in R11.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-15`,
  `argument@fewer-review-rounds@arg-16`, `argument@fewer-review-rounds@arg-27`,
  `argument@fewer-review-rounds@arg-55`.
- **Rival weighed**: the owner's two files of R3, the design skill keeping its own closure text.
- **Its shape**: `spec@fewer-review-rounds@heads-cut-by-act`, "Decided design".
- **Relations**: serves `thread@fewer-review-rounds@criterion-consistency` and
  `thread@fewer-review-rounds@split-carries-entry-test`; answers the argument of
  `rejected@agent-skills@decision-lined-in-the-commit-that-writes-its-head` that
  `thread@fewer-review-rounds@commit-lines-judged` reverses.

### A rule's exception, parameter and delivery always belong to its head; any other statement is a decision of its own only when defeating its nearest rival needs a premise the head's argument does not state `##criterion-consistency`

- **Proposed by** the session, in the reply to R2, from the conflict of two sentences of the rule,
  and carrying the owner's third idea of R1, a less strict criterion.
- **What changed across rounds**: the default changed twice. In the reply to R2 it was to drop "or
  whose arguments share no premise", so that different nearest rivals were the only reason to split.
  In the reply to R5, after the transcript report's seven disputes, it became the premise test: a
  statement belongs to the head when the argument defeating its nearest rival uses only premises the
  head's argument states. In the reply to R9 the record search returned the tripwire
  `split-rule-from-exception`, now `tripwire@agent-skills@premise-test-read-two-ways`: the premise test as drafted would split a rule
  from its own exception, so exceptions, parameters and deliveries always stay with the rule, and
  the clause "unless one loses to a nearest rival of its own" goes.
- **Final state**: argued, on `argument@fewer-review-rounds@arg-59`, the last argument brought
  before convergence; no rival stood after the search. Confirmed with the table in R11. D1, the
  question whether a Migration entry names the design-record axis for this change, was ruled by the
  owner in R10: none does, `argument@fewer-review-rounds@arg-67`; reversed by the owner in R14: the
  entry names the axis, `argument@fewer-review-rounds@arg-76`.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-1`,
  `argument@fewer-review-rounds@arg-6`, `argument@fewer-review-rounds@arg-9`,
  `argument@fewer-review-rounds@arg-15`, `argument@fewer-review-rounds@arg-25`,
  `argument@fewer-review-rounds@arg-29`, `argument@fewer-review-rounds@arg-30`,
  `argument@fewer-review-rounds@arg-33`, `argument@fewer-review-rounds@arg-37`,
  `argument@fewer-review-rounds@arg-59`, `argument@fewer-review-rounds@arg-65`,
  `argument@fewer-review-rounds@arg-67`, `argument@fewer-review-rounds@arg-68`,
  `argument@fewer-review-rounds@arg-69`.
- **Rivals weighed**: the current wording with examples added, in
  `spec@fewer-review-rounds@heads-cut-by-act`, "Losing alternatives"; the premise test as first
  drafted, defeated by `argument@fewer-review-rounds@arg-59`.
- **Its shape**: `spec@fewer-review-rounds@heads-cut-by-act`, "Decided design".
- **Relations**: relaxes `design@agent-skills@one-decision-per-head`; the harvest re-aims
  `split-rule-from-exception`, now `tripwire@agent-skills@premise-test-read-two-ways`, at the new test or removes it. Premortem cause P1
  stresses it.

### A statement is a sentence that states what is built or excluded; a sentence that argues is none `##statement-defined`

- **Proposed by** the session, in the reply to R2: "statement" and "delivery" are not defined in the
  shipped text, so every sentence of a head, argument sentences included, can be read as one.
- **Final state**: argued, on `argument@fewer-review-rounds@arg-11`; no rival was argued. Confirmed
  with the table in R11.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-6`,
  `argument@fewer-review-rounds@arg-11`.
- **Its shape**: `spec@fewer-review-rounds@heads-cut-by-act`, "Decided design".
- **Relations**: serves `thread@fewer-review-rounds@criterion-consistency`.

### A bundle finding gives each group its entry verdict, a head under a named test or a comment at a named site, and the repairer applies that verdict `##split-carries-entry-test`

- **Proposed by** the owner, in R1: a split proposal must consider whether each statement of the
  split earns a head at all, and a reviewer's list of groups must carry that, or a receiving agent
  applies the split as received. The session stated it as a thread in the reply to R2.
- **Final state**: argued, on `argument@fewer-review-rounds@arg-37`: a split always writes heads, so
  each split adds a round, and the history report names parts of splits that plausibly pass no entry
  test; no rival was argued. Confirmed with the table in R11.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-2`,
  `argument@fewer-review-rounds@arg-3`, `argument@fewer-review-rounds@arg-10`,
  `argument@fewer-review-rounds@arg-15`, `argument@fewer-review-rounds@arg-17`,
  `argument@fewer-review-rounds@arg-28`, `argument@fewer-review-rounds@arg-37`,
  `argument@fewer-review-rounds@arg-38`.
- **Its shape**: `spec@fewer-review-rounds@heads-cut-by-act`, "Decided design".
- **Relations**: carried by the step of `thread@fewer-review-rounds@one-partition-step`; changes what
  `design@agent-skills@reviewer-reports-the-partition` asks of a bundle finding.

### The writer's final check runs every binding rule of `head-shape.md` and `head-ground.md` on each head as committed `##finish-check-runs-shape-tests`

- **Proposed by** the session, in the reply to R3: the final check of
  `skill@knowledge-architect-decision-recording@before-you-finish` runs one shape rule of about
  twelve, so a writer that follows the skill never runs the one-decision test the reviewer runs.
- **What changed across rounds**: the reply to R5 supported it with PR 114's per-head tables. The
  reply to R9 narrowed and widened it after the search: every binding rule, so the title advice is
  out, and the rules of `head-ground.md` as well, the standing argument included.
- **Final state**: argued, on `argument@fewer-review-rounds@arg-34` and
  `argument@fewer-review-rounds@arg-61`; no rival was argued. Confirmed with the table in R11.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-4`,
  `argument@fewer-review-rounds@arg-14`, `argument@fewer-review-rounds@arg-27`,
  `argument@fewer-review-rounds@arg-29`, `argument@fewer-review-rounds@arg-34`,
  `argument@fewer-review-rounds@arg-38`, `argument@fewer-review-rounds@arg-56`,
  `argument@fewer-review-rounds@arg-61`, `argument@fewer-review-rounds@arg-68`.
- **Its shape**: `spec@fewer-review-rounds@heads-cut-by-act`, "Decided design".
- **Relations**: the writer's side of
  `issue@agent-skills@a-review-repair-writes-heads-unchecked-and-its-re-reviews-chain`, which closes
  with slice 1; premortem cause P2 stresses it.

### A decision that has a head owes no extra line in the commit that writes it; a deliberation record keeps its lines, and the reviewer judges a line only for a decision with no head `##commit-lines-judged`

- **Proposed by** the session, in the reply to R5, as an open question from the history report:
  whether the reviewer's row-by-row judgement of commit lines, added by PR 103, is kept, narrowed or
  dropped. It had no default until the sort of the 37 findings came back.
- **What changed across rounds**: in the reply to R8 the session proposed that a decision with a
  head needs no line in the commit message at all. In the reply to R9 the search made it precise:
  `design@agent-skills@decision-recorded-in-one-line` keeps a line in a bounded path's commit message
  and in a plan document's decided design, so only the extra line a commit owes when it writes a head
  for a decision its thread's record gives none goes.
- **Final state**: argued, on `argument@fewer-review-rounds@arg-54`,
  `argument@fewer-review-rounds@arg-55` and `argument@fewer-review-rounds@arg-62`. Confirmed with the
  table in R11.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-33`,
  `argument@fewer-review-rounds@arg-35`, `argument@fewer-review-rounds@arg-52`,
  `argument@fewer-review-rounds@arg-53`, `argument@fewer-review-rounds@arg-54`,
  `argument@fewer-review-rounds@arg-55`, `argument@fewer-review-rounds@arg-56`,
  `argument@fewer-review-rounds@arg-62`, `argument@fewer-review-rounds@arg-68`.
- **Rival weighed**: keep the lines and narrow the review to lines that contradict their head,
  `argument@fewer-review-rounds@arg-55`.
- **Its shape**: `spec@fewer-review-rounds@heads-cut-by-act`, "Decided design".
- **Relations**: reverses `rejected@agent-skills@decision-lined-in-the-commit-that-writes-its-head`;
  premortem cause P5 stresses it.

### Every dispatch an installed text fixes at a step stays, each head that cites the orchestration goal re-argued on its own ground, and the head on dividing work by judgement leaves with its two retrospective questions `##fixed-dispatches-kept`

- **Proposed by** the session, in the reply to R9, from the act verdicts of the record search on the
  sixteen heads that cite the goal `session-orchestrates-the-work` or
  `design@agent-skills@dispatch-fixed-only-on-a-step-property`.
- **Final state**: argued, on `argument@fewer-review-rounds@arg-42` and
  `argument@fewer-review-rounds@arg-63`: the fixed dispatches rest on independence or on another
  property of the step that holds whatever the task's size, never on the goal; the size wording
  that argument gave the record search is superseded by its step property, an output whose form a command
  checks, per `design@agent-skills@dispatch-fixed-only-on-a-step-property`, as slice 2's decided
  design states, and its count of independent verification among the fixed dispatches is superseded
  too, since that verification is no fixed dispatch. Confirmed with the table in R11.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-42`,
  `argument@fewer-review-rounds@arg-63`, `argument@fewer-review-rounds@arg-66`,
  `argument@fewer-review-rounds@arg-68`.
- **Its shape**: `spec@fewer-review-rounds@session-carries-the-work`, "Decided design".
- **Relations**: follows `thread@fewer-review-rounds@orchestration-goal`; keeps
  `design@agent-skills@dispatch-fixed-only-on-a-step-property`, on which the primer sentence of
  `thread@fewer-review-rounds@primer-dispatch-section` depends; removes
  the design head now `rejected@agent-skills@work-divided-by-judgement`, and with it the two standing questions of
  `retrospective-watches-the-division-of-work`. Premortem cause P4 stresses it.

### The last step of `head-writing.md` restates the claim check of a commit message, with its pointer `##claim-check-at-head-commit`

- **Proposed by** the session, in the reply to R9: 13 of the 37 commit-line findings were false or
  unchecked claims in a message, and the trigger of
  `issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
  is met, since `head-writing.md` changes what a writer runs at a commit.
- **Final state**: argued, on `argument@fewer-review-rounds@arg-64`; no rival was argued. Confirmed
  with the table in R11.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-52`,
  `argument@fewer-review-rounds@arg-64`.
- **Its shape**: `spec@fewer-review-rounds@heads-cut-by-act`, "Decided design".
- **Relations**: narrows the issue above to commits that write no head; a step of
  `thread@fewer-review-rounds@head-fragment-split`'s procedure.

### A reading of a rule's text that an auditor or a reviewer reports as open does not go to the owner before a split, since an argument from the record ranks it `##owner-reading-at-a-doubt`

- **Proposed by** the session, in the reply to R5: where an auditor or a reviewer says a rule's text
  admits both readings, the reading goes to the owner before a split, as the planning skill says for
  auditors; PR 118 split with no question to the owner.
- **Final state**: withdrawn by the session, its proposer, in the reply to R9, on
  `argument@fewer-review-rounds@arg-60`.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-28`,
  `argument@fewer-review-rounds@arg-32`, `argument@fewer-review-rounds@arg-60`.
- **Its shape**: the milestone document's "Losing alternatives".

### The rule paragraph is laid out by act: the test in one place, when it runs, and what happens to each part `##rule-paragraph-layout`

- **Proposed by** the session, in the reply to R2, from the owner's observation in R2 that the
  paragraph holds instructions unrelated to one decision.
- **Final state**: superseded by `thread@fewer-review-rounds@head-fragment-split`, which the owner's
  R3 widened to a split of the fragment; the note of the reply to R3 records the absorption, and the
  checkpoint confirmed in R11 lists it.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-7`,
  `argument@fewer-review-rounds@arg-8`.
- **Its shape**: the milestone document's "Losing alternatives".

### The touched-head rule moves to a fragment of its own, hosted by the planning skill and the decision-record reviewer `##touched-heads-fragment`

- **Proposed by** the owner, in R4: the rule is not about shape and not needed by a writer, only at
  planning and review. The session agreed in the reply to R4 and placed it.
- **Final state**: superseded by `thread@fewer-review-rounds@touched-head-scope`, in the reply to R5:
  the owner said in R5 that the rule is needed at writing as it stands, and proposed the relaxation,
  under which no fragment of its own is needed.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-18`,
  `argument@fewer-review-rounds@arg-19`, `argument@fewer-review-rounds@arg-20`,
  `argument@fewer-review-rounds@arg-21`.
- **Its shape**: the milestone document's "Losing alternatives".

### The main session passes a finding to the repairer, which runs the writing procedure; the main session dictates no split and no wording `##repair-brief-passes-the-finding`

- **Proposed by** the session, in the reply to R5, from the transcript report's finding that the
  main sessions decided every split without loading the skill.
- **Final state**: superseded by `thread@fewer-review-rounds@brief-carries-no-shape`, in the reply
  to R7: under the owner's ruling A the session carries its repairs, and what remains applies only to
  briefs.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-26`,
  `argument@fewer-review-rounds@arg-31`, `argument@fewer-review-rounds@arg-34`,
  `argument@fewer-review-rounds@arg-48`.
- **Its shape**: the milestone document's "Losing alternatives".

### The owner's global instruction file is changed in the direction decided here, after the milestone lands `##global-claude-md`

- **Proposed by** the session, in the reply to R6, as a consequence of shape A, and put to the owner
  as Q2 in the reply to R7: the owner's global instruction file has a section on using subagents
  that states the abandoned goal and binds every project on the owner's machines.
- **Final state**: approved, on the owner's word in R8 on Q2: the session drafts the change to the
  owner's file in a direction like the one decided here, after the milestone lands, and shows it to
  the owner before writing it.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-44`,
  `argument@fewer-review-rounds@arg-50`, `argument@fewer-review-rounds@arg-51`.
- **Its shape**: the milestone document's "Decided design" and "Later consequences".
- **Relations**: follows `thread@fewer-review-rounds@orchestration-goal`; the file is tracked in the
  owner's dotfiles, so its change follows the owner's rules on them.

### A Migration entry names no audit section for a change under which every record that met the old rules still meets the new ones `##migration-on-failing-content`

- **Proposed by** the session, in the reply to R12, after the design-conformance review of the plan
  found D1 against `design@agent-skills@audit-triggers` and `design@knowledge-architect@changelog-entries`,
  both of which require the entry for any change of the rules recorded content must meet, and the
  session's premise for D1, that the head "lets" the entry name the axis, false.
- **Final state**: approved, on the owner's word in R14 on Q6, `argument@fewer-review-rounds@arg-76`.
  It was first approved in R13 on D2, `argument@fewer-review-rounds@arg-73`, with a wider exception
  that also covered a stricter case with no recorded instance; the re-read of the plan and the
  second record search defeated that half, `argument@fewer-review-rounds@arg-74`, and the thread
  reopened.
- **Arguments that moved it**: `argument@fewer-review-rounds@arg-70`,
  `argument@fewer-review-rounds@arg-71`, `argument@fewer-review-rounds@arg-72`,
  `argument@fewer-review-rounds@arg-73`, `argument@fewer-review-rounds@arg-74`,
  `argument@fewer-review-rounds@arg-75`, `argument@fewer-review-rounds@arg-76`,
  `argument@fewer-review-rounds@arg-77`, `argument@fewer-review-rounds@arg-78`.
- **Rivals weighed**: D2's wider exception, defeated by `argument@fewer-review-rounds@arg-74`; a
  test made looser in every case so that D1 holds, the session's default in Q6, set aside by the
  owner's pick in R14, `argument@fewer-review-rounds@arg-75`; a Migration entry naming a pass
  narrowed to the heads the change affects, defeated for this change,
  `argument@fewer-review-rounds@arg-77`.
- **Its shape**: `spec@fewer-review-rounds@heads-cut-by-act`, "Decided design".
- **Relations**: rewrites `design@agent-skills@audit-triggers` and
  `design@knowledge-architect@changelog-entries`; reverses D1 of
  `thread@fewer-review-rounds@criterion-consistency`.

## Arguments

### The owner's report of the cost: three to four decision-record review rounds per branch, and work of 20 to 30 minutes now taking up to two hours `##arg-1`

R1, the owner. Bears on `thread@fewer-review-rounds@criterion-consistency`. The owner reported that
the rule that a head hold one decision, and that a bundle be split, costs too much in reviews: most
recent branches had three to four decision-record review rounds, because agents still write heads
that bundle decisions. The cost is the time to finish a branch, not tokens: work that took agents
20 to 30 minutes now often takes up to two hours, mostly in that back and forth. The owner judged
the rule a fairly good idea, for readability and for pruning clauses that would earn no head, and
allowed that the design audit not having been run may account for splits of past heads, while
bundles still recur in new heads. The owner asked three questions: whether the decision-recording
skill still has a defect (an unclear instruction, or a text not equivalent to the reviewer's),
whether it is loaded at the right moments, and whether the criterion of a bundle should be less
strict.

### A split must say whether each part earns a head, or the receiving agent applies it as received `##arg-2`

R1, the owner. Bears on `thread@fewer-review-rounds@split-carries-entry-test`. The owner argued that a
split proposal probably also needs to strongly consider whether each statement of the split earns a head at all, and
that the list of decisions a reviewer's finding identifies must carry that too; otherwise an agent
receiving the split applies it as it is.

### The writer and the reviewer receive the same rule text; the reviewer's extra instruction asks for no entry verdict `##arg-3`

Reply to R1, the session. Bears on `thread@fewer-review-rounds@split-carries-entry-test`. "The
paragraph 'A head holds one decision' comes from one fragment, `path@agent-skills@fragments/head-shape.md`,
and the build copies it into both the decision-recording skill and the decision-record reviewer."
The reviewer must report a bundled head "with every statement it holds, each with its nearest rival
and its group"; the rule says each part "takes a head of its own when it passes an entry test, and
a comment at its code when it passes none", and "the reviewer is not asked to give that verdict for
each group".

### The open issue on repair chains: repair briefs never asked the writer to run the shape tests on its heads `##arg-4`

Reply to R1, the session. Bears on `thread@fewer-review-rounds@finish-check-runs-shape-tests`.
`issue@agent-skills@a-review-repair-writes-heads-unchecked-and-its-re-reviews-chain`: "Repair
briefs gave each finding its outcome ('split into three heads') but did not ask the writer to run
the head-shape tests on the heads it committed. So each re-review found defects that the repair
itself had added." It also records that "once the brief asked for one table per head, the re-review
found no more bundles".

### The open issue on touched heads: one edited sentence caused up to four re-review rounds `##arg-5`

Reply to R1, the session. Bears on `thread@fewer-review-rounds@touched-head-scope`.
`a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`: "in
planned work, any edit to an older head makes the branch split that head completely. Its recorded
instances include up to four re-review rounds caused by a single edited sentence."

### The rule's record answers another failure than the one reported, and five candidate mechanisms `##arg-6`

Reply to R1, the session. Bears on `thread@fewer-review-rounds@criterion-consistency` and
`thread@fewer-review-rounds@statement-defined`. "`design@agent-skills@one-decision-per-head` was
written because bundles were found one per review pass, never all at once. What you report is a
different failure: the review loop does not settle." The candidates: "The criterion leaves room to
disagree. 'Nearest rival' is chosen by whoever reads the head"; "'Statement' is not defined"; "Split
parts get a head without an entry test"; "Repair writers do not run the shape tests"; "Older heads
touched by planned work owe a full split".

### The rule paragraph holds instructions unrelated to one decision, such as what goes in a commit message `##arg-7`

R2, the owner. Bears on `thread@fewer-review-rounds@rule-paragraph-layout` and
`thread@fewer-review-rounds@head-fragment-split`. The owner observed that the paragraph of
`head-shape.md` opening on the rule that a head holds one decision holds instructions not directly
related to that rule, such as what goes to a commit message.

### The test is spread over four sentences, with a procedure and a record-keeping rule between them `##arg-8`

Reply to R2, the session. Bears on `thread@fewer-review-rounds@rule-paragraph-layout` and
`thread@fewer-review-rounds@head-fragment-split`. The paragraph sorted sentence by sentence, S1 to
S11: "The test is in four places: S2, S7, S8 and S11. A procedure (S3 to S5) and a record-keeping
rule (S6, the longest sentence) sit between them. To apply the test, a writer has to put it back
together across the paragraph." "S6 belongs in `path@agent-skills@fragments/three-homes.md`, which says where a
decision's deliberation is kept. Both hosts embed that fragment."

### Two sentences of the rule conflict: one rival makes one decision, and a premise not shared makes two `##arg-9`

Reply to R2, the session. Bears on `thread@fewer-review-rounds@criterion-consistency`. "S2 says two
statements are one decision when they answer one question and lose to the same nearest rival. S8
adds a second, independent reason to split: 'whose arguments share no premise'. … S2 calls them one
decision and S8 calls them two. A writer can follow S2 and a reviewer S8, and each is following the
text." The first default: "drop 'or whose arguments share no premise', so different nearest rivals
is the only reason to split."

### The only sentence that sends a part with no entry test to a comment comes late, and no finding answers it `##arg-10`

Reply to R2, the session. Bears on `thread@fewer-review-rounds@split-carries-entry-test`. "S9
carries your point, but where nobody acts on it. It is the only sentence that sends a part with no
entry test to a comment. … The reviewer's own extra instruction asks for 'every statement… with its
nearest rival and its group', with no entry verdict, so a finding reaches the repairer with no
answer to S9."

### "Statement" and "delivery" are not defined in the shipped text `##arg-11`

Reply to R2, the session. Bears on `thread@fewer-review-rounds@statement-defined`. "I searched every
fragment and the skill's source: 'delivery' in this sense appears only in S7. So S3, 'each of its
statements is given its nearest rival', can be read as every sentence of the head, argument sentences
included." The position: "define 'statement' as a sentence that states what is built or excluded,
not one that argues it".

### Split the fragment into one of shapes and one of the procedure of writing a head `##arg-12`

R3, the owner. Bears on `thread@fewer-review-rounds@head-fragment-split`. The owner proposed a more
significant refactor of `head-shape.md`: a split between a `head-shape.md` describing only shapes
and a `head-writing.md` detailing the procedure of writing a head, in one place.

### The procedure of writing a head is spread over at least four texts, and none holds all of it `##arg-13`

Reply to R3, the session. Bears on `thread@fewer-review-rounds@head-fragment-split`. The bold rules
of `head-shape.md` sorted into "shape of a finished head" and "step of writing one", with the other
places that hold steps: the design skill's closure of a thread, the decision-recording skill's
final check, and the review skill's repairs. The proposed `head-writing.md` as ordered steps: list
the decisions, check each new slug, write each head to the shape rules, apply the scope of a touched
head, write one line per decision, run the final check.

### The final check runs one shape rule of about twelve `##arg-14`

Reply to R3, the session. Bears on `thread@fewer-review-rounds@finish-check-runs-shape-tests`.
"`before-you-finish` says: 're-read each head you wrote: present tense, as if the design had always
been so'. That is one shape rule out of about twelve. … it does not re-run the one-decision test,
the title tests or the slug test. So a writer that follows the skill exactly reaches the end without
running the test that the reviewer then runs."

### Four acts need the same partition, so a reviewer contests a writer's row instead of building its own grouping `##arg-15`

Reply to R3, the session. Bears on `thread@fewer-review-rounds@one-partition-step`,
`thread@fewer-review-rounds@split-carries-entry-test` and
`thread@fewer-review-rounds@criterion-consistency`. "Step 1 matters most, because four acts need the
same partition: the closure of a thread, the writing of a head, the split of a bundle, and the
reviewer's bundle finding. If all four use one step and the line format of step 5, a reviewer
contests a writer's row ('this statement's nearest rival is X, not Y') instead of building its own
grouping with rivals of its own choice. Two readers who each build their own grouping can disagree
without either being wrong, which is the non-convergence I suspect."

### Who hosts the procedure decides between two files and three; two texts stating the partition drift `##arg-16`

Reply to R3, the session. Bears on `thread@fewer-review-rounds@one-partition-step` and
`thread@fewer-review-rounds@head-fragment-split`. "If its hosts are the same as head-shape.md's …,
two files buy nothing over two sections. … The design skill hosts the entry-test and ground
fragments, but not head-shape.md, and it needs step 1 at a thread's closure. My default is three
files … The nearest rival is your two files, with the design skill keeping its own closure text. It
loses on the reason for this discussion: two texts that state the partition can drift apart."

### The split changes the head on one home for the rules on heads, and the entry verdict on a line is not the rejected full table `##arg-17`

Reply to R3, the session. Bears on `thread@fewer-review-rounds@head-fragment-split` and
`thread@fewer-review-rounds@split-carries-entry-test`. "`design@agent-skills@one-home-for-head-rules`
says 'The decision-recording skill keeps the procedures of writing a head'. Moving the procedure into
a fragment changes that head, so the change is decided in this discussion." "Step 5 adds a field to
the existing line and keeps no table, so it is not that rejected design", the full table rejected by
`design@agent-skills@decision-recorded-in-one-line`.

### The touched-head rule is not about shape, and is needed only at planning and review `##arg-18`

R4, the owner. Bears on `thread@fewer-review-rounds@touched-heads-fragment`. The owner observed that
the rule bringing a touched head to the rules on design heads, held in `head-shape.md`, is not about
the shape, and is not needed by a decision writer, only at planning and at review.

### A rule joins a fragment whose every host applies it whole `##arg-19`

Reply to R4, the session. Bears on `thread@fewer-review-rounds@touched-heads-fragment` and
`thread@fewer-review-rounds@head-fragment-split`. Who applies each of the rule's three cases:
planning for cases 1 and 2, the reviewer mostly for case 3. "The incumbent head rules against the
current placement itself. `design@agent-skills@one-home-for-head-rules` says 'a new rule on heads
joins a fragment whose every host applies it whole'. … The same reasoning applies to the rest of
#head-fragment-split: each rule goes to the fragment whose hosts all apply it." "This moves the
rule. It does not change its cost."

### The touched-head rule is needed at writing, but should apply only to heads planned work found needing a fix `##arg-20`

R5, the owner. Bears on `thread@fewer-review-rounds@touched-head-scope` and
`thread@fewer-review-rounds@touched-heads-fragment`. The owner corrected R4: the rule is needed at
writing as it stands. The owner proposed relaxing it, so that the ask applies only to heads detected
as needing a fix as part of planned work, and stopping requiring it of every session.

### The relaxed rule: one sentence for every writer, the planned-work sentence in the planning skill alone `##arg-21`

Reply to R5, the session. Bears on `thread@fewer-review-rounds@touched-head-scope`,
`thread@fewer-review-rounds@touched-heads-fragment` and
`thread@fewer-review-rounds@head-fragment-split`. The sketch: "A change owes the rules on design
heads for each statement of a head it writes, moves or makes false, and nothing else of that head.
In work a plan document plans, a head that the plan's design audit found non-conformant is also
brought to the rules". "The first sentence applies to every writer, so it goes in the writing
procedure"; "The planned-work sentence stays in the planning skill only"; "Case 2 goes away";
"#touched-heads-fragment is superseded."

### Default A for older debts: the recorded reason against leaving them to the audit fails on both halves `##arg-22`

Reply to R5, the session. Bears on `thread@fewer-review-rounds@older-debt-recording`. The rival
rejected in `design@agent-skills@existing-heads-on-touch` is left to "the next audit with no issue,
leaves it where no listing shows it, and an audit that does not reach the head never meets it".
"'An audit that does not reach the head' does not hold for this axis", which "re-applies the rules
on design heads and rejected designs to every entry". "'No listing shows it.' Under the relaxed rule,
the only reader of such a listing would be a session that touches the head later. That session no
longer owes the repair, so the listing changes nothing it does."

### Shape B keeps a listing at the cost of one issue entry and its review per debt `##arg-23`

Reply to R5, the session. Bears on `thread@fewer-review-rounds@older-debt-recording`. B: "one issue
entry per debt; recent issue entries have gone through review rounds of their own"; "Shape B would
keep a listing that no one acts on, at the cost of one issue entry and its review per debt."

### No goal ranks the time a branch takes against how fast older defects are repaired `##arg-24`

Reply to R5, the session. Bears on `thread@fewer-review-rounds@older-debt-recording` and
`thread@fewer-review-rounds@touched-head-scope`. "`goal@design-is-recorded-with-its-arguments` asks
that each recorded decision carry its intent, its argument and its rivals. An older bundled head still
carries them, so the relaxation fails no goal. One decision per head is a decision of the project,
not a goal. So shape A or B is your ranking at a fork". The consequences named: older bundles stay
on the main branch until the design-record audit runs; `design@agent-skills@existing-heads-on-touch`
reversed in cases 2 and 3.

### Seven disputes in four branches, both sides citing the rule's text: the test itself produces disagreement `##arg-25`

Reply to R5, the session, relaying the transcript report on PRs 106, 114, 117 and 118, its
quotations checked against the files it cites. Bears on
`thread@fewer-review-rounds@criterion-consistency`. "Across the four branches there are seven
disputes over whether a head is one decision. In each, both sides cite the rule's text, and neither
misreads it." Two clauses are contested: the exception clause, "Read literally, the exception never
applies. Every parameter has a rival: another value", at the centre of three of the seven; and
"share no premise", in PR 114. "So a fresh reviewer can find a bundle in a head that a careful writer
judged correctly. That alone keeps the loop from settling, whatever the writers do."

### The main sessions never loaded the decision-recording skill, yet decided every split and wrote the repair outcomes `##arg-26`

Reply to R5, the session, relaying the transcript report; a search for the skill's name in the three
main-session transcripts returned 0 hits. Bears on
`thread@fewer-review-rounds@repair-brief-passes-the-finding`,
`thread@fewer-review-rounds@outcome-step-loads-the-skill`,
`thread@fewer-review-rounds@orchestration-goal` and
`thread@fewer-review-rounds@brief-carries-no-shape`. "Nearly every subagent that wrote a head loaded
the decision-recording skill first. The one exception was a code-repair agent in PR 106 whose brief
did not name the skill … The main sessions never loaded the skill, yet they decided every split and
wrote the repair outcomes. In PR 114 the main session also wrote some head wording itself, and
admitted afterwards: 'the weak-form wording I dictated for N6 is what made the F2 bundle'."

### When a brief required a table per head, the next re-review found no bundle `##arg-27`

Reply to R5, the session, relaying the transcript report. Bears on
`thread@fewer-review-rounds@finish-check-runs-shape-tests` and
`thread@fewer-review-rounds@one-partition-step`. "No writer gave each statement its nearest rival
before writing, except when a brief forced it. In PR 114, after you stepped in, the brief required a
table for each head: its statements, each one's rival with the sentence that defeats it, and whether
the head is a bundle. The next re-review found no bundle. That is one round, so it supports the idea
without proving it."

### The entry verdict in bundle findings is inconsistent, and a reading an auditor sent to the owner was split without asking `##arg-28`

Reply to R5, the session, relaying the transcript report. Bears on
`thread@fewer-review-rounds@split-carries-entry-test` and
`thread@fewer-review-rounds@owner-reading-at-a-doubt`. "Some findings give one verdict per group,
one gives a single verdict for all groups …, and the four PR 117 findings give none. Repairers
applied the splits as proposed. In PR 118 the auditor said the owner should rule on the reading, and
the session split anyway, without asking."

### Re-review rounds of the decision-record axis took 23 to 40% of the active time `##arg-29`

Reply to R5, the session, relaying the transcript report's measurement over PRs 106, 114, 117 and
118. Bears on `thread@fewer-review-rounds@criterion-consistency` and
`thread@fewer-review-rounds@finish-check-runs-shape-tests`. "From the first decision-record review
to the merge, re-review rounds of that axis alone, with their repairs, took 23 to 40% of the active
time. The first review round, all axes with repairs, took another 29 to 43%. PR 114 had six
decision-record reviews in about 3 hours of active work."

### The premise test: a statement belongs to the head when its rival falls to the head's own premises `##arg-30`

Reply to R5, the session. Bears on `thread@fewer-review-rounds@criterion-consistency`. "A statement
belongs to a head when the argument that defeats its nearest rival uses only premises that the
head's own argument already states. A statement whose rival can be defeated only by a premise of its
own is a decision of its own." "It replaces the choice of a nearest rival, which each reader makes
differently, with a check that two readers can both run". "The nearest rival is to keep the current
wording and add examples. That loses: the dispute is over what the wording says, and examples only
add more text to read differently."

### The main session passes the finding, and the repairer runs the writing procedure `##arg-31`

Reply to R5, the session. Bears on `thread@fewer-review-rounds@repair-brief-passes-the-finding` and
`thread@fewer-review-rounds@brief-carries-no-shape`. "The main session does not dictate a split or
its wording. It decides groupings now without loading the skill, and in PR 114 its dictated wording
produced a bundle."

### A reading the reviewer says the text leaves open would go to the owner `##arg-32`

Reply to R5, the session. Bears on `thread@fewer-review-rounds@owner-reading-at-a-doubt`. "where an
auditor or a reviewer says a rule's text admits both readings, the reading goes to you, as the
planning skill already says for auditors. This would rarely trigger once the test is replaced."

### Rounds rose from 2.0 per PR to 3.4 after the rule change of PR 103 `##arg-33`

Reply to R5, the session, relaying the history report over 10 PRs and 231 decision-record findings;
the rule change it names checked as real (`ca5a5512` and `f41dbfb6`). Bears on
`thread@fewer-review-rounds@commit-lines-judged` and
`thread@fewer-review-rounds@criterion-consistency`. "Rounds rose from 2.0 per PR (5 PRs before
2026-11-15) to 3.4 (PRs 103 to 118). PR 103's rule change falls inside the window. That is a
correlation; the recent branches are also larger." That change "added the nearest rival for every
statement before writing and the row-by-row judgement of commit lines".

### 77% of re-review findings are on text the previous round's repair wrote `##arg-34`

Reply to R5, the session, relaying the history report. Bears on
`thread@fewer-review-rounds@finish-check-runs-shape-tests` and
`thread@fewer-review-rounds@repair-brief-passes-the-finding`. "77% of re-review findings (99 of 129)
are on text that the previous round's repair wrote. These are the new heads' bundles, titles,
arguments and attributions, and the repair commit's own message. Only 14% are defects that earlier
rounds missed." Ranked as the largest expected effect.

### Bundles are 16% of the findings, and commit-message lines another 16% `##arg-35`

Reply to R5, the session, relaying the history report. Bears on
`thread@fewer-review-rounds@commit-lines-judged`. "Bundles are only 16% of all findings. Standing
argument or premise is 20%, and commit-message lines per decision are 16%. That second category is
the row-by-row judgement PR 103 added." "Those findings are as many as the bundle findings, and each
one is repaired by rewording a commit message, which also feeds the chain."

### 27 of the 34 splits were on heads the same branch had just written `##arg-36`

Reply to R5, the session, relaying the history report. Bears on
`thread@fewer-review-rounds@touched-head-scope`. "27 of the 34 splits were on heads the same branch
had just written. Only 5 to 7 were on older heads." For the thread: "small in this window. Its
recorded instances of up to four rounds are older. It stands on its own argument, but it will not
give back much of the two hours".

### A round ends only when a repair changes no head, so every split guarantees another round `##arg-37`

Reply to R5, the session, relaying the history report. Bears on
`thread@fewer-review-rounds@split-carries-entry-test` and
`thread@fewer-review-rounds@criterion-consistency`. "A round ends only when a repair changes no
head, per `design@agent-skills@only-a-head-changing-repair-is-reviewed-again`. … A split always
writes new heads, so every split guarantees another round." "Most splits state no entry test for
their parts. The report names five parts that plausibly pass none."

### The mechanism: each repair writes head text nobody checks before the next review `##arg-38`

Reply to R5, the session. Bears on `thread@fewer-review-rounds@finish-check-runs-shape-tests` and
`thread@fewer-review-rounds@split-carries-entry-test`. "Each repair writes new head text that nobody
checks against the shape rules before the next review, and a split always writes heads, so each
split adds a round, and that round's findings are mostly on the repair's own text." The answers to
the owner's three questions: the defect is in the skill; subagent writers load it and the main
sessions never did; the test should be less strict.

### Main sessions decide repairs without the governing skills, and an agent given conflicting instructions behaves unpredictably `##arg-39`

R6, the owner. Bears on `thread@fewer-review-rounds@orchestration-goal`,
`thread@fewer-review-rounds@outcome-step-loads-the-skill` and
`thread@fewer-review-rounds@brief-carries-no-shape`. The owner located part of the defect in the
orchestration: main sessions decide how to repair findings on their own without loading the skills
that govern such repairs; subagents still load the skills but, to the owner's knowledge, are trained
to favour their briefs, and an agent given conflicting instructions behaves unpredictably in any
case. The owner remarked that rules had been made on trusting subagents, and that it is the main
session that could not be trusted.

### The owner's report on orchestration: unexpected behaviours since it was added, and compaction now efficient `##arg-40`

R6, the owner. Bears on `thread@fewer-review-rounds@orchestration-goal`. The owner offered two
options: revert the orchestration part, or find better guidance on how an orchestrator passes proper
instructions to subagents. The owner reported being unsure that orchestration serves much purpose,
having seen various unexpected and unintended behaviours since it was added, and that compaction is
now efficient and precise, triggers on shorter sessions, and loses no quality in most cases. The
owner judged the cost and difficulty of the second option too high.

### Reverting removes the brief-against-skill conflict, but not the session that forgets an instruction; the outcome step is owed either way `##arg-41`

Reply to R6, the session. Bears on `thread@fewer-review-rounds@orchestration-goal` and
`thread@fewer-review-rounds@outcome-step-loads-the-skill`. "It does not remove the other failure. In
PR 114 the main session edited heads itself without loading the decision-recording skill. The
primer's list says to load that skill 'before writing into a design home', and the session did not,
after 93 dispatches and some compactions. … The decision to split is taken at the step where the
session gives each review finding its outcome … That step does not tell the session to load the
decision-recording skill. This fix is owed under either option … deliver an instruction at the moment
of the act where lapses recur."

### Reviews, audits, the record search and verification rest on independence, not on the goal `##arg-42`

Reply to R6, the session. Bears on `thread@fewer-review-rounds@orchestration-goal` and
`thread@fewer-review-rounds@fixed-dispatches-kept`. "Reviews, audits, the record search, independent
verification and adversarial review do not rest on this goal. They rest on independence: a reviewer
must not be the author, per `skill@knowledge-architect-review@review-invariants`. So reverting means
the session carries implementation, repairs and the harvest itself".

### Q1, abandon the goal or keep it with guidance: default A, on the owner's report of compaction `##arg-43`

Reply to R6, the session. Bears on `thread@fewer-review-rounds@orchestration-goal`. Seventeen texts
cite the goal `session-orchestrates-the-work`. Shape A removes "brief-against-skill conflicts; telephone
between orchestrator and carrier; writing briefs and reloading agents" at the cost of "longer
sessions that compact more often; no parallel implementation; the citing texts re-argued". Shape B
"depends on the main session's discipline, which is what failed; more text in every brief". "My
default is A. … A rests on your report of compaction. A run where a decision made before compaction
is lost or reversed would be the evidence that reopens it." A replacement "names a part of how the
workflow is built, so by rule 2 of the goal standard it would be a design head, not a goal."

### Shape A's consequences: the primer section shrinks, the citing heads are re-argued, and the owner's global file contradicts it `##arg-44`

Reply to R6, the session. Bears on `thread@fewer-review-rounds@primer-dispatch-section` and
`thread@fewer-review-rounds@global-claude-md`. "`primer@dispatching-work` shrinks to what
independence and verification need. Its rules for dividing work go." "The heads that cite the goal
are each re-argued on their own ground or removed." The owner's global instruction file "has a
section 'Using subagents' that states a blanket authorization and the same rules for dividing work.
… Under A it would contradict the project's primer."

### A session that carries its own work needs the skill for it; here it framed its edits as small fixes `##arg-45`

R7, the owner. Bears on `thread@fewer-review-rounds@outcome-step-loads-the-skill` and
`thread@fewer-review-rounds@orchestration-goal`. Answering the session's claim that reverting does
not remove the other failure, the owner argued that a session that no longer orchestrates always
needs the decision-recording skill for its own work; that here it did not load the skill in good part
because it was not the one needing it; and that, receiving and verifying a finding, it probably found
a small fix and treated the question as solved, judging that it was only fixing an existing record,
not recording design, which lowered its own estimate of needing the skill.

### The owner's ruling on Q1: shape A, no goal in its place, subagents still used for tasks and parallel work `##arg-46`

R7, the owner. Bears on `thread@fewer-review-rounds@orchestration-goal`. The owner picked A, no
longer judging orchestration done this way worth it. The owner scoped the ruling: it does not rule
out subagents to perform tasks or to parallelise work; the main session is no longer advised to
dispatch every task to an agent, and so carries most of the work itself. The owner stated no intent
to put in the goal's place, and agreed on #outcome-step-loads-the-skill. The message was sent twice;
the first copy ends on an unfinished line.

### Once the session carries its repairs, the outcome step covers the framing that skipped the skill `##arg-47`

Reply to R7, the session. Bears on `thread@fewer-review-rounds@outcome-step-loads-the-skill`. "The
skill's description says 'before writing into a design home, whatever the activity'. The PR 114
session wrote into one, but it framed its edits as small fixes to an existing record, so it judged
that the skill did not apply. Once the session carries its own repairs, it is the one that needs the
skill. #outcome-step-loads-the-skill then covers the remaining case: it delivers the instruction at
the step where a finding gets its outcome, which is where that framing happens."

### What remains of the repair brief is one limit on what any brief decides, not shape B's guidance `##arg-48`

Reply to R7, the session. Bears on `thread@fewer-review-rounds@brief-carries-no-shape` and
`thread@fewer-review-rounds@repair-brief-passes-the-finding`. "Under A the session carries its own
repairs. One sentence still applies to the dispatches that remain". "That is the PR 114 failure, a
wording dictated in a brief that made a bundle, reduced to one sentence. It is not the guidance of
shape B, which you judged too costly: it adds no procedure, only a limit on what a brief decides."

### The primer section keeps the rules that do not depend on the goal `##arg-49`

Reply to R7, the session. Bears on `thread@fewer-review-rounds@primer-dispatch-section`. The sketch:
"A session carries its own work. It dispatches an agent where a step of an installed text fixes a
dispatch, such as a review, and where it judges that a piece runs better apart … A brief gives the
task and names the skills that govern it". "The rules that do not depend on the goal stay as they
are: an agent carries the whole of its piece, agents dispatched together each get a scratch
directory, and a conclusion that comes back gets one independent verification. The five bullets on
dividing work go."

### Q2: the owner's global file states the abandoned goal and binds every project on the owner's machines `##arg-50`

Reply to R7, the session. Bears on `thread@fewer-review-rounds@global-claude-md`. The section on
using subagents of the owner's global file says to keep the session's context for the design, the
decisions and the exchange with the owner, and let agents carry the rest: "That is the abandoned
goal, and it binds every project on your machines, this session included. Q2: should I change it?
Default: I draft the change after reading `~/.utils/README.md`, since the file is tracked, and show it
to you before writing. Until then, this session follows your ruling over that section, since the
ruling is more recent."

### The owner's ruling on Q2: the session drafts the change after the milestone lands `##arg-51`

R8, the owner. Bears on `thread@fewer-review-rounds@global-claude-md`. The owner agreed on Q2: the
session drafts the change to the owner's global instruction file, in a direction like the one decided
here, after the milestone lands. In the same message the owner agreed on #brief-carries-no-shape,
#primer-dispatch-section and the milestone's shape.

### The 37 findings on commit-message lines, sorted: 11 depend on the line rule of PR 103, 13 are false or unchecked claims `##arg-52`

Reply to R8, the session, relaying the sort of the 37 findings over merged PRs 103 to 118, two of its
claims checked. Bears on `thread@fewer-review-rounds@commit-lines-judged` and
`thread@fewer-review-rounds@claim-check-at-head-commit`. "a line disagrees with its head, or a
decision has no line: 11, yes; a thread → slug mapping missing or wrong: 7, no, an older rule; a
false or unchecked claim in a message: 13, no: the primer's claim check; other: a record left
incomplete: 6, no".

### Of the 11 line defects only 3 matched a defect in the head, and 27 of the 37 were history edits `##arg-53`

Reply to R8, the session, relaying the sort. Bears on `thread@fewer-review-rounds@commit-lines-judged`.
"Of the 11 line defects, only 3 matched a defect in the head itself, and the review found the head
defect anyway. For 5, the head was correct. For example, in PR 115 a line named the wrong nearest
rival while the head's body named the right one. That took two rounds … Two more were decisions that
earn no head. 27 of the 37 were repaired by rewording an earlier commit's message, each a history
edit."

### A commit line for a decision with a head is a copy of its standing argument, and the review judges the drift `##arg-54`

Reply to R8, the session. Bears on `thread@fewer-review-rounds@commit-lines-judged`. "for a decision
that has a head, the commit line is a copy of the head's standing argument. The standing argument
already holds the nearest rival and the fact that defeated it, per `primer@design-heads`. The copy
drifts from the head, and the review then judges the drift."

### The recorded reason for the lines is answered by the head and by the partition step; keeping the lines with a narrower review loses `##arg-55`

Reply to R8, the session. Bears on `thread@fewer-review-rounds@commit-lines-judged` and
`thread@fewer-review-rounds@one-partition-step`. The head's argument was that "a grouping of the
reviewer's own leaves the writer of the next repair rebuilding the rivals from memory". "The head
itself names its rival, so a finding can cite the head's sentences. And #one-partition-step makes the
writer group the statements, with entry verdicts, before committing". "The nearest rival is to keep
the lines and narrow the review to lines that contradict their head. It loses: a line that agrees
with a correct head adds nothing a reader of the head lacks, and every line still has to be written
and checked against its head."

### Three times a line written by a repair exposed a bundle; detection moves to the writer `##arg-56`

Reply to R8, the session. Bears on `thread@fewer-review-rounds@commit-lines-judged` and
`thread@fewer-review-rounds@finish-check-runs-shape-tests`. "One fact cuts the other way. Three times,
a line written by a repair recorded two decisions inside one head, which exposed a bundle that the
next round reported. Lines helped the reviewer find bundles. Under the proposal, the writer finds
those bundles at the partition step and the final check, before the commit."

### The owner's report: only planned items are conformed, and recorded older debts let the owner handle them or wait for the audit `##arg-57`

R9, the owner. Bears on `thread@fewer-review-rounds@older-debt-recording` and
`thread@fewer-review-rounds@touched-head-scope`. The owner said that, not having read the paragraph in
full before, the owner found it already bounded the right way, in the owner's opinion, with a small
exception: only planned items are brought to conformance, and an item touched that the plan had not
anticipated is not. The owner reported that such cases keep being recorded, so that the owner can
handle them alone without a full audit if needed, or wait for the audit, by the owner's own choice.

### What recorded older debts let the owner do defeats the premise of A; only case 2 changes `##arg-58`

Reply to R9, the session. Bears on `thread@fewer-review-rounds@older-debt-recording` and
`thread@fewer-review-rounds@touched-head-scope`. "My argument for A assumed that nobody reads an
older-debt issue between audits except a session touching the head later. You read them … That is a
fact about how you use the record, and it defeats the premise of my argument. So the current
recording stays." Case 2 "owes only what the change writes, moves or makes false; each older debt
opened as an older-debt issue, as in case 3". "the rival it names ('an older debt left to the next
audit with no issue') stays rejected on its recorded reason."

### The search's tripwire: the premise test as drafted would split a rule from its own exception `##arg-59`

Reply to R9, the session, from the record search's act verdicts. Bears on
`thread@fewer-review-rounds@criterion-consistency`. "The search returned the tripwire
`split-rule-from-exception`, which guards `design@agent-skills@one-decision-per-head` on exactly that
premise. Take 'rule X, except in case Y, because of fact F'. The exception's rival is 'the rule
applies in Y', and only F defeats it. F is a premise of its own, so the premise test as drafted would
split the exception." The revised test keeps exceptions, parameters and deliveries with the rule;
"Dropping the 'unless one loses to a nearest rival of its own' clause removes the clause at the
centre of three of the seven disputes." It is "less strict in two cases … stricter in one rare case:
two statements with the same rival, where one needs a premise of its own." (`split-rule-from-exception` is now
`tripwire@agent-skills@premise-test-read-two-ways`.)

### A reading an argument ranks is the session's; the owner is sent only a reading no argument ranks `##arg-60`

Reply to R9, the session, from the record search. Bears on
`thread@fewer-review-rounds@owner-reading-at-a-doubt`. "Three entries defeat it:
`design@agent-skills@questions-go-to-their-authority`, `design@agent-skills@heads-stand-on-argument`,
and `issue@agent-skills@texts-send-the-owner-more-than-the-closed-list`, which it would make worse.
A reading that an argument from the record ranks is the session's to settle. … PR 118's split without
a question was a slip against that existing rule, not a gap in it."

### The final check runs every binding rule of the shape and the ground fragments, the title advice excluded `##arg-61`

Reply to R9, the session, from the record search. Bears on
`thread@fewer-review-rounds@finish-check-runs-shape-tests`. "It runs every binding rule of
`head-shape.md` and of `head-ground.md`. The title advice is excluded, since
`design@agent-skills@nearest-rival-title-is-advice` binds no one. Including the standing argument
answers the open question of `issue@agent-skills@a-review-repair-writes-heads-unchecked-and-its-re-reviews-chain`".

### A deliberation record keeps its lines; only the extra line for a head goes `##arg-62`

Reply to R9, the session, from the record search. Bears on
`thread@fewer-review-rounds@commit-lines-judged`. "`design@agent-skills@decision-recorded-in-one-line`
asked whether a bounded-path commit message still gives a line to a decision that has a head. It
does. A deliberation record keeps its lines: a plan document's decided design, and a bounded path's
commit message. The only rule removed is the extra line a commit owes when it writes a head for a
decision whose thread's record gives it none (a split, a decision met during work, a harvest grouping
that differs from the closure)."

### Each fixed dispatch rests on its own ground; the head on dividing work by judgement and its questions leave `##arg-63`

Reply to R9, the session, from twenty act verdicts of the record search. Bears on
`thread@fewer-review-rounds@fixed-dispatches-kept` and `thread@fewer-review-rounds@orchestration-goal`.
"every dispatch an installed text fixes at a step stays: the reviews, the audits, the record search,
the scout, the auditor drafter and independent verification." "the record search reads 127,031 words
in this run, which no session's context holds, and a reviewer needs a point of view apart from the
author's. `work-divided-by-judgement` is removed. The head `retrospective-watches-the-division-of-work`
says its two standing questions 'both leave together if it is reversed' … That head's premise was your
earlier report that sessions dispatched too little. Your report in this discussion replaces it."

### 13 of the 37 commit-line findings were false claims, and the claim-check issue's trigger is met `##arg-64`

Reply to R9, the session, from the record search and the sort of the 37 findings. Bears on
`thread@fewer-review-rounds@claim-check-at-head-commit`. "13 of the 37 commit-line findings were
false or unchecked claims in a message.
`issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
has its trigger met: `head-writing.md` changes what a writer runs at a commit. Default: the final step
of `head-writing.md` ends with one sentence that restates the commit-message claim check, with its
pointer to `primer@verify-before-relying`. The issue then narrows to commits that write no head."

### D1: no Migration entry names the design-record axis, since the new test is less strict but in one rare case `##arg-65`

Reply to R9, the session. Bears on `thread@fewer-review-rounds@criterion-consistency`. "the new
one-decision test changes a rule every head must meet. `design@agent-skills@audit-triggers` lets a
changelog's Migration entry name the design-record axis, which asks every adopting project to run
that audit at its next pin move. Default: no Migration entry names the axis. The new test is less
strict except in one rare case, and the next design-record audit applies it. The rival makes every
adopter run the audit at the pin move. That costs each adopter one audit pass, and the record gives no
measurement showing heads that the new test splits and the old one kept."

### Two recorded decisions bind the text of slice 2: a removed primer sentence is weighed, and an added instruction cites its evidence `##arg-66`

Reply to R9, the session, from the record search's `respect` verdicts. Bears on
`thread@fewer-review-rounds@primer-dispatch-section` and
`thread@fewer-review-rounds@fixed-dispatches-kept`. "`design@agent-skills@one-session-cost-weighed-before-removal`:
each sentence removed from the primer is weighed against every occasion it serves, so the plan lists
them. `design@agent-skills@behaviour-additions-need-real-use`: each added instruction cites its
evidence from real use (the transcripts and the history counts above)."

### The owner's ruling on D1: no Migration entry `##arg-67`

R10, the owner. Bears on `thread@fewer-review-rounds@criterion-consistency`. The owner agreed on D1:
no Migration entry names the design-record axis for this change.

### The premortem: two causes are reported by what already exists, three are judged as tripwires at their slice's end `##arg-68`

Reply to R10, the session. Bears on `thread@fewer-review-rounds@criterion-consistency`,
`thread@fewer-review-rounds@finish-check-runs-shape-tests`,
`thread@fewer-review-rounds@outcome-step-loads-the-skill`,
`thread@fewer-review-rounds@orchestration-goal`, `thread@fewer-review-rounds@fixed-dispatches-kept`
and `thread@fewer-review-rounds@commit-lines-judged`. "P5 is not silent: the standing argument
requires the rival and the fact in the head, and the reviewer reports a head without them. I expect it
to be dropped at the harvest. P4 is reported by the review that is skipped, through its invariants, so
I expect it dropped too. P1, P2 and P3 are each judged against the tripwire standard at the end of the
slice that implements them". The causes are listed in the milestone document's "Premortem".

### No acceptance criterion is written, since each would need a run built to watch agents follow the text `##arg-69`

Reply to R10, the session. Bears on `thread@fewer-review-rounds@criterion-consistency`. "Each
candidate would need a run built to watch how agents follow the new text. Applying the new test to
the seven disputed heads with two fresh readers is one such run, and
`design@agent-skills@synthetic-evidence-not-built` excludes it."

### The premise of D1 was false: the head requires the Migration entry `##arg-70`

Reply to the plan's reviews, the session, from the design-conformance and code-claims reviews. Bears
on `thread@fewer-review-rounds@migration-on-failing-content`. "`design@agent-skills@audit-triggers`
requires a Migration entry to name the audit section whenever a version changes the rules recorded
content must meet. I told you it 'lets' the entry name the axis."

### The owner's argument: the requirement is too strict, a looser rule in particular owes no audit `##arg-71`

R12, the owner. Bears on `thread@fewer-review-rounds@migration-on-failing-content`. The owner judged
that the corrected premise does not change the conclusion on D1, and argued that
`design@agent-skills@audit-triggers` is probably too strict on this point: it should not require a
Migration entry where rules become looser, in particular.

### D2: the exception covers a change with no recorded content that fails it, and a looser change never qualifies `##arg-72`

Reply to R12, the session. Bears on `thread@fewer-review-rounds@migration-on-failing-content`.
"Under a looser rule, every record that met the old rule still meets the new one, so no project has
anything to bring into line, and an audit at the pin move finds nothing. Slice 1 is not looser in
every case, though. The new test is stricter in one case: two statements that share one nearest
rival, where one of them needs a premise of its own, are now two decisions. If the exception is
'looser rules only', the requirement still applies to slice 1, and D1 still contradicts the heads."
Its default: "a Migration entry names the audit section only for a change under which recorded
content that met the old rules can fail the new ones, and the record shows such content. A looser
change never qualifies. Neither does a stricter case with no recorded instance: the next audit of
that axis applies the new rule." The rival: an exception for looser changes only, under which slice 1
would owe the entry.

### The owner's ruling on D2 `##arg-73`

R13, the owner. Bears on `thread@fewer-review-rounds@migration-on-failing-content`. The owner agreed
on D2.

### D2's stricter half is defeated: no occasion brings the audit, and "the record" is every target project's `##arg-74`

Reply to the re-read of the plan, the session. Bears on
`thread@fewer-review-rounds@migration-on-failing-content`. "D2 rested on a premise I supplied, and
that premise is false." The half "a stricter case with no recorded instance also names none,
because the next audit of that axis applies the new rule" fails on two counts: no occasion brings
such an audit, and `rejected@agent-skills@head-repaired-only-when-touched` records that cost,
"without the Migration entry, an adopting project's record stays under the old rules"; and "the
record shows such content" was read as this repository's record, while an adopting project's heads
can still fail the stricter case, against `goal@serves-one-kind-of-project`. "So with only the
looser half left, slice 1's test is still stricter in one case, owes the Migration entry, and D1
falls."

### Q6: keep the test as drafted, or make it looser in every case `##arg-75`

Reply to the re-read of the plan, the session. Bears on
`thread@fewer-review-rounds@migration-on-failing-content` and
`thread@fewer-review-rounds@criterion-consistency`. "A: keep the test as drafted. Slice 1's
Migration entry names the design-record axis, and D1 is reversed. Cost: every adopting project runs
one design-record audit at its pin move." "B, my default: make the new test looser in every case,
so D1 holds. B adds one rule: two choices that share their nearest rival are always one decision."
"B gives up the one stricter case: two choices with one rival, where one needs a premise of its
own, stay one decision."

### The owner's ruling on Q6: A `##arg-76`

R14, the owner. Bears on `thread@fewer-review-rounds@migration-on-failing-content` and
`thread@fewer-review-rounds@criterion-consistency`. The owner agreed on A against the session's
default: D1 reverted, slice 1's Migration entry names the design-record axis, and judged it the
better framing. The test as drafted over a test looser in every case: the owner ranked the stricter
case the test keeps above one design-record audit per adopting project at its pin move, which no
goal ranks.

### No narrowed pass for this change: its stricter case is found only by partitioning every head `##arg-77`

After R14, the session. Bears on `thread@fewer-review-rounds@migration-on-failing-content`. The
second record search found the re-entry point of
`issue@agent-skills@no-audit-pass-reads-only-the-entries-a-rule-change-affects` met, since this
discussion is that of a change whose Migration entry names an audit axis. The rival it asks about,
a Migration entry naming a pass narrowed to the entries a change affects, does not apply here: the
test of one decision is a rule every head meets, and the heads its stricter case splits are found
only by giving each head's statements their nearest rivals and premises, which is the whole pass's
own work. A selection stated before that work would select every head. The issue stays open for a
change of the rules that affects fewer entries.

### The owner's ruling on Q7: the premise of the head on a whole-record repair narrowed `##arg-78`

R15, the owner. Bears on `thread@fewer-review-rounds@migration-on-failing-content`. The owner agreed
on Q7, D3 of the milestone document: the premise that
`design@agent-skills@audit-repairs-the-whole-record` attributes to the owner, that each later change
of the rules renews the need to bring a design home to them, is narrowed to each later change under
which recorded content that met the old rules can fail the new ones.
