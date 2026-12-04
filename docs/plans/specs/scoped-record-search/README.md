# The record search reads a selection computed from seeds, design principles get a home of their own, and a head may list what it relies on

## Status and audience

This spec is the plan of the work that replaces the record search's reading of the whole record
with a selection computed from seeds, adds an agent that reviews the seeds and reads every title
before the selection, adds a register of design principles read whole by every search in their
scope, and adds an optional `**Relies on:**` list to design heads and principles. It leaves the
repository in a commit of its own once its work and its harvest have landed and the review before
the merge has read the tip that holds it.

- It is written for a session that did not witness the design discussion that produced it.
- Where this spec and a design home disagree on a point that "What is already decided" does not
  list as reversed or rewritten, the design home wins, and the disagreement is a defect of this
  spec.
- Every name it uses is defined in it, under Names or New names, or exists in the tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits: no default awaits it; D1, under "Defaults awaiting the owner", is ruled.
- **The spec merges before its work, in a pull request of its own**, per
  `design@agent-skills@plan-landing-is-not-tied-to-its-work`: step 1's first commit adds a built-in
  register with a required home, which changes what the per-commit gate checks, so the commit that
  adds this spec would fail the gate on the work's branch. The work then starts on a branch of its
  own from main, its first commit step 1's first commit, per
  `thread@scoped-record-search@code-moves-placement`.
- It was assembled from one transcript. The discussion begins at the owner's message that opens "I
  want to relax the design record searches that this project asks in design discussions and slice
  audits." and ends at the owner's message "agreed on this table". It is committed as
  [the transcript](transcripts/1.txt). Find the session by that opening message, not by a file
  name.

**The rounds**, each named by the opening words of the owner's message; "the reply to round n" is
every message of the session between round n and round n + 1:

| round | the owner's message opens |
| --- | --- |
| 1 | "I want to relax the design record searches that this project asks in design discussions and slice audits." |
| 2 | "Q1 agreed on this way to measure" |
| 3 | "About citation-means-reliance, I would consider making it official" |
| 4 | "I agree with the overall shape of the Relies on section." |
| 5 | "I think we've converged." |
| 6 | "agreed on principles relying on another one" |
| 7 | "For the principle standard, the difference IMO" |
| 8 | "For the draft wording of principle standard, I think it might also be important" |
| 9 | "applying to more than one component is not a requirement" |
| 10 | "Point 2 was idneed your previous message" |
| 11 | "agreed on this table" |
| 12 | "Q8: I think we planned to add to the design standard about citing other heads" |
| 13 | "q9 default, session judges" |
| 14 | "Q10 default, leave for later" |
| 15 | "q11 default" |
| 16 | "D1 defqult too" |

The questions the session put to the owner carry the labels Q1 to Q11 and the material findings F1
to F4, numbered in the transcript but for Q8 to Q11; the owner's answers are attributed in the
items of [the deliberation](deliberation.md). Rounds 12 to 15 answer Q8 to Q11, and round 16
rules D1; the session put them during the reviews of this spec, after the owner's word on the last
checkpoint table: the committed transcript ends before them, so their attribution in this spec is
their whole record.

## How the work is done

Per `skill@knowledge-architect-planning@working-a-slice`, the work of a spec, with a review of the
work after each of the four steps, per `thread@scoped-record-search@work-split`.

## Names

- **the record search**: the saved workflow `knowledge-architect-record-search`, source
  `path@agent-skills@content/workflows/record-search.js`, which runs `klarch worklist --out`, the
  searcher agents of `agent@knowledge-architect-record-searcher`, and `klarch worklist --verify`, at
  three occasions: the design grounding of `skill@knowledge-architect-design`, the design audit of
  `skill@knowledge-architect-planning@working-a-slice` point 2, and the intake of
  `skill@knowledge-architect-retrospective-intake`.
- **`worklist`**: the command `klarch worklist`, whose library is `path@query@src/worklist.rs` and
  whose grouping is `path@query@src/graph.rs`; its parsing is in `path@cli@src/cli/mod.rs`.
- **the whole record**: every entry of every register but the plan registers and the item
  registers, as `record_kinds` in `path@query@src/graph.rs` keeps them.
- **a seed**: a reference the work names, given to `worklist` as `--seed` or through `--seeds-from`;
  by `design@agent-skills@seeds-name-decisions`, a design head or a declared-register entry the
  work changes or stands on. A goal or a principle named so is a seed too, and is not expanded.
- **a unit entry**: a design head or an entry of a declared register, an entry of the role `Unit`
  of `Role` in `path@query@src/graph.rs`.
- **a head cites an entry**: the head's text holds a backticked reference to that entry.
- **V1**: the selection of `thread@scoped-record-search@seeded-selection`: the seeds, every entry
  that cites a seed, every entry a seed cites, one hop, with the standing entries attached to them.
  The variants measured beside it, each with the same attached entries: **V1a**, the seeds and the
  entries that cite them; **V3**, V1 and the heads that cite V1's citers, two hops back; **VF**, V1
  and the other heads of each seed's file; **V2a** and **V2**, V1a or V1 and the other heads of the
  level-two section of each selected head; **VC**, every head of each Component holding a seed, and
  the heads of other Components that cite a seed.
- **attached standing entries**: the `rejected` entries a selected unit entry cites, and the issues
  and tripwires that cite a selected unit entry, as `gathered` in `path@query@src/graph.rs`
  attaches them to a cluster today, but without its filter on the cluster's own search unit, line
  318: an attached entry of another search unit is selected too, and goes to its own unit's
  remainder. A pull-in, an entry a `search-whole-for` rule selects, a goal and a principle attach
  none.
- **a pull-in**: an entry the seed review names as one that may bear on the work; it is read whole,
  its neighbours are not selected through it, and it attaches no standing entry.
- **the title-pass trial**: one agent run in the reply to round 6, beside this discussion's
  whole-record search, which read the title of every entry of the record, a listing the session
  built in its scratch space, with the draft, and named seeds to add, pull-ins and candidate
  principles; its picks were then compared with the search's verdicts. Its count is a lead, not a
  ground, per `design@agent-skills@synthetic-evidence-not-built`; the picks a reading confirmed are
  used.
- **the reversal check**: the reading, before a decision is reversed, of every text that stands on
  it, as the repair bullet of `skill@knowledge-architect-decision-recording@reversal-check` asks;
  the `**Relies on:**` lists tell it which citing heads and principles stand on the decision, among
  every citing text `cargo klarch show` lists.
- **the seed review**: the agent of `thread@scoped-record-search@seed-review`.
- **the title listing**: the file `worklist` writes for the seed review, defined under the decided
  design of `thread@scoped-record-search@seed-review`.
- **the left-out list**: the entries of the whole record that a search's selection did not hold.
- **planned files**: the files of the tree that the work's draft or plan document says it will
  change or create.
- **a Component the work touches**: the deepest Component holding a planned file, and every
  Component enclosing it, the root included, per `primer@checker-model`: "A Component is bound by
  the design of the root and of every intermediate Component that encloses it". At an intake, which
  plans no file, the Components whose text the received findings name, given to `worklist` as
  `--component`. The mapping table "A planned file and the Components it touches" gives it whole.
- **a principle**: an entry of the register `principle` that step 1 adds, defined by the standard
  of `thread@scoped-record-search@principle-standard`.
- **a direction change, D**: a verdict of a past search whose outcome changed the direction of the
  work: a shape dropped, moved or reversed. **A gap fill, G**: a verdict whose outcome filled a gap
  with no change of direction. These are the owner's classes of round 1.
- **K01 to K49**: the 49 record searches of this repository run under the current verdict set, from
  2026-11-10 to 2026-12-02, measured in the discussion; **S1 to S16**: the 16 record searches of the
  project thaum, at `path@elsewhere@../games/thaum`, measured likewise.
- **the conformance reviewer**: `agent@knowledge-architect-design-conformance-reviewer`.
- **the heads derived from the goals refactor**: the heads that the commit "[goals] The one pass: 21
  goals in the root's goals home, under the standard of three kinds, and no goal in any Component"
  (`1561d612` on main, found by `git log --grep='The one pass: 21 goals'`) lists under "New heads",
  each argued on the in-change path of the design skill when a goal became design.

## What the work is

**What exists today.**

- `worklist --out` packs every entry of the whole record into searcher agents, whatever the work,
  per `design@agent-skills@search-reads-the-whole-record` and the heads of `register@query@design`
  it rests on: `design@query@record-is-every-register-entry`, `design@query@packed-by-search-unit`,
  `design@query@cluster-rooted-at-a-subject`, `design@query@residual-grouped-by-search-unit` and
  `design@query@clusters-packed-under-a-word-bound`. Over the 45 searches of K01 to K49 that the
  size measurement reports, which sets aside K03, K05 and K09 as abnormal and names no fourth
  search left out, a search read 1,127 entries and
  about 298,000 words on average. This discussion's own search packed the record into 26 agents,
  about 3.7 million subagent tokens.
- The search runs again, whole, for a thread that opens on a subject the first search did not
  cover, per `design@agent-skills@record-searched-before-the-work`.
- `--seed` only marks: a seed's citers are never graded `unrelated`, per
  `design@agent-skills@a-seed-and-its-citers-are-never-unrelated`.
- The goal agents grade every goal whole, per `design@agent-skills@searcher-grades-goals` and
  `design@query@goal-context-once`.
- No register holds design principles. Rules that constrain later design decisions are design
  heads, some stated piecewise in several Components: in K16, 13 heads across `check`, `model` and
  `agent-skills`, among them `design@check@the-regime-has-no-opt-out`,
  `design@model@a-reference-is-live-in-every-prose` and `design@agent-skills@plain-text-is-no-repair`,
  together state that every reference in every prose is judged, with no opt-out, and no head states
  that rule as one: `design@agent-skills@plain-text-is-no-repair` cites
  `design@check@the-regime-has-no-opt-out` as a narrower stance
  making the same argument, and the other two cite neither of the others.
- No syntax marks which citations of a head are premises of its argument. Of the citations between
  heads, a stratified sample of 80 here and 50 in thaum found 46% and 50% that express reliance; the
  rest are pointers, member lists and contrasts.
- The register `goal` is the one built-in register the root alone carries, per
  `design@model@goal-register-carried-by-the-root-alone`, cited with no anchor, per
  `design@model@root-register-reference-has-no-anchor`. `Registers::built_in` and
  `is_root_register_name` in `path@model@src/manifest.rs` declare it; `home_text` in
  `path@create@src/command.rs` writes its home in a new project; the mock projects of
  `path@testing@tests/projects/` carry it.

**The issues this spec schedules**, both closed in the commit that adds this spec.

The issue `a-lighter-pass-for-untouched-components` of `agent-skills`. Its closing condition, a
lighter pass with the rule that decides what it reads lightly, is met by this spec's selection and
seed review; the rule is not by Component, per `thread@scoped-record-search@component-selection`.
Its leads:

- the owner's earlier proposal of a searcher that reads titles and reads deeper where a title raises
  a doubt, which `thread@scoped-record-search@seed-review` builds;
- a title shows neither a tripwire's firing clause nor a deferred issue's trigger, which the title
  listing answers by holding both;
- which Components the work does not touch can be computed, and a cluster of an untouched Component
  with an edge into a cluster of a touched one is read whole; and `klarch worklist` can take a
  Component filter without changing the report format: the selection by Component lost, per
  `thread@scoped-record-search@component-selection`, and the planned files give the Components the
  work touches for the principles and the declared registers alone;
- the owner reported that filtering by the Components touched may make sense in a project with more
  Components, and that the owner expects to start a project of about 30 core Components, about 20
  of them nearly standalone: no measurement of that project exists, and the selection's cost follows
  the seeds, not the count of Components, per `thread@scoped-record-search@seeded-selection`.

Its measured costs that bear on this spec's threads:

- two slice audits whose work lists held 21 and 22 searchers, above the 20 agents the harness
  started at once, the rest sent as slots freed: the bound on agents started at once that
  `thread@scoped-record-search@seed-review-load` keeps in view when the title listing is cut over
  several seed reviewers;
- a follow-up search made the day of a first search over the same record, 18 agents and about 2.7
  million subagent tokens, of whose 6 verdicts that asked something 4 repeated the first search's
  and 2 were new: the cost of a second whole-record search that
  `thread@scoped-record-search@rerun-per-thread` replaces by a search of the new thread's selection;
- two searches where 4 of 18 and 6 of 18 agents graded every entry `unrelated`, and thaum's second
  search of one discussion, for seven threads opened after the first, which packed the whole record
  into 15 agents and found three conflicts that changed the design.

Its other costs are superseded by this spec's own measurements over K01 to K49 and S1 to S16: the 9
agents over this repository at `ed9dd60` and the 8 agents and 3 sent alone over thaum at `edd2cb5d`,
measured at the decision of the whole-record search; the 12 agents of the intake of seventeen
files; and the sizes of `bears.md` and `may-bear.md` at the groundings and the slice audits, which
the issue itself marked as replaced by the verdict report of `design@agent-skills@verdict-report`.

The issue `worklist-rs-holds-a-writer-and-a-judge-past-one-read` of `query`, graded `closes,
close-with-the-work` by the discussion's search: this spec plans the split of
`path@query@src/worklist.rs` whole, `thread@scoped-record-search@worklist-split`, which meets its
closing condition, "a split of the module planned and committed before the work that next changes
the writer". Its facts, on which that thread's decided design rests: a Read of the file returned lines
1 to 1263 of 3123, 52,538 tokens against a cap of 25,000; the writer, `write` and the packing it
calls, and the judge, `verify`, `check`, `judge_reports`, `judge_report`, `outputs`,
`closing_sections` and `write_all`, change apart, two commits having changed the judge alone; and
the signal against a split, that both halves read the same formats, `agents.txt`, `work.txt`, the
snapshot and the report's line grammar, which the third module of the split answers.

**Outside the work**, each with what owns it:

- the verdict set and the report format, `design@agent-skills@verdict-report`, beyond the row that
  `principle` takes, and the judgements of `worklist --verify`;
- the standing-state review before every merge,
  `design@agent-skills@standing-state-review-before-every-merge`;
- reopening `design@agent-skills@one-record-searcher`, which
  `issue@agent-skills@a-record-search-misses-what-is-added-after-it` schedules on the owner's word:
  this discussion does not reopen it, so the issue's re-entry point, a design discussion whose own
  work includes that reopening, is not met, and the issue is not edited;
- the rest of `issue@agent-skills@the-review-does-not-ask-whether-items-are-cited-where-they-bear`.
  The owner ruled Q8 in round 12: the standard that a head cites what it relies on, the
  `**Relies on:**` standard, each item cited in the body and judged by the decision-record review
  axis, answers part of the issue, and the citation of heads in code is separate work. Two parts
  are the session's decisions, not the owner's: that the conformance reviewer, owed at every merge
  whose message carries a grounding search's lines, answers the issue's question on a departure
  from what bears on the work; and that the review table's other questions are separate work too.
  The harvest rewrites the issue to what remains;
- how parallel work is partitioned among agents in general,
  `issue@agent-skills@how-parallel-work-is-partitioned-among-agents`, which stays open with its
  question: this spec decides only how step 2's one-time pass is partitioned, per
  `thread@scoped-record-search@conformance-partition`;
- narrowing V1 to the `**Relies on:**` lists, which waits for the lists to be complete, per
  "Later consequences";
- thaum's own manifest rule for its register `rules`, which thaum writes after its pin move;
- widening `thread@scoped-record-search@rerun-per-thread` to a decided thread whose shape changes
  after the search, an option an agent the session dispatched to answer the search's verdicts
  offered in the reply to round 8, and the session did not take: a shape that changes after the
  search is the case `issue@agent-skills@a-record-search-misses-what-is-added-after-it` records, and
  is left to it.

## What is already decided

**Rests on, not argued again:**

- `design@agent-skills@one-record-searcher`, `design@agent-skills@verdict-report`,
  `design@agent-skills@session-acts-on-the-verdicts`, `design@agent-skills@search-reads-the-draft`,
  `design@agent-skills@no-thread-closes-before-the-search`, `design@agent-skills@design-audit-checks-fit`;
- `design@agent-skills@searcher-grades-goals`, `design@query@goal-context-once`,
  `rejected@query@goals-pull-their-citers`, `rejected@agent-skills@goal-seeds`;
- `design@agent-skills@title-states-the-rule`, `design@agent-skills@one-decision-per-head`,
  `design@agent-skills@nearest-rival-title-is-advice` (the seed review reads titles written under
  that advice);
- `design@agent-skills@synthetic-evidence-not-built` (the title-pass trial's count is a lead, its
  picks used where a reading confirmed them, and the seed review's recall is judged in real use, by
  the label "left out by the search");
- `goal@the-owner-decides` and `design@agent-skills@questions-go-to-their-authority` (the session
  judges each principle candidate against the standard, on the owner's ruling Q9 of round 13, and
  lists every verdict under "Decided", where the owner contests it);
- `design@model@goal-register-carried-by-the-root-alone`,
  `design@model@root-register-reference-has-no-anchor`, `design@check@heading-register-two-shapes`
  (the pattern the register `principle` follows, its home in either shape);
- `design@agent-skills@work-divided-by-judgement` (the seed review is one agent, merged with the
  title pass);
- `design@query@verify-reads-the-snapshot-and-no-model`;
- `design@agent-skills@a-reference-claims-a-revisit`: every reference still claims a revisit; the
  `**Relies on:**` list marks the subset that are premises of the standing argument, per
  `design@agent-skills@standing-argument-in-head`;
- `design@check@no-citation-direction-rule`: unchanged, since a principle's list may hold heads, per
  `thread@scoped-record-search@principle-relies-on`;
- `design@agent-skills@record-split-found-by-a-command`, kept standing by
  `thread@scoped-record-search@subject-notice`;
- `design@agent-skills@search-record-kept-per-occasion`,
  `design@agent-skills@plan-commits-the-generated-lines` and `design@model@plan-document-directory`,
  kept standing by `thread@scoped-record-search@left-out-list-survives`.

**Reversed or rewritten**, each with the texts its change repairs. The sites are those
`cargo klarch show` lists as referencing the head at main `3e0f52ab`, and those a grep of the
changed wording returns. Their line numbers are those of main `3e0f52ab`, but in
`path@agent-skills@docs/design/record-search.md`, which this spec's branch edits, where they are
those of the branch's tip. A site in a design home, another head among them, is rewritten in place
by the harvest; every other site is judged and updated at the step named.

| head | change | texts repaired, and the step |
| --- | --- | --- |
| `design@agent-skills@search-reads-the-whole-record` | reversed: the search reads a selection. Its ground: the owner withdrew in round 10 (Q7) the judgement the head attributes to the owner, that a choice by title was bad practice, a clause that left the head in the first review's repairs, on the owner's word Q11 of round 15, the head standing meanwhile on its other premise, that the rival rests on every pointer being a reference; the owner reported in round 10 that titles hold fairly good information to carry such a decision, better since `design@agent-skills@one-decision-per-head`, a judgement of what is plausible, recorded as the owner's report; and the coverage measured over K01 to K49 and S1 to S16 | the issue this spec closes, in this spec's commit; the wording "the whole record" at step 3 in `path@query@README.md` (line 5), `path@query@CRATES-IO.md` (line 3), `path@cli@README.md` (lines 64 and 376), and in `path@agent-skills@content/skills/design/SKILL.md` (lines 497 and 513), `path@agent-skills@content/skills/planning/SKILL.md` (line 623), `path@agent-skills@content/skills/retrospective-intake/SKILL.md` (line 66), `path@agent-skills@content/skills/development/SKILL.md` (lines 22 and 31), the doc comment of `worklist` in `path@cli@src/cli/mod.rs` (line 98), which is its help text, and the module docs of `path@query@src/graph.rs` (line 1) and `path@query@src/worklist.rs` (lines 1 and 145) |
| `design@agent-skills@seeds-name-decisions` | rewritten: seeds decide the selection, the seed review adds to them; a goal or principle seed is not expanded | `path@agent-skills@content/skills/design/SKILL.md` line 558, `path@agent-skills@docs/design/record-search.md` lines 280, 288 and 501, `register@query@design` line 304; step 3 |
| `design@agent-skills@record-searched-before-the-work` | rewritten: every standing entry is covered at each occasion by the seed review's reading of every trigger, re-entry point and firing clause, and read whole when pulled in; a new thread's search grades its whole selection against the thread; the evidence on misses is argued again with the measurements of this spec | `path@agent-skills@content/skills/design/SKILL.md` line 495, `path@agent-skills@content/skills/planning/SKILL.md` lines 614 to 640, `path@agent-skills@docs/design/plan-documents.md` line 113, `path@agent-skills@docs/design/project-configuration.md` line 199, `path@agent-skills@docs/design/record-search.md` line 404, `path@agent-skills@docs/design/retrospective.md` line 137, `path@agent-skills@docs/design/reviews.md` lines 12 and 82, `issue@agent-skills@a-pending-ruled-file-is-reached-by-no-installed-search` (lines 80 and 97), `issue@agent-skills@a-record-search-misses-what-is-added-after-it` (line 111); step 3 |
| `design@agent-skills@search-runs-once-the-shapes-settle` | rewritten: the search once the shapes settle reads the selection of the draft; a thread opened after it gets a search of its own selection, per `thread@scoped-record-search@rerun-per-thread`, never a pass over the entries changed since, per `rejected@agent-skills@delta-search-at-convergence`; its cost argument is argued again | `path@agent-skills@content/skills/design/SKILL.md` lines 494 to 520, `path@agent-skills@docs/design/design-skill-and-heads.md` line 10, `path@agent-skills@docs/design/development.md` line 336, `path@agent-skills@docs/design/record-search.md` lines 429 and 499, `register@agent-skills@rejected` line 489; step 3 |
| `design@agent-skills@search-runs-a-saved-workflow` | rewritten: the workflow runs the seed review before `worklist` at every occasion; its `args` gain the planned files, empty at an intake; one workflow still serves the three occasions | `path@agent-skills@content/agents/record-searcher.md` line 10, `path@agent-skills@docs/design/record-search.md` line 172, `path@agent-skills@docs/design/reviews.md` line 160, `issue@agent-skills@a-record-search-misses-what-is-added-after-it` (line 145), `register@query@design` line 420, and the design, planning and retrospective-intake skills where they name the workflow's `args`; step 3 |
| `design@agent-skills@workflow-runs-the-worklist` | rewritten: the first step is the seed review, which runs the listing; `worklist --out` runs in the second | `path@agent-skills@content/agents/record-searcher.md` line 12, `path@agent-skills@docs/design/dispatching.md` line 99, `path@agent-skills@docs/design/record-search.md` line 34, `path@agent-skills@content/workflows/record-search.js`; step 3 |
| `design@agent-skills@a-seed-and-its-citers-are-never-unrelated` | rewritten ground: "an entry that cites a seed claims a revisit when the seed changes", the rule and its cost unchanged | `path@agent-skills@content/agents/record-searcher.md` line 19, `path@agent-skills@docs/design/record-search.md` lines 239, 373 and 480; `judge` in `path@query@src/worklist.rs`, whose line 1895 refuses `unrelated` on a seed or an entry citing a seed, is re-read; step 3 |
| `design@agent-skills@code-change-reads-its-record` | reworded, decision unchanged: "It is no record search" | the head itself in `path@agent-skills@docs/design/project-configuration.md` line 176, `path@agent-skills@content/skills/development/SKILL.md` lines 22 and 31; the other sites `cargo klarch show` lists cite the decision, which does not change; step 3 |
| `design@agent-skills@retrospective-asks-about-missed-entries` | rewritten: the question watches the selection, whose recall this spec measures, and names a fourth cause, an entry outside the selection that the seed review did not pull in | `path@agent-skills@content/skills/retrospective/SKILL.md` lines 150 to 155, `path@agent-skills@docs/design/retrospective.md` line 163; re-read: `issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts` (line 46), `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it` (line 82); step 3 |
| `design@agent-skills@split-issue-reenters-at-planning` | rewritten: the seed review reads every issue's re-entry point at the grounding and pulls a met one in, where it is graded `trigger-met`; the rule is unchanged | `path@agent-skills@content/skills/design/SKILL.md` line 519, `path@agent-skills@content/skills/planning/SKILL.md` line 424, `path@agent-skills@content/skills/development/SKILL.md` line 117, `path@agent-skills@content/agents/code-shape-reviewer.md` line 51, `path@agent-skills@fragments/module-split.md` line 10; `issue@agent-skills@an-issue-s-re-entry-point-is-read-by-no-review` rewords its sentence on the search agent to name the seed review, and stays open; the split issues citing the head need no change; step 3 |
| `design@agent-skills@code-split-scout` | reworded: dispatched "before the record search"; it runs before the seed review | `path@agent-skills@content/agents/code-split-scout.md` line 7, `path@agent-skills@content/skills/design/SKILL.md` line 516, `path@agent-skills@content/skills/planning/SKILL.md` lines 425 and 644; step 3 |
| `design@agent-skills@tripwire-admission-test` | one premise sentence reworded: the intake's seed review reads every tripwire's **Fires when:** against the received file, and a tripwire it meets is read whole | `issue@agent-skills@a-tripwire-on-agent-behaviour-fires-where-this-project-cannot-see` rewords its re-entry sentence (line 97); `path@agent-skills@fragments/tripwire-standard.md` condition 2 stays true; step 3 |
| `design@agent-skills@plan-read-against-the-record`, `design@agent-skills@verdicts-reach-the-conformance-review` | rewritten: the conformance reviewer computes the left-out list and labels a finding on an entry in it "left out by the search"; at a merge, the conformance axis is owed whenever the commit message carries a grounding search's lines | `path@agent-skills@content/agents/design-conformance-reviewer.md` line 52, `path@agent-skills@content/skills/planning/SKILL.md` line 790, `path@agent-skills@docs/design/dispatching.md` line 126, `path@agent-skills@docs/design/record-search.md` lines 349, 371 and 505, `path@agent-skills@docs/design/reviews.md` line 64, `register@agent-skills@rejected` line 491, the row of the design-conformance axis in `skill@knowledge-architect-review@review-axes`; re-read: `issue@agent-skills@a-light-verdict-s-demand-can-be-left-unanswered`, `issue@agent-skills@the-review-does-not-ask-whether-items-are-cited-where-they-bear`; step 3 |
| `design@agent-skills@subject-split-standard` | ground restated, rule kept: its first test rests on the worst case, a selection that reaches a whole subject | `path@agent-skills@fragments/subject-split.md` line 11 and the texts that host it, `path@agent-skills@content/skills/component-creation/SKILL.md` line 26, `path@agent-skills@content/skills/planning/SKILL.md` line 427; step 3 |
| `design@query@record-is-every-register-entry`, `design@query@packed-by-search-unit`, `design@query@cluster-rooted-at-a-subject`, `design@query@residual-grouped-by-search-unit`, `design@query@clusters-packed-under-a-word-bound` | rewritten: `worklist --out` packs the selection, not the whole record; a subject read in part is the point of the reversal; the notice of a subject above the bound stays computed over the whole subject | `register@query@design` (lines 94 to 97, 106, 141, 185, 190, 291), `path@query@src/worklist.rs` (lines 345 and 632), `path@check@docs/design/entities-and-headings.md` line 51, `register@query@rejected` line 86, `path@agent-skills@content/skills/retrospective-intake/SKILL.md` line 75, `path@agent-skills@content/skills/planning/SKILL.md` lines 429 and 430, `path@agent-skills@docs/design/record-search.md` lines 16, 203 and 567, `path@agent-skills@docs/design/development.md` line 299, `path@agent-skills@docs/design/what-earns-a-record.md` line 127, `register@agent-skills@rejected` lines 508 and 555, `path@cli@README.md` line 384, `issue@query@a-register-home-given-as-work-is-read-twice-and-shrinks-every-agent-s-bound`; step 3 |
| `design@query@occasion-shaped-output` | rewritten: `generated-lines.md` and `fit-lines.md` mark each seed and each pull-in; the snapshot holds the planned files, the Components named at an intake, the seeds, the pull-ins and the whole selection | `register@query@design` lines 246, 397, 399 and 415, `path@query@src/worklist.rs` line 1486, `path@agent-skills@docs/design/record-search.md` lines 265 and 616; re-read: `issue@agent-skills@a-criterion-admitted-without-condition-two-can-have-no-record-at-the-leaving`, `issue@agent-skills@the-intake-s-search-lands-a-batch-s-whole-neighbourhood-on-one-session`, `issue@query@two-query-heads-may-each-bundle-a-second-decision`; step 3 |
| `design@query@context-entries-given-whole` | rewritten: an entry a graded entry cites that no agent grades is given by its title line, but a head cited by an attached issue or tripwire, which is given whole | `register@query@design` lines 107, 130 and 171, `path@query@src/graph.rs` line 19; step 3 |
| `design@query@worklist-writes-and-verifies-the-reports` | rewritten: `--out` takes the pull-ins, the planned files, the Components named at an intake and the seed review's added seeds as `--seed`, writes them and the whole selection into its snapshot, and prints the selection's size; a mode writes the title listings; `--verify` marks seeds and pull-ins in the lines it writes; a mode computes the left-out list from a snapshot | `path@query@src/worklist.rs` line 146, `path@agent-skills@content/agents/record-searcher.md` line 20, `path@agent-skills@docs/design/record-search.md` lines 8, 117, 242, 264 and 309, `register@agent-skills@rejected` line 557, `register@query@design` line 270; re-read: the four `query` issues `cargo klarch show` lists; step 3 |
| `design@model@registers-are-declared` | rewritten: twelve registers are compiled in, `principle` refused in a location's `registers` list as `goal` is (step 1); a declared register may carry its search rule, `search-whole-for` (step 3) | `path@check@README.md` lines 237 and 332, `path@check@docs/design/run-model.md` lines 25 and 185, `register@check@rejected` line 328, `path@check@src/check/registers.rs` line 636, `path@model@docs/design/anchors.md` line 55, `path@model@docs/design/paths-and-links.md` line 95, `path@model@docs/design/plan-documents.md` line 176, `path@model@src/manifest.rs` lines 13, 18 and 2584, `path@model@src/entity.rs` line 9; step 1, and step 3 for the key |
| `design@agent-skills@design-home-is-built-intent` | member: the principles home is a design home for every rule that names one | `path@agent-skills@docs/design/owner-and-intent.md` line 449, `path@agent-skills@docs/design/plan-documents.md` lines 168, 194, 205, 218 and 253, `path@agent-skills@docs/design/premortem-and-tripwires.md` line 14, `path@agent-skills@docs/design/project-configuration.md` line 78, `path@agent-skills@docs/design/what-earns-a-record.md` line 68, `register@agent-skills@rejected` line 162, `issue@model@a-span-with-an-empty-head-is-malformed-against-its-head` (line 42), and `primer@intent-and-claims` in `path@agent-skills@content/PRIMER.md`; step 1 |
| `design@agent-skills@goals-bind` | rewritten: a principle binds as a presumption above a head and below a goal; a head that conflicts with a principle without arguing the departure is presumed the defect | `path@agent-skills@docs/design/project-configuration.md` line 71, `primer@goals-bind` in `path@agent-skills@content/PRIMER.md`; step 1 |
| `design@agent-skills@design-record-axis` | rewritten: its corpus adds every principle; its rules add the principle standard, the presumption of a principle over a head, and the rules of the two lists | `skill@knowledge-architect-project-audit@design-record-axis` and `agent@knowledge-architect-design-record-auditor`, through their sources under `path@agent-skills@content/`; the cases of `design@agent-skills@audit-outcomes`: a head that is a principle is applied as a split, and a head conflicting with a principle without an argued departure is routed as a divergence, per `design@agent-skills@divergence-routed-by-its-authority`; the work's branch writes a Migration entry naming the axis's section in the changelog of `agent-skills`, per `design@agent-skills@audit-triggers`; steps 1 and 2 |
| `design@agent-skills@shared-code-decisions-go-to-the-lowest-enclosing-component` | rewritten: except a decision the principle standard admits, which goes to the principles home with its `**Constrains:**` list | `path@agent-skills@content/skills/component-creation/SKILL.md` line 53, `path@agent-skills@docs/design/components.md` lines 207 and 228, `path@agent-skills@fragments/owning-component.md` line 7; step 1 |
| `design@agent-skills@dependency-decision-home` | rewritten first sentence: "a decision that constrains the code of more than one Component, other than one the principle standard admits"; a dependency decision stays a head | `path@agent-skills@content/skills/component-creation/SKILL.md` line 56, `path@agent-skills@docs/design/components.md` line 169, `path@agent-skills@docs/design/goals.md` line 292, `path@agent-skills@fragments/owning-component.md` line 5; step 1 |
| `design@agent-skills@repairs-read-against-the-record` | member: the record check also reads the principles home | `skill@knowledge-architect-agent-configuration@admission-standard` through its source, `path@agent-skills@docs/design/audit-workflow-axis.md` line 199, `path@agent-skills@docs/design/premortem-and-tripwires.md` line 167, `register@agent-skills@tripwire` lines 103 and 111; step 1 |
| `design@agent-skills@pre-harvest-conformance`, `design@agent-skills@scoped-auditor-on-touched-heads` | rewritten, by D1, ruled in round 16: a touched head is a head the plan's work or its harvest touches, not the harvest alone; conformance stays out of the harvest, per `rejected@agent-skills@conformance-in-the-harvest` | the definition in `path@agent-skills@content/skills/planning/SKILL.md` lines 459, 460, 467 to 470 and 658; `path@agent-skills@docs/design/audit-record-axes.md` line 125, `path@agent-skills@docs/design/design-skill-and-heads.md` lines 301 and 327, `path@agent-skills@fragments/head-shape.md` line 107; re-read: `issue@agent-skills@a-record-search-misses-what-is-added-after-it` (line 88), `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it` (lines 117 and 118); step 3, and the harvest closes `issue@agent-skills@a-touched-head-is-defined-by-the-harvest-and-not-by-the-plan-s-steps` |
| `design@agent-skills@existing-heads-on-touch` | one sentence added: adding a `**Relies on:**` list of references the head's body already cites touches no head, like re-pointing a reference, since the list changes no decision and no argument | `path@agent-skills@fragments/head-shape.md` line 106 and the texts that host it, `path@agent-skills@docs/design/audit-method.md` line 426, `path@agent-skills@docs/design/design-skill-and-heads.md` line 332, `path@agent-skills@docs/design/owner-and-intent.md` line 288; re-read: the two touched-head issues, `issue@agent-skills@the-review-cost-counts-are-not-compared-yet`, `issue@check@core-heads-bundle-decisions-with-many-citing-sites`; step 2 |
| `design@agent-skills@verdict-report` | member: `principle` takes the row of `design`, with the skeleton of `design@query@skeleton-names-the-admitted-verdicts` | `path@agent-skills@content/agents/record-searcher.md` line 16, `path@agent-skills@content/skills/retrospective-intake/SKILL.md` line 76, `path@agent-skills@docs/design/development.md` line 279, `issue@agent-skills@a-light-verdict-s-demand-can-be-left-unanswered`, `register@query@design` lines 245 and 259; step 3 |
| `design@check@orphan-rejected-entry` | rewritten: a citation from a principle counts, as one from a design entry does | `orphans` in `path@check@src/check/references.rs` (line 27, the function with its doc comment at lines 89 to 116, and the tests at lines 1050 to 1054, 1145, 1195 and 1236), `path@agent-skills@content/agents/routing-reviewer.md` line 42, `path@agent-skills@docs/design/what-earns-a-record.md` line 108, `path@check@README.md` line 242, `path@model@src/records.rs` line 254, `issue@query@no-command-lists-the-standing-entries-citing-a-set-of-entries` (line 60); step 1 |
| `design@check@tripwire-horizon-unchecked` | decision kept, ground rewritten: its clause that no syntax exists for a field of a heading entry is dropped, since this work builds one; `rejected@check@validity-marker-checked` loses the same premise and keeps its other reason, that a marker would protect none | `issue@query@no-command-counts-a-tripwire-s-horizon` (lines 48 and 60), `path@check@docs/design/registers.md` lines 31 and 39; harvest |

**Members recorded directly**, each covered by its head's argument, per `primer@design-heads`:
`design@check@nothing-of-a-project-is-compiled-in` (a second built-in root register; step 1),
`design@check@citation-free-paths` (`register@goal`'s row gains the principles home, with the code
of `path@check@src/check/citation_free.rs`; step 1), `design@agent-skills@one-home-for-head-rules`
(the rules of the `**Relies on:**` list go to the head-rules fragment; step 2). The reading of the
principles home at the grounding before a change is no member of
`design@agent-skills@enclosing-design-read-at-grounding`, whose argument covers the design homes of
the Components enclosing the one touched: it answers another question, and takes a head of its own,
harvested from `thread@scoped-record-search@design-principles`.

**The heads the harvest will touch** without reversing or rewriting them:

- the three members above;
- the heads the table above marks as reworded, or as gaining a member, with their decision
  unchanged: `design@agent-skills@code-change-reads-its-record`, `design@agent-skills@code-split-scout`,
  `design@agent-skills@tripwire-admission-test`, `design@agent-skills@design-home-is-built-intent`,
  `design@agent-skills@repairs-read-against-the-record`, `design@agent-skills@existing-heads-on-touch`
  and `design@agent-skills@verdict-report`;
- `design@model@root-register-reference-has-no-anchor`, whose words "today the register `goal`"
  turn false at step 1;
- the heads step 4 splits or moves into the principles home.

By D1, ruled in round 16, a touched head is a head the plan's work or its harvest touches, so the
list holds the heads a step edits, `design@model@root-register-reference-has-no-anchor` at step 1
and the heads step 4 splits or moves, beside those the harvest writes into; step 2's
`**Relies on:**` lists touch no head, per F2. A head a step edits is brought to the rules before
that step's commit, by the conforming step or in the step itself; one the harvest writes into,
before the harvest.

The list was drawn from the verdicts of the discussion's search, the rows of the table above and
the citing sites `cargo klarch show` lists. The design-record auditor of
`skill@knowledge-architect-planning@cutting-steps-and-slices` judges it at the design audit that
starts the work, and each head a verified draft finds non-conformant gets a conforming step before
the harvest, cut at that audit as `skill@knowledge-architect-planning@working-a-slice` says of a
gap. A head step 4 splits or moves is judged alone by the auditor briefed to check, before step 4's
commit, as that skill says of a split or a move.

**The verdicts of the discussion's search that changed something**, beyond the rows above, with
their outcome; the other verdicts are in [the discussion's search](search/discussion-1.txt):

- `rejected@agent-skills@entry-test-for-unbuilt-work` (brings-back): the draft standard's "constrains
  work not yet built" repeated the refused test; the standard was rewritten to read the argument,
  with the deletion test, per `thread@scoped-record-search@principle-standard`.
- `rejected@agent-skills@one-agent-reads-every-standing-entry` (brings-back): answered by
  `thread@scoped-record-search@seed-review-load`. The seed review reads every trigger, re-entry point
  and firing clause, not every standing entry whole, and its listing is cut by search unit above the
  bound, so the entry's reason, one agent's load growing with the project, is defeated in part: the
  entry stays `live` for its own design, and the seed review's head cites it where its argument
  meets that design.
- `design@agent-skills@a-head-is-owed-by-an-entry-test` (conflicts): the principles home adds a
  class of record whose admission the head does not cover, and the head argues from "Every grounding
  reads the design homes whole". Outcome: the principle standard is no entry test, it places a
  decision the entry tests already admit; and the grounding reads the whole principles home, the
  root's, as it reads the root's design home, so the head's premise stays true. The head stands.
- `issue@agent-skills@the-review-does-not-ask-whether-items-are-cited-where-they-bear`
  (trigger-met): answered in part, on the owner's ruling Q8 of round 12 and two decisions of the
  session, as "Outside the work" says; the issue stays open, and the harvest rewrites it to what
  remains.
- `design@agent-skills@record-split-found-by-a-command`, `design@agent-skills@subject-split-standard`
  and `design@agent-skills@design-audit-checks-fit`: answered by
  `thread@scoped-record-search@subject-notice` and `thread@scoped-record-search@subject-split-ground`.
- `design@agent-skills@search-record-kept-per-occasion`,
  `design@agent-skills@plan-commits-the-generated-lines`: answered by
  `thread@scoped-record-search@left-out-list-survives`.
- `issue@agent-skills@how-parallel-work-is-partitioned-among-agents` (trigger-met): answered in
  part by `thread@scoped-record-search@conformance-partition`, which decides only how step 2's
  one-time pass is partitioned and earns no head. The issue stays open, its question intact, and
  becomes a `todo` with no trigger, in the review's repairs, on the owner's word Q10 of round 14:
  the owner kept the question for later and judged it no `deferred` entry since, as far as the
  owner knows, the workflow needs no decision on it to function today, and its work adds a
  capability, or guidance, on a new subject. The session's reason beside it: each brief judges its
  partition meanwhile.
- `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`
  (depends-on): answered by F2, the list is no touch.
- `issue@agent-skills@a-touched-head-is-defined-by-the-harvest-and-not-by-the-plan-s-steps`
  (trigger-met, owner-question): D1, ruled in round 16 on its default, the first of the issue's
  three shapes. The work meets the issue's closing condition, "The discussion picks a shape and
  rewrites the planning skill's definition and the two heads to it": step 3 rewrites the
  definition in the planning skill's source, and the harvest rewrites
  `design@agent-skills@pre-harvest-conformance` and
  `design@agent-skills@scoped-auditor-on-touched-heads` and closes the issue in its commit.
- `worklist-rs-holds-a-writer-and-a-judge-past-one-read` of `query` (closes): closed in the commit
  that adds this spec, its split planned whole by `thread@scoped-record-search@worklist-split`.
- `manifest-rs-is-past-one-read` of `model`, `issue@testing@binary-rs-is-past-one-read` (closes or
  trigger-met): answered by `thread@scoped-record-search@worklist-split` and
  `thread@scoped-record-search@manifest-split`.
- `issue@check@references-rs-is-past-one-read`, `issue@model@tree-rs-is-past-one-read`
  (trigger-met): answered by `thread@scoped-record-search@list-checks-module`, an argued no-split
  for both.
- `design@agent-skills@plan-landing-is-not-tied-to-its-work`, `design@agent-skills@branch-commits-judged-at-tip`
  and `design@check@every-commit-judged-by-the-tip-checker` (light verdicts read as act verdicts):
  answered by `thread@scoped-record-search@code-moves-placement` and by this spec merging alone
  first.
- `design@agent-skills@nearest-rival-title-is-advice` (conflicts): stands; the seed review reads
  titles written under that advice, and no fact ranks the shapes.

## Criteria

### A search's cost follows the scope of the work, not the size of the record `##cost-follows-scope`

Weighed. Source: the owner, round 1. Satisfaction: met. V1 reads 12 to 17% of the record's words
over K01 to K49 and S1 to S16, the title listing about 7 to 9% here, and the principles in scope,
against today's whole record; this discussion's own search cost 26 agents and about 3.7 million
subagent tokens, its title-pass trial one agent and about 0.22 million.

### Few direction changes are missed; gap fills are left to the reviews `##few-direction-changes-missed`

Weighed. Source: the owner, round 1. Threshold: the session's default of the reply to round 1
(Q1), which the owner agreed to in round 2 while doubting that a miss can be shown to be caught by
the remainder pass or a plan review: a variant is acceptable if each D it misses would be caught by
the remainder pass, which the seed review absorbs, or by a plan review, and a miss that neither
could catch is brought to the owner as an instance to weigh. Satisfaction: met by the session's
weighing, which the owner agreed to on the checkpoint table of round 11: V1 reaches 56% of the
independent changes here and about half in thaum, where it misses 22 of 45 to 47; titles state
their rule, per `design@agent-skills@title-states-the-rule` and
`design@agent-skills@one-decision-per-head`, and the seed review reads every title; the misses the
verification read one by one are a title's to show or a review's to catch, as P2 counts them; the
reviews get the left-out list and label what it held. No instance was brought to the owner under
Q1: the session found no miss that neither the seed review nor a review could catch. The title-pass
trial's count, 27 of the 38 act verdicts of `acceptance@scoped-record-search@built-selection-reaches-the-trial`,
is a lead, not a ground, per `design@agent-skills@synthetic-evidence-not-built`.

### `goal@records-reach-their-reader` `##records-reach-their-reader`

Binding. Satisfaction: met: the seed review reads every title, trigger, re-entry point and firing
clause; the conformance reviewers get the left-out list, and label each finding on an entry in it.

### `goal@agents-work-without-drift` `##no-drift`

Binding. Satisfaction: met: principles are read whole in their scope, and the conformance reviewer
is owed whenever a search left entries out.

### `goal@session-orchestrates-the-work` `##session-context-kept`

Binding. Satisfaction: met: the search, the seed review and the conformance pass are carried by
agents.

### `goal@tasks-a-tool-does-better-are-the-tool-s` `##tool-computes-the-selection`

Binding. Satisfaction: met: `worklist` computes the selection, the title listing, the selection's
size and the left-out list.

## New names, in one place

```text
crates/model/src/manifest.rs (then its register module, per #manifest-split)
  PRINCIPLE_REGISTER            "principle", a built-in register, Scope::Root, heading shape, level 3
  Registers::built_in           existing; gains `principle`
  is_root_register_name         existing; true for "goal" and "principle"
  Components::owning            existing, `#[cfg(test)]` today; built for every caller at step 3,
                                since the selection maps a planned file to its deepest Component
  search-whole-for              key of [registers.<name>]: a list of Component names; optional

docs/principles/                the principles home of the root, a file or a directory
principle@<id>                  the reference form of a principle: no anchor, as goal@<id>

**Constrains:**                 a bullet list in a principle's body: Component names in backticks,
                                or the one item `*`, in backticks too, every Component
**Relies on:**                  a bullet list, the last block of a head or a principle, after its
                                body: references to heads or principles, each also cited in the body

crates/model/src/records.rs     the parse of both lists (existing file)
crates/check/src/check/lists.rs the checks of both lists (new module, #list-checks-module)

crates/query/src/graph.rs (existing)
  Role::Principle               new variant; `word()` writes "principle" in agents.txt; not a
                                context role in `is_context`
  Role::of                      existing; gains the arm PRINCIPLE_REGISTER => Role::Principle
  GroupKind::Principles         new variant: the principles in scope, graded whole by a principle
                                agent, packed as GroupKind::Goals is
  Graph::cited_by               new field: the map `graph()` builds today as a local, kept for the
                                selection
crates/query/src/selection.rs   the selection from seeds (new module, #selection-module)
crates/query/src/worklist.rs    split into a writer, a judge and their shared format (#worklist-split)
  WorklistMode::Titles          new variant of the public mode (crates/query/src/lib.rs re-exports it)
  WorklistMode::LeftOut         new variant of the public mode
crates/testing/tests/worklist.rs  the tests of `worklist`, moved out of crates/testing/tests/binary.rs

klarch worklist --pull-in <REF>     repeatable, with --out: an entry read whole, its neighbours not
                                    selected
klarch worklist --planned <PATH>    repeatable, with --out or --titles: a planned file
klarch worklist --component <NAME>  repeatable, with --out or --titles: a Component the work touches,
                                    given at an intake, which plans no file
klarch worklist --titles <DIR>      a mode: writes titles.md, the title listing the seed review
                                    reads, or, when it exceeds the bound, titles-<unit>.md, one
                                    listing per search unit
klarch worklist --left-out <DIR>    a mode: prints the left-out list from the snapshot of the search
                                    whose scratch directory is <DIR>

`agent@knowledge-architect-seed-reviewer`
                                    the installed agent of the seed review, source
                                    crates/agent-skills/content/agents/seed-reviewer.md
"left out by the search"            the label the conformance reviewer gives a finding on a left-out entry
```

The flag names, the key name, the module names, the variants and the agent's name were chosen at
the assembly or at the first review, since the discussion named none; a reviewer or the implementer
may propose others before step 1, and the harvest records the names built. The spelling of the seed
and pull-in marks in the lines files is fixed at step 3 and recorded in the rewrite of
`design@query@occasion-shaped-output`. The hand-written flag lists of `path@cli@src/cli/mod.rs`,
the `conflicts_with_all` list of `--check` and the guards and refusal texts of `worklist_mode`, take
each new flag and mode.

## Decided design

### The register `principle`

From `thread@scoped-record-search@design-principles`.

- A built-in register carried by the root alone, as `goal` is: kind `principle`, home
  `register@principle`, a heading register whose entries are level-three
  headings, cited `principle@<id>` with no anchor; a `principle` span with an anchor is malformed, as
  for `goal`. Its home takes either shape, one file or a directory behind a `README.md` that links
  every subdocument, per `design@check@heading-register-two-shapes`: "Both shapes serve every heading
  register". This repository's home starts as a directory.
- Every principle carries a `**Constrains:**` bullet list: one or more Component names in
  backticks, or `*`, in backticks, for every Component. The checker refuses a principle without the
  list, an empty list, and an item that names no Component. The selection reads only the items that
  name a Component or `*`, since `worklist` runs no phase-4 check; the check reports the others.
- A `**Constrains:**` list on an entry of any register but `principle` is a finding, as a
  `**Relies on:**` list on an entry that is neither a head nor a principle is: the session's
  decision at step 3. The selection reads the list of a principle alone, so a list elsewhere names
  Components no reader acts on, which is the ground step 2's review gave for reporting a label no
  check reads.
- **Binding.** (ii) Every search whose work touches a Component the list names, or every search
  where the list is `*`, reads the principle whole. (iii) A head that conflicts with a principle is
  presumed the defect, unless the head's body argues the departure, citing the principle: the
  principle does not apply to this case, or applying it gives a worse shape on named grounds. Both
  stay presumptions, below a goal.
- A principle stands on its argument like any head. Its rejected rivals go to the root's `rejected`
  home, and a citation from a principle counts against the orphan check of
  `design@check@orphan-rejected-entry`.
- The principles home is a design home for every rule that names one: the decision-recording skill
  is loaded before writing into it, per `design@agent-skills@design-home-write-loads-recording`.
- **The grounding before a change reads the whole principles home**, the root's, as it reads the
  root's design home, beside the design homes of the Components enclosing the one touched; the
  search reads the principles in scope. This keeps true the premise of
  `design@agent-skills@a-head-is-owed-by-an-entry-test`, "Every grounding reads the design homes
  whole". It is a head of its own, not a member of
  `design@agent-skills@enclosing-design-read-at-grounding`, whose argument covers the design of the
  enclosing Components.
- `names_a_goal_form` in `path@check@src/check/references.rs`, line 469, has two branches: a root
  register's span, and `register@<anchor>@<root register>`. Its first branch is narrowed to `goal`:
  through `is_root_register` it would otherwise admit a malformed `principle` span in the goals home
  with a repair the goals home refuses. Its second branch keeps admitting every root register, so a
  malformed `register@<anchor>@principle` still gets the repair that names the principles home
  with no anchor, as `register@goal` names the goals home, which `admitted_in_goals_home` admits. `admitted_in_goals_home` already refuses a `principle` span
  there, as `design@check@goals-home-cites-only-goals-and-root-homes` asks.
- The finding on a root-alone home outside the root, built in `foreign_root_homes` in
  `path@model@src/tree.rs` (lines 1253 to 1304: the statement at lines 1286 to 1292, the repair at
  lines 1293 to 1302, and the doc comment at lines 1243 to 1252), names its repair's skill per
  register: goal-setting for `goal`, decision-recording for `principle`.
- `home_text` in `path@create@src/command.rs` writes an empty principles home in a new project; the
  mock projects of `path@testing@tests/projects/` gain one, and so does every fixture written in
  Rust that writes the required homes by hand, such as the project of
  `path@testing@tests/binary.rs` lines 385 to 410 and the `present` lists of
  `path@check@src/check/registers.rs` tests (lines 1021 and 1109 to 1112); `git grep -c 'docs/goals' -- '*.rs'`
  lists the files to read.
- The checker's model text, `primer@checker-model`, names the register and the root's home; the
  knowledge table of `primer@where-knowledge-goes` gains a row for a principle, "a rule every future
  design decision on its subject must follow, and why", whose home is the root's principles home.
- The shipped-set check of `path@model@src/shipped_set.rs`, line 191, which reads only `register`
  and `goal` spans of the installed text, reads `principle` spans too, since step 1 writes them into
  the primer.
- The statements "Eleven registers are compiled in" become "Twelve", at the sites the row of
  `design@model@registers-are-declared` lists.
- Nearest rival: a mark on heads left in their Component's design home. Defeated by K16: the rule a
  principle states is spread over several Components, and a mark in place leaves it piecewise, so no
  reader sees it whole.

### The principle standard

From `thread@scoped-record-search@principle-standard`. It goes into the decision-recording skill,
the decision-record review axis and the design-record audit axis, which apply it per head.

- **What a principle is.** A design decision whose argument states why every future design decision
  on its subject must follow it, for a goal of the project or another criterion the argument names.
  It binds those decisions as a presumption stronger than a head's, as "Binding" says. It lists the
  Components whose design it constrains.
- **The test reads the argument, not the reach of the rule.** Any decision constrains some later
  work, so a test of reach admits nearly every head under a wide reading and almost none under a
  narrow one, as `rejected@agent-skills@entry-test-for-unbuilt-work` measured over 178 heads. A head
  whose argument says only why this shape was chosen is no principle, however often its rule
  applies elsewhere.
- **The deletion test.** Delete from the head its comparison with its rivals, its measurements and
  any fork's choice. If what remains, the goal or named criterion and the constraint drawn from it,
  still entails the rule for every future decision on the subject, the decision is a principle;
  otherwise a head. A fork's choice is never a principle. Admitted:
  `design@knowledge-architect@no-history-beyond-the-branch`,
  `design@knowledge-architect@ask-checked-where-cheaper`. Refused:
  `design@model@root-register-reference-has-no-anchor`, which rests on a choice of the owner at a
  fork, and `design@check@orphan-rejected-entry`, which rests on a judgement of the owner.
- **A principle describes no single built shape.** A head of its own states that shape and cites the
  principle. Where a principle and the shape that applies it were written as one head, they are
  split.
- **What fails the test, and where it goes instead:**
  - a decision on one built shape, whose argument defeats its rivals for that shape: a head;
  - a rule that recurs across heads without an argument for its future obligation: those heads stay
    heads; making it a principle is a new decision with its own argument, under the design skill,
    never a reclassification during an audit;
  - a purpose of the project, a scope that bounds one or a ranking between two: a goal, under the
    goal-setting skill;
  - a convention kept for consistency alone: no head at all, per entry test 2 of
    `primer@design-heads`;
  - a list of members, the heads that apply one rule: no principle by itself; the rule it collects
    may be one, if its argument holds.
- **Scope.** A principle may constrain one Component. A rule that recurs in the heads of several
  Components is a hint that a principle may exist, never a requirement; the test stays the argument.
- It is no entry test: it places a decision the entry tests of `primer@design-heads` already admit.
- **What is already built may give rise to principles**, the owner's addition of round 10.

### The `**Relies on:**` list

From `thread@scoped-record-search@citation-means-reliance` and
`thread@scoped-record-search@principle-relies-on`.

- An optional bullet list, `**Relies on:**`, at the end of a design head or a principle. Each item is
  a reference to a head or a principle the entry stands on: if that entry were reversed, this one
  would have to be argued again. Illustration of the shape, not authority:

  ```markdown
  ### <decision> `##<slug>`

  <body, which cites each entry below and says why it stands on it>

  **Relies on:**

  - `design@<anchor>@<id>`
  - `principle@<id>`
  ```

- **Each item is also cited in the body**, checked by the checker: the reason lives in the argument,
  and the list only marks which citations are premises.
- A head's list and a principle's list may each hold heads and principles.
- No entry of another kind carries the list; an item that is neither a head nor a principle is a
  finding.
- Every reference still claims a revisit, per `design@agent-skills@a-reference-claims-a-revisit`; the
  list marks the subset that are premises of the standing argument.
- **The list is the last block of the entry**, after its body: the body is everything above the
  label. A `**Relies on:**` label anywhere else in the entry is a finding.
- The lists are a syntax of their own, unlike the `void` marker `rejected@check@validity-marker-checked`
  refused, which no entry carried: every head that opts in carries the list, and the reversal check
  reads it; a principle's list carries the principle's reliances. The selection does not read it:
  V1 follows every citation, per premortem P1.
- The model parses both lists in `path@model@src/records.rs`, beside `guards` at line 445, which
  collects every span of a guarded kind in the section of every entry; no labelled list is parsed
  there today, so the parse is new code. The checks go to the new module of
  `thread@scoped-record-search@list-checks-module`.

**The conformance pass over this repository's heads**, in step 2:

- agents mark a reliance only when it is certain and already argued in the body; they write no
  argument and change no sentence;
- adding such a list touches no head, a sentence added to `design@agent-skills@existing-heads-on-touch`;
- the uncited reliances the agents find go into one issue entry of `agent-skills`, for design
  sessions to decide;
- the partition of this one-time pass is by design-home file: one agent per file, editing disjoint
  files in the shared tree, committing nothing; the session verifies and commits each part, per
  `thread@scoped-record-search@conformance-partition`, which decides this pass alone and earns no
  head; how parallel work is partitioned in general stays the question of
  `issue@agent-skills@how-parallel-work-is-partitioned-among-agents`;
- the gaps the pass leaves are accepted as a temporary weakness of the record's shape, the owner's
  ranking of round 10.

### The selection

From `thread@scoped-record-search@seeded-selection`, `thread@scoped-record-search@declared-register-inclusion`,
`thread@scoped-record-search@goals-graded-whole`, `thread@scoped-record-search@context-outside-the-selection`
and `thread@scoped-record-search@subject-notice`. Computed by `worklist --out` in the new module
`path@query@src/selection.rs`.

- **V1.** The seeds, every entry that cites a seed by any reference, every entry a seed cites by any
  reference: one hop, in both directions, since reliance sometimes runs against the citation. A
  `**Relies on:**` list does not narrow it: the lists are partial, and every listed item is cited in
  the body, so a list can only remove an edge (premortem P1).
- **Attached standing entries**: the `rejected` entries a selected unit entry cites, and the issues
  and tripwires citing a selected unit entry, whatever their search unit, as "Names" defines them.
- **The pull-ins** the seed review names, each read whole, with no hop from it and no attached entry.
- **A goal seed and a principle seed are not expanded**: no entry is selected because it cites a goal
  or a principle, per `rejected@agent-skills@goal-seeds` and `rejected@query@goals-pull-their-citers`.
- **Principles reach a search as goals do**, per `design@query@goal-context-once`: a principle in
  scope, a principle seed, or a principle pulled in, is graded whole, once, by a principle agent, a
  group of the kind `GroupKind::Principles` that `worklist --out` packs as it packs the goal agents;
  every other principle is given to a cluster agent by its title line, as goals are, and is not
  graded. A principle pulled in is graded, the session's decision at step 3, since a pull-in exists
  to be read whole and a principle agent is the one reader of a principle whole: given by its title
  line, the seed review's pick would change nothing. No
  principle is selected through V1, and none starts a hop. In scope: a principle whose list names
  `*` or a Component the work touches.
- **Goal agents** keep grading every goal whole.
- **A declared register's manifest rule**, `search-whole-for`, optional: without one, the register's
  entries are selected as design heads are, through V1. With one, the whole register is selected when
  the work touches a Component the list names; each entry so selected is read whole like a pull-in,
  with no hop from it and no attached entry, since a hop from every entry of a register would grow
  the selection with the register's size, against
  `criterion@scoped-record-search@cost-follows-scope`. Phase 1 refuses a malformed rule: an empty
  list, an item that names no Component, and the key on a built-in register; a rule that names the
  wrong Components is premortem P5's silent miss. The Components touched are computed from the
  planned files, or given by `--component` at an intake.
- **The grouping.** The selected entries keep the grouping of `path@query@src/graph.rs`: each cluster
  filtered to its selected entries; a selected entry whose cluster keeps no selected unit entry goes
  to its search unit's remainder. The selection reads the `cites` field of `Graph` and the
  `cited_by` map, which `graph()` builds as a local today and step 3 keeps on `Graph`.
- **Context outside the selection**: an entry a graded entry cites, that no agent grades, is given by
  its title line, except a head cited by an attached issue or tripwire, which is given whole.
- **The subject notice** of `worklist --out` stays computed over each whole subject that holds a
  selected head, whatever the selection holds of it.
- **The selection's size** is printed against the whole record's, in entries and words, so the
  session sees a seed list that inflates it (premortem P4).
- The rule of `design@agent-skills@a-seed-and-its-citers-are-never-unrelated` applies to every
  entry that cites a seed, on its rewritten ground.
- Nearest rivals, defeated by measurement: `thread@scoped-record-search@subject-expansion`,
  `thread@scoped-record-search@component-selection`, `thread@scoped-record-search@path-derived-seeds`;
  and a walk with no hop limit, which reaches 79% (here) and 54% (thaum) of all heads from a median
  head.

### The seed review

From `thread@scoped-record-search@seed-review` and `thread@scoped-record-search@seed-review-load`.

- **One agent**, `agent@knowledge-architect-seed-reviewer`, or one per listing above the bound, as "Its
  load" says, which also does the title pass: both readers
  hold the same input and make the same judgement, so one carrier takes both, per
  `primer@dispatching-work`.
- **Its input**: the draft, or the spec's `README.md` at a design audit, or the received files at an
  intake; the session's seeds; the planned files, empty at an intake, or the Components named at an
  intake; and the title listing that `worklist --titles` writes: the title of every head, principle,
  `rejected` entry and entry of a declared register; every issue's title with its `### Trigger`
  subsection and its re-entry point, read from a `### Re-entry` or `### Re-entry point` subsection,
  in any case, or else from the first paragraph that names a re-entry point, in any case, since the
  issue entry prescribes no form and the issues of this repository use five (`Re-entry point:`,
  `The re-entry point:`, `**The re-entry point**:` and `Its re-entry point is` within a paragraph,
  beside the subsections), the issue entry's shape unchanged; and every tripwire's title and its
  `**Fires when:**` clause, up to the next bold label of the entry. It
  reads a planned file's comments, and opens an entry whole, only where a title leaves a doubt.
- **Its output**, two lists: seeds to add, the heads the work changes or stands on, whose one-hop
  neighbourhood is then selected; and pull-ins, the entries that may bear, read whole without their
  neighbours. It pulls in each issue whose trigger or re-entry point the work meets, and each
  tripwire whose firing condition it meets.
- **When**: at all three occasions of the search. At the grounding, in the order code-split scout,
  seed review, `worklist --out`, so the scout's threads are in the draft the seed review reads; at a
  design audit, which extends no draft, the scout may run beside the search or after it.
- **Its load**: the listing counts against the bound less the words of the work, since each seed
  reviewer reads the work beside its listing, as `--out` takes the work's words out of every agent's
  bound; this subtraction is the session's decision at step 3's review, on the point an adversarial
  reviewer raised that a work above about 10,600 words gave one reviewer more than the bound. Above
  it, `worklist --titles` writes one listing per search unit, and the saved workflow dispatches one
  seed reviewer per listing, each given the draft; the agents start as the harness admits them, 20
  at once as the closed issue measured. Measured roughly here at `3e0f52ab` with `grep` and
  `wc -w`, by a script that was not committed: about 27,000 words. Re-taken at step 3 with
  `cargo klarch worklist --titles <dir>` then `wc -w <dir>/titles.md`: 29,373 words at the tip of
  step 3 before its review, and 29,143 once that review made the listing read every re-entry point a paragraph names and cut
  each firing clause at the entry's next bold label, under the 40,000-word bound.
- **Its ground.** Titles state their rule, per `design@agent-skills@title-states-the-rule` and
  `design@agent-skills@one-decision-per-head`; the verification of past searches read each direction
  change one by one, and the coverage figures count entries a reading confirmed; the owner ranked
  the cost of a review that catches a miss below the cost of the whole-record search, round 1; and
  the reviewers get the left-out list, with the label of premortem P2. The seed review is one agent
  that reads every trigger, re-entry point and firing clause, which meets the design of
  `rejected@agent-skills@one-agent-reads-every-standing-entry`, one agent reading every standing
  entry: that entry's reason, a load that grows with the project, is answered by the cut above the
  bound, and the entry stays `live` for its own design.
- **Its recall** is judged in real use only, per `design@agent-skills@synthetic-evidence-not-built`,
  by the label "left out by the search" in the review records. The title-pass trial's count, 27 of
  the 38 act verdicts of `acceptance@scoped-record-search@built-selection-reaches-the-trial`, is a
  lead, not a ground: the trial ran beside a search that had done the reading the work needed, to
  compare its picks with it. Two of its picks that a reading confirmed changed the design: the
  rejected test of reach, `rejected@agent-skills@entry-test-for-unbuilt-work`, and the subject
  notice of `thread@scoped-record-search@subject-notice`.

### The search at each occasion, and a new thread's search

From `thread@scoped-record-search@rerun-per-thread` and the rewritten
`design@agent-skills@search-runs-a-saved-workflow`.

```text
1. seed review  one agent runs `worklist --titles`; one seed reviewer per listing it writes, one
                below the bound; each returns seeds to add and pull-ins
2. worklist     V1(seeds) + attached standing entries + pull-ins + declared registers by their rule;
                packs the selection, the goal agents and the principle agents; prints the
                selection's size
3. graders      grade the selection whole; goal agents grade every goal; principle agents grade
                every principle in scope and every principle seed
4. reviewers    the conformance reviewers compute the left-out list and label what it held
5. new thread   steps 1 to 3, the draft extended by the thread as the work, the thread as its
                subject; every entry of its selection graded against the thread, those the first
                search read included; no earlier verdict reused
```

The saved workflow runs steps 1 to 3; its `args` gain the planned files, and the Components named
at an intake. A session without the workflow dispatches the seed review by hand, in the workflow's
order, per `design@agent-skills@fallback-dispatch-line`.

### What the reviewers get

From `thread@scoped-record-search@unselected-to-reviewers` and
`thread@scoped-record-search@left-out-list-survives`.

- `worklist --out` writes into its snapshot the planned files, the Components named at an intake,
  the seeds, the pull-ins and the whole selection. `generated-lines.md` and `fit-lines.md` mark each
  seed and each pull-in, for a reader of the lines. No list file is committed.
- The conformance reviewer runs `worklist --left-out <dir>` on the search's scratch directory, which
  the session keeps until the review before the merge, and reads the left-out list: every entry of
  the snapshot's whole record that its selection does not hold. A pull-in graded `unrelated` was
  read, so it is not left out.
- It labels each finding on an entry in that list "left out by the search", so the evidence of what
  the selection missed lands in the review records, where it is counted (premortem P2).
- At a merge, the design-conformance axis is owed whenever the commit message carries a grounding
  search's lines, not only when a verdict other than `constrains` and `unrelated` stands there.

### The code moves and the new modules

From `thread@scoped-record-search@worklist-split`, `thread@scoped-record-search@manifest-split`,
`thread@scoped-record-search@selection-module`, `thread@scoped-record-search@list-checks-module`,
`thread@scoped-record-search@planning-skill-source` and `thread@scoped-record-search@code-moves-placement`.

- `path@query@src/worklist.rs`, past one read in whole and in its code alone: the `--out` writer
  (`write` at line 225 through `actions` at 946) and the `--verify`/`--check` judge (`verify` at 968
  through `judge`, which ends where the tests open at line 1909) move into one module each; a third
  module takes what both read: the formats of `agents.txt`, `work.txt` and the snapshot, the marks,
  and `QUOTE_WORDS`. The move commits re-point every text that names an item of the file, among them
  `design@query@occasion-shaped-output`, `design@agent-skills@every-verdict-quotes-its-entry`,
  `design@agent-skills@worklist-notices-returned` and
  `issue@check@a-quotation-beside-a-reference-is-not-checked-against-its-entry`, the doc comments
  of the tests of `path@testing@tests/binary.rs` that name an item of the file
  (`git grep -n "src/worklist.rs"` lists them), lines 98 and 307 of
  `path@agent-skills@docs/design/record-search.md`, line 342 of `register@query@design`, and the
  issues that name an item; re-pointing touches no head. The issue `worklist-rs-holds-a-writer-and-a-judge-past-one-read` of `query`, which
  recorded the split's signals, closes in the commit that adds this spec.
- The tests of `worklist` in `path@testing@tests/binary.rs` move into a file of their own under
  `path@testing@tests/`, using the shared support module, as the transcript tests were moved; the
  tests of the principle register and of the list checks go into new files.
  `issue@testing@binary-rs-is-past-one-read` stays open for the other commands.
- `path@model@src/manifest.rs`, whose code alone, lines 1 to 2111, is past one read: its test module,
  from line 2112, moves into a file of its own, and its register list (`Register`, `Scope`, `Shape`,
  `Registers` with `built_in` and `is_root_register_name`, `resolve_registers`, `resolve_carries`)
  into a module of its own. The `#[cfg(test)]` items inside the code part, at lines 579, 600, 610
  and 647 to 660, stay with the types they belong to, but `Components::owning` at line 600, which
  step 3 builds for every caller. The scout measures each result.
  `manifest-rs-is-past-one-read` of `model` closes if each reads whole.
- The selection goes into a new module of `query` beside `path@query@src/graph.rs`, reading the
  `cites` field of `Graph` and the `cited_by` map that step 3 keeps on it; `graph.rs` keeps the
  grouping and the packing.
- The checks of both lists go into a new module of `check`, not into `references.rs` or
  `registers.rs`, each already past one read and holding other subjects.
  `path@check@src/check/references.rs` takes only the narrowing of `names_a_goal_form` and the
  principle citation in `orphans`; it threads no new rule through `judge_part`, `id_lint` or
  `link`, so its split is weighed and not taken, and `issue@check@references-rs-is-past-one-read`
  gains this instance. `path@model@src/tree.rs` takes only the repair's skill per register, and
  `issue@model@tree-rs-is-past-one-read` gains this instance.
- `path@check@src/check/registers.rs`, refused whole by a Read at 40,748 tokens in the discussion,
  holds no code the work writes but its test fixtures' `present` lists; no issue records that signal, so step 1 opens one in `check`, per
  `design@agent-skills@split-not-needed-is-an-issue`.
- The planning skill's source is past one read by about 100 tokens with its `%%` lines; it is not
  split: a skill is one activity, its installed copy reads whole, and the work edits two passages.
- The record side of `skill@knowledge-architect-planning@cutting-steps-and-slices`:
  `klarch worklist --out` with this `README.md` as the work, run at the assembly on main `3e0f52ab`,
  printed no notice, and run again at the first review it packed 26 agents with no notice, so no
  subject of the design record is split before the harvest.
- **Placement.** The register `principle` lands in the first commit of the work's branch, with an
  empty principles home here, in `create` and in the mock projects of `testing`, so that every later
  commit's tree passes the tip's checker; the moves follow it, in move-only commits; a repair of the
  first commit is folded into it, per `primer@branch-commits`.

### The subject-split ground

From `thread@scoped-record-search@subject-split-ground`.

- The rule of `design@agent-skills@subject-split-standard` is kept: a subject is split when
  `worklist --out` names its cluster in a notice, or when its heads answer questions about parts
  that change apart.
- Its first test is restated on the worst case: a selection that reaches a whole subject packs it
  as the whole-record search did, so the bound on one subject still holds, and the notice stays
  computed over the whole subject, per `thread@scoped-record-search@subject-notice`.
- Nearest rival: the ground as it stands, that every search packs every subject whole, which the
  selection makes false; the worst case, a seed list that reaches a whole subject, as K03's
  selected 797 of 979 entries, still packs a subject whole, so the rule keeps a ground.

## Mapping tables

**An entry of the record, and how a search reaches it after the work.** The first row that holds
for an entry applies, so each entry has one outcome.

| entry of the record | how a search reaches it after the work |
| --- | --- |
| a goal | always, whole, by the goal agents |
| a principle that is a seed, or whose list names `*` or a touched Component | always, whole, by the principle agents |
| a principle pulled in | whole, by the principle agents |
| any other principle | by its title line, where a cluster agent's entries cite it; not graded, whatever cites it or it cites |
| a seed | selected |
| an entry that cites a seed, or that a seed cites | selected |
| a `rejected` entry a selected unit entry cites; an issue or a tripwire citing a selected unit entry | selected, attached |
| a pull-in | selected, without its neighbours, attaching none |
| an entry of a declared register with a `search-whole-for` list naming a touched Component | selected, without its neighbours, attaching none |
| an entry a graded entry cites, outside the selection | its title line; whole if a head cited by an attached issue or tripwire |
| any other entry | left out: in the title listing the seed review read, and in the left-out list the conformance reviewer reads |

**A planned file, and the Components it touches.**

| the work's input | the Components it touches |
| --- | --- |
| a planned file under a Component's directory, existing or to be created | the deepest Component whose directory holds it, as `Components::owning` finds it, and every Component enclosing that one, the root included |
| a planned file under no Component's directory but the root's | the root |
| a Component given by `--component`, at an intake | that Component |

**A register, and the role `Role::of` gives its entries.**

| register | role | word in `agents.txt` |
| --- | --- | --- |
| `goal` | `Role::Goal` | goal |
| `principle` | `Role::Principle` | principle |
| `rejected` | `Role::Rejected` | rejected |
| `issue` | `Role::Issue` | issue |
| `tripwire` | `Role::Tripwire` | tripwire |
| any other, `design` and every declared register | `Role::Unit` | unit |

## Losing alternatives

- `thread@scoped-record-search@subject-expansion`, the heads of each selected head's level-two
  section (V2): lost to `thread@scoped-record-search@seed-review`. It reads 36% of the record's words
  for 25 to 26 of the 34 independent changes, against V1's 12% for 19: three times the cost for about
  6 more changes; the title listing covers subjects for about 7% of the words.
- `thread@scoped-record-search@component-selection`, every head of each Component holding a seed and
  the heads of other Components citing a seed (VC): lost to V1 with the seed review. It reaches 29 to
  30 of 34 changes here and about 87% in thaum, at 57% and 60% of the words; its cost grows with the
  size of a Component rather than with the scope of the work, and its remaining misses are the
  general rules held in other Components.
- `thread@scoped-record-search@path-derived-seeds`, entries cited in, or citing, the files the work
  touches: withdrawn, lost to the seed review's planned-files input. Against a random baseline of the
  same added count, each file seed with its neighbourhood reached 13 of the 15 changes the session's
  seeds missed here, at 58% of the words, against 12.0 by chance; the cheapest form reached 5 for
  2.9 by chance here, and 5 for 3.5 to 4.4 in thaum. A search runs before the work and must predict
  the files, and thaum's S4 shows a direction change removing the files that would have led to it.
- `thread@scoped-record-search@remainder-pass` and `thread@scoped-record-search@seed-definition`:
  superseded by `thread@scoped-record-search@seed-review`.
- `thread@scoped-record-search@attached-standing-entries`: superseded by
  `thread@scoped-record-search@seeded-selection`.
- `thread@scoped-record-search@manifest-tests-split`: superseded by
  `thread@scoped-record-search@manifest-split`, on the fact that the code alone is past one read.
- Reading (i) of `thread@scoped-record-search@design-principles`, a principle reversed only on the
  owner's word: lost to (ii) and (iii); a principle only the owner could reverse is a goal by another
  name, against "The owner's intent earns no head of its own" of `primer@design-heads`.
- A `principle` register carried by every Component, or a mark on heads in place: lost to the
  root-only register, on K16's facts.
- A principle's list holding principles only: lost to F1.
- The conformance pass writing an argument for an uncited reliance: lost to F2.
- The conformance pass carried by one agent per design-home file, each in its own worktree, the
  parts combined by cherry-pick, which an agent the session dispatched to answer the search's
  verdicts proposed in the reply to round 8: lost to `thread@scoped-record-search@conformance-partition`.
  The pass writes only `**Relies on:**` lists, one design-home file per agent, so the parts are
  disjoint files and a shared tree loses nothing, while a worktree per agent costs a cold build
  each and a round of cherry-picks, per the facts of
  `issue@agent-skills@how-parallel-work-is-partitioned-among-agents`.
- A new thread's search skipping what the first search read: lost to F3.
- The left-out list committed as a file: lost to `thread@scoped-record-search@left-out-list-survives`.

**Where the measurements were taken.** In the session's scratch space, by agents whose scripts were
not committed, over: K01 to K49, the searches of this repository from 2026-11-10 to 2026-12-02, with
their recording commits, three of them, K03, K05 and K09, left out of the size figures as abnormal
(seeded with a whole milestone, with no seed, with a seed the record did not hold); S1 to S16, the
thaum searches since 2026-11-03 that recorded an outcome under the current verdict vocabulary; and
the citation graphs of both repositories at their heads of 2026-12-04, 739 heads here and 410 in
thaum. The direction changes were classified twice, by two independent groups of agents, then
verified one by one: 82 of 94 entries confirmed, grouped into 43 independent changes, 34 outside the
intake K32, whose two readings were not independent. A figure is re-taken by repeating the
classification over a corpus named so, with `worklist --out` and the recording commits, not by a
command in this tree.

## Readings

The work reads no external specification.

## Premortem

The design shipped and failed. Each cause, the thread it stresses, and its verdict:

| # | cause | thread | verdict |
| --- | --- | --- | --- |
| P1 | partial `**Relies on:**` lists narrow the selection, if V1 followed a head's list where it has one; every listed item is cited in the body, so a list can only remove an edge, and V1 would reach less than measured | `thread@scoped-record-search@seeded-selection`, `thread@scoped-record-search@citation-means-reliance` | converted into a clause of the design: V1 follows every citation; narrowing to the lists is a later consequence |
| P2 | the seed review misses a collision invisible from titles, 2 of the 16 changes outside V1 in the verification (K08, K33), the 16 being the union of the two classifications, 15 under the first reading and K02-c1 under the second; a direction change is then found at a plan or merge review, and the work reworked | `thread@scoped-record-search@seed-review` | converted into a clause, the label "left out by the search"; and named as a cause for the harvest to judge as a tripwire; it is not silent, since a review reports it, and the owner ranked review-time rework below the search's cost |
| P3 | principles proliferate, all read whole at every search, and the cost creeps back | `thread@scoped-record-search@design-principles`, `thread@scoped-record-search@principle-standard` | dropped as a tripwire: the deletion test refuses a head resting on a fork's choice or its comparison with rivals, the session lists every candidate's verdict under "Decided", where the owner contests it, on the owner's ruling Q9 of round 13, and the cost is visible to the owner |
| P4 | a bad seed list inflates the selection: K03, seeded with 192 entries, selected 797 of 979 entries | `thread@scoped-record-search@seeded-selection`, `thread@scoped-record-search@seed-review` | converted into a clause: `worklist --out` prints the selection's size against the whole record's |
| P5 | a wrong `search-whole-for` rule in a project's manifest, such as thaum's for `rules`, misses entries silently | `thread@scoped-record-search@declared-register-inclusion` | named as a cause for the harvest to judge as a tripwire: it would watch an entry of the register found only by a review that labels it left out by the search |
| P6 | the single branch grows past what one review reads well | `thread@scoped-record-search@work-split` | survives into the reviews after each step |

## Acceptance criteria

### The built selection reaches at least what the measured selection and the title-pass trial reached on this discussion's search `##built-selection-reaches-the-trial`

- **Guards**: `thread@scoped-record-search@seeded-selection`.
- **Judged at**: step 3, before the harvest.
- **The set**: the 38 act verdicts of the discussion's search on entries that the draft the search
  read does not cite. The lines file, [the discussion's search](search/discussion-1.txt), holds 55
  act verdicts, every line but those `constrains` or `touches` with `respect` or `none`; the draft
  cited 17 of their entries, and the other 38 are listed below. The set is these and not the act
  verdicts on entries that are not seeds, 41 of them, since the title-pass trial was asked to name
  what the draft omitted: the 3 between the two sets, `design@agent-skills@verdict-report`,
  `design@agent-skills@search-runs-once-the-shapes-settle` and
  `design@query@worklist-writes-and-verifies-the-reports`, are cited by the draft, which is not
  committed. `issue@agent-skills@a-record-search-misses-what-is-added-after-it` is `touches, respect`
  in the lines file, its question for the owner held by the verdict file alone, so it is in neither.
- **Check**: run the built `worklist --out` on the branch at step 3, with this spec's `README.md` as
  the work, the 22 seeds of the discussion's search below as `--seed`, and the 27 entries of the
  title-pass trial below as `--pull-in`. Count, among the 38, those the selection holds.
- **Fires when**: the selection holds fewer than 29 of the 38: the 27 the trial named, plus the 2 V1
  reaches from the seeds among the other 11 (`design@agent-skills@code-change-reads-its-record`,
  which cites and is cited by `design@agent-skills@record-searched-before-the-work`, and
  `issue@agent-skills@how-parallel-work-is-partitioned-among-agents`, which cites
  `design@agent-skills@work-divided-by-judgement`). A lower count shows the built selection narrower
  than the one measured. An entry renamed by steps 1 and 2 counts under its new name.

The 22 seeds: `design@agent-skills@search-reads-the-whole-record`,
`design@agent-skills@seeds-name-decisions`, `design@agent-skills@record-searched-before-the-work`,
`design@agent-skills@search-runs-a-saved-workflow`,
`design@agent-skills@a-seed-and-its-citers-are-never-unrelated`,
`design@agent-skills@searcher-grades-goals`, `design@agent-skills@title-states-the-rule`,
`design@agent-skills@plan-read-against-the-record`,
`design@agent-skills@verdicts-reach-the-conformance-review`,
`design@agent-skills@work-divided-by-judgement`, `design@query@record-is-every-register-entry`,
`design@query@packed-by-search-unit`, `design@query@cluster-rooted-at-a-subject`,
`design@query@residual-grouped-by-search-unit`, `design@query@clusters-packed-under-a-word-bound`,
`design@query@occasion-shaped-output`, `design@query@goal-context-once`,
`design@query@verify-reads-the-snapshot-and-no-model`,
`design@model@goal-register-carried-by-the-root-alone`,
`design@model@root-register-reference-has-no-anchor`, `design@check@heading-register-two-shapes`,
and the issue this spec closes, which no longer exists at step 3 and is dropped from the run.

The 27 entries the trial named among the 38: `design@agent-skills@a-head-is-owed-by-an-entry-test`,
`design@agent-skills@a-reference-claims-a-revisit`, `design@agent-skills@code-split-scout`,
`design@agent-skills@dependency-decision-home`, `design@agent-skills@design-home-is-built-intent`,
`design@agent-skills@goals-bind`, `design@agent-skills@nearest-rival-title-is-advice`,
`design@agent-skills@plan-commits-the-generated-lines`,
`design@agent-skills@record-split-found-by-a-command`,
`design@agent-skills@retrospective-asks-about-missed-entries`,
`design@agent-skills@search-record-kept-per-occasion`,
`design@agent-skills@shared-code-decisions-go-to-the-lowest-enclosing-component`,
`design@agent-skills@split-issue-reenters-at-planning`, `design@agent-skills@subject-split-standard`,
`design@agent-skills@workflow-runs-the-worklist`, `design@check@no-citation-direction-rule`,
`design@check@nothing-of-a-project-is-compiled-in`, `design@check@orphan-rejected-entry`,
`design@model@registers-are-declared`, `design@query@context-entries-given-whole`,
`issue@agent-skills@a-touched-head-is-defined-by-the-harvest-and-not-by-the-plan-s-steps`,
`issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`,
`issue@agent-skills@the-review-does-not-ask-whether-items-are-cited-where-they-bear`,
`manifest-rs-is-past-one-read` of `model`,
`worklist-rs-holds-a-writer-and-a-judge-past-one-read` of `query`,
`rejected@agent-skills@entry-test-for-unbuilt-work`,
`rejected@agent-skills@one-agent-reads-every-standing-entry`. Two of them are dropped from both
counts once closed: `manifest-rs-is-past-one-read` of `model`, which step 1's moves may close, and
`worklist-rs-holds-a-writer-and-a-judge-past-one-read` of `query`, which the commit that adds this
spec closes.

The other 9 of the 38, which neither the trial nor V1 reached:
`design@agent-skills@design-record-axis`, `design@agent-skills@repairs-read-against-the-record`,
`design@agent-skills@tripwire-admission-test`, `design@check@citation-free-paths`,
`design@check@tripwire-horizon-unchecked`, `issue@agent-skills@an-issue-s-re-entry-point-is-read-by-no-review`,
`issue@check@references-rs-is-past-one-read`, `issue@model@tree-rs-is-past-one-read`,
`issue@testing@binary-rs-is-past-one-read`.

## Implementation sequence

Each step ends with a review of the work, per `skill@knowledge-architect-review`. A step is no unit
of the history, per `design@agent-skills@step-is-no-commit`.

### Step 1: the register `principle`, then the moves

Builds:

1. **The first commit of the branch**: the register `principle` in the model (`Registers::built_in`,
   `is_root_register_name`), its `**Constrains:**` list parsed and checked, the empty home
   `register@principle` with its `README.md`, the home in `home_text` of
   `create`, the homes of the mock projects of `testing` and of every Rust fixture that writes the
   required homes, the first branch of `names_a_goal_form` narrowed to `goal`, the repair of the
   root-alone finding per register, the principle citation in `orphans`, the principles home in
   `path@check@src/check/citation_free.rs`, `principle` spans read by the shipped-set check of
   `path@model@src/shipped_set.rs`, `principle` refused in a location's `registers` list, the
   "Eleven registers" statements, and every fix the tree needs to pass the tip's checker.
2. The moves, in move-only commits: `worklist.rs` into writer, judge and format; `worklist`'s tests
   out of `path@testing@tests/binary.rs`; `manifest.rs`'s tests and register list. Then the issue of
   `registers.rs` opened, and the instances added to the issues of `references.rs` and `tree.rs`.
3. The standard and the text: the principle standard in the decision-recording skill's source, the
   decision-record review axis and the design-record audit axis; `primer@checker-model`,
   `primer@goals-bind`, `primer@intent-and-claims` and the principles row of the knowledge table of
   `primer@where-knowledge-goes` in `path@agent-skills@content/PRIMER.md`; the reading of the whole
   principles home at the grounding before a change, in the design skill's source and the primer;
   the owning-Component fragment; every other site the table "Reversed or rewritten" gives step 1,
   outside the design homes; the words "today the register `goal`" of
   `design@model@root-register-reference-has-no-anchor`, which the register makes false, the one
   head step 1 edits; then `cargo klarch install-agent-skills`.
4. The changelog entries, in the `Next release` section of each crate whose public surface a
   consumer meets the change through, per `design@knowledge-architect@entry-owning-component`, read
   whole with `design@knowledge-architect@changelog-entries` and
   `design@knowledge-architect@versioning-policy`: at least `check`, for the required principles
   home, the reference form and the findings on the `**Constrains:**` list, with a Migration entry,
   since every adopting project must create the home; `create` and `cli`, for the home `klarch init`
   writes; `model`, for each public item it changes; and `agent-skills`, for the standard, the
   reading of the principles and the audit axis, with a Migration entry naming the design-record
   axis's section, per `design@agent-skills@audit-triggers`.

Claims:

- The built-in register `principle` is carried by the root alone: a principles home in another
  Component is refused in phase 2, and an anchored `principle` span is malformed. Test: a mock
  project with a principles home in a Component, and a span `principle@<anchor>@<id>`; shown to fail
  against a register declared with a Component scope.
- A principle without a `**Constrains:**` list, with an empty one, or with an item naming no
  Component, is a finding; `*` is admitted. Test: one mock principle per case; shown to fail with the
  check removed.
- A malformed `principle` span in the goals home gets no `principle@<id>` repair. Test: the goals home
  of a mock project with such a span; shown to fail against the generic `is_root_register`.
- A `rejected` entry cited by a principle alone is no orphan. Test: a mock project whose one citing
  entry is a principle; shown to fail against the old `orphans`.
- `klarch init` writes an empty principles home that passes the check. Test: the init tests of
  `path@cli@tests/init.rs`, beside their goals-home assertions; shown to fail with the home removed
  from `home_text`.
- A malformed `register@<anchor>@principle` in the goals home still gets the repair that names the
  principles home with no anchor. Test: the goals home of a mock project with such a span; shown to fail
  against a `names_a_goal_form` narrowed in both branches.
- Each move commit changes no behaviour: the test suite passes unchanged at each, and its diff is a
  move.

Fails alone on: a mock project with a principle failing or passing the check against its claim.

### Step 2: the `**Relies on:**` list and the conformance pass

Builds: the list's parse in `path@model@src/records.rs` and its checks in the new `check` module;
the rule in `path@agent-skills@fragments/head-shape.md` and the decision-recording skill, with the
sentence added to `design@agent-skills@existing-heads-on-touch`; the changelog entries, for the
findings in `check` and the rule in `agent-skills`, per
`design@knowledge-architect@entry-owning-component`; then the conformance pass over this
repository's design homes, one agent per design-home file, and the issue entry listing the uncited
reliances found.

Claims:

- An item of a `**Relies on:**` list that the body does not cite is a finding. Test: a mock head
  whose list names an entry its body does not; shown to fail with the check removed.
- An item that is neither a head nor a principle is a finding, and a list on any entry other than a
  head or a principle is a finding. Test: one mock entry per case.
- A principle's list may hold a head. Test: a mock principle listing a head passes.
- A `**Relies on:**` list that is not the last block of its entry is a finding. Test: a mock head
  whose list stands before a paragraph of its body; shown to fail with the check removed.
- The conformance pass changes no sentence of any head: its diff adds only `**Relies on:**` lists,
  each item already cited in the head's body. Test: a script over the pass's diff, run by the
  session before each commit; shown to fail on a diff that adds a word to a body.

Fails alone on: a list the checker refuses or admits against its claim, or a pass diff that adds
anything but a list.

### Step 3: the selection, the seed review, the workflow and the text

Builds: the selection module of `query`, with `Graph::cited_by` and `Components::owning` built for
every caller; `worklist --out` with `--pull-in`, `--planned`, `--component`, the snapshot's new
contents and the selection's size; the modes `--titles` and `--left-out`, with their
`WorklistMode` variants and the CLI's flag lists; the marks of `--verify`; the subject notice over
whole subjects; context entries by title line; `Role::Principle`, `GroupKind::Principles` and the
principle agents; the manifest key `search-whole-for`; the seed review agent; the saved workflow's
order, one seed reviewer per listing; the rewritten text of every site listed under "What is already
decided" for step 3 outside the design homes, the doc comment and help of `worklist`; the changelog
entries, at least in `query` for the public `WorklistMode`, in `cli` for the flags, in `model` for
the manifest key, and in `agent-skills` for the seed reviewer and the workflow, per
`design@knowledge-architect@entry-owning-component`; then `cargo klarch install-agent-skills`.

Claims:

- V1 selects the seeds, their citers and their cited entries, one hop, with the attached standing
  entries, and no entry through a goal or a principle seed. Test: a mock project with a chain of
  three heads and a goal; shown to fail against a two-hop walk and against an expanded goal seed.
- A pull-in is selected without its neighbours. Test: a mock pull-in with a citer; shown to fail when
  the pull-in is passed as a seed.
- A principle in scope, or a principle seed, is graded whole by a principle agent; a principle out of
  scope and not a seed is given by its title line, even where a seed cites it. Test: a mock project
  with three principles, two of different `**Constrains:**` lists and one out of scope that a seed
  cites, and a planned file in one Component.
- A planned file touches its deepest Component and every Component enclosing it. Test: a mock
  project with a nested Component, a planned file in it, and a principle constraining the enclosing
  one; shown to fail against the deepest Component alone.
- An attached entry of another search unit is selected, in its own unit's remainder. Test: a mock
  issue of another Component citing a seed; shown to fail with `gathered`'s own-unit filter kept.
- `search-whole-for` selects the whole register when a planned file is in a named Component, and
  nothing more otherwise, with no hop from its entries. Test: a mock declared register.
- The title listing holds every head, principle, `rejected` entry and declared-register entry's
  title, every issue's title, trigger and re-entry point in each of its three forms, and every
  tripwire's title and **Fires when:** line; above the bound it is one listing per search unit.
  Test: a mock project holding each kind and each form, and a small `--bound`.
- `--left-out` prints exactly the entries of the snapshot's whole record that its selection does not
  hold, and no pull-in. Test: round-trip on a mock project with a pull-in graded `unrelated`.
- The subject notice is unchanged by the selection. Test: a mock subject above a small `--bound`,
  one of whose heads alone is selected.
- `worklist --out` prints the selection's size against the whole record's.
- The acceptance criterion `acceptance@scoped-record-search@built-selection-reaches-the-trial` is run
  and reported.

Fails alone on: the acceptance criterion's count, or a mock selection that differs from its claim.

### Step 4: the principle candidates

Builds: each candidate judged by the session, by the deletion test against the standard, on the
owner's ruling Q9 of round 13. The candidates: the heads the owner named in round 3 (the heads
derived from the goals refactor, as "Names" finds them; the subagent-trust heads such as
`design@agent-skills@at-least-one-independent-verification`; the general-rule heads such as
`design@agent-skills@plain-text-is-no-repair`); the heads the standard's examples admit; and the
candidates of the title-pass trial, leads only:

- `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`;
- `design@knowledge-architect@printed-paths-with-slashes`, with `design@model@path-spelling-home`;
- `design@knowledge-architect@no-history-beyond-the-branch`;
- `design@knowledge-architect@the-record-lives-in-the-repository`;
- `design@knowledge-architect@one-program-for-the-tools`, with
  `design@knowledge-architect@build-or-test-tools-outside-klarch`;
- `design@knowledge-architect@a-typed-command-prints-and-returns-its-code`;
- `design@knowledge-architect@checker-asks-git-through-the-crate`, with
  `design@knowledge-architect@tools-read-cargo-through-the-crate`;
- `design@knowledge-architect@api-facade`, with `design@check@ne-minimal`;
- `design@knowledge-architect@platforms-served`, with `design@knowledge-architect@platform-skips`;
- `design@knowledge-architect@scratch-removed-by-a-guard`;
- `design@knowledge-architect@capability-cost-before-migration`, with
  `design@knowledge-architect@no-future-breaking-cost-argument`;
- `design@knowledge-architect@ask-by-reliance`, with `design@knowledge-architect@ask-checked-where-cheaper`;
- `design@git@failed-git-is-an-error`, with `design@cargo-reader@failed-cargo-is-an-error`;
- `design@cli@exit-code-ladder`, with `design@gates@verdict-from-exit-codes`,
  `design@gates@a-refusal-exits-two` and `design@mutate@report-not-gate`;
- `design@cli@a-refusal-by-arguments-writes-nothing`, with `design@create@init-asks-no-confirmation`;
- `design@check@one-question-one-command`;
- `design@check@finding-names-the-repair`;
- `design@check@nothing-of-a-project-is-compiled-in`;
- `design@check@generated-files-are-pure`, with `design@check@safe-fix-definition`;
- `design@query@query-depends-on-no-check`, `design@model@no-check-below-the-model` and
  `design@git@the-library-brings-no-parse-of-the-model-into-a-tool-s-build`;
- `design@agent-skills@dependency-decision-home` and
  `design@agent-skills@shared-code-decisions-go-to-the-lowest-enclosing-component`;
- `design@agent-skills@default-code-shape`, `design@agent-skills@integrated-test-through-public-api`
  and `design@agent-skills@test-economy`.

Each candidate that passes is moved into the principles home, split where its body states a built
shape, with the `**Constrains:**` list the session proposes for it, its rejected citations and its
citing sites re-pointed; a rule that recurs without an argument is not promoted, and goes to the
design skill if the owner wants it. Each head the step splits or moves is judged alone by the
design-record auditor briefed to check, before the step's commit. The full list, each candidate with
its verdict, the sentence of its head that passes or fails the deletion test, and the
`**Constrains:**` list proposed for a passing one, goes to the owner under "Decided" in the turn that
reports the step, where the owner contests any verdict before the merge; no default awaits the
owner on it.

Claims:

- Every moved principle passes the check, and every head split from it cites it.
- Every candidate has a verdict, with the sentence that passes or fails the deletion test, in the
  step's commit message and under "Decided".

Fails alone on: a moved principle the check refuses, or a citing site left dangling.

## Order rationale

- Step 1 before step 2: the `**Relies on:**` list of a principle needs the register, and the first
  commit must set what every later tree is checked against.
- Step 2 before step 3: step 2 changes the model's parse of every head, and the conformance pass
  writes into most design homes, so both are reviewed before step 3 builds the selection on that
  model and over those homes; the reversal check reads the parsed lists, the selection does not.
- Step 3 before step 4: the principle agents and the scoped reading are built and reviewed before
  the register is filled, so a failure of step 4 is a failure of the candidates, not of the reading.

## Defaults awaiting the owner

### D1: which heads a plan's harvest touches

Bears on `thread@scoped-record-search@work-split` and the list of heads the harvest will touch.
`issue@agent-skills@a-touched-head-is-defined-by-the-harvest-and-not-by-the-plan-s-steps` met its
re-entry point at this planning, and its three shapes are not ranked by the record. Default: "a head
the plan's work or its harvest touches", the reading five plans took by its reason; the list then
includes the heads step 4 writes into, while step 2's lists touch no head, per F2. **Ruled** in
round 16: the owner took the default. The work then answers the issue's closing condition, as
"What is already decided" says, and the harvest closes it.

## Harvest

| what | threads | home |
| --- | --- | --- |
| the register `principle`, its reference form, its home and its `**Constrains:**` list | `thread@scoped-record-search@design-principles` | new heads in `register@model@design` and `register@check@design`, the head of the list's checks stating the grammar the doc of `table::labelled_lists` in `path@model@src/records.rs` and the checks of `path@check@src/check/lists.rs` build: the label alone on its line, outside a fenced block and an HTML comment; the bullets `-`, `*` or `+` after it, blank lines allowed; a line opening with two spaces continuing an item; the list ending at a paragraph, a heading, a fence, a comment or a thematic break; one list per principle; a `**Constrains:**` list on an entry of any other register a finding; the principle's binding in `design@agent-skills@goals-bind`, rewritten in `path@agent-skills@docs/design/project-configuration.md`; a new head of `agent-skills` on reading the whole principles home at the grounding before a change |
| the principle standard and the deletion test | `thread@scoped-record-search@principle-standard` | a head of `agent-skills`, citing `rejected@agent-skills@entry-test-for-unbuilt-work` as covered |
| the `**Relies on:**` list and its checks | `thread@scoped-record-search@citation-means-reliance`, `thread@scoped-record-search@principle-relies-on` | heads in the design homes of `model` and `check`; `design@agent-skills@existing-heads-on-touch` gains its sentence |
| the conformance partition | `thread@scoped-record-search@conformance-partition` | no head: it decides step 2's one-time pass alone, which no site states after the pass; `issue@agent-skills@how-parallel-work-is-partitioned-among-agents` stays open |
| the selection, the attached entries, the pull-ins, the principles graded whole, context by title line, the subject notice, the size printed | `thread@scoped-record-search@seeded-selection`, `thread@scoped-record-search@context-outside-the-selection`, `thread@scoped-record-search@subject-notice` | the `query` heads listed as rewritten, and a new head for the selection, citing `rejected` entries for V2, VC and the path seeds |
| the goals graded whole | `thread@scoped-record-search@goals-graded-whole` | none: `design@agent-skills@searcher-grades-goals` and `design@query@goal-context-once` stand |
| the losing alternatives V2, VC and the path seeds | `thread@scoped-record-search@subject-expansion`, `thread@scoped-record-search@component-selection`, `thread@scoped-record-search@path-derived-seeds` | `register@query@rejected`, each with the measurement that defeated it |
| the declared register's rule | `thread@scoped-record-search@declared-register-inclusion` | `design@model@registers-are-declared`, rewritten |
| the seed review, its input, its occasions, its load | `thread@scoped-record-search@seed-review`, `thread@scoped-record-search@seed-review-load` | a new head in `path@agent-skills@docs/design/record-search.md`, citing `rejected@agent-skills@one-agent-reads-every-standing-entry` where its argument meets that design, the entry staying `live`; `design@agent-skills@search-reads-the-whole-record` reversed into it, its rival recorded in `register@agent-skills@rejected` |
| a new thread's search with no skip | `thread@scoped-record-search@rerun-per-thread` | `design@agent-skills@record-searched-before-the-work` and `design@agent-skills@search-runs-once-the-shapes-settle`, rewritten |
| the left-out list and the label | `thread@scoped-record-search@unselected-to-reviewers`, `thread@scoped-record-search@left-out-list-survives` | `design@agent-skills@verdicts-reach-the-conformance-review` and `design@query@occasion-shaped-output`, rewritten |
| the subject-split ground | `thread@scoped-record-search@subject-split-ground` | `design@agent-skills@subject-split-standard`, its ground rewritten |
| the code moves and the modules | `thread@scoped-record-search@worklist-split`, `thread@scoped-record-search@manifest-split`, `thread@scoped-record-search@selection-module`, `thread@scoped-record-search@list-checks-module`, `thread@scoped-record-search@planning-skill-source`, `thread@scoped-record-search@code-moves-placement` | no head: module doc comments and commit messages, per `primer@design-heads`; the split issues closed or gaining their instances |
| the work split | `thread@scoped-record-search@work-split` | no head: this spec and its commits |
| the definition of a touched head, D1 | `thread@scoped-record-search@work-split` | `design@agent-skills@pre-harvest-conformance` and `design@agent-skills@scoped-auditor-on-touched-heads`, rewritten; `issue@agent-skills@a-touched-head-is-defined-by-the-harvest-and-not-by-the-plan-s-steps` closed in the harvest's commit |
| the losing designs with no thread of their own: a `principle` register carried by every Component, or a mark on heads in place; a principle's list holding principles only; the left-out list committed as a file | `thread@scoped-record-search@design-principles`, `thread@scoped-record-search@principle-relies-on`, `thread@scoped-record-search@left-out-list-survives` | judged by the tests of `skill@knowledge-architect-decision-recording@losing-alternatives`: each would change a document grammar or a file format, test 1, so each is written as a `rejected` entry, the first in `register@model@rejected`, cited by the register's head, with K16's evidence; the second in `register@check@rejected`, cited by the head of the list checks, with F1's fact; the third in `register@agent-skills@rejected`, cited by `design@agent-skills@verdicts-reach-the-conformance-review` |
| the issue the work answers in part | | `issue@agent-skills@the-review-does-not-ask-whether-items-are-cited-where-they-bear` rewritten to what remains: the citation of heads in code, on the owner's ruling Q8 of round 12, and the review table's other questions, on the session's decision |
| every citation of this spec in the tree | | each re-pointed to the head the harvest writes, in the harvest's commit, since the citation of this spec dangles once it leaves: the `%%` comments of the shipped text and the comments of the code that name it, `git grep -n 'spec@plans@scoped-record-search'` listing them; the checker reports any left once the spec leaves |
| the sites in `rejected` homes that the table "Reversed or rewritten" gives step 3 | | rewritten by the harvest with the heads whose reversal they follow, not at step 3, since each entry's reason cites a head the harvest rewrites, and rewriting the entries alone would set the record against itself until then: `register@agent-skills@rejected` lines 489, 491, 508, 555 and 557 and `register@query@rejected` line 86, at main `3e0f52ab`, in the rows of `design@agent-skills@search-runs-once-the-shapes-settle`, `design@agent-skills@plan-read-against-the-record`, the five `query` heads and `design@query@worklist-writes-and-verifies-the-reports` |
| the figures the heads rest on | | each head the harvest writes on a figure of this spec carries the command that re-takes it, or names by its subject the commit whose message keeps the script that took it, per `primer@design-heads`; the scripts of the discussion's measurements, in the session's scratch space, were not committed |
| premortem P2 and P5 | | judged as tripwires by `skill@knowledge-architect-decision-recording@ruled-tripwires` |
| the acceptance criterion | | reported at step 3, and judged again when the spec leaves |

## Later consequences

- When the `**Relies on:**` lists are complete, V1 may follow them in place of every citation, which
  cuts the pointer noise measured at about half of today's citations between heads; that is a design
  decision of its own, reopening `thread@scoped-record-search@seeded-selection` on the fact P1 names.
- The uncited reliances of the issue step 2 opens are decided by design sessions, one head at a time.
- Each project that declares a register, thaum first, may add `search-whole-for` after its pin move;
  thaum's `rules` would name its engine Components.
- The new built-in register is an ask of every adopting project, whose principles home its pin move
  creates, as the Migration entries step 1 writes say; the pin move that crosses them runs the
  design-record axis, whose section the Migration entry of `agent-skills` names.
- The recall of the seed review is watched by the label "left out by the search" in the review
  records, and by the question of `design@agent-skills@retrospective-asks-about-missed-entries`.
- A search function of `query` across the project's documentation, which the owner expected in
  round 1 to attenuate further the risk of relying on searches and reviewers, may replace or narrow
  the seed review's title pass;
  that is a design decision of its own, reopening `thread@scoped-record-search@seed-review`.
