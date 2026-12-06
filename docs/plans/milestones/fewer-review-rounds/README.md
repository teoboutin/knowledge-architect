# Fewer review rounds: the rules on heads cut by act, a test of one decision two readers apply alike, and a session that carries its own work

## Status and audience

This milestone document is the plan of the work that cuts the decision-record review rounds a
branch takes. Slice 1 reshapes the rules on design heads in the installed text: the rules on a
head's shape apart from the procedure of writing one, one partition step shared by the four acts
that group statements into decisions, a test of one decision two readers apply alike, a final check
that runs every binding rule, and the review's outcome step loading the skill that governs a
finding. Slice 2 removes the goal that the main session orchestrates agents, so that a session
carries most of its work itself, and re-argues every text that stood on that goal. The document
leaves the repository in a commit of its own once its last slice has landed and every default it
lists is ruled, cited as `milestone@plans@fewer-review-rounds`.

- It is written for a session that did not witness the design discussion that produced it.
- Where it, or one of its slice specs, and a design home disagree on a point its section "What is
  already decided" does not list as reversed or rewritten, the design home wins, and the
  disagreement is a defect of the plan.
- Every name it uses is defined in it, under Names or New names, in one place, or exists in the
  tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits. No default awaits the owner: D1, D2 and D3 of "Defaults awaiting the owner" are ruled, D1
  reversed in R14.
- It was assembled from the transcript of one session. The discussion begins at the owner's message
  that opens "I'd like to discuss the design record standard rrule about entries needing to hold
  only one decision", and ends at the owner's word on the last checkpoint, the message "agreed on
  the table". Seven later rounds, R12 to R18, answer the plan's reviews and slice 1's design audit
  in the same session. The transcript runs to R17, past the checkpoint at which
  `design@agent-skills@transcript-ends-at-the-last-checkpoint` ends it, the owner's word on Q6 in
  R14: the owner kept it so in R18, Q12, judging the departure trivial. Find the session by that
  opening message. It holds eighteen rounds,
  below, each named
  by the opening words of the owner's message; R7 was sent twice in the same minute, and its first
  copy, cut after "agreed on outcome-step-loads-the-skill and", is superseded by the complete
  second. "The reply to round n" is every message of the
  session between round n and round n+1.

| round | the owner's message opens with |
| --- | --- |
| R1 | "I'd like to discuss the design record standard rrule about entries needing to hold only one decision" |
| R2 | "The **A head holds one decision.** paragraph of head-shape.md seems to be holding instructions" |
| R3 | "maybe a more significant refactor of head-shape.md is warranted" |
| R4 | "head shape holds **A head that a change touches is brought to the rules on design heads**" |
| R5 | "actually it is needed at writing as it is." |
| R6 | "Okay, I suspected that too. A part of the defect lies in the orchestration bit." |
| R7 | "About \"It does not remove the other failure\"" |
| R8 | "brief-carries-no-shape agreed" |
| R9 | "older-debt-recording : on this one, I had not read in full this paragraph." |
| R10 | "d1 agreed, no migration." |
| R11 | "agreed on the table" |
| R12 | "doesn't change the conclusion on D1 IMO." |
| R13 | "D2 agreed" |
| R14 | "q6 agreed to revert D1, name a migration entry." |
| R15 | "q7 agreed" |
| R16 | "q8 default" |
| R17 | "all three defaults" |
| R18 | "q12 leave as it is, this is trivial" |

The threads and the arguments are in [deliberation](deliberation.md), those of both slices
included, since this document cites each thread, per
`skill@knowledge-architect-planning@spec-contents`; no slice has a `deliberation.md`. The generated
lines of the discussion's record search are [the discussion's search](search/discussion-1.txt), and
the trimmed transcript is [the transcript](transcripts/1.txt).

## How the work is done

Read `skill@knowledge-architect-planning@working-a-slice` whole before each slice, and follow it.
Four additions bind this milestone:

1. **Each edit of the installed text is argued from the side of a target project other than
   knowledge-architect**, following what knowledge-architect asks, per
   `path@agent-skills@CLAUDE.md`, section "Editing an installed skill or agent", read whole before
   each slice, and `principle@installed-text-works-with-what-an-installing-project-holds`.
2. **Snippets of proposed text in these documents are illustrations of a shape**, never authority:
   each text is written under `skill@knowledge-architect-agent-configuration` at its step, and its
   wording is the step's.
3. **The session carries the work of both slices itself**, the repairs of their reviews included.
   The owner's ruling of R7, `thread@fewer-review-rounds@orchestration-goal`, has the main session
   carry most of the work itself and leaves subagents available for tasks and parallel work; the
   stricter rule for this milestone is the session's decision, since the measurements that motivate
   it are of repairs written by agents from briefs that dictated their shape, and a repair of this
   milestone written so would be one more instance of what it measures. Until slice 2 removes the goal `session-orchestrates-the-work` and rewrites
   `primer@dispatching-work`, that ruling prevails, for this milestone's work, over the goal, over
   the installed section and over the section on subagents of the owner's global instruction file,
   since it is the owner's later word on the same subject: in R7 the owner abandoned the goal,
   judging that orchestration done this way is no longer worth it, with no intent put in its place,
   and a goal leaves on the owner's word, per `skill@knowledge-architect-goal-setting`;
   slice 2 removes its text and repairs what cites it. A dispatch an installed text fixes at a
   step, such as each reviewer axis or the record search, is made as that text says.
4. **A rule slice 1 builds binds from the commit that installs it**: a later step and the harvest
   apply it, and an earlier step applies the rule as it stood.

## Names

| name | what it names |
| --- | --- |
| the rules on heads | the three fragments the primer and the texts that write or judge a head host today: `path@agent-skills@fragments/head-entry-tests.md`, `path@agent-skills@fragments/head-ground.md`, `path@agent-skills@fragments/head-shape.md` |
| a host | an installed text the build copies a fragment into, as `FRAGMENT_HOSTS` in `path@agent-skills@src/lib.rs` lists it |
| the reviewer | `agent@knowledge-architect-decision-record-reviewer`, source `path@agent-skills@content/agents/decision-record-reviewer.md` |
| the auditor | `agent@knowledge-architect-design-record-auditor`, source `path@agent-skills@content/agents/design-record-auditor.md` |
| the outcome step | the step of `skill@knowledge-architect-review@what-review-leaves` where the session gives each finding an outcome |
| a decision-record round | one dispatch of the reviewer, with the repairs of what it found |
| the orchestration goal | the goal `session-orchestrates-the-work`, which slice 2 removes |
| the touched-head rule | the rule of `design@agent-skills@existing-heads-on-touch` and `design@agent-skills@pre-harvest-conformance`, delivered today by the paragraph of head-shape.md that opens "A head that a change touches is brought to the rules on design heads" and the paragraph after it, by `skill@knowledge-architect-planning@cutting-steps-and-slices` for case 1, and by point 6 of `skill@knowledge-architect-planning@working-a-slice` for case 2 at the harvest |
| case 1, case 2, case 3 | the three cases of the touched-head rule: a head a plan lists; a head a plan's list missed; a head a change no plan document plans touches |
| an older-debt issue | an issue entry of kind `deferred` naming a head and a defect a change neither wrote, moved nor made false, its trigger the next pass of the design-record axis, as `design@agent-skills@existing-heads-on-touch` defines it |
| a fixed dispatch | a dispatch an installed text fixes at a step, per `design@agent-skills@dispatch-fixed-only-on-a-step-property` |

## What the work is

**The measurement.** Ten pull requests merged 2026-12-05 and 2026-12-06 (103, 104, 106, 108, 111,
113, 114, 115, 117, 118) took 2 to 6 decision-record rounds each, 3.4 on average; five merged
before 2026-11-15 that wrote heads (61, 64, 66, 71, 72) took 1 to 3, 2.0 on average. Re-taken by
reading each pull request's commits on main whose subject names a review or a re-review of the
record. Of 129 findings of the re-reviews, 99 were on text the previous round's repair wrote. Of
231 decision-record findings, 38 were bundles, counting with the splits the bundles repaired by
removing a part; 37 were on commit-message lines per decision, of
which 11 depend on the line rule, the commit line per decision of
`rejected@agent-skills@decision-lined-in-the-commit-that-writes-its-head`, and 13 were false claims. 27 of 34 splits were of heads the same
branch had just written. The transcripts of pull requests 106, 114, 117 and 118 show seven disputes
over whether a head is one decision, each side citing the rule's text, read in the owner's sessions
722c0170, 04ad352c and b6878ddf with `cargo klarch transcript show`, each named by the pull request,
the parties and their agents' ids as the investigator's report in the session's reply to R5 gives
them:

1. pull request 106, reviewer against reviewer: round 2 F4 grouped (a) and (b) as one rule, round 3
   F4 reported all three;
2. pull request 114, repairer a21903bd ("the three lose to one nearest rival") against the
   re-review's N2 ("their arguments share no premise");
3. pull request 114, reviewer against reviewer: the third re-review's F1 conceded a reading of (a)
   to (d) as members of one rule, which conflicts with the "unless" clause;
4. pull request 117, auditor a16bc0e0 and the writer ("they share a nearest rival") against
   reviewer abe0598b F1;
5. pull request 117, auditor aad568e6 ("conforms") against reviewer aae203b2 F2 (a bundle);
6. pull request 117, auditor a92f72b0 (the scope a parameter) against reviewer a24115f0 F3 (two
   decisions);
7. pull request 118, auditor a31e0fee and the writer (S2 the ask's parameter) against reviewer
   ae946246 F2.

In 3, 6 and 7 both sides cite the clause "unless one loses to a nearest rival of its own". The
same pull requests show main sessions deciding every
split and every repair outcome with no load of `skill@knowledge-architect-decision-recording`; and
repairers applying a split as the reviewer proposed it. The measurements, the classifications and
their sources are in the session's replies to R5 and R8, in the transcript; the per-pull-request
counts behind them are re-taken by the method above.

**What exists at each site the work touches:**

- `path@agent-skills@fragments/head-shape.md`, hosted by the decision-recording skill, the reviewer
  and the auditor, holds the rules on a finished head's shape, and among them procedure: the slug
  check with `klarch id`, the mapping of a thread to its entries' slugs, when the one-decision test
  runs, the line per decision in a commit message, and the three cases of the touched-head rule. Its
  paragraph "A head holds one decision." states the test in four sentences apart, with the
  procedure and the commit-line rule between them, and two of them conflict: one makes two
  statements one decision when they answer one question and lose to the same nearest rival, the
  other makes them two when "their arguments share no premise".
- `skill@knowledge-architect-decision-recording@before-you-finish` re-reads each head for present
  tense, re-applies the entry tests, re-reads each text citing a head the change edits, checks each
  attribution of the owner against the owner's words, and re-reads a rewritten head against the one
  it replaced; of head-shape.md's rules it runs, besides these, only those `cargo klarch check`
  enforces, such as where a slug is defined and the shape of a `**Relies on:**` list.
- `skill@knowledge-architect-design@threads-and-states` groups a closed thread's statements into
  decisions by the test of head-shape.md.
- the reviewer's section "The predicates" reports a bundle with each statement's nearest rival and
  group, and no entry verdict, and judges each commit's lines per decision row by row.
- `skill@knowledge-architect-review@what-review-leaves` has the session give each finding an
  outcome, and sends named cases to the issue-tracking, goal-setting and design skills, but loads
  no skill for a finding on a design home.
- `primer@dispatching-work` divides the work between the session and its agents by judgement,
  under the orchestration goal.

**Outside the work:**

- the entry tests of `primer@design-heads`, unchanged; the backstop's sentence after them, which
  states the one-question criterion, is rewritten by slice 1 to name the test of one decision;
- the stop rule of re-reviews, `design@agent-skills@only-a-head-changing-repair-is-reviewed-again`,
  unchanged;
- a delivery of the staged check and of the push rule at the commit,
  `issue@agent-skills@a-command-chained-after-a-failing-check-recurs`: the claim check is delivered at
  the last step of `head-writing.md` on the 13 false or unchecked claims among the 37 commit-line
  findings measured, and no lapse of a chained command was counted in those pull requests;
- the owner's global instruction file, outside the project, changed after the milestone lands, on
  the owner's word Q2: `thread@fewer-review-rounds@global-claude-md`;
- the split of the planning skill's source, `the-planning-skill-source-is-past-one-read`, an issue closed by D4:
  this work changes the sentences of that skill the steps of both slices name, the third mapping
  table of slice 1 included, and adds only the text those steps add beside them; the owner ruled in
  D4 that no split is made.

## What is already decided

**The decisions the work rests on and does not argue again:**

- `design@agent-skills@shared-text-fragment`: a text several installed texts apply whole is a
  fragment.
- `design@agent-skills@a-head-is-owed-by-an-entry-test`, and the entry tests it names.
- `design@agent-skills@standing-argument-in-head`: a head holds the fact that defeated its nearest
  rival.
- `design@agent-skills@thread-mapped-to-the-entries-it-gave`.
- `design@agent-skills@only-a-head-changing-repair-is-reviewed-again`.
- `design@agent-skills@design-home-write-loads-recording`.
- `design@agent-skills@questions-go-to-their-authority`, which defeated
  `thread@fewer-review-rounds@owner-reading-at-a-doubt`.
- `design@agent-skills@behaviour-additions-need-real-use`: each instruction about agent behaviour
  the work adds cites the evidence from real use in "What the work is".
- `design@agent-skills@one-session-cost-weighed-before-removal`: slice 2 weighs each sentence it
  removes against every occasion it serves, in its step that removes it.
- case 1 of `design@agent-skills@pre-harvest-conformance`, kept.

**The decisions the work reverses or rewrites, each with the texts that cite it and the slice that
repairs them** (re-taken with `cargo klarch show <reference>`):

| decision | change | citing texts | repaired by |
| --- | --- | --- | --- |
| `design@agent-skills@one-decision-per-head` | the test replaced | design homes of agent-skills (14 sites), tripwires.md (2), head-shape.md, three issues of agent-skills and one of check | slice 1, its harvest |
| `design@agent-skills@one-home-for-head-rules` | the procedure leaves the decision-recording skill for fragments; a fragment hosted by the design skill | design homes (8 sites), three fragments | slice 1 |
| `design@agent-skills@reviewer-reports-the-partition` | the finding carries an entry verdict per group | the reviewer, the auditor, what-earns-a-record.md (2) | slice 1 |
| the design head now `rejected@agent-skills@decision-lined-in-the-commit-that-writes-its-head` | reversed: a decision with a head takes no line in the commit that writes its head | the reviewer, design homes (2), head-shape.md | slice 1 |
| `design@agent-skills@decision-recorded-in-one-line` | rewritten: a line is owed in a plan document's decided design, in a bounded path's commit message, and in the commit implementing a decision with no head; the rule that a decision with a head takes no line, and the reviewer's judgement of a line only for a decision with no head, split into `design@agent-skills@no-line-for-a-decision-with-a-head` | the design skill, the planning skill, what-earns-a-record.md, a `%%` line of head-shape.md | slice 1 |
| `design@agent-skills@thread-yields-its-decisions-at-closure` | its test, its statement and the entry verdict | the design skill, what-earns-a-record.md (4) | slice 1 |
| `design@agent-skills@existing-heads-on-touch` | case 2 takes case 3's obligation, and stays a case of its own | design homes (6 sites), head-shape.md, four issues of agent-skills, one of check | slice 1 |
| `design@agent-skills@pre-harvest-conformance` | its sentence on a missed head | the planning skill, design homes (5 sites), rejected.md, head-shape.md, two issues | slice 1 |
| `design@agent-skills@audit-triggers` | an exception: a change under which every record that met the old rules still meets the new ones names no audit section, per D2 as R14 narrowed it | the project-audit and setup skills, design homes of agent-skills (9 sites), three issues of agent-skills, the root's versions-and-releases.md (2) | slice 1 |
| `design@agent-skills@audit-repairs-the-whole-record` | its premise, the owner's prediction that each later change of the rules renews the need to bring a design home to them, narrowed to a change under which recorded content can fail the new rules, per D3 | `path@agent-skills@docs/design/design-skill-and-heads.md` (1) | slice 1, its harvest |
| `design@knowledge-architect@changelog-entries` | the same exception, in its sentence on an entry for a change of the rules | `agent@klarch-changelog-reviewer`, `skill@klarch-release`, the root `CLAUDE.md`, design homes of agent-skills (2), model (1) and the root (4), two issues of agent-skills, one of model and `milestone@plans@history-commands` | slice 1 |
| the goal `session-orchestrates-the-work` | removed, on the owner's word | the primer, record-search.md (8 heads), dispatching.md, two heads of query, five issues of agent-skills and one of query | slice 2 |
| the design head now `rejected@agent-skills@work-divided-by-judgement` | reversed: replaced by `design@agent-skills@session-carries-its-own-work`, as slice 2 states | the primer (4), the retrospective-intake skill, design homes (6 sites), three issues | slice 2 |
| `retrospective-watches-the-division-of-work` | removed with the head it watches, as its own text says | the retrospective skill, dispatching.md, one issue | slice 2 |
| `design@agent-skills@dispatch-fixed-only-on-a-step-property` | rewritten in place: its rule kept, its reliance on the design head now `rejected@agent-skills@work-divided-by-judgement` re-argued | the scout, the design and planning skills, the admission fragment, design homes (10 sites) | slice 2 |
| `dispatch-size-hint` | judged by the recording tests for a `rejected` entry: its one citing head and the retrospective question it names leave | the design head now `rejected@agent-skills@work-divided-by-judgement` | slice 2 |

**Every text that cites a decision the work reverses or rewrites**, from `cargo klarch show` at this
document's commit, with how many of its lines cite it where more than one. Where each is repaired: a
text under `path@agent-skills@content/` or `path@agent-skills@fragments/` by the step of its slice
that changes the rule it states, or the step that restates it there; the root `CLAUDE.md`, a project
skill or agent, a design home, a tripwire, a rejected entry, an issue and another plan document by
its slice's harvest, which re-reads each and repairs the false ones, per
`skill@knowledge-architect-decision-recording@before-you-finish`.

- `design@agent-skills@one-decision-per-head`, slice 1: `path@agent-skills@docs/design/design-skill-and-heads.md`; `path@agent-skills@docs/design/record-search.md` (2); `path@agent-skills@docs/design/reviews.md` (3); `path@agent-skills@docs/design/what-earns-a-record.md` (8); `a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`; `issue@agent-skills@the-title-states-the-rule-head-holds-an-unrunnable-measurement`; `register@agent-skills@tripwire` (2); `path@agent-skills@fragments/head-shape.md`; `issue@check@core-heads-bundle-decisions-with-many-citing-sites` (2).
- `design@agent-skills@one-home-for-head-rules`, slice 1: `path@agent-skills@docs/design/components.md`; `path@agent-skills@docs/design/design-skill-and-heads.md` (3); `path@agent-skills@docs/design/how-installed-text-changes.md`; `path@agent-skills@docs/design/project-configuration.md` (2); `path@agent-skills@docs/design/shipped-set.md`; `path@agent-skills@fragments/head-entry-tests.md`; `path@agent-skills@fragments/head-ground.md`; `path@agent-skills@fragments/head-shape.md` (2).
- `design@agent-skills@reviewer-reports-the-partition`, slice 1: `path@agent-skills@content/agents/decision-record-reviewer.md`; `path@agent-skills@content/agents/design-record-auditor.md`; `path@agent-skills@docs/design/what-earns-a-record.md` (2).
- the design head now `rejected@agent-skills@decision-lined-in-the-commit-that-writes-its-head`, slice 1: `path@agent-skills@content/agents/decision-record-reviewer.md`; `path@agent-skills@docs/design/design-skill-and-heads.md`; `path@agent-skills@docs/design/what-earns-a-record.md`; `path@agent-skills@fragments/head-shape.md`.
- `design@agent-skills@decision-recorded-in-one-line`, slice 1: `path@agent-skills@content/skills/design/SKILL.md`; `path@agent-skills@content/skills/planning/SKILL.md`; `path@agent-skills@docs/design/what-earns-a-record.md` (4); `path@agent-skills@fragments/head-shape.md`.
- `design@agent-skills@thread-yields-its-decisions-at-closure`, slice 1: `path@agent-skills@content/skills/design/SKILL.md`; `path@agent-skills@docs/design/what-earns-a-record.md` (4).
- `design@agent-skills@existing-heads-on-touch`, slice 1: `path@agent-skills@docs/design/audit-method.md` (2); `path@agent-skills@docs/design/design-skill-and-heads.md` (3); `path@agent-skills@docs/design/owner-and-intent.md`; `a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it` (3); `issue@agent-skills@the-cross-check-pick-of-one-run-pass-names-no-rival`; `issue@agent-skills@the-review-cost-counts-are-not-compared-yet`; `issue@agent-skills@the-three-layers-head-bundles-the-rule-on-reach`; `path@agent-skills@fragments/head-shape.md`; `issue@check@core-heads-bundle-decisions-with-many-citing-sites`.
- `design@agent-skills@pre-harvest-conformance`, slice 1: `path@agent-skills@content/skills/planning/SKILL.md`; `path@agent-skills@docs/design/audit-record-axes.md` (2); `path@agent-skills@docs/design/design-skill-and-heads.md`; `path@agent-skills@docs/design/plan-documents.md` (2); `issue@agent-skills@a-record-search-misses-what-is-added-after-it`; `a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it` (4); `register@agent-skills@rejected`; `path@agent-skills@fragments/head-shape.md`.
- `design@agent-skills@audit-triggers`, slice 1: `path@agent-skills@content/skills/project-audit/SKILL.md`; `path@agent-skills@content/skills/setup/SKILL.md`; `path@agent-skills@docs/design/audit-method.md`; `path@agent-skills@docs/design/audit-record-axes.md` (2); `path@agent-skills@docs/design/design-skill-and-heads.md`; `path@agent-skills@docs/design/documents-point.md`; `path@agent-skills@docs/design/goals.md` (3); `path@agent-skills@docs/design/premortem-and-tripwires.md`; `issue@agent-skills@audit-axes-beyond-the-design-record`; `issue@agent-skills@no-audit-pass-reads-only-the-entries-a-rule-change-affects` (4); `issue@agent-skills@the-closing-audit-of-a-move-reaches-no-planning-text`; `path@knowledge-architect@docs/design/versions-and-releases.md` (2).
- `design@agent-skills@audit-repairs-the-whole-record`, slice 1: `path@agent-skills@docs/design/design-skill-and-heads.md`.
- `design@knowledge-architect@changelog-entries`, slice 1: `agent@klarch-changelog-reviewer` (2); `skill@klarch-release`; `path@knowledge-architect@CLAUDE.md`; `path@agent-skills@docs/design/audit-method.md`; `path@agent-skills@docs/design/audit-record-axes.md`; `issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`; `path@model@docs/design/reference-lints.md`; `path@knowledge-architect@docs/design/versions-and-releases.md` (4); `milestone@plans@history-commands` (3); `register@knowledge-architect@rejected`.
- the goal `session-orchestrates-the-work`, slice 2: `path@agent-skills@content/PRIMER.md`; `path@agent-skills@docs/design/dispatching.md`; `path@agent-skills@docs/design/record-search.md` (8); `issue@agent-skills@a-slice-audit-s-work-holds-what-the-search-does-not-need`; `issue@agent-skills@dispatched-agents-write-their-report-as-they-work`; `issue@agent-skills@how-parallel-work-is-partitioned-among-agents`; `issue@agent-skills@the-intake-s-search-lands-a-batch-s-whole-neighbourhood-on-one-session`; `issue@agent-skills@the-split-scout-weighs-the-size-of-a-changelog`; `register@query@design` (2); `issue@query@the-title-listing-split-by-search-unit-packs-no-unit-with-another`.
- the design head now `rejected@agent-skills@work-divided-by-judgement`, slice 2: `path@agent-skills@content/PRIMER.md` (4); `path@agent-skills@content/skills/retrospective-intake/SKILL.md`; `path@agent-skills@docs/design/dispatching.md` (3); `path@agent-skills@docs/design/project-configuration.md`; `path@agent-skills@docs/design/retrospective.md` (2); `issue@agent-skills@a-searcher-misjudges-an-entry-the-work-contradicts`; `issue@agent-skills@how-parallel-work-is-partitioned-among-agents`; `issue@agent-skills@the-intake-s-search-lands-a-batch-s-whole-neighbourhood-on-one-session`.
- `retrospective-watches-the-division-of-work`, slice 2: `path@agent-skills@content/skills/retrospective/SKILL.md`; `path@agent-skills@docs/design/dispatching.md`; `a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`.
- `design@agent-skills@dispatch-fixed-only-on-a-step-property`, slice 2: `path@agent-skills@content/agents/code-split-scout.md`; `path@agent-skills@content/skills/design/SKILL.md`; `path@agent-skills@content/skills/planning/SKILL.md`; `path@agent-skills@docs/design/audit-record-axes.md` (2); `path@agent-skills@docs/design/development.md` (4); `path@agent-skills@docs/design/dispatching.md`; `path@agent-skills@docs/design/how-installed-text-changes.md`; `path@agent-skills@docs/design/record-search.md` (2); `path@agent-skills@fragments/admission-evidence.md`.
- `dispatch-size-hint`, slice 2: `path@agent-skills@docs/design/dispatching.md`.

**The heads the work or its harvest touches without reversing them** are listed in each slice's
spec, drawn from the search the planning skill names; each slice's design audit takes them as
seeds.

**The verdicts of the discussion's record search whose outcome changed something:**

- `split-rule-from-exception`, now `tripwire@agent-skills@premise-test-read-two-ways`, changed
  `thread@fewer-review-rounds@criterion-consistency`: a rule's exception, its parameter and its
  delivery always stay with the rule; the harvest re-aims the tripwire at the new test or removes
  it, by the tripwire standard.
- `design@agent-skills@questions-go-to-their-authority`, `design@agent-skills@heads-stand-on-argument`
  and `issue@agent-skills@texts-send-the-owner-more-than-the-closed-list` withdrew
  `thread@fewer-review-rounds@owner-reading-at-a-doubt`.
- `design@agent-skills@nearest-rival-title-is-advice` narrowed
  `thread@fewer-review-rounds@finish-check-runs-shape-tests` to the binding rules, and
  `issue@agent-skills@a-review-repair-writes-heads-unchecked-and-its-re-reviews-chain` widened it to
  `path@agent-skills@fragments/head-ground.md`.
- `design@agent-skills@decision-recorded-in-one-line` made
  `thread@fewer-review-rounds@commit-lines-judged` precise: a deliberation record keeps its lines.
- sixteen heads that cite the orchestration goal or `design@agent-skills@dispatch-fixed-only-on-a-step-property`
  opened `thread@fewer-review-rounds@fixed-dispatches-kept`.
- `issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
  opened `thread@fewer-review-rounds@claim-check-at-head-commit`.
- `issue@agent-skills@no-audit-pass-reads-only-the-entries-a-rule-change-affects` and
  `design@agent-skills@audit-triggers` raised D1, ruled in R10: no Migration entry names the
  design-record axis. The premise D1 was put on, that the head lets the entry name the axis, was
  false: the head requires it. D2 then gave an exception for a change with no recorded content that
  fails it, and the second record search, for
  `thread@fewer-review-rounds@migration-on-failing-content`, defeated its stricter half:
  `rejected@agent-skills@head-repaired-only-when-touched` records that a change no audit brings
  leaves an adopting project's record under the old rules, and "the record" read as this
  repository's alone narrows what the workflow covers for every target project, against
  `goal@serves-one-kind-of-project`. In R14 the owner reversed D1: slice 1's Migration entry names
  the design-record axis, and the exception covers a looser change alone. The issue's re-entry point is
  met, since this is the discussion of a change whose Migration entry names an axis: the narrowed
  pass it asks about is answered for this change, a whole-axis pass, since the rule slice 1 changes
  is met by every head and its stricter case is found only by partitioning each head, the audit's
  own work; the issue stays open for a change that affects fewer entries, and gains this instance.
- `rejected@agent-skills@head-split-by-independent-reversal`, graded `respect` by both searches:
  its evidence compares the independent-reversal test with a split by different nearest rivals;
  the independent-reversal test stays rejected, and the new test answers the evidence, as slice 1's
  "Decided design" argues.
- issues closed with the work: `a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`, whose
  deferral of three points of `design@agent-skills@shared-text-fragment` moves first to an
  older-debt issue of its own; and, closed in this plan's own branch since the plan schedules the
  work it defers, `the-one-decision-per-head-head-holds-an-account-and-an-unrunnable-measurement`,
  whose two debts of `design@agent-skills@one-decision-per-head`, an account of its change and a
  measurement re-taken by a procedure, leave with slice 1's rewrite of that head;
  `issue@agent-skills@a-review-repair-writes-heads-unchecked-and-its-re-reviews-chain` is narrowed
  to its second question, which no thread rules, its first answered by the final check;
  `issue@agent-skills@the-review-cost-counts-are-not-compared-yet` takes the round counts of the
  fifteen pull requests into its series; its trigger was judged no occasion, the owner told and
  taking the default in R16, Q8, and the comparison is not run: no shape of this milestone turns on whether the workflow
  lowers the cost of a change across branches, the shapes turned on where re-review findings land,
  measured within branches, and the cost is the one the owner reported in R1.
- judged unmet or unaffected, with the ground in the session's reply to the search:
  `issue@agent-skills@a-light-verdict-s-demand-can-be-left-unanswered`,
  `issue@agent-skills@the-repairs-the-re-review-rule-exempts-held-every-record-defect-of-one-review`,
  `issue@agent-config@a-rust-edit-inside-another-task-is-made-without-the-development-skills`,
  `the-planning-skill-source-is-past-one-read`, which slice 1's design audit found met and D4 closed.

Every other verdict is in [the discussion's search](search/discussion-1.txt), the second search's
lines after the first's.

## Criteria

### Each recorded decision keeps its intent, its argument and its rivals `##decisions-keep-their-argument`

- **Kind**: binding, derived from `goal@design-is-recorded-with-its-arguments`.
- **Satisfied by**: met by `thread@fewer-review-rounds@commit-lines-judged`, which keeps the nearest
  rival and the fact that defeated it in the head, and `thread@fewer-review-rounds@older-debt-recording`,
  which keeps older debts listed.

### Decision-record re-review rounds go down `##fewer-rounds`

- **Kind**: weighed, stated by the owner in R1: work that took 20 to 30 minutes takes up to two
  hours, mostly in review back and forth.
- **Satisfied by**: met as far as a design meets it, by
  `thread@fewer-review-rounds@finish-check-runs-shape-tests`,
  `thread@fewer-review-rounds@outcome-step-loads-the-skill`,
  `thread@fewer-review-rounds@criterion-consistency`,
  `thread@fewer-review-rounds@split-carries-entry-test`,
  `thread@fewer-review-rounds@commit-lines-judged` and
  `thread@fewer-review-rounds@orchestration-goal`; cause P2 of the premortem watches it.

### An installing project follows each edit with none of this repository's record `##followed-without-the-record`

- **Kind**: binding, derived from `principle@installed-text-works-with-what-an-installing-project-holds`.
- **Satisfied by**: met: every rule lands in shipped fragments and skills, citing no entry of this
  repository.

### Each rule on heads has one home, hosted where it is applied `##one-home-where-applied`

- **Kind**: binding, derived from `design@agent-skills@one-home-for-head-rules`, rewritten by slice 1.
- **Satisfied by**: met by `thread@fewer-review-rounds@head-fragment-split` and
  `thread@fewer-review-rounds@one-partition-step`.

### A reading an argument ranks is the session's `##reading-is-the-session-s`

- **Kind**: binding, derived from `primer@question-authority`.
- **Satisfied by**: met: `thread@fewer-review-rounds@owner-reading-at-a-doubt` withdrawn.

### An instruction about agent behaviour is added only on evidence from real use `##added-on-real-use`

- **Kind**: binding, derived from `design@agent-skills@behaviour-additions-need-real-use`.
- **Satisfied by**: met: the transcripts of pull requests 106, 114, 117 and 118, and the counts over
  fifteen pull requests, in "What the work is".

## New names, in one place

```text
crates/agent-skills/fragments/decision-partition.md   new: the partition step (slice 1)
crates/agent-skills/fragments/head-writing.md         new: the procedure of writing a head (slice 1)
crates/agent-skills/fragments/head-shape.md           existing: keeps the properties of a finished head
crates/agent-skills/src/lib.rs FRAGMENT_HOSTS         existing: gains two rows (slice 1)
`skill@knowledge-architect-decision-recording@head-writing`                                      new: the section slug, in the decision-recording skill, hosting decision-partition.md and head-writing.md (slice 1)
```

## Decided design

The design of each slice is in its spec: [slice 1, the rules on heads](harvested/heads-cut-by-act/README.md) and
[slice 2, the session carries its own work](session-carries-the-work/README.md). No rule crosses
the two: no rule slice 1 writes rests on the goal slice 2 removes, and slice 2 changes no rule slice
1 writes. What crosses them is how the work is carried, the owner's ruling of R7, which binds both
slices from now, per addition 3 of "How the work is done".

### The owner's global instruction file: `thread@fewer-review-rounds@global-claude-md`

After slice 2 merges, the session drafts the change to the section on subagents of the owner's
global instruction file, in the direction slice 2 gives the primer, and shows the draft to the owner
before writing it. The file is outside the project and tracked in the owner's dotfiles, so no slice
carries the change: it is a later consequence, and the milestone's leaving does not wait for it.

## Mapping tables

None crosses slices; slice 1's spec holds the mapping of head-shape.md's rules to their new
fragments.

## Losing alternatives

- `thread@fewer-review-rounds@owner-reading-at-a-doubt`, withdrawn by its proposer, the session:
  `design@agent-skills@questions-go-to-their-authority` gives the session a reading an argument
  from the record ranks, and the primer and the planning skill already send the owner a reading no
  argument ranks; the instance of pull request 118 was a slip against that rule.
- `thread@fewer-review-rounds@rule-paragraph-layout`, superseded by
  `thread@fewer-review-rounds@head-fragment-split`: reordering one paragraph is part of splitting
  the fragment by act.
- `thread@fewer-review-rounds@touched-heads-fragment`, superseded by
  `thread@fewer-review-rounds@touched-head-scope`: the writer applies case 3, so the rule has the
  writer among its hosts.
- `thread@fewer-review-rounds@repair-brief-passes-the-finding`, superseded by
  `thread@fewer-review-rounds@brief-carries-no-shape`: the session carries its repairs, and what
  remains of the thread applies to any brief.
- Each slice's spec holds the rivals its threads defeated.

## Readings

None: the work reads no external specification.

## Premortem

Assume the milestone shipped and branches still take three decision-record rounds or more.

| # | cause | thread it stresses | verdict |
| --- | --- | --- | --- |
| P1 | reviewers disagree on what counts as "a premise the head's argument states", so the premise test moves the dispute | `thread@fewer-review-rounds@criterion-consistency` | named as a cause for slice 1's harvest to judge as a tripwire; its evidence lands in review-repair commits that split a head and later merge it back on that ground; judged against `design@agent-skills@slip-is-no-firing`: a clause counting what a branch's own reviews report is `rejected@agent-skills@recurrence-of-slips-fires`, so only a later procedure's report, such as an audit pass or a later branch's review splitting a merged head, can fire it |
| P2 | writers run the final check, but repairs written late in a long session skip it, and re-review findings stay on the repairs' own text | `thread@fewer-review-rounds@finish-check-runs-shape-tests`, `thread@fewer-review-rounds@outcome-step-loads-the-skill` | named as a cause for slice 1's harvest to judge; its evidence lands in the series of `issue@agent-skills@the-review-cost-counts-are-not-compared-yet`; judged against `design@agent-skills@slip-is-no-firing`, since a repair that skips the final check is a slip its own re-review reports, and `rejected@agent-skills@recurrence-of-slips-fires` refuses a clause that counts those |
| P3 | without the orchestration goal, long sessions compact more often, and a ruling given before a compaction is lost or reversed after it | `thread@fewer-review-rounds@orchestration-goal` | judged at slice 2's harvest, against `design@agent-skills@session-carries-its-own-work`, and dropped: it fails condition 1, since the transcript reviewer of each branch's review reads every ruling of the owner and reports one lost or reversed, so the failure reaches the work; a clause counting those reports counts slips, which `rejected@agent-skills@recurrence-of-slips-fires` refuses; and the owner, who drives the sessions, sees a ruling lost |
| P4 | with the goal gone, sessions carry a fixed dispatch themselves, such as a review of their own work | `thread@fewer-review-rounds@fixed-dispatches-kept` | dropped at slice 2's harvest: a session that carries a dispatch an installed text fixes slips on that text's instruction, and a slip is no firing, per `design@agent-skills@slip-is-no-firing` |
| P5 | without the extra commit line, a later session cannot tell why a head was split | `thread@fewer-review-rounds@commit-lines-judged` | expected dropped at slice 1's harvest: the standing argument requires the rival and the fact in the head, and the reviewer reports a head without them |

## Acceptance criteria

None. Each candidate needs a run built to observe how agents follow the new text, which
`design@agent-skills@synthetic-evidence-not-built` excludes.

## Implementation sequence

1. [Slice 1, the rules on heads](harvested/heads-cut-by-act/README.md): the fragments, the test, the partition
   step, the final check, the outcome step, the scope of a touched head, the commit lines.
2. [Slice 2, the session carries its own work](session-carries-the-work/README.md): the goal
   removed, the primer's dispatch section, the brief rule, the heads and issues that cite the goal.

## Order rationale

Slice 1 goes first because it targets most of the measured rounds, the 99 of 129 re-review findings
on repair text, and slice 2 rests on nothing it builds.

## Defaults awaiting the owner

- **D1**, on `thread@fewer-review-rounds@criterion-consistency`: no Migration entry of slice 1's
  changelog names the design-record axis; the next design-record audit applies the new test. Ruled
  by the owner in R10: no migration. The premise it was put on was false; reversed by the owner in
  R14, Q6: slice 1's Migration entry names the design-record axis.
- **D2**, on `thread@fewer-review-rounds@migration-on-failing-content`: a Migration entry names an
  audit section only for a change under which recorded content that met the old rules can fail the
  new ones, and the record shows such content; slice 1 rewrites `design@agent-skills@audit-triggers`
  and `design@knowledge-architect@changelog-entries` to state it. Ruled by the owner in R13: agreed.
  Its stricter half defeated by the second record search; narrowed by the owner in R14, Q6: the
  exception, under which no section is named, covers a looser change alone, and every other change
  of the rules names the section.
- **D3**, Q7 to the owner, on `thread@fewer-review-rounds@migration-on-failing-content`:
  `design@agent-skills@audit-repairs-the-whole-record` attributes to the owner the prediction that
  each later change of the rules renews the need to bring a design home to them; the exception for a
  looser change makes that false for a looser change. Default: the premise is narrowed to "each
  later change under which recorded content that met the old rules can fail the new ones renews
  it", on the owner's argument in R12 that a looser rule owes no audit. A report the head attributes
  to the owner is narrowed only on the owner's word, per
  `design@agent-skills@existing-heads-on-touch`. Ruled by the owner in R15, Q7: agreed.
- **D4.** Slice 1's design audit found the trigger of
  `the-planning-skill-source-is-past-one-read` met: steps 3 and 7 of slice 1
  change that skill's source, and the issue closes on a split planned before that work, or on its
  argued decision that no split pays, of which the milestone held neither. Default: no split in this
  milestone, the issue kept open with its re-entry point narrowed to the next work that adds a
  procedure to the skill, since the issue's suspected mechanism is a procedure added to the one skill
  that owns the activity, and this work adds none: its edits re-point references and rewrite one
  sentence of the harvest point. A split is into two skills, which changes what activity a skill
  covers, a design question of its own; a fragment is no shape for it, since a fragment holds text
  that several hosts apply whole. The rival: a slice before slice 1 that splits the skill, after a
  design discussion of where the activity is cut. The cost the default leaves: a review of slice 1
  reads the source in parts, as the scout measured at 932 lines, refused one read; the installed copy
  is shorter by its `%%` lines. Ruled by the owner in R18: no split, and the issue closed, the
  owner reporting that both the planning skill and the design skill work as they stand.

## Harvest

- The milestone document: harvests nothing of its own; each slice's row is in its spec. The
  causes P1 to P5 are judged at the harvest of the slice that implements the thread each stresses.

## Later consequences

- The owner's global instruction file is changed in the direction decided here, after the
  milestone lands, per `thread@fewer-review-rounds@global-claude-md`.
- `issue@agent-skills@no-audit-pass-reads-only-the-entries-a-rule-change-affects` stays open; the
  next design-record audit of this repository applies the new one-decision test.
- `issue@agent-skills@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
  narrows to commits that write no head.
