# Slice 1: the rules on heads cut by act

The spec of the first slice of `milestone@plans@fewer-review-rounds`. Read the milestone's
`README.md` first: its names, its additions to "How the work is done" and its premortem bind this
slice. The threads and their arguments are in the milestone's `deliberation.md`.

This slice changes installed text, its build's host table, and this repository's record; it adds
no logic. Each head it writes or rewrites is written under
`skill@knowledge-architect-decision-recording` read whole, a reversal under its reversal check.

## Builds

In this order, each step a commit or more of its own:

1. **The conforming step**, per "The conforming step" of
   `skill@knowledge-architect-planning@cutting-steps-and-slices`, for each head of "What is already
   decided" below that the design audit's auditor finds non-conformant and that a later step writes
   into.
2. **The move**, in commits that hold the move alone: the sentences of
   `path@agent-skills@fragments/head-shape.md` that the mapping table below sends to
   `planned@agent-skills@fragments/head-writing.md` or `planned@agent-skills@fragments/decision-partition.md`
   move there unchanged; `FRAGMENT_HOSTS` of `path@agent-skills@src/lib.rs` gains the two rows of
   "Decided design"; each host gains its placeholder lines; the design skill's grouping at a
   thread's closure, in `skill@knowledge-architect-design@threads-and-states`, is replaced by the
   host line of `decision-partition.md`; `cargo klarch install-agent-skills`. The move changes no
   rule's wording, so a review can diff it as a relocation.
3. **The test of one decision**, in `head-shape.md` and `decision-partition.md`, as "Decided design"
   states it: `thread@fewer-review-rounds@criterion-consistency` and
   `thread@fewer-review-rounds@statement-defined`.
4. **The partition step's entry verdict, and the reviewer's and the auditor's bundle finding**:
   `thread@fewer-review-rounds@one-partition-step` and
   `thread@fewer-review-rounds@split-carries-entry-test`, in `decision-partition.md`, the reviewer's
   section "The predicates" and the auditor's draft shape.
5. **The writing procedure's final check and record step**:
   `thread@fewer-review-rounds@finish-check-runs-shape-tests`,
   `thread@fewer-review-rounds@claim-check-at-head-commit` and
   `thread@fewer-review-rounds@commit-lines-judged`, in `head-writing.md`; the head-specific
   re-reads of `skill@knowledge-architect-decision-recording@before-you-finish` point to the final
   check; the reviewer's row-by-row judgement of lines narrowed to a decision with no head.
6. **The scope of a touched head**: `thread@fewer-review-rounds@touched-head-scope` and
   `thread@fewer-review-rounds@older-debt-recording`, in `head-writing.md`, and the harvest
   sentence of `skill@knowledge-architect-planning@working-a-slice`, point 6.
7. **The outcome step**: `thread@fewer-review-rounds@outcome-step-loads-the-skill`, in
   `skill@knowledge-architect-review@what-review-leaves`.
8. **The changelog entry** of `knowledge-architect-agent-skills`, in its `Next release` section,
   after reading `design@knowledge-architect@changelog-entries`,
   `design@knowledge-architect@entry-owning-component` and
   `design@knowledge-architect@versioning-policy` whole: no Migration entry names the
   design-record axis, per D1 of the milestone document; then `cargo klarch index`.
9. **The harvest**, per "Harvest" below.

Each step from 2 ends with `cargo klarch install-agent-skills` and the installed copies under
.claude committed with it, per `path@agent-skills@CLAUDE.md`.

## Claims

- **C1. Every rule of head-shape.md as it stands lands in exactly one of the three fragments.**
  Test: the mapping table below read against head-shape.md at the slice's base, sentence by
  sentence, `%%` lines included. Shown to fail: a rule in no row, or in two.
- **C2. Each fragment ships in exactly the texts its row of `FRAGMENT_HOSTS` names.** Test: the
  crate's tests, `cargo test -p knowledge-architect-agent-skills`. Shown to fail: with the design
  skill's row for `decision-partition.md` removed, staged first, the test fails, as
  `cargo x mutate` shows.
- **C3. head-shape.md states no step of a procedure.** Test: each of its sentences read and
  classed as a property of a finished head, in the commit message of step 2. Shown to fail: the
  slug check with `klarch id`, which head-shape.md holds at the slice's base.
- **C4. The test of one decision is stated once, with no "share no premise" and no "unless one
  loses to a nearest rival of its own".** Test: a search of `path@agent-skills@fragments/`,
  `path@agent-skills@content/` and the installed copies under .claude for "share no premise",
  "nearest rival of its own" and "answer one question and lose", matching across a line break,
  returning no hit; and a reading of each text that states when two statements are one decision.
  Shown to fail: the search at the slice's base returns the paragraph "A head holds one decision."
- **C5. A bundle finding and an auditor's draft for a bundle carry an entry verdict per group.**
  Test: the reviewer's and the auditor's installed texts read at the instruction. Shown to fail:
  the reviewer's text at the slice's base asks for "its nearest rival and its group" alone.
- **C6. The outcome step loads the governing skill before an outcome is chosen.** Test: the review
  skill's installed text read at the step. Shown to fail: the text at the slice's base names no
  load there.
- **C7. The record passes, and the installed copies match their sources.** Test:
  `cargo klarch check`, and the gates `cargo x gates` runs for a change to the installed text.

## Audit subjects

- `path@agent-skills@fragments/head-shape.md`, `path@agent-skills@fragments/head-ground.md`,
  `path@agent-skills@fragments/head-entry-tests.md`, `path@agent-skills@fragments/three-homes.md`,
  and `FRAGMENT_HOSTS` with its tests in `path@agent-skills@src/lib.rs`.
- The hosts: `skill@knowledge-architect-decision-recording`, `skill@knowledge-architect-design`,
  the reviewer, the auditor, `skill@knowledge-architect-review@what-review-leaves`,
  `skill@knowledge-architect-planning@working-a-slice`.
- `issue@agent-skills@whether-a-fragment-s-hosts-are-separate-sites-for-entry-test-2`, which the
  harvest meets when it judges whether a rule stated by one fragment earns a head.
- `rejected@agent-skills@conformance-in-the-harvest`, whose text describes case 2 as it stands
  today.

## Fails alone on

- A head that two fresh readers of the new test would split differently, found by a reviewer on a
  later branch: P1 of the milestone's premortem.
- A repair of a later branch that reaches its re-review with a defect the final check names.

## Premises that expire

None: slice 2 changes no rule this slice writes.

## What is already decided

**The decisions this slice reverses or rewrites** are listed with their citing texts in the
milestone document's "What is already decided"; slice 1 repairs the rows marked "slice 1".

**The heads this slice's work or harvest touches without reversing them**, drawn from the heads
`cargo klarch show` lists as citing each decision this slice changes, and from a grep of the
design homes of every Component for "share no premise", "list missed", "one line per decision" and
"lose to the same nearest rival", each kept where a step or the harvest will change its text:

- `design@agent-skills@new-or-reshaped-head-needs-design`: restates the one-question wording of the
  test.
- `design@agent-skills@entry-slug-unrelated-to-its-thread`: counts its sites for entry test 2 in
  the shape rules and the design skill's closure, which the move changes.
- `design@agent-skills@new-slug-refused-by-design-or-rejected-entry`: names head-shape.md as the
  text that states its rule.
- `design@agent-skills@attribution-replaces-quotation` and `design@agent-skills@audit-outcomes`:
  state when an older debt is converted or opened, case 2 included.
- `design@agent-skills@thread-mapped-to-the-entries-it-gave` and
  `design@agent-skills@design-home-write-loads-recording`: name the text that delivers them.
- `design@agent-skills@shared-text-fragment`, `design@agent-skills@restatement-size-test`,
  `design@agent-skills@primer-limit`, `design@agent-skills@component-head-reasons-over-each-criterion`,
  `design@agent-skills@scoped-auditor-on-touched-heads`, `design@agent-skills@audit-repairs-the-whole-record`,
  `design@agent-skills@bounded-work-found-unbounded-moves-to-the-full-path`,
  `design@agent-skills@seed-review` and `design@agent-skills@term-defined-at-first-load`: cite a
  head this slice changes; each is kept on the list where its citing sentence restates what
  changes, and dropped by the design audit otherwise, with the reason in the audit's commit.

## Decided design

### The fragments, by act: `thread@fewer-review-rounds@head-fragment-split` and `thread@fewer-review-rounds@one-partition-step`

- `head-shape.md` holds the properties of a finished head: present tense; the slug, its level and
  its place; a list item is no definition site; the statement first and the slug last; the title
  advice; the title states the rule; the title does not mislead; the test of one decision; the
  purpose head reasons over each criterion; fidelity to the position the owner was shown; the slug
  and the title do not mislead; the `**Relies on:**` list.
- `decision-partition.md` holds the partition step: each statement of a decision, as
  `thread@fewer-review-rounds@statement-defined` defines one, given its nearest rival; the
  statements grouped into decisions by the test of `head-shape.md`; each group given its entry
  verdict, the entry test it passes or "a comment at its code", by the entry tests of
  `head-entry-tests.md`.
- `head-writing.md` holds the procedure, in order: the partition step; each new slug checked with
  `klarch id`; each head written to `head-shape.md` and `head-ground.md`; the scope of a touched
  head; the record of the decisions; the final check.
- Hosts: `decision-partition.md` by the design skill, the decision-recording skill, the reviewer and
  the auditor; `head-writing.md` and `head-shape.md` by the decision-recording skill, the reviewer
  and the auditor.
- Decision lines:
  - each rule goes to the fragment whose every host applies it whole; rival, two fragments with the
    design skill keeping its own closure text; defeated by the fact that two texts then state the
    partition and drift.
  - `head-shape.md` holds no procedure; rival, one paragraph reordered in place; defeated by the
    final check, which runs `head-shape.md` whole and would run procedure as a property.

### The test of one decision: `thread@fewer-review-rounds@criterion-consistency` and `thread@fewer-review-rounds@statement-defined`

Illustration of the shape:

> A rule's exception (a case the rule does not cover), its parameter (a value the rule takes) and
> its delivery (where the rule is stated or applied) belong to its head. Any other statement belongs
> to the head when the argument that defeats its nearest rival uses only premises the head's
> argument states; a statement whose rival is defeated only by a premise of its own is a decision of
> its own. A statement states what is built or excluded; a sentence that argues for one is no
> statement.

- Decision lines:
  - exception, parameter and delivery always with the rule; rival, "unless one loses to a nearest
    rival of its own"; defeated by the fact that every parameter has a rival value, so the clause
    reads two ways, and by three of the seven disputes measured.
  - a statement splits only on a premise of its own; rival, "different nearest rivals, or arguments
    that share no premise"; defeated by the two clauses' conflict on a pair with one rival and no
    shared premise, met in pull request 114.
  - a statement states what is built or excluded; rival, every sentence of the head; defeated by the
    partition it would make of every argument sentence.
- Against the current test, the new one is less strict for an exception and for statements with
  different rivals whose defeat uses the head's premises, and stricter for two statements with one
  rival where one needs a premise of its own.

### The bundle finding: `thread@fewer-review-rounds@split-carries-entry-test`

- A reviewer's finding on a head holding more than one decision, and an auditor's draft, give the
  partition step's output whole: each statement, its nearest rival, its group, and each group's
  entry verdict. The writer of the repair applies each verdict, and runs the partition step again
  on every head it leaves.
- Decision line: the entry verdict in the finding; rival, the finding as it stands, statements,
  rivals and groups; defeated by the parts that plausibly pass no entry test and took a head, five
  named in the session's reply to R6, and the findings of pull request 117 that gave none.

### The final check and the record: `thread@fewer-review-rounds@finish-check-runs-shape-tests`, `thread@fewer-review-rounds@claim-check-at-head-commit` and `thread@fewer-review-rounds@commit-lines-judged`

- The final step of `head-writing.md` runs every binding rule of `head-shape.md` and
  `head-ground.md` on each head as committed; the title advice binds no one and is not run. It ends
  with one sentence restating the claim check of a commit message, with its pointer to
  `primer@verify-before-relying`.
- A decision with a head takes no line in the commit that writes it; the head holds the nearest
  rival and the fact that defeated it. A decision with no head keeps its line. The mapping of a
  thread to its entries' slugs is kept. A deliberation record keeps its lines: a plan document's
  decided design and a bounded path's commit message.
- The reviewer judges heads, and judges a line only for a decision with no head.
- Decision lines:
  - every binding rule of both fragments at the final check; rival, present tense alone as now;
    defeated by the 99 of 129 re-review findings on repair text.
  - the claim check restated at the final step; rival, the primer's statement alone; defeated by
    the 13 false or unchecked claims among the 37 commit-line findings.
  - no line for a decision with a head; rival, lines kept and the review narrowed to lines that
    contradict their head; defeated by the five line defects whose head was correct, and the 27 of
    37 commit-line findings repaired by a history edit.

### The scope of a touched head: `thread@fewer-review-rounds@touched-head-scope` and `thread@fewer-review-rounds@older-debt-recording`

- Case 1 unchanged: a head a plan lists is brought to the rules before the change that touches it.
- Case 2 becomes case 3: a head a plan's list missed owes only the statements the change writes,
  moves or makes false; each older debt of it is opened as an older-debt issue.
- Case 3 unchanged.
- Decision lines:
  - case 2 as case 3; rival, the missed head conformed in the change; the owner ranked the time a
    branch takes above the conformance of a head no plan sized, in R9, which no goal ranks.
  - older-debt issues opened by whoever meets the debt; rival A, no issue, the audit finds the
    debt; defeated by the owner's report in R9 that the owner reads the listing between audits.

### The outcome step: `thread@fewer-review-rounds@outcome-step-loads-the-skill`

- Before giving a finding its outcome, the session loads the skill that governs what the finding
  is about: `skill@knowledge-architect-decision-recording` for a finding on a design home.
- Decision line: the load at the outcome step; rival, the load at writing alone, as the primer's
  list says today; defeated by the main sessions of pull requests 106 and 114, which decided splits
  and repair outcomes, and in 114 edited heads, with no load, framing the edit as a fix of an
  existing record, as the owner reported in R7.

## Mapping tables

The rules of head-shape.md at the slice's base, each to its fragment:

| rule, by its opening words | fragment |
| --- | --- |
| "The deliberation is not copied into the head." | head-shape.md |
| "A head is written as if the design had always been so." | head-shape.md |
| "Never list what cites a head" | head-shape.md |
| "A decision that relies on the checker of this workflow" | head-shape.md |
| "Give the decision a slug anchor" | head-shape.md |
| "A new entry's slug is checked with `{{command}} id`" | head-writing.md |
| "When the decision comes from a thread of a design discussion, its entry takes its slug" | head-writing.md |
| "A list item is not a definition site either" | head-shape.md |
| "The statement comes first and the slug last" | head-shape.md |
| "A title false of the nearest rival it beat tells the reader most." | head-shape.md |
| "A title states the rule that decided" | head-shape.md |
| "A title must not mislead." | head-shape.md |
| "A head holds one decision.": the test | head-shape.md |
| "A head holds one decision.": when it runs, a split's re-run, the thread's closure | decision-partition.md and head-writing.md |
| "A head holds one decision.": the line per decision in a commit message | head-writing.md, narrowed by step 5 |
| "A head holds one decision.": each part to a head or a comment | decision-partition.md |
| "The head that argues a Component's existence reasons over each default criterion" | head-shape.md |
| "A head is read against the position the owner was shown" | head-shape.md |
| "The slug and the title do not mislead" | head-shape.md |
| "A head or a principle may end with a list of what it stands on" | head-shape.md |
| "A head that a change touches is brought to the rules" | head-writing.md, case 2 changed by step 6 |

## Losing alternatives

The rivals each decision line above names, and:

- the current test kept with examples added: the disputes are over what its words say, and
  examples add words to read two ways.
- shape B of `thread@fewer-review-rounds@older-debt-recording`, the reviewer alone opens an
  older-debt issue: the session meets older debts too.

## Harvest

At the end of the slice, under `skill@knowledge-architect-decision-recording`. Each new slug is
checked with `cargo klarch id` before it is used. The entry tests decide whether each decision
earns a head; a rule stated by one fragment alone meets
`issue@agent-skills@whether-a-fragment-s-hosts-are-separate-sites-for-entry-test-2`, and the
harvest names the reading it takes.

- `thread@fewer-review-rounds@criterion-consistency` and
  `thread@fewer-review-rounds@statement-defined`: `design@agent-skills@one-decision-per-head`
  rewritten in place, its test and its standing argument; the test it replaces judged by the
  recording tests for a `rejected` entry; `tripwire@agent-skills@split-rule-from-exception` re-aimed at the
  new test or removed, by the tripwire standard; cause P1 judged.
  `#criterion-consistency → one-decision-per-head`, `#statement-defined → one-decision-per-head`.
- `thread@fewer-review-rounds@head-fragment-split` and `thread@fewer-review-rounds@one-partition-step`:
  `design@agent-skills@one-home-for-head-rules` rewritten.
  `#head-fragment-split → one-home-for-head-rules`, `#one-partition-step → one-home-for-head-rules`.
- `thread@fewer-review-rounds@split-carries-entry-test`:
  `design@agent-skills@reviewer-reports-the-partition` and
  `design@agent-skills@thread-yields-its-decisions-at-closure` rewritten.
- `thread@fewer-review-rounds@finish-check-runs-shape-tests` and
  `thread@fewer-review-rounds@claim-check-at-head-commit`: judged by the entry tests; where none
  passes, a `%%` line at the instruction and the commit; cause P2 judged.
- `thread@fewer-review-rounds@commit-lines-judged`:
  `design@agent-skills@decision-lined-in-the-commit-that-writes-its-head` reversed, judged by the
  recording tests for a `rejected` entry; `design@agent-skills@decision-recorded-in-one-line`
  narrowed; cause P5 judged.
- `thread@fewer-review-rounds@touched-head-scope` and
  `thread@fewer-review-rounds@older-debt-recording`: `design@agent-skills@existing-heads-on-touch`
  and `design@agent-skills@pre-harvest-conformance` rewritten on case 2;
  `rejected@agent-skills@conformance-in-the-harvest` read again.
- `thread@fewer-review-rounds@outcome-step-loads-the-skill`: judged by the entry tests, against
  `design@agent-skills@design-home-write-loads-recording`, whose reason it delivers at another
  site.
- The issues: an older-debt issue opened for the three points of
  `design@agent-skills@shared-text-fragment` deferred in
  `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`; then
  that issue, `issue@agent-skills@a-review-repair-writes-heads-unchecked-and-its-re-reviews-chain`
  and `issue@agent-skills@the-one-decision-per-head-head-holds-an-account-and-an-unrunnable-measurement`
  closed; the round counts of the fifteen pull requests added to the series of
  `issue@agent-skills@the-review-cost-counts-are-not-compared-yet`;
  `issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
  narrowed to commits that write no head.
