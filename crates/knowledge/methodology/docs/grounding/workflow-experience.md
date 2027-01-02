# Historical measurements of the workflow in use

This note keeps counts that would be costly to reconstruct.
Unless another source is stated, each item names the file and subject of the methodology docs at the commit
“Migrate open issues and separate leads from commitments”, which cite
the original commands and commit messages. Items are counts from files, history or tool output
unless marked judged, meaning an agent's or session's reading, or reported, meaning the owner's
account. No item estimates a success rate or shows that a later design caused a change.

## Can a small model carry a design discussion? `subject:a-small-model-kept-the-format-and-lost-the-discussion`

### One trial over four turns

A script played the owner in a design discussion of four turns, led by a model under the design skill of that time.

- In the August 2026 four-turn probe, the Haiku 4.5 run reproduced the
  requested table of open threads, introduced states outside the declared set and dropped
  open threads (design.md, the decision on considering alternatives). This illustrates the
  difference between following a format and tracking the discussion.
  It establishes no comparative model ranking.

## What did the old rules for decisions lead to? `subject:counts-on-the-old-rules-for-decisions`

Before 0.13 the record held decisions, one to an entry, and reviewers checked each against rules on its division and its title.

### Disputes over divisions, long titles and a test that admitted everything

- The former rule separating individual decisions led to seven disputes
  across pull requests 106, 114, 117 and 118, three about the exception
  clause (rejected.md, discussion of the one-decision test).
- Two decision titles reached 51 and 54 words under tests for full scope
  and distinction from the nearest alternative (rejected.md,
  title-tests-of-reach-and-full-scope, measured at c811787e).
- Four readers applied an entry test to 178 decisions at ca83444.
  A broad reading admitted almost everything, a narrow one almost
  nothing (rejected.md, entry-test-for-unbuilt-work).

## How many rounds did reviews take before 0.13? `subject:how-many-rounds-reviews-took`

A round is one pass of reviewers over a piece of work, followed by repairs.

### Counts from pull requests and from reports

- The fewer-review-rounds milestone (README at 28ca67dcc, “The
  measurement”) reports that 27 of 34 splits divided entries written
  on the same branch. Of 129 follow-up findings, 99 concerned text
  written by the preceding repair. The study compared ten December
  pull requests with five earlier ones. These are counts from the
  old decision review process. They cannot isolate the effect of
  splitting on the number of rounds.
- Reports received from November to 7 December 2026 give the cost of review for 95 branches of three
  projects. The 85 that state a plain number of rounds range from 1 to 11, with a median of 4.
  75 of the 95 report no correction of drift by the owner, five report one and 15 say nothing. That counts only
  drift that the owner noticed, so it does not show that the other branches had none.
  A round could hold one reader or fourteen, and the methods have changed since, so compare
  only like units. The list was an open issue, “What can the historical review
  costs tell us about the redesigned methods?”. Its file is
  the-review-cost-counts-are-not-compared-yet.md among the open issues of methodology at 15a07a6d6.

## What did pruning remove from the design record? `subject:record-pruning`

### Placement tests used on 12 and 13 December 2026 `tag:applicability`

Compare the removal lists in 418abc00c and 642afe21c with the account
at 3d0f60f4d. The first pass removed 18 design entries and 116 rejected
alternatives. Disagreements over what counted as evidence or a second
use led to changes in the tests. The second pass removed another nine
design entries and ten rejected alternatives. Reasons often moved into
comments next to the instructions or code. The review repairs at
fe3a3f3bf restored some lost reasons.

These counts describe entries removed, not the reduction in reading or
maintenance. The later goal at 3d1080101 and the test for deciding
whether to write a statement at all at 1d7c25ca9 followed both passes.
For the owner's objection to estimating the cost of unnecessary
readings, see the account of Q23 in the commit message at 4eb69e1f1.

## What searchers could find and how much they read `subject:what-record-searches-by-many-agents-missed-and-cost`

### Record search

#### Report form incidents

The Query issue beginning “A searcher's report skeleton” at 2295bd4d1
reports three searches in this project and thaum. Of 45 searchers,
13 supplied at least one relation the verifier refused. The instructions
listed allowed relations by entry kind. The report supplied a blank
field per entry. In the search of 3 November 2026,
72 of 113 refused lines supplied a relation for a grade that admitted
none, 38 supplied free text and three concerned issues. The session
used a script. In another search the dispatcher sent lines back.
The totals cover the three searches cited in that issue.

Several things changed. The verdict-report subject at d0ba6a451
describes a single verdict replacing the combination of grade and
relation. The Query subject skeleton-names-the-admitted-verdicts in
the parent of 5f883f650 explains why each line offered the available
choices. At 33f5c59d2 searchers could check their own reports.
The worklist implementation left in 5f883f650.
These observations cannot isolate the effect of listing the choices.

#### Most searchers failed their first check of quotations

In the archived thaum long-draw retrospective of 13 November 2026,
C1 reports all 14 searchers failing their first check on quotations
and using scripts to repair them. The account cites punctuation and
short quotations. It illustrates the cost of a different field.

It was no single incident. On 13 and 14 November 2026 the reports of three more searches say the same of their first check.

| Report | Searchers that failed first on quotations |
| --- | --- |
| knowledge-architect, split guidelines | Of 19, every one whose first run is in its report |
| knowledge-architect, conformance before harvest | 22 of 25 |
| knowledge-architect, component arguments | Nearly all of 25, with 4 to 35 quotations each |

Nearly always the last word had lost its comma or period. Most agents wrote a script to repair them, and several took the matcher for broken.
A better message does not remove that work. Ten of twelve sessions counted in November 2026 ran after the message had been repaired, and the scripts followed a correct message too. All 18 searchers of
a thaum search of 27 November failed first as well. The issue at v0.12.0, crates/query/docs/open-issues/a-quotation-cut-from-its-punctuation-is-refused-as-out-of-order.md, has the cases.
Each searcher had to quote many entries, so the cost of a check on a few quotations in prose would be lower.

#### Search coverage and cost

- Of 49 searches from 2026-11-10 to 2026-12-02, the size measurement covers 45 and sets three aside
  as abnormal without naming a fourth. They averaged 1,127 entries and about 298,000 words, and one
  search in 2026-12 used 26 agents. Selection by seeds read 12 to 17% of those words. The whole-record
  searches still missed five standing entries, each recorded days before the search, and graded
  unrelated a head that later decided a question (rejected.md, whole-record-search and
  delta-search-at-convergence).
- Over 29 design searches, neighbours of the seed reviewer's additions added 1,569 entries and about
  27% of words read for 11 of 346 act verdicts. Over 7 design audits they cost about 35% of words for
  5 of 142. Of the 346, 93 were reached only through that second reviewer, and 82 of these were entries it named itself
  (message of `a1de756c3`). Nobody judged whether those 93 were real corrections. Of the 16 acts that the neighbours gave, six were, and none
  was critical (rejected.md, reviewer-additions-as-seeds). So reading the neighbours cost much and gave little.
- Over 38 runs of the saved search workflow from 2026-12-04 to 2026-12-10, seed review cost about an
  eighth of each search in input-token equivalents. A cut listing reached 17 seed reviewers in one
  search. One reviewer reading a single-file listing peaked under 250,000 tokens every time
  (rejected.md, title-listing-cut-by-search-unit).
- One search run before and after the challenge took 10 agents and about 1.07M subagent tokens
  summed from completion reports (rejected.md, search-before-and-after-the-challenge).
- In one grounding search, 29 of 137 entries graded may-bear alone carried one goal seed's mark, and
  80 of the same 137 gave only an unestablished bearing or a shared subject as reason (rejected.md,
  goal-seeds and may-bear-on-a-doubt-naming-nothing).
- One search's whole output held 8,193,395 bytes against 22,581 for its generated lines
  (rejected.md, search-output-committed-whole).

#### What selection could reach

The first transcript of the scoped-record-search plan at df9ea6de2
(lines 359–371, 785–817 and 1033–1041) compared ways of selecting
material from this project. A seed was a starting entry the session
identified. The first column describes additions to the seeds.
The size study above measured words. The comparison of reach asked
whether the selection included material behind 34 independently
classified changes of direction, excluding the retrospective intake.

| Selection | Share of words | Changes reached out of 34 |
| --- | ---: | ---: |
| Entries citing the seeds | 9.3% | 16–17 |
| Direct citations in both directions | 12.3% | 19 |
| Both directions plus entries citing the citers | 19.7% | 23–24 |
| Both directions plus other entries in a seed's file | 20.9% | 21–22 |
| Both directions expanded to level-two sections | 36.1% | 25–26 |
| Whole components holding a seed | 56.6% | 29–30 |

The transcript separately classified 16 misses under either of two
readings. Five concerned a general rule, five a missed starting entry,
three an uncited dependence and three a shared mechanism or missing
premise. Keep that tally separate from the 15 misses in the single
19-of-34 comparison. The script account at 6c4ac13c5 also depends on
local session material and human or agent judgements. These figures
are reported historical comparisons, not a rerun against today's model.

In one trial a reader scanned 1,736 title lines and opened five entries.
The discussion credits that pass with identifying 27 of 38 entries
outside the initial seeds that the full search flagged for action
(same transcript, lines 1469 and 1794–1804). The proposed briefing
included the original seeds (lines 702 and 960). These results cannot
establish the effect of withholding them. A flag measures someone's
judgement of relevance. Reading an argument can inform a choice without
producing a flag, and even a full search can dismiss a relevant entry.

### Reading load

- At the forty-file intake of 2026-11-07, bears.md held 333 entries in 133,010 words and may-bear.md
  249 in 78,434. Six of seven slice design audits from 2026-11-02 to 2026-11-07 split graded files
  among fresh readers (rejected.md, relevance-grades-read-by-the-session).
- In one search, 202 entries graded bears or may-bear made 576 KB read in 12 reads, and about 30
  changed a proposal, 6 of them may-bear. Judged, reading on touch would have read about 10 of 137
  may-bear entries. A nine-file intake returned 169 entries, about 400 KB, and its session read about
  35 whole (same heading, and design.md, verdict-report).
- Unread entries did bear. Two plan reviews of the goal standard spec found three, then six. Reading
  266 entries whole at the merge review of the slice moving Git support found five items that grade
  lines missed (same heading, and design.md, verdicts-reach-the-conformance-review).
- A thaum slice on 2026-11-02 graded about 110 of 125 may-bear entries so only for citing a seed
  (rejected.md, slice-audit-seeded-by-the-milestone).
- Thaum's standing entries at ef21314 held 318,947 bytes (rejected.md,
  one-agent-reads-every-standing-entry). Its state-model subject at edd2cb5d held 55,103 words against
  a former 40,000-word budget (design.md, subject-split-standard). The structured-plans README reached
  1,624 lines (rejected.md, milestone-holds-every-slice-design).
- Deliberation and copied outcomes made about 80% of the goals-at-the-root README's bytes. A slice
  audit took 44 search agents where the spec alone needed about 15, and seven of its first 27 reports
  said the reader could not finish the document (rejected.md, deliberation-in-the-searched-document).

## Mistaken premises caught by plan audits `subject:plan-audit-results`

### What could go wrong before implementation?

The audit accounts describe two distinct reasons to check a plan.

- The proposed change could already be wrong. In thaum's 500bcb3a,
  a set could have lost the order in which players passed. The
  implementation read the last player to determine priority. The audit
  called for preserving insertion order.
- A once-complete account could have aged. Here 13bbd7041 reports that
  two functions added to git.rs were missing from the planned split.
  The audit placed both with the other listing functions.

The history command audit in 7c1002ab0 also revisited proposed
interfaces, including a proposed public path formatting function.
Its inputs included 25 searchers across 456 entries and examination
of the actual code. The reports establish problems worth detecting.
They cannot tell us which checks would have found them independently,
or how often a full audit would repay its cost.

## What did repeated audits find? `subject:audits-kept-finding-faults-in-their-own-repairs`

An audit read a whole part of the project, such as all our instructions for agents. It went in passes. Agents with different questions, their lenses, reported findings,
the session sorted and repaired them, and the next pass read the result.

### First agentic-workflow audit

- Passes 1 and 2 repaired at sites, applying 63 findings with 57 ruled by the owner. Auditors'
  returns at pass 3 placed about 25 findings in interactions among those repairs, a figure from
  returns rather than a classification (rejected.md, one-repair-per-finding).
- At pass 4, the sort read 63 drafts in 3,738 lines, confirming 36 and refuting 3, all refutable from
  evidence a verifier could hold. The merge read 1,074 lines for two boundary choices. Confirmation
  read 23 proposals in 4,030 lines and returned none, by the session's unrecorded account. The diff
  read 1,290 lines and changed three wrapped lines and one claim (rejected.md, three-runs-per-pass and
  session-rereads-every-draft).
- Pass 5's 38 findings were classified by the commit last writing the defective words. 8 sat on text
  main held before the audit, 16 on repairs of passes 1 to 4 and method commits, and 14 on the
  one-run rewrite (rejected.md, plain-confirmed-findings-count).
- At pass 5, 37 of 38 findings were confirmed, and every lens with several agents produced findings
  reported by only one agent of that lens. 14 of 15 two-readings findings were confirmed, 9 of the 15 on branch-new text.
  Requiring a separate prohibition would have excused 6 of 14 confirmed cases (rejected.md,
  narrower-two-readings-lens and two-readings-left-to-judgement).

#### What did the six disputed cases show?

The agentic-workflow-axis plan at 3cc5a7905 reports a second reading
of the fifteen findings against the instructions, design and goals at
the audited revision. Eight had a reading ruled out there. Of the
other seven, the session had rejected C23. The six remaining cases
split as follows.

| Where the intended reading could be found | Findings |
| --- | --- |
| Only in the temporary specification | C3, C13, C24, C25 |
| No text identified by that investigation | C4, C20 |

Recover the comparison with
`git show 3cc5a7905:docs/plans/specs/agentic-workflow-axis.md`.
D34 records the owner's choice under the goal then in force. The
comparison reports where a constraint was found. It does not show
that both actions in the last two cases were intentionally permitted.

For example, the C20 repair at cf7534672 widened the direction to
refresh a reviewer's instructions. The trigger had been an edit by
the session. The repair covered any change on disk since session
start, including installation. The wording affected which edition
of the standard a reviewer might apply.

### Other audits and reviews

- On the first design-record audit, each recheck found violations missed or introduced, and two
  samples showed one entry read two ways. That first audit put 72 items to the owner over three
  passes (rejected.md, audit-without-calibration-or-recheck and head-repaired-only-when-touched).
- Of 37 decision-record findings on per-decision commit lines across ten pull requests, 27 were
  repaired by history edit, and 5 of the 11 depending on the rule were defects of a line whose head
  was correct (rejected.md, decision-lined-in-the-commit-that-writes-its-head).
- Judged, a census of 61 criteria from plan documents
  deleted before 741f655e found about 49 completeness checks and 3 measuring the built result in use
  (rejected.md, criteria-as-they-stand and criteria-removed).

## What did drafting and reviewing goals show? `subject:counts-from-drafting-and-reviewing-goals`

Reviewers read all our goals together, in rounds. A finding could block the goal, or ask the owner something.

### The questions moved to the wording that repairs had added

- In the goal set review after the standard's revision, blocks and asks went from 136 over all
  wording at round 1 to 6 over old wording at round 2, with three blocks on old wording. At round 3,
  25 of 28 blocking or asking findings concerned round two's edits, and blocks on unchanged wording
  fell from three to one before the owner stopped. Whether it could reach zero remains unknown (rejected.md,
  goal-review-stop-at-a-fifth, and design.md, the former goal review stopping rule).

### Goals under a limit of sentences

- Of 31 goals drafted under a two-to-four sentence bound, 9 broke it and 51 of their 129 sentences
  exceeded 40 words (rejected.md, goal-body-in-two-to-four-sentences). At cb8d5a22, 22 of 33 Component
  goals named a goal they refined. In thaum at e98e296, 8 of 12 Components stated no goal
  (rejected.md, a-goal-for-every-component).

## How often was a standing warning needed? `subject:most-tripwires-were-judged-unneeded`

A tripwire was a standing warning in the record of 0.12. It described an event that would reveal a failing premise. The counts come from the time before that release, when the owner still ruled on each possible cause of failure. They were a reason to decide by stated conditions instead.

### A census of the warnings

- The owner dropped 23 of 66 ruled causes. Judged, about 45 of 64 tripwires watched failures caught
  anyway (rejected.md, owner-rules-each-tripwire).

### When a warning changed the judgement

The census above and the usefulness of warnings
that actually fired answer different questions. The tripwire-standard
specification just before 79c923922 (arguments 20 and 21) reports a
retrospective judgement on 49 occasions across this project and thaum.
The investigator judged that eight needed the warning, or twelve if
four occasions in thaum where it elevated a known problem count too.

Of the six counted in thaum under the narrower reading, the account
attributes five to a reviewer reading the standing list. Examples
include a tool quietly losing coverage and code crossing a boundary.
The observed behaviour could look successful or a local slip could
look resolved while the premise behind a choice was failing. These
are judgements about what someone would have missed in the absence
of the warning. They concern the practice before that specification,
not the effectiveness of the later admission criteria.

## Misattributed words of the owner, and copied rules that disagreed `subject:misattributed-owner-words-and-conflicting-rules`

### Consistency and attribution

- At eee5176f about ten texts restated parts of the decision-recording skill with nine
  inconsistencies (rejected.md, directive-hand-copied-wherever-delivered).
- An audit of heads written in the week to eee5176f found about two in five owner citations to be
  approvals of the agent's position, often a batch word (rejected.md, head-cites-every-owner-ruling).
- An intake of three retrospective files found two sessions bending an owner quotation to pass the
  checker. In the forty-file intake, 13 of 23 workflow files reported at least 24 attribution slips,
  five of them quotations in three files (rejected.md, owner-words-quoted-in-head and
  owner-words-verbatim-in-plan-items).

### Path classification

- On 2026-10-29, two rootpoint commits said "as bounded work" and none here, while 60 here and 7 in
  rootpoint named the in-change path. A zero cannot separate absent bounded work from work done
  without the skill. Of three bounded uses one retrospective file counts, two were classed on a false
  condition and caught only at merge review (rejected.md, bounded-by-three-conditions).

## What did intakes of session reports show? `subject:what-intakes-of-session-reports-showed`

### Findings that would have been recorded wrongly, and repeated ones

- The first intake read five files holding 40 findings. 14 would have been recorded or applied
  wrongly, being 4 already repaired, 3 already recorded, 2 on a false premise, 2 crediting a repair
  history places earlier and 3 reversing a head. The files were mostly about the workflow, and the
  rate on a project's own file was not measured (rejected.md,
  retrospective-finding-straight-to-issue).
- In 60 intake analyses deleted through 6f75bc98, 305 of 356 Outcome lines began with approved or
  accepted (rejected.md, owner-rules-each-intake-finding).
- The commit-message claim check was reported in 21 of 23 workflow files of one intake (rejected.md,
  caught-slip-kept-as-finding-by-its-cause).

## What did the owner report about the workflow before 0.13? `subject:what-the-owner-reported-about-the-old-workflow`

### Accounts of several pieces of work

Nobody counted any of these.

- Implementers forced untested plan snippets into code and copied their comments (rejected.md,
  spec-plus-detailed-plan).
- The owner approved a proposal contradicting a recorded decision whose head, its statement in one sentence, had not been read (design.md,
  the former decision on when to search).
- Under a general division of labour the owner saw unexpected behaviour, and a slice its session
  carried went faster. Costs of briefs, regrounding and verification were suspected, not measured
  (rejected.md, work-divided-by-judgement).
- In the engineering knowledge discussion on 20 December 2026, answer
  to Q854 in `grounding@methodology@exchanges-with-the-owner`, the owner recalled that the earlier workflow helped make
  designs fairly complete at least on the surface and kept implementation
  aligned with the design. They found both gains much less assured
  outside the workflow, especially after several days of agent work.
  They also found agents following the workflow less able to adapt to
  unexpected results such as bugs uncovered by review. The comparison
  does not isolate the effect of instructions, tasks or models.
  The owner found the new handbook approachable for personal use
  despite the reasoning it asks of the reader. Their expectation that
  it can preserve quality while allowing greater discretion concerns
  future use.

## Edits made without reading the skill that governed them `subject:edits-made-without-reading-the-governing-skill`

### When another activity arises inside a task

The following sources count reported incidents or compare texts.
They give no denominator for how often a nested activity arose.

- At v0.12.0 the issue beginning “A small Rust edit” under
  `path@elsewhere@knowledge-architect/.claude/open-issues/` reports six Rust edits, four
  by main sessions and two by dispatched agents. None loaded the
  project development skill. Two edits changed a single line during
  text work. One repair went against a recorded interpretation. The
  report leaves open whether that repair arose inside apparent text
  work and, for another edit, whether the shared skill was consulted.
- At the same tag the issue beginning “A write into a design home”
  under `path@elsewhere@knowledge-architect/crates/agent-skills/docs/open-issues/` reports three sessions
  in two projects writing design entries without loading the recording
  skill. Two reached the main branch without a reviewer flagging the
  omission. In the history case, the two agents briefed for repair
  and harvest read the skill even though the main session did not.

These reports establish missed consultations. Forgetting an earlier
instruction is one suspected explanation. Whether each edit would have
benefited from the entire skill is a separate question.

## What readers still had to infer from repeated advice `subject:repeated-instructions-drifted-and-lost-conditions`

### Partial explanations and shared wording

The inventory reported in `path@elsewhere@knowledge-architect/crates/agent-skills/docs/design/project-configuration.md`
at v0.12.0 compared restatements of recording rules at eee5176f. It
identified nine inconsistencies across about ten texts (judged).
For example, the recording skill asked for a measurement while the
decision record reviewer also expected the command to reproduce it.
See I4 in `path@elsewhere@knowledge-architect/docs/plans/specs/head-rules.md`
at 7843c69ee for the two passages.

In `path@elsewhere@knowledge-architect/docs/plans/specs/tripwire-standard.md` at 16e6b79a6, argument 7
reports about 35 entries across two projects that violated the rule
excluding mechanically checkable evidence (judged). The writing step
repeated the falsifiability condition alone and gave no direction to
consult the omitted rule. The incident cannot establish that writers
ignored an explicit pointer. The concern that someone who remembers
reading a standard will skip rereading it is an owner expectation
discussed under tripwire-standard-home and cited in argument 26.
The owner then favoured fragments for delivering whole standards
at multiple locations.

#### What sharing left to the author

These are retrospective judgements from the owner's archived workflow
reports for this project. The incidents illustrate different limits.

- On 31 October 2026, intake-authority W3 reports that one shared
  passage had to distinguish where each recipient should send a
  conclusion. The directions went into the individual texts instead.
- On the same day, intake-seventeen-files W4 reports that a change
  in what counts as a new tripwire missed a reviewer who needed the
  rule. Following the source of the shared passage missed a reader
  outside the set of texts that included it.
- On 16 November 2026, doc-gate-and-lints W4 reports a statement about
  file size in shared splitting guidance that drifted from its design.
  All copies of the passage could agree and still teach the wrong thing.

#### Two ways of anticipating the next activity

The owner described the difficulty of spelling out every return to an
earlier activity in the second executable-methodology transcript at
4e35caffa. The concern was keeping the directions consistent and leaving
room in context for the work. During the authoring discussion after
Q858 the owner recalled that tracking work mechanically to select
instructions instead had imposed substantial administrative effort for
little value. These accounts concern the burden of the two approaches.
They do not measure how often a reader missed a necessary step.
