# Slice 2: the session carries its own work

The spec of the second slice of `milestone@plans@fewer-review-rounds`. Read the milestone's
`README.md` first: its names, its additions to "How the work is done" and its premortem bind this
slice. The threads and their arguments are in the milestone's `deliberation.md`.

This slice removes a goal on the owner's word, rewrites the primer's section on dispatching work,
and re-argues every head that stood on the removed goal or on the head this slice removes. It adds
no logic. The goal is removed under `skill@knowledge-architect-goal-setting@when-it-runs-again`,
read whole; each head is rewritten under `skill@knowledge-architect-decision-recording`, read whole.
Where a re-argument must write what a head's argument does not hold, it goes to
`skill@knowledge-architect-design` before its text is written, and the step waits for it.

## Builds

In this order, each step a commit or more of its own:

1. **The conforming step**, per "The conforming step" of
   `skill@knowledge-architect-planning@cutting-steps-and-slices`, for each head of "What is already
   decided" below that the design audit's auditor finds non-conformant, on what a later step does
   not rewrite.
2. **The goal removed**, `thread@fewer-review-rounds@orchestration-goal`: its heading and body
   deleted from `path@knowledge-architect@docs/goals/workflow.md`, and every reference it leaves
   dangling repaired in the same commit, as the goal-setting skill asks: each head re-argued on the
   ground "Decided design" gives it, or removed where none is left; each issue entry read again,
   its reference removed or the entry closed where its subject was the goal. The commit message
   records the owner's ruling in R7, attributed.
3. **The primer's section and the brief rule**, `thread@fewer-review-rounds@primer-dispatch-section`
   and `thread@fewer-review-rounds@brief-carries-no-shape`: `primer@dispatching-work` rewritten in
   `path@agent-skills@content/PRIMER.md`; the dispatch sentence of point 3 of
   `skill@knowledge-architect-planning@working-a-slice` and every other installed sentence that
   divides the work between a session and its agents brought to it. Each sentence removed is
   weighed in the commit message against every occasion it serves, per
   `design@agent-skills@one-session-cost-weighed-before-removal`, and moved to the text whose act
   applies it where one does.
4. **The fixed dispatches**, `thread@fewer-review-rounds@fixed-dispatches-kept`:
   `design@agent-skills@work-divided-by-judgement` removed;
   `design@agent-skills@dispatch-fixed-only-on-a-step-property` re-argued without it;
   `design@agent-skills@retrospective-watches-the-division-of-work` removed with the two standing
   questions of `skill@knowledge-architect-retrospective` it argues, as its own text says; each head
   relying on `design@agent-skills@dispatch-fixed-only-on-a-step-property` read again.
5. **The changelog entry** of `knowledge-architect-agent-skills`, in its `Next release` section,
   after reading `design@knowledge-architect@changelog-entries`,
   `design@knowledge-architect@entry-owning-component` and
   `design@knowledge-architect@versioning-policy` whole; then `cargo klarch index`.
6. **The harvest**, per "Harvest" below.

Each step that edits the installed text ends with `cargo klarch install-agent-skills` and the
installed copies under .claude committed with it.

## Claims

- **C1. No text of the project cites the removed goal.** Test: `cargo klarch check`, which reports
  a dangling reference. Shown to fail: the check run after the goal's heading alone is deleted
  reports each of its citing texts.
- **C2. The primer's section states the sketch of "Decided design" and keeps whole piece, scratch
  directories and one independent verification.** Test: the installed primer read at the section.
  Shown to fail: the section at the slice's base holds the five bullets on dividing work.
- **C3. Every dispatch an installed text fixes at a step is still stated where it was.** Test: a
  search of the installed skills and agents for the dispatch of each reviewer axis, the record
  search's workflow, the code-split scout, the design-record auditor as a drafter, and the
  independent verification, at the slice's base and at its tip, returning the same sites. Shown to
  fail: a fixed dispatch removed with the primer's bullets is missing at the tip.
- **C4. The two standing questions of the retrospective on the division of work are gone.** Test:
  the installed retrospective skill read at its standing questions. Shown to fail: the text at the
  slice's base holds them.

## Audit subjects

- `path@agent-skills@content/PRIMER.md` at `primer@dispatching-work`, and the design subdocument
  `path@agent-skills@docs/design/dispatching.md`.
- The record-search heads of `path@agent-skills@docs/design/record-search.md` and the two heads of
  `register@query@design` that cite the goal.
- `skill@knowledge-architect-retrospective` at its standing questions, and
  `skill@knowledge-architect-retrospective-intake`, which cites `design@agent-skills@work-divided-by-judgement`.
- The seven issue entries that cite the goal, listed in the milestone document's "What is already
  decided".

## Fails alone on

- A session that, after the slice, carries a fixed dispatch itself: P4 of the milestone's
  premortem.
- A ruling of the owner lost or reversed across a compaction: P3.

## Premises that expire

None: slice 1 has landed before this slice starts, and this slice changes no rule it wrote.

## What is already decided

**The decisions this slice reverses or rewrites** are listed with their citing texts in the
milestone document's "What is already decided"; slice 2 repairs the rows marked "slice 2".

**The heads this slice's work touches without reversing them**, drawn from the heads
`cargo klarch show` lists as citing `goal@session-orchestrates-the-work`,
`design@agent-skills@dispatch-fixed-only-on-a-step-property` and
`design@agent-skills@work-divided-by-judgement`, each kept because step 2, 3 or 4 rewrites its
ground:

- `design@agent-skills@a-seed-and-its-citers-are-never-unrelated`,
  `design@agent-skills@design-audit-checks-fit`, `design@agent-skills@every-verdict-quotes-its-entry`,
  `design@agent-skills@one-record-searcher`, `design@agent-skills@search-runs-a-saved-workflow`,
  `design@agent-skills@session-acts-on-the-verdicts`, `design@agent-skills@verdict-report`,
  `design@agent-skills@verdict-states-a-conclusion`, `design@query@occasion-shaped-output` and
  `design@query@verdicts-split-by-action`: each cites the goal among its grounds.
- `design@agent-skills@admission-rules-home`, `design@agent-skills@code-split-scout`,
  `design@agent-skills@record-split-found-by-a-command`,
  `design@agent-skills@scoped-auditor-on-touched-heads` and
  `design@agent-skills@workflow-runs-the-worklist`: each relies on
  `design@agent-skills@dispatch-fixed-only-on-a-step-property`.
- `design@agent-skills@primer-limit` and `design@agent-skills@at-least-one-independent-verification`:
  each names the primer's division of the work.

## Decided design

### The goal removed: `thread@fewer-review-rounds@orchestration-goal`

- `goal@session-orchestrates-the-work` leaves on the owner's word in R7, with no goal in its place.
  Subagents stay available for a task and for parallel work; what leaves is the direction that the
  main session hands the work to agents, so a session carries most of its work itself.
- Each head that cites the goal is re-argued on the ground its searcher named, or removed where no
  ground is left: the record search runs in agents because its selection, 127,031 words in the
  discussion's own run, exceeds what a session reads in its context, and a reviewer reads from a
  point of view apart from the author's.
- Decision line: the goal removed; rival B, the goal kept with guidance on how an orchestrator
  briefs an agent; the owner ranked the reliability of a session carrying its own work above the
  context it keeps by dispatching, in R6 and R7, reporting that compaction now runs earlier with
  little loss of quality in most cases and that dispatching as practised caused unintended
  behaviour, which no goal ranks.

### The primer's section and the brief rule: `thread@fewer-review-rounds@primer-dispatch-section` and `thread@fewer-review-rounds@brief-carries-no-shape`

Illustration of the shape:

> A session carries its own work. It dispatches an agent where a step of an installed text fixes a
> dispatch, such as a review, and where it judges that a piece runs better apart: an investigation
> whose result it needs and not the reading behind it, or pieces that run in parallel. A brief gives
> the task and names the skills that govern it; a shape those skills govern is decided by the agent
> that holds them.

- Kept as they stand: an agent carries the whole of its piece; agents dispatched together each get
  a scratch directory; a conclusion that comes back gets one independent verification.
- Removed: the five bullets that divide the work by judgement between the session and its agents.
- Decision lines:
  - the session carries its work by default; rival, the division by judgement; falls with the goal.
  - a brief names the governing skills and decides no governed shape; rival, a brief that dictates
    an outcome's shape, as in pull request 114; defeated by the bundle that the wording dictated
    in a brief made there, which the session reported at the time.

### The fixed dispatches: `thread@fewer-review-rounds@fixed-dispatches-kept`

- Every dispatch an installed text fixes at a step stays: each reviewer axis, the record search,
  the code-split scout, the design-record auditor as a drafter, and the independent verification.
- `design@agent-skills@dispatch-fixed-only-on-a-step-property` stays: the primer's new sentence
  "where a step of an installed text fixes a dispatch" rests on it; its reliance on
  `design@agent-skills@work-divided-by-judgement` is re-argued on its own text, that without the
  test the fixed dispatches become a list a later writer extends by analogy.
- `design@agent-skills@work-divided-by-judgement` is removed; the owner's report it rested on, that
  sessions dispatched too little, is replaced by the owner's report in R6.
- `design@agent-skills@retrospective-watches-the-division-of-work` and its two standing questions
  leave with it.
- Decision line: the fixed dispatches kept; rival, every dispatch left to the session's judgement
  with the goal; defeated by the grounds the record gives each fixed dispatch apart from the goal:
  a point of view apart from the author's, and a reading larger than a session's context.

## Mapping tables

None: the slice moves no thing from one form to another.

## Losing alternatives

The rivals each decision line above names.

## Harvest

At the end of the slice, under `skill@knowledge-architect-decision-recording`.

- `thread@fewer-review-rounds@orchestration-goal`: the goal's removal is its record, in the commit
  of step 2; each head re-argued keeps its slug; cause P3 judged.
- `thread@fewer-review-rounds@primer-dispatch-section` and
  `thread@fewer-review-rounds@brief-carries-no-shape`: the heads of
  `path@agent-skills@docs/design/dispatching.md` rewritten to the new section, a new head where the
  brief rule passes an entry test, its slug checked with `cargo klarch id`.
- `thread@fewer-review-rounds@fixed-dispatches-kept`: `design@agent-skills@work-divided-by-judgement`
  and `design@agent-skills@retrospective-watches-the-division-of-work` reversed, each judged by the
  recording tests for a `rejected` entry; `design@agent-skills@dispatch-fixed-only-on-a-step-property`
  rewritten; cause P4 judged.
- The issues that cite the goal, read again in step 2: each closed, rewritten or left with its
  reference removed, with the reason in the commit.
