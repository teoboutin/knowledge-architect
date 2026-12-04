# One bounded path, chosen by the scope of the change, and an audit that acts on the findings an issue records

## Status and audience

This spec is the plan of the work that replaces the design skill's two short courses, bounded work
and the in-change path, by one **bounded path**, chosen by a test on the scope of the change rather
than by the number of decisions it makes or by when its work began; and that lets a project audit
act on a finding an issue entry records, unless the entry holds a reason to wait. The work edits
the installed text under `path@agent-skills@content/` and `path@agent-skills@fragments/`, and the
record of `agent-skills`. It writes no Rust code.

The spec is written for a session that did not witness the design discussion that produced it. It
leaves the repository in a commit of its own, after its harvest and the review before the merge.

- Where this spec and a design home disagree on a point that "What is already decided" does not
  list as reversed or rewritten, the design home wins, and the disagreement is a defect of this
  spec.
- Every name it uses is defined in it, under Names or New names, or exists in the tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits. No default awaits the owner at this commit.
- The work starts on the branch that adds this spec, named by its id. No step changes what the
  per-commit gate checks, so the spec need not merge before its work.
- It was assembled from one session's transcript. The discussion begins at the owner's message that
  opens "I'd like to change how bounded and in-change paths of the design skill are selected", and
  ends at the owner's word on the last checkpoint table, the message that opens "agreed on this
  design". Find the session by that opening message, not by its name. The committed copy is
  [the discussion's transcript](transcripts/1.txt). It holds 5 owner messages, called rounds 1 to 5
  below, each named by its opening words:
  - **round 1**: "I'd like to change how bounded and in-change paths";
  - **round 2**: "bounded-work-test: it is pretty much right";
  - **round 3**: "decision-met-in-planned-work agreed on this shape";
  - **round 4**: "for F1, tbh here I think the audit outcome instruction";
  - **round 5**: "agreed on this design".

  "The reply to round n" is every message of the session between round n and round n+1. The reply
  to round 3 holds the outcome of the first record search, the reply to round 4 that of the
  second, with the last checkpoint table and the premortem.
- The threads and the arguments are in [the deliberation](deliberation.md). The generated lines of
  the two record searches are in [the discussion's search file](search/discussion-1.txt).

## How the work is done

Per `skill@knowledge-architect-planning@working-a-slice`, the work of a spec.

## Names

- **the bounded path**: the one short path of the design skill that this work builds, defined by
  `thread@bounded-path-by-scope@one-bounded-path`. **The full path** is the existing path that
  hands off to `skill@knowledge-architect-planning`.
- **bounded work**: the work the bounded path takes.
- **the test**: the test that chooses between the two paths, defined by
  `thread@bounded-path-by-scope@bounded-work-test`.
- **the purpose head** of a Component: the head of the root's design home that argues the
  Component's existence, the home the primer's knowledge table gives "what a Component is for", per
  `primer@where-knowledge-goes`. In this repository, `register@knowledge-architect@design` holds
  one per crate.
- **the misread issue**: `issue@agent-skills@sessions-misread-which-course-a-design-discussion-takes`.
  Its instances 1 to 7 are the numbered items of its section "What".
- **the touched-head issue**:
  `issue@agent-skills@a-touched-head-owes-its-older-bundles-in-the-change-that-touches-it`. Its
  "shape 2" is the second shape its section "What" proposes: a touched head owes only what the
  change writes, moves or makes false.
- **the open-space issue**: the `question` issue of agent-skills that asked whether the third
  condition of bounded work, that no second defensible shape survives the nearest-rival test, left
  bounded work almost unreachable. The commit that adds this spec closes it.
- **the tripwire**: `tripwire@agent-skills@a-shortcut-decision-earns-a-head`.
- **W1 of the tmp-cleanup retrospective**: finding W1 of the received workflow file
  2026-11-25-knowledge-architect-tmp-cleanup-klarch-workflow, as the open-space issue recorded it: of
  three uses of bounded work, two were classed bounded on a false second condition.
- **F1, F2, F3**: the three findings of the first record search that changed a thread the owner had
  agreed to, as the reply to round 3 numbers them.
- **P1 to P6**: the causes of the premortem, under Premortem.
- **an older debt**: a defect of a head that a change touches and that the change neither wrote,
  moved nor made false.
- **a reason to wait**: defined by `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`.
- **the draft**: the session's scratch draft of this spec, which the two record searches read as their
  work; not kept, and never the source of this spec.
- **the installed copies**: the files `cargo klarch install-agent-skills` writes under .claude from
  the source under `path@agent-skills@content/` and `path@agent-skills@fragments/`.
- **the audit's saved workflows**: `path@agent-skills@content/workflows/design-record-audit.js`,
  `path@agent-skills@content/workflows/tripwire-audit.js` and
  `path@agent-skills@content/workflows/agentic-workflow-audit.js`.
- **the first search** and **the second search**: the record searches of the discussion, the first
  on every thread then open, the second on `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`
  alone.

## What the work is

What exists today at each site the work touches:

- **The design skill**, `path@agent-skills@content/skills/design/SKILL.md`:
  - `skill@knowledge-architect-design@decision-authority` defines two paths. The in-change path is
    open when the decision lands in the change under way, whose work began before the discussion
    opened, or in the record of a decision no work implements; its deliberation goes in a commit
    message. The full path is taken otherwise, and when the work needs a branch of its own, several
    pull requests, or nobody has started it. The paragraph after them says when the in-change path
    runs a premortem: when a later reversal would touch any of four things (stored data, a consumed
    interface, behaviour users adapted to, a decided thread that would reopen).
  - `skill@knowledge-architect-design@bounded-work` classes the work as bounded after the grounding
    when it reverses no recorded decision, every decision it makes fails the entry tests, and no
    second defensible shape survives the nearest-rival test; it then sends one message with the
    default, which it builds, and a reply that brings an argument, a new shape or a doubt returns
    the work to the loop, on the in-change path or the full path.
  - `skill@knowledge-architect-design@discussion-loop` names the in-change path or bounded work in
    step 1 (the draft of the commit message; "The in-change path and bounded work dispatch no
    scout"), step 7 (the acceptance criteria on the in-change path) and step 8 (no hand-off on the
    in-change path); `skill@knowledge-architect-design@threads-and-states` and
    `skill@knowledge-architect-design@incumbent-evaluation` name the in-change path as where a
    record goes; the skill's description names bounded work.
  - The installed copy is `skill@knowledge-architect-design`.
- **The primer**, `path@agent-skills@content/PRIMER.md`: the entry of `primer@installed-skills`
  for the design skill says "to ground it and find out whether it is bounded work"; the coined
  terms of `primer@coined-terms` define "bounded work" and "in-change path, full path".
- **The other installed texts that name the in-change path or bounded work**, found by
  `grep -rniE "in-change|bounded work|bounded path" crates/agent-skills/content crates/agent-skills/fragments`:
  - `path@agent-skills@content/skills/planning/SKILL.md`: its scope note, its section on acceptance
    criteria, and point 2 of its section on working a slice;
  - `path@agent-skills@content/skills/review/SKILL.md`: the design-conformance row of
    `skill@knowledge-architect-review@review-axes`;
  - `path@agent-skills@content/skills/retrospective/SKILL.md`, on what the design skill does given
    bounded work;
  - `path@agent-skills@content/skills/retrospective-intake/SKILL.md`, on a finding settled on the
    in-change path;
  - `path@agent-skills@content/skills/decision-recording/SKILL.md`: where the causes of a premortem
    are judged on the in-change path;
  - `path@agent-skills@content/agents/design-conformance-reviewer.md`: its description and its
    opening name an in-change deliberation and bounded work's proposal;
  - `path@agent-skills@content/agents/decision-record-reviewer.md`: the in-change commit message;
  - `path@agent-skills@content/agents/code-split-scout.md`: dispatched "at the grounding of a design
    discussion that expects its full path";
  - `path@agent-skills@fragments/head-entry-tests.md`, `path@agent-skills@fragments/head-shape.md`
    (twice, and its touched-head rule, the installed statement of
    `design@agent-skills@existing-heads-on-touch`) and `path@agent-skills@fragments/three-homes.md`;
  - `path@agent-skills@README.md`, its diagram and its prose.
- **A project audit and a finding an issue records**: the fragment
  `path@agent-skills@fragments/finding-outcomes.md`, delivered in
  `skill@knowledge-architect-project-audit@finding-outcomes` and in the three auditor agents, gives
  the outcome "nothing" to "a finding an issue entry already records". Point 4 of
  `skill@knowledge-architect-project-audit@audit-method` counts as a violation left only a finding
  "that no issue entry records". Each auditor agent,
  `path@agent-skills@content/agents/design-record-auditor.md`,
  `path@agent-skills@content/agents/tripwire-auditor.md` and
  `path@agent-skills@content/agents/workflow-auditor.md`, briefed to verify, marks known "a draft
  whose finding an issue entry records". The audit's saved workflows count the drafts marked known
  in a field `known` of each report.
- **The record of agent-skills**: the heads, the tripwire, the rejected entries and the issues
  "What is already decided" lists.

**Outside the work:**

- **When a spec merges apart from its work**, the merge rule of
  `skill@knowledge-architect-planning@plan-reviews`: out of scope per
  `thread@bounded-path-by-scope@spec-merge-timing`. The misread issue stays open, narrowed to it by
  the harvest; it is not narrowed in the commit that adds this spec.
- **The touched-head rule on the full path**, `design@agent-skills@pre-harvest-conformance`: kept.
  The touched-head issue is narrowed to it by the harvest.
- **The questions of `issue@agent-skills@the-review-does-not-ask-whether-items-are-cited-where-they-bear`**:
  left open, per the search outcomes below.
- **An illustration naming another project.** The discussion used a test-harness crate of another
  project, thaum, as an example. Installed text names none, per
  `principle@installed-text-works-with-what-an-installing-project-holds`: it says "a test-harness
  Component every suite depends on".

## What is already decided

The design rests on these decisions, and does not argue them again: `goal@agents-get-a-complete-workflow`,
`goal@design-is-recorded-with-its-arguments`, `goal@the-owner-decides`,
`design@agent-skills@a-head-is-owed-by-an-entry-test`,
`design@agent-skills@search-runs-once-the-shapes-settle`, `design@agent-skills@structure-the-flow`
(its argument; its text is touched, below), `design@agent-skills@derived-decision-proceeds-on-default`,
`design@agent-skills@design-home-is-built-intent`, `design@agent-skills@new-or-reshaped-head-needs-design`,
`design@agent-skills@record-searched-before-the-work`, `design@agent-skills@audit-repairs-the-whole-record`,
`design@agent-skills@split-issue-reenters-at-planning`, `design@agent-skills@splits-planned-before-work`,
`design@agent-skills@pre-harvest-conformance`, and `design@agent-skills@adopting-existing-docs`,
which stands: the first search graded it `conflicts`, since the test would class the move of an
adopting project's documents as a records fix; its own argument, that the move decides which
recorded decisions still hold, stands under the new test, so the bounded path names it as an
exclusion, per `thread@bounded-path-by-scope@one-bounded-path`.

### Reversed or rewritten

Each head below is rewritten at the harvest under
`skill@knowledge-architect-decision-recording@reversal-check`. The texts that cite it, by
`cargo klarch show`, and those that restate its wording, by the grep of "What the work is" and by
`grep -rniE "in-change|bounded work|bounded path"` over the design homes, are listed with the step
or the harvest row that updates each. A text that only cites the head and stays true is not listed.

| head | what changes | texts the reversal repairs, and who repairs each |
| --- | --- | --- |
| `design@agent-skills@in-change-path` | the in-change path leaves; its record-in-the-commit-message rule passes to the bounded path, chosen by the test | the design skill and the primer (step 2); the planning, retrospective-intake and decision-recording skills, the decision-record reviewer, the fragments `head-entry-tests.md`, `head-shape.md`, `three-homes.md` and the crate README (step 3); `design@agent-skills@design-hands-off-to-planning` and `design@agent-skills@plan-records-the-exchange`, which cite it (harvest row 1); the misread issue (harvest row 5) |
| `design@agent-skills@bounded-path-in-design` | the three conditions leave for the test; its argument that the class is known only after the grounding stays, with `rejected@agent-skills@separate-bounded-problem-skill` and `rejected@agent-skills@grounding-split-from-discussion` | the design skill and the primer (step 2); the retrospective skill and the crate README (step 3); `design@agent-skills@settled-means-recorded` and `design@agent-skills@record-searched-before-the-work`, which cite it (harvest row 1); the tripwire (harvest row 3); the two rejected entries (harvest row 2); `issue@agent-skills@an-issue-s-re-entry-point-is-read-by-no-review`, which says a re-entry point is read "before bounded work" (harvest row 5) |
| `design@agent-skills@settled-means-recorded` | a member a head's argument covers no longer ends on the bounded path by that alone: it can fail the contract half of the test; "the skill's section on bounded work" is renamed | the section `skill@knowledge-architect-design@bounded-work` (step 2); `rejected@agent-skills@trigger-judges-settled-design` and `rejected@agent-skills@design-load-unconditioned` cite it and stay true (none) |
| `design@agent-skills@design-hands-off-to-planning` | its sentence on the in-change path's draft names the bounded path | `skill@knowledge-architect-planning` scope note (step 3); `design@agent-skills@search-reads-the-draft` (harvest row 1) |
| `design@agent-skills@existing-heads-on-touch` | on the bounded path a touched head owes only what the change writes, moves or makes false, and each older debt opens an issue | the touched-head rule of `path@agent-skills@fragments/head-shape.md` (step 4); `design@agent-skills@pre-harvest-conformance`, whose rival sentence describes "a change no plan document plans" (harvest row 1); `design@agent-skills@attribution-replaces-quotation` (below); the touched-head issue (harvest row 5); `issue@agent-skills@the-review-cost-counts-are-not-compared-yet`, which cites it (none: see the search outcomes) |
| `design@agent-skills@attribution-replaces-quotation` | a quotation already in a head is converted on touch only on the full path, or where the bounded change writes that statement; the bounded path commits no transcript, so its commit message's attributions are the owner's only record | the planning skill's assembly bullet that cites it (step 3); `design@agent-skills@committed-transcript`, which cites it and stays true (none) |
| `design@agent-skills@acceptance-criteria-in-the-document` | the acceptance criteria of the bounded path are in its commit message, as the in-change path's were, now for requested work too | the planning skill's section on acceptance criteria (step 3) |
| `design@agent-skills@plan-records-the-exchange` | its sentence on the in-change path names the bounded path: its commit message carries the same record, every thread with its proposer, its arguments on each side and the owner's rulings attributed | the design skill's bounded path (step 2) |
| `design@agent-skills@tripwire-recording-authority` | the commit that records the decision on the bounded path replaces the in-change path as where causes are judged | the decision-recording skill (step 3); `design@agent-skills@criterion-ruled-at-reopening`, `design@agent-skills@session-removes-an-excluded-tripwire` and `design@agent-skills@decisions-reported-to-the-owner` cite it and stay true (none) |
| `design@agent-skills@code-split-scout` | "the in-change path and bounded work dispatch none" names the bounded path; the scout is also dispatched once the test sends work to the full path after the search | loop step 1 of the design skill (step 2); `path@agent-skills@content/agents/code-split-scout.md` (step 3); `design@agent-skills@seed-review`, which says the scout runs before the seed review at the grounding (harvest row 1) |
| `design@agent-skills@verdicts-reach-the-conformance-review` | "on the in-change path and for bounded work" names the bounded path; the reviewer also contests the test's quotations | the review skill's design-conformance row and the design-conformance reviewer (step 3); `design@agent-skills@conformance-axis-owed-at-a-searched-merge` and `design@agent-skills@search-record-kept-per-occasion` (harvest row 1) |
| `design@agent-skills@transcript-of-a-design-discussion-alone` | the bounded path, now taken by requested work with unbounded rounds, commits no transcript; its argument names why a bounded-path discussion's words need none | the planning skill's bullet on the committed transcript (step 3); `design@agent-skills@discussion-record-apart` and `design@agent-skills@committed-transcript` cite it and stay true (none) |
| `design@agent-skills@audit-outcomes` | a finding an issue records takes its outcome unless its entry holds a reason to wait | the fragment `finding-outcomes.md` and the project-audit skill (step 5); `design@agent-skills@workflow-axis-finding-standard`, `design@agent-skills@tripwire-audit-axis`, `design@agent-skills@root-cause-repair`, `design@agent-skills@installed-fix-goes-upstream` and `design@knowledge-architect@workflow-findings-stay-here` cite it, and are read at harvest row 1 for a restatement of "no action" |
| `design@agent-skills@audit-passes-repeat-while-the-count-falls` | a violation left excludes only a finding whose issue holds a reason to wait | point 4 of the project-audit method (step 5); `design@agent-skills@convergence-count-scope` (harvest row 1) |
| `design@agent-skills@verifier-in-the-run` | the verifier marks known a draft only where the issue entry, read whole, holds a reason to wait | the three auditor agents and the audit's saved workflows (step 5); `design@agent-skills@one-run-pass` (harvest row 1), and the tripwires that cite it (harvest row 3) |

The tripwire `tripwire@agent-skills@a-shortcut-decision-earns-a-head` fired: the bounded path
writes and reverses heads, so a bounded-path decision that passes an entry test is the intended
case. Its response is this reversal of `design@agent-skills@bounded-path-in-design`, so it leaves
with it, at harvest row 3, with the doubt of `rejected@agent-skills@separate-bounded-problem-skill`
that names it.

### Heads the work or its harvest touches without reversing them

Drawn from two searches: the heads `cargo klarch show` lists as citing each decision above, and
those `grep -rniE "in-change|bounded work|bounded path"` returns in the design homes of every
Component, keeping each whose text a step or the harvest will change; and, for the audit,
`grep -rniE "already records|issue entry records|marks? known|no action"` over the same homes. No
head outside agent-skills names the old courses or the old audit outcome: the two hits outside it,
both in `design@knowledge-architect@received-caught-slips-tallied`, say "already records" of an
issue that holds the rows of a tally, another subject. The session dispatches
`agent@knowledge-architect-design-record-auditor` on this list after this spec's commit; a head its
verified drafts find non-conformant takes step 1.

- `design@agent-skills@structure-the-flow`: "bounded work already gets a single proposal. A path
  chosen by the cost of reversal, or by where the work lands" turns false.
- `design@agent-skills@derived-decision-proceeds-on-default`: its title and body name bounded work
  and "the bounded path's one message".
- `design@agent-skills@unruled-default-recorded-at-the-harvest`: "an in-change decision's default".
- `design@agent-skills@completeness-check-is-a-step-claim`: "on the in-change path, the change
  applies the test".
- `design@agent-skills@thread-slug-is-entry-id`: "message on the in-change path".
- `design@agent-skills@a-seed-and-its-citers-are-never-unrelated`,
  `design@agent-skills@search-record-kept-per-occasion`, `design@agent-skills@search-reads-the-draft`
  and `design@agent-skills@record-searched-before-the-work`: each names "the in-change path and
  bounded work".
- `design@agent-skills@conformance-axis-owed-at-a-searched-merge`: names a branch "on the in-change
  path or for bounded work".
- `design@agent-skills@pre-harvest-conformance`: its rival sentence on "a change no plan document
  plans".
- `design@agent-skills@seed-review`: the scout's timing at the grounding.
- `design@agent-skills@convergence-count-scope` and `design@agent-skills@one-run-pass`: read for the
  count of violations left and the verifier's mark.
- The rejected entries `rejected@agent-skills@separate-bounded-problem-skill` and
  `rejected@agent-skills@grounding-split-from-discussion`, rewritten at harvest row 2.

### The verdicts whose outcome changed something

Of the two searches, these verdicts changed the design, a thread or the work. Every other verdict is
in [the discussion's search file](search/discussion-1.txt).

- The act verdicts `conflicts`, `check-reversal` on the heads of the table above: each is a reversal
  or a rewrite this work owes.
- `design@agent-skills@audit-outcomes`, first search, a searcher's item met outside its task: a
  project audit takes no action on a finding an issue records, so older debts opened as issues would
  be skipped. It produced F1, which the owner contested in round 4, and opened
  `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`.
- `design@agent-skills@transcript-of-a-design-discussion-alone`, `conflicts`: F2, the bounded path
  commits no transcript, accepted by the owner in round 4.
- `issue@agent-skills@texts-send-the-owner-more-than-the-closed-list`, `worsens`: F3, the per-case
  choice of the owner left `thread@bounded-path-by-scope@decision-met-in-planned-work`.
- `design@agent-skills@record-searched-before-the-work`, a searcher's item met outside its task: a
  decision met mid-work on the bounded path gets a record search of its own.
- `design@agent-skills@design-home-is-built-intent`, read for the full-path trigger the draft had
  dropped: work needing more than one branch takes the full path.
- `design@agent-skills@adopting-existing-docs`, `conflicts`: it stands, as an exclusion of the
  bounded path.
- `design@agent-skills@code-split-scout`, `conflicts`: the scout is dispatched once the test sends
  work to the full path after the search.
- `the-open-space-test-may-admit-every-problem`, the open-space issue, `closes`, `close-with-the-work`:
  the commit that adds this spec closes it, since the third condition it asks about leaves with this
  work, and repairs its two citations, in the misread issue and in
  `rejected@agent-skills@grounding-split-from-discussion`.
- `issue@agent-skills@the-review-cost-counts-are-not-compared-yet`, `trigger-met`: no comparison is
  owed, since the decisions argue from scope, not from counts of review rounds: an older debt is
  outside the change's scope however many rounds it would cost, and the plan review is dropped
  because the effect is contained. The commit of step 4 records why.
- `issue@agent-skills@the-review-does-not-ask-whether-items-are-cited-where-they-bear`,
  `trigger-met`: left open, since its questions do not bear on the class check this work adds, per
  `issue@agent-skills@a-deferred-trigger-brings-unrelated-work-into-a-design-at-a-bad-moment`.
- `tripwire@agent-skills@a-shortcut-decision-earns-a-head`, `fires`: it leaves with the reversal,
  above.
- `issue@agent-skills@sessions-misread-which-course-a-design-discussion-takes` and the touched-head
  issue, `touches`: narrowed by the harvest, to the spec-merge rule and to the full path.
- Second search, a searcher's item met outside its task: the reasons to wait lacked a `design` issue
  whose re-entry point is a later discussion; it is in the decided design.
- Second search, a searcher's item met outside its task: the audit's saved workflows count drafts
  marked known, so step 5 reaches them.
- First search, a searcher's item met outside its task: a bounded change of code that an open split
  issue names. The record answers it, as the decided design of older debts says.

## Criteria

### One test chooses the path, judged at the moment the session chooses `##one-test-chooses-the-path`

Binding. Source: `goal@agents-get-a-complete-workflow`, since a session that cannot tell which
procedure applies follows the wrong one, and the misread issue. Satisfied by
`thread@bounded-path-by-scope@bounded-work-test` and `thread@bounded-path-by-scope@one-bounded-path`.

### The class can be contested from the record `##class-contestable-from-the-record`

Binding. Source: `primer@working-prose`: a qualitative claim offered as an argument is replaced by
its checkable form. Satisfied by `thread@bounded-path-by-scope@bounded-work-test`: the quotations
and the migration instructions in the one message and the commit message, which the
design-conformance reviewer contests.

### The owner's examples come out bounded, and a change every dependent must adapt to does not `##examples-sort-as-the-owner-expects`

Weighed. Source: the examples the owner gave in round 1, and the test-harness case of round 1.
Satisfied by `thread@bounded-path-by-scope@bounded-work-test`.

### Unplanned work still gets its decisions recorded and reviewed `##unplanned-decisions-recorded`

Binding. Source: `goal@design-is-recorded-with-its-arguments`. Satisfied by
`thread@bounded-path-by-scope@one-bounded-path`: the full record in the commit message, the heads
written at landing, the review before the merge.

## New names, in one place

No code name. The new terms of the installed text, each with the file and the section that define it:

- **the bounded path**: `path@agent-skills@content/skills/design/SKILL.md`, section
  `skill@knowledge-architect-design@bounded-work`; coined in `path@agent-skills@content/PRIMER.md`,
  section `primer@coined-terms`;
- **the purpose head**, **adapt** and **mechanical migration**:
  `path@agent-skills@content/skills/design/SKILL.md`, section
  `skill@knowledge-architect-design@bounded-work`;
- **a reason to wait**: `path@agent-skills@fragments/finding-outcomes.md`;
- **the full path**: existing, `path@agent-skills@content/skills/design/SKILL.md`, section
  `skill@knowledge-architect-design@decision-authority`.

The term "in-change path" leaves the primer's coined terms and every installed text.

## Decided design

### The test (#bounded-work-test)

After the grounding and its record search, the work is bounded when all of these hold:

1. **Function.** For each Component the work writes into, every statement of its purpose head stays
   true, and the change needs no new statement there. Where the Component has no purpose head, as in
   a project that recorded none, the session states the Component's function from its README and its
   code, as its own reading, in the one message, for the owner to contest (P2).
2. **Contract.** No other Component and no consumer has to adapt, and none gains a new kind of thing
   to rely on.
   - A dependent **adapts** when it must change what it does: its behaviour, or a choice of its own.
   - A **mechanical migration**, in which every edit a dependent must make follows from the change
     alone and leaves it no choice, keeps the work bounded, even where it breaks the build: a
     function moved or renamed; a signature reordered with the same meaning; an enum variant that a
     wildcard arm absorbs or that falls into an existing path. An enum variant the dependent must
     decide how to handle, a new event kind its exhaustive `match` has to act on, is a new kind:
     the dependent adapts.
   - A new member of a kind the Component's README or design home already lists is no new kind: an
     option of an existing command, a supported platform, a displayed field.
3. **One branch.** The work fits one branch and one pull request. Work that needs more than one
   takes the full path, since decided design not yet built needs a home across branches, and that
   home is a plan document, per `design@agent-skills@design-home-is-built-intent`.

**The flag.** Each change a user or a dependent can observe makes the session quote the sentence of
the purpose head, the README or the design home that admits it; each break a dependent meets is
stated as a migration instruction, such as "rename X to Y". An instruction that cannot be written
without "decide how to" shows the work is not bounded. The one message and the commit message carry
the quotations and the instructions, which the owner and the design-conformance reviewer contest.

**Exclusion.** The move of an adopting project's existing documents is planned work, per
`design@agent-skills@adopting-existing-docs`, whatever the test says.

**Neither the number of decisions nor whether one earns a head decides the class.** The bounded path
writes and reverses heads, recorded at its landing.

Illustrations, generic, for the installed text: a bug fix toward the stated contract is bounded; the
fix of a design defect, where the contract is what is wrong, is not; a dependency update, a
documentation or record fix, a test, a port to another platform, a small option on an existing
command and a visual adjustment of an interface are bounded; a new command, a new file format, and a
change to a test-harness Component every suite depends on that every suite must adapt to, are not.

Argument: the owner's criterion of round 1, that the overall function of a Component in the project
decides, with a change of surface-level behaviour as a flag, anchored in the record by the purpose
head (`argument@bounded-path-by-scope@arg-3`, `argument@bounded-path-by-scope@arg-7`). Nearest
rival: the current three conditions, defeated by W1 of the tmp-cleanup retrospective, two of three
counted uses classed on a false second condition, and by the owner's argument that the number of
decisions does not measure the scope of a change (`argument@bounded-path-by-scope@arg-1`,
`argument@bounded-path-by-scope@arg-6`).

### One bounded path (#one-bounded-path)

- The bounded path replaces bounded work and the in-change path. The test chooses it, not whether
  the work began before the discussion opened.
- **The loop runs as long as it needs**, threads and rounds unbounded. Where after the search no
  thread has a surviving rival, the session sends one message with the default, which it builds,
  per `design@agent-skills@derived-decision-proceeds-on-default`. A reply that brings an argument
  keeps the work on the bounded path, unless the argument shows the test fails.
- **The record is in the commit message**: every thread with its proposer, its final state and its
  ground, the arguments on each side, the owner's rulings attributed, the rivals that lost with
  their reasons, every premortem cause with its outcome, its acceptance criteria, the test's
  quotations and migration instructions, and the lines of `generated-lines.md` of the grounding's
  search. It goes in the message of the commit that writes the decision's design entry, or, for a
  decision that earns none, of the commit that implements it, or, where neither exists, where
  `skill@knowledge-architect-review@what-review-leaves` puts a record carried by a message.
- **No plan document, no code-split scout, no plan reviews, and no committed transcript.** The
  decisions are recorded at the landing under `skill@knowledge-architect-decision-recording`, and
  the review before the merge reviews them, its design-conformance axis included.
- **The premortem runs** when a later reversal of the decision would touch any of the four (stored
  data, a consumed interface, behaviour users adapted to, a decided thread that would reopen), as
  the in-change path's did; the four never decide the path.
- **The code-split scout** is dispatched at the grounding of a discussion that expects its full
  path, as today, and, where the test sends work to the full path after the search, at that moment;
  each signal it reports opens a thread with a search of its own.
- **A decision no work implements** takes the bounded path whatever the test says, since a plan
  document carries work.

Argument: the owner's proposal of round 1 (`argument@bounded-path-by-scope@arg-2`), with the
consequences of `argument@bounded-path-by-scope@arg-10` and the completions of
`argument@bounded-path-by-scope@arg-21`. The cost of no transcript is weighed in
`argument@bounded-path-by-scope@arg-19`: the test keeps the effect inside one Component's function,
so a lost verbatim word costs little; the owner accepted it in round 4. Nearest rival: the current
two courses, chosen by the head count and by timing, defeated by instances 1, 3 and 7 of the misread
issue and by W1 of the tmp-cleanup retrospective.

### Where a decision met during work lands (#decision-met-in-planned-work)

- **Inside work a plan document plans**: it lands in that work, as
  `skill@knowledge-architect-planning@working-a-slice` says; the test is not applied, since the
  plan's review covered that work's scope.
- **Inside bounded work, a decision the work needs that fails the test**: the classification was
  wrong. The session stops and reports it at the top of the turn as a material finding against the
  classification. The work moves to the full path on the same branch: the decision gets a record
  search of its own, per `design@agent-skills@record-searched-before-the-work`; a spec is written
  for the whole work, the decision included, and goes through the plan reviews before the rest is
  built; the code already written stays on the branch. No per-case choice of the owner keeps the
  work on the bounded path.
- **A decision the work does not need** goes where `primer@met-outside-the-task` sends it.
- **A decision no work implements** takes the bounded path, as above.

Argument: the owner's argument of round 2, that a decision the current work needs cannot land on a
separate branch (`argument@bounded-path-by-scope@arg-15`), and
`argument@bounded-path-by-scope@arg-17`; the per-case choice left on
`argument@bounded-path-by-scope@arg-20`.

### Older debts on the bounded path (#bounded-path-leaves-older-debts)

- On the bounded path, a head the change touches owes only the statements the change writes, moves
  or makes false. Each older debt of the head is opened, in the same change, as an issue entry
  naming the head and the defect, whose re-entry point is the next pass of the design-record axis
  of `skill@knowledge-architect-project-audit`; the audit acts on it, per
  `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`.
- On the full path, `design@agent-skills@pre-harvest-conformance` stands unchanged.
- A split signal over code the bounded work only touches opens a `design` issue, as
  `design@agent-skills@split-issue-reenters-at-planning` shapes it, since no audit reads code. A
  split issue the search grades `trigger-met`, because the bounded work changes its code, is weighed
  in the bounded path's discussion: a split the work needs lands as commits of the move alone
  before the work, on the same branch, per `design@agent-skills@splits-planned-before-work`, and one
  it does not need leaves the issue open.
- A change that gives a Component a second reason to change fails the test already.

Argument: the owner's argument of round 1, that a bounded path made to split touched code or
documentation records loses its bounded scope at review time (`argument@bounded-path-by-scope@arg-4`),
shape 2 of the touched-head issue (`argument@bounded-path-by-scope@arg-12`), and the owner's
argument of round 4 against leaving the debts to the audit with no issue
(`argument@bounded-path-by-scope@arg-23`).

### A project audit acts on a finding an issue records, unless the issue holds a reason to wait (#audit-acts-on-recorded-findings)

A finding an issue entry records takes no action only when the entry holds a **reason to wait**:

- the entry records the owner's deferral;
- its trigger or its re-entry point names an occasion other than a pass of this axis, and that
  occasion has not occurred;
- this same audit opened it for a finding it did not repair.

Otherwise the finding takes the outcome its axis gives it, and its repair closes the issue. A
finding on the kept list still takes no action. Conditions:

- the verifier marks known a draft only where it has read the issue entry whole and found a reason
  to wait in it, since the issues listing shows none, per `design@agent-skills@verifier-in-the-run`;
- a finding of the re-check is no violation left only where its issue holds a reason to wait, per
  `design@agent-skills@audit-passes-repeat-while-the-count-falls`;
- the audit's saved workflows count as known the drafts so marked, and no other;
- an older-debt issue of the bounded path names the next pass of the design-record axis as its
  re-entry point, so the audit acts on it.

Argument: the owner's argument of round 4 (`argument@bounded-path-by-scope@arg-23`) and
`argument@bounded-path-by-scope@arg-25`. Nearest rival: the current outcome, "nothing" for every
recorded finding, which leaves each older debt until someone works its issue.

### Names (#path-names)

"The bounded path" and "the full path". "In-change path" leaves the primer's coined terms and every
installed text; "bounded work" names the work the bounded path takes.

### The merge of a spec apart from its work (#spec-merge-timing)

Out of scope. The misread issue is narrowed to it at the harvest.

## Mapping tables

The course a discussion takes today, and the course it takes after the work:

| today | after the work |
| --- | --- |
| bounded work (three conditions hold) | the bounded path, where the test holds; the full path otherwise |
| the in-change path, work begun before the discussion | the bounded path, where the test holds; the full path otherwise, on the same branch |
| the in-change path, a decision no work implements | the bounded path |
| the full path, one branch, test holds, work not started | the bounded path |
| the full path, more than one branch | the full path |
| the full path, the move of an adopting project's documents | the full path |
| a decision met in planned work | that work, as today |
| a decision met in bounded work that fails the test | the full path, on the same branch, with its own search and a spec for the whole work |

## Losing alternatives

- **The current bounded test, three conditions** (lost to `thread@bounded-path-by-scope@bounded-work-test`):
  two of three counted uses were classed on a false second condition, per W1 of the tmp-cleanup
  retrospective; the number of decisions does not measure the scope of a change.
- **The owner's criterion with no record anchor, judged by the session alone** (lost to
  `thread@bounded-path-by-scope@bounded-work-test`): it fails the criterion
  `criterion@bounded-path-by-scope@class-contestable-from-the-record`.
- **Consumer-facing behaviour as the criterion** (lost to
  `thread@bounded-path-by-scope@bounded-work-test`): the owner's own objection of round 1, that a
  maintenance Component can bear on the whole project's design while facing no consumer.
- **The purpose head alone** (lost to `thread@bounded-path-by-scope@bounded-work-test`): a whole new
  command of a query Component leaves its purpose head true; the contract half catches it.
- **"Adapt" read as any change of the public API** (lost to
  `thread@bounded-path-by-scope@bounded-work-test`): it classes a rename or a move as not bounded,
  though its migration needs no decision, per the owner's argument of round 2.
- **The in-change path's timing trigger** (lost to `thread@bounded-path-by-scope@one-bounded-path`):
  misread in instances 1, 3 and 7 of the misread issue; timing does not measure the scope of a change.
- **A decision met mid-change that fails the test moved to a branch of its own** (withdrawn in the
  reply to round 2, lost to `thread@bounded-path-by-scope@decision-met-in-planned-work`): a decision
  the work needs cannot land apart from it, per the owner's argument of round 2.
- **The owner's per-case choice to stay on the bounded path** (withdrawn at F3, lost to
  `thread@bounded-path-by-scope@decision-met-in-planned-work`): the rival fails the work's own test,
  so it is no fork, per `goal@the-owner-decides`.
- **Older debts left to the next audit with no issue** (F1, lost to
  `thread@bounded-path-by-scope@bounded-path-leaves-older-debts` and
  `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`): the owner's argument of round 4,
  that the audit should act on such a finding, made the issue the better carrier: it is listed by
  `cargo klarch issues`, and the audit acts on it.
- **The reasons to wait without a re-entry point** (superseded within
  `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`): an audit would repair a `design`
  issue whose re-entry point is a later discussion, pre-empting it.

## Readings

None: the work reads no external specification.

## Premortem

Run at the last checkpoint, in the reply to round 4, on the assumption that the work shipped and
failed:

| # | cause | thread it stresses | outcome |
| --- | --- | --- | --- |
| P1 | sessions stretch "a member of a listed kind" until a new capability passes as bounded, and the review before the merge accepts the quotation | `thread@bounded-path-by-scope@bounded-work-test` | named, for the harvest to judge as a tripwire: silent once the review passes, and a later review or audit would find it in the history |
| P2 | an adopting project has no purpose head, so the function half of the test has nothing to read | `thread@bounded-path-by-scope@bounded-work-test` | converted into a clause of the design: the session states the Component's function from its README and code as its own reading, in the one message, for the owner to contest |
| P3 | older-debt issues pile up, since audits run only on the owner's word | `thread@bounded-path-by-scope@bounded-path-leaves-older-debts` | named, for the harvest to judge as a tripwire; `cargo klarch issues` shows them to the owner, so a wrong drop costs little |
| P4 | an audit repairs an issue that was deliberately waiting | `thread@bounded-path-by-scope@audit-acts-on-recorded-findings` | converted into a clause of the design: the reasons to wait |
| P5 | a late misclassification leaves a spec written after part of its work, which its review can hardly change | `thread@bounded-path-by-scope@decision-met-in-planned-work` | named, for the harvest to judge as a tripwire; an accepted cost, since the rest of the work is still reviewed |
| P6 | a long bounded-path discussion loses the owner's verbatim words | `thread@bounded-path-by-scope@one-bounded-path` | accepted at F2 in round 4; no outcome owed |

## Acceptance criteria

None. Each decision here would show itself wrong only in later sessions' use of the installed text,
which is a tripwire's ground (P1, P3, P5), not a check the built text can apply; each check the built
text can apply is a claim of the step that builds it, per
`skill@knowledge-architect-planning@acceptance-criteria`.

## Implementation sequence

Every step that edits the installed text follows `path@agent-skills@CLAUDE.md`, section "Editing an
installed skill or agent", read whole: the source under `path@agent-skills@content/` and
`path@agent-skills@fragments/` is edited by hand under `skill@knowledge-architect-agent-configuration`,
read whole, and each edit is argued from the side of a target project other than knowledge-architect
that installs the text, with none of this repository's record, its `%%` comments included, per
`principle@installed-text-works-with-what-an-installing-project-holds`. A `%%` comment that cites a
reversed head is updated with the text it explains. Each step ends with
`cargo klarch install-agent-skills`, then `cargo klarch check`, and commits the source and the
installed copies together. A claim on agent-facing text is checked by a reading of the installed
copies, or by a grep over them that matches across a line break: a phrase search is a lead, and a
site written in other words escapes it.

### Step 1: conform the touched heads the auditor finds non-conformant

- **Builds**: the conforming edits of each head of "Heads the work or its harvest touches without
  reversing them" that a verified draft of the design-record auditor finds non-conformant, per
  `skill@knowledge-architect-planning@cutting-steps-and-slices`. An edit that must write what the
  head's argument does not hold goes to `skill@knowledge-architect-design` first.
- **Claims**: each listed head conforms, checked by the auditor briefed to check on each head the
  step splits, merges, renames or retitles, and by `cargo klarch check`.
- **Fails alone on**: a conforming edit that changes a decision.

Empty where no draft finds a head non-conformant; the session amends this step from the auditor's
drafts.

### Step 2: the bounded path in the design skill and the primer

- **Builds**: in `path@agent-skills@content/skills/design/SKILL.md`, the sections
  `skill@knowledge-architect-design@decision-authority` and `skill@knowledge-architect-design@bounded-work`
  rewritten to the decided design of the test, the bounded path, the decision met during work and
  the names; loop steps 1, 7 and 8, `skill@knowledge-architect-design@threads-and-states`,
  `skill@knowledge-architect-design@incumbent-evaluation` and the description re-pointed from the
  in-change path and bounded work to the bounded path. In `path@agent-skills@content/PRIMER.md`, the
  design skill's entry of `primer@installed-skills` and the coined terms. The sections keep
  their slugs, so `skill@knowledge-architect-design@bounded-work` and
  `skill@knowledge-architect-design@decision-authority` still resolve.
- **Claims**:
  - no installed copy of the design skill or of the primer holds "in-change", checked by
    `grep -rni "in-change" .claude/skills/knowledge-architect-design .claude/knowledge-architect`
    returning nothing;
  - the section on the bounded path states the three parts of the test, the flag, the exclusion of
    the move of an adopting project's documents, the illustrations with no other project named, and
    the P2 clause, checked by a reading of the installed copy against "Decided design";
  - the bounded path's record in the commit message names every item "One bounded path" lists,
    checked by the same reading.
- **Fails alone on**: a session reading the design skill that cannot tell which path a change takes.

### Step 3: the other installed texts that name the old courses

- **Builds**: the sites of "What the work is" other than the design skill, the primer, the touched-head
  rule and the audit: the planning, review, retrospective, retrospective-intake and
  decision-recording skills, the design-conformance reviewer, whose duty grows to contest the test's
  quotations and migration instructions, the decision-record reviewer, the code-split scout's
  description, the fragments `head-entry-tests.md` and `three-homes.md`, the in-change mentions of
  `head-shape.md`, and `path@agent-skills@README.md`.
- **Claims**:
  - `grep -rniE "in-change" .claude/skills .claude/agents .claude/knowledge-architect .claude/workflows`
    returns nothing, and each line `grep -rniE "bounded work|bounded path"` returns over the same
    directories names the bounded path or the work it takes, checked by reading each hit;
  - the design-conformance reviewer's installed copy names the test's quotations and migration
    instructions among what it contests, checked by a reading;
  - `path@agent-skills@README.md` names no other project, checked by
    `grep -ni thaum crates/agent-skills/README.md` returning nothing.
- **Fails alone on**: a reviewer or a skill that still sends work to the in-change path.

### Step 4: older debts on the bounded path

- **Builds**: the touched-head rule of `path@agent-skills@fragments/head-shape.md` scoped to the
  bounded path as "Older debts on the bounded path" says, and the issue each older debt opens, with
  its re-entry point; the split rule of loop step 1 for code the bounded work only touches.
- **Claims**: the installed copies that deliver the fragment state that a touched head on the bounded
  path owes only what the change writes, moves or makes false, and that each older debt opens an
  issue whose re-entry point is the next pass of the design-record axis; the full path's rule is
  unchanged. Checked by a reading of each host's installed copy, the hosts found by
  `grep -rln "fragment:head-shape.md" crates/agent-skills/content`.
- **Fails alone on**: a bounded change that conforms an older debt, or leaves one with no issue.

The commit records why `issue@agent-skills@the-review-cost-counts-are-not-compared-yet` owes no
comparison here, as "The verdicts whose outcome changed something" says.

### Step 5: an audit acts on a finding an issue records

- **Builds**: `path@agent-skills@fragments/finding-outcomes.md`, its row "nothing" and the reasons to
  wait; point 4 of `skill@knowledge-architect-project-audit@audit-method` and the paragraph on a
  finding marked known in `skill@knowledge-architect-project-audit@agentic-workflow-axis`; the
  verifier's mark in the three auditor agents; the counts of the audit's saved workflows and the
  prompts that brief their verifiers.
- **Claims**:
  - every installed copy that delivers the outcome table names the reasons to wait, checked by
    `grep -rln "reason to wait" .claude/skills .claude/agents` returning the project-audit skill and the three auditor
    agents;
  - each auditor's verify brief marks known only a draft whose issue entry, read whole, holds a
    reason to wait, checked by a reading of each agent and each saved workflow's verify prompt;
  - each saved workflow still parses, checked by `node --check` on each of the three files.
- **Fails alone on**: an audit that repairs an issue deliberately waiting, or skips an older debt.

### Step 6: the changelog entry

- **Builds**: entries in the `Next release` section of `path@agent-skills@CHANGELOG.md`, per
  `design@knowledge-architect@changelog-entries`, `design@knowledge-architect@entry-owning-component`
  and `design@knowledge-architect@versioning-policy`, read whole: the installed skills are the crate
  agent-skills' surface, so the entries go there alone. One **Workflow, patch** entry for the
  bounded path, its test and the paths' names, and one for an audit acting on recorded findings: a
  person watching agent sessions observes a requested change built with no plan document, an older
  debt opened as an issue, and an audit repairing a recorded finding. A **Migration** entry is owed
  only where a step renames a section slug of an installed skill, which a project's own text may
  cite; this spec keeps them. Then `cargo klarch index`, which writes the root CHANGELOG.md.
- **Claims**: `cargo klarch check` passes on the changelog's shape; the entries describe the net
  effect, checked by a reading against "Decided design".
- **Fails alone on**: a check finding on the changelog.

### Step 7: the harvest

- **Builds**: every row of "Harvest".
- **Claims**: each row is done, checked by `cargo klarch show` on each new or rewritten entry and by
  the review before the merge.
- **Fails alone on**: a harvest row left undone.

## Order rationale

- Step 1 before step 2: a head is conformed before the change that touches it.
- Step 2 before step 3: the other texts point at the bounded path the design skill defines.
- Step 3 before step 4: step 4 edits a fragment whose other mentions step 3 re-points.
- Step 4 before step 5: the older-debt issue's re-entry point is what step 5's audit acts on.
- Step 5 before step 6: the changelog describes the net effect of steps 2 to 5.
- Step 6 before step 7: the harvest consumes the built text.

## Defaults awaiting the owner

None.

## Harvest

| row | what it harvests | threads | home |
| --- | --- | --- | --- |
| 1 | the heads of the table "Reversed or rewritten", rewritten in place under the reversal check, and the heads listed as touched, edited where their text names the old courses or the old audit outcome; whether `design@agent-skills@in-change-path` and `design@agent-skills@bounded-path-in-design` merge into one head, and under which slug, is settled by the test of one decision per head of `skill@knowledge-architect-decision-recording@head-shape`, a renamed slug named beside its new reference | `thread@bounded-path-by-scope@bounded-work-test`, `thread@bounded-path-by-scope@one-bounded-path`, `thread@bounded-path-by-scope@decision-met-in-planned-work`, `thread@bounded-path-by-scope@bounded-path-leaves-older-debts`, `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`, `thread@bounded-path-by-scope@path-names` | `register@agent-skills@design` |
| 2 | each losing alternative, judged by `skill@knowledge-architect-decision-recording@losing-alternatives`; `rejected@agent-skills@separate-bounded-problem-skill`, whose doubt names the tripwire, and `rejected@agent-skills@grounding-split-from-discussion`, whose doubt this spec's commit re-points, rewritten or removed by the same tests | the threads of row 1 | `register@agent-skills@rejected` |
| 3 | the removal of `tripwire@agent-skills@a-shortcut-decision-earns-a-head`, fired, its response being this reversal; P1, P3 and P5 judged as tripwires by `skill@knowledge-architect-decision-recording@ruled-tripwires` | `thread@bounded-path-by-scope@bounded-work-test`, `thread@bounded-path-by-scope@bounded-path-leaves-older-debts`, `thread@bounded-path-by-scope@decision-met-in-planned-work` | `register@agent-skills@tripwire` |
| 4 | the commit messages of steps 4 and 7 report the outcome of the two triggered issues: no comparison for the review-cost counts, and `issue@agent-skills@the-review-does-not-ask-whether-items-are-cited-where-they-bear` left open | `thread@bounded-path-by-scope@bounded-path-leaves-older-debts` | the commit messages |
| 5 | the misread issue narrowed to the spec-merge rule; the touched-head issue narrowed to the full path; the issues that state the old courses as current, `issue@agent-skills@an-issue-s-re-entry-point-is-read-by-no-review`, `issue@agent-skills@a-deferred-trigger-brings-unrelated-work-into-a-design-at-a-bad-moment` and `issue@knowledge-architect@heads-stand-on-heads-they-do-not-cite`, reworded where they do; an issue that names a past in-change discussion keeps it | `thread@bounded-path-by-scope@spec-merge-timing`, `thread@bounded-path-by-scope@bounded-path-leaves-older-debts` | `register@agent-skills@issue`, `register@knowledge-architect@issue` |
| 6 | the citations of this spec, in the misread issue and in `rejected@agent-skills@grounding-split-from-discussion`, rewritten so none dangles once the spec leaves | none | those entries |

## Later consequences

- The merge of a spec apart from its work stays the misread issue's, narrowed: a later design
  discussion takes it.
- `issue@agent-skills@the-review-does-not-ask-whether-items-are-cited-where-they-bear` stays open
  for the next discussion on the review axes.
- The next pass of the design-record axis acts on the older-debt issues the bounded path opens.
- P1, P3 and P5, where the harvest keeps them, are read by the tripwire axis and the retrospectives.
