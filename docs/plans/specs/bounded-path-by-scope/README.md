# One bounded path, chosen by the scope of the change, and an audit that acts on the findings an issue records

## Status and audience

This spec is the plan of the work that replaces the design skill's two short courses, bounded work
and the in-change path, by one **bounded path**, chosen by a test on the scope of the change rather
than by the number of decisions it makes or by when its work began; and that lets a project audit
act on a finding an issue entry records, unless the entry holds a reason to wait; and that records
the expectations the workflow is designed under as principles, delivered by one fragment, with the
agent-configuration skill loaded when a design decides what agent-facing text will instruct. The
work edits the root's principles home and the installed text under `path@agent-skills@content/` and `path@agent-skills@fragments/`, and the
record of `agent-skills`. Its only Rust change is a row of `FRAGMENT_HOSTS` in
`path@agent-skills@src/lib.rs`, a test table.

The spec is written for a session that did not witness the design discussion that produced it. It
leaves the repository in a commit of its own, after its harvest and the review before the merge.

- Where this spec and a design home disagree on a point that "What is already decided" does not
  list as reversed or rewritten, the design home wins, and the disagreement is a defect of this
  spec.
- Every name it uses is defined in it, under Names or New names, or exists in the tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits. D1, D2 and D3 are ruled, under "Defaults awaiting the owner"; none awaits the owner.
- The work starts on the branch that adds this spec, named by its id. No step changes what the
  per-commit gate checks, so the spec need not merge before its work.
- It was assembled from one session's transcript, which holds two design discussions. The first
  begins at the owner's message that opens "I'd like to change how bounded and in-change paths of the design skill are selected", and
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
- The second discussion, in the same session after the plan reviews, begins at the owner's message
  that opens "D1 D2 defaults." and ends at the owner's word on its checkpoint table, the message
  "agreed on this table". The committed copy is [the second discussion's transcript](transcripts/2.txt).
  It holds 10 owner messages, called rounds 6 to 15:
  - **round 6**: "D1 D2 defaults.";
  - **round 7**: "it is not a lack of rule";
  - **round 8**: "sessions-end-between-pieces-of-work agreed, D3 agreed.";
  - **round 9**: "btw, what head exists about the expectation set";
  - **round 10**: "workflow-designed-within-expectations is important as a design principles";
  - **round 11**: "agreed on shape A with the default.";
  - **round 12**: "btw, the agent config skill points to the retrospective skill";
  - **round 13**: "no need for another search for expectation-set-as-fragment";
  - **round 14**: "expectation set are principles here.";
  - **round 15**: "agreed on this table".

  The reply to round 13 holds the outcome of the third search, and the reply to round 14 the
  checkpoint table and the premortem of the second discussion.
- The threads and the arguments are in [the deliberation](deliberation.md). The generated lines of
  the first discussion's two record searches are in [the first search file](search/discussion-1.txt),
  those of the third search in [the second search file](search/discussion-2.txt).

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
  bounded work almost unreachable, `the-open-space-test-may-admit-every-problem`. The commit
  "[plans, agent-skills] The spec of one bounded path chosen by the scope of the change, and of an
  audit that acts on a finding an issue records; the open-space issue closes" deletes it; its text is
  read with `git show` on that commit's parent, at
  `path@elsewhere@crates/agent-skills/docs/open-issues/the-open-space-test-may-admit-every-problem.md`.
- **the tripwire**: `tripwire@agent-skills@a-shortcut-decision-earns-a-head`.
- **W1 of the tmp-cleanup retrospective**: finding W1 of the received workflow file
  2026-11-25-knowledge-architect-tmp-cleanup-klarch-workflow, which the tree does not hold: of three
  uses of bounded work, two were classed bounded on a false second condition. Instance 5 of the
  misread issue records it in the tree. Its evidence, as the open-space issue recorded it, which
  harvest row 2 carries into the rejected entry of the three conditions:
  - the three uses: the rootpoint branch of commits 8bdeced and d20eac7, whose messages say the
    proposal was "put to the owner as bounded work"; the branch that moved three value checks into
    the command-line declaration; and the branch on the cleanup of what the tests leave in the
    temporary directory, whose review found three decisions that earned heads;
  - the count commands, run on each project's main branch:
    `git log main --oneline -i --grep='as bounded work'` and
    `git log main --oneline -i --grep='in-change path'`;
  - W3 of the received file 2026-11-25-knowledge-architect-intake-items-divided-klarch-workflow: a
    branch classed bounded whose reviewers found no head owed and none contradicted.
- **F1, F2, F3**: the three findings of the first record search that changed a thread the owner had
  agreed to, numbered 1 to 3 in the reply to round 3 and labelled F1 to F3 by the owner in round 4.
- **P1 to P6**: the causes of the premortem, under Premortem.
- **an older debt**: a defect of a head that a change touches and that the change neither wrote,
  moved nor made false.
- **an older-debt issue**: the issue entry an older debt opens, of kind `deferred`, whose trigger is
  the next pass of the design-record axis of `skill@knowledge-architect-project-audit`. The trigger
  passes the test of `path@agent-skills@fragments/trigger-test.md`, since that pass's own work is
  bringing heads to the rules.
- **a reason to wait**: defined by `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`.
- **the draft**: the session's scratch draft of this spec, which the two record searches read as their
  work; not kept, and never the source of this spec.
- **the installed copies**: the files `cargo klarch install-agent-skills` writes under .claude from
  the source under `path@agent-skills@content/` and `path@agent-skills@fragments/`.
- **the audit's saved workflows**: `path@agent-skills@content/workflows/design-record-audit.js`,
  `path@agent-skills@content/workflows/tripwire-audit.js` and
  `path@agent-skills@content/workflows/agentic-workflow-audit.js`.
- **the first search** and **the second search**: the record searches of the first discussion, the
  first on every thread then open, the second on `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`
  alone. **The third search**: the record search of the second discussion, on
  `thread@bounded-path-by-scope@workflow-designed-within-expectations`,
  `thread@bounded-path-by-scope@expectations-as-principles`,
  `thread@bounded-path-by-scope@sessions-end-between-pieces-of-work` and
  `thread@bounded-path-by-scope@agent-config-loaded-when-designing-instructions`; it read both entries
  `thread@bounded-path-by-scope@expectation-set-as-fragment` touches.
- **the expectation sets**: the section `skill@knowledge-architect-retrospective@expectation-sets`,
  "What the installed skills expect of the owner", source
  `path@agent-skills@content/skills/retrospective/SKILL.md`: 13 bullets for the design skill, 1 for
  the setup skill and 1 for the review skill. **An expectation** is one bullet of it, or the
  workflow-wide one this work adds.
- **the umbrella principle**: the principle of
  `thread@bounded-path-by-scope@workflow-designed-within-expectations`.
- **the expectations fragment**: the fragment that holds the sets, `planned@agent-skills@fragments/expectation-sets.md`.
- **Q1 to Q3**: the causes of the second discussion's premortem, under Premortem.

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
    in-change path); `skill@knowledge-architect-design@threads-and-states` skips the convergence
    checkpoint on the in-change path for a ledger of one thread;
    `skill@knowledge-architect-design@incumbent-evaluation` names the in-change path as where a
    record goes; the skill's description names bounded work.
  - The installed copy is `skill@knowledge-architect-design`.
- **The primer**, `path@agent-skills@content/PRIMER.md`: the entry of `primer@installed-skills`
  for the design skill says "to ground it and find out whether it is bounded work"; the coined
  terms of `primer@coined-terms` define "bounded work" and "in-change path, full path";
  `primer@intent-and-claims` says "Design that is decided and not built is in a plan document until
  it lands".
- **The fragment both texts deliver**, `path@agent-skills@fragments/head-entry-tests.md`, included
  by the primer and by the design skill: "The design skill's in-change path keeps the deliberation
  in the commit message".
- **The other installed texts that name the in-change path or bounded work**, found by
  `grep -rniE "in-change|bounded work|bounded path" crates/agent-skills/content crates/agent-skills/fragments`,
  except the code-split scout, which says "full path" only and was found by reading, and the crate
  README, outside both directories:
  - `path@agent-skills@content/skills/planning/SKILL.md`: its scope note, its section on acceptance
    criteria, point 2 of its section on working a slice, its assembly bullet on attributions, and
    its bullet on the committed transcript, which already says "on the full path" and gains that a
    bounded-path discussion commits none;
  - `path@agent-skills@content/skills/review/SKILL.md`: the design-conformance row of
    `skill@knowledge-architect-review@review-axes`;
  - `path@agent-skills@content/skills/retrospective/SKILL.md`, on what the design skill does given
    bounded work;
  - `path@agent-skills@content/skills/retrospective-intake/SKILL.md`, on a finding settled on the
    in-change path;
  - `path@agent-skills@content/skills/decision-recording/SKILL.md`: where the causes of a premortem
    are judged on the in-change path, and lines 24 and 25, "While the work is open, the decision is
    unbuilt intent, and the spec or the milestone document is the only place it exists";
  - `path@agent-skills@content/agents/design-conformance-reviewer.md`: its description and its
    opening name an in-change deliberation and bounded work's proposal;
  - `path@agent-skills@content/agents/decision-record-reviewer.md`: the in-change commit message;
  - `path@agent-skills@content/agents/code-split-scout.md`: dispatched "at the grounding of a design
    discussion that expects its full path";
  - `path@agent-skills@fragments/head-shape.md` (twice, and its touched-head rule, the installed
    statement of `design@agent-skills@existing-heads-on-touch`) and
    `path@agent-skills@fragments/three-homes.md`;
  - `path@agent-skills@fragments/head-ground.md`, lines 66 to 68, "the verbatim words of a design
    discussion stay in its plan document's committed transcripts", and its `%%` comment, which cites
    `design@agent-skills@attribution-replaces-quotation`; delivered in the primer, the design and
    decision-recording skills, the decision-record reviewer and the design-record auditor;
  - `path@agent-skills@README.md`, its diagram and its prose.
- **The design home's index**, the README.md of `register@agent-skills@design`, line 24, which describes
  plan-documents.md as covering "the in-change path".
- **A project audit and a finding an issue records**: the fragment
  `path@agent-skills@fragments/finding-outcomes.md`, delivered in
  `skill@knowledge-architect-project-audit@finding-outcomes` and in the three auditor agents, gives
  the outcome "nothing" to "a finding an issue entry already records". Point 4 of
  `skill@knowledge-architect-project-audit@audit-method` counts as a violation left only a finding
  "that no issue entry records". Each auditor agent,
  `path@agent-skills@content/agents/design-record-auditor.md`,
  `path@agent-skills@content/agents/tripwire-auditor.md` and
  `path@agent-skills@content/agents/workflow-auditor.md`, briefed to verify, marks known "a draft
  whose finding an issue entry records". The workflow auditor also marks known at drafting: lines
  46 to 49 tell the drafter to "draft the finding marked as known, with the entry's reference", and
  line 147 defines the draft's field "**known**: the reference of the issue entry that records it".
  The audit's saved workflows sum the field `known` each verifier returns into the report
  (design-record-audit.js, tripwire-audit.js and agentic-workflow-audit.js, each at its `sum('known')`);
  their prompts do not define the mark, which the agents' files define. The outcome table's row
  "sent upstream" takes "a finding on the installed text that the row "nothing" does not name".
- **An issue that quotes the audit's rules**:
  `issue@agent-skills@an-upstream-finding-stays-in-every-later-old-text-count` quotes the row
  "nothing" and point 4's "that no issue entry records", and its mechanism rests on both.
- **The record of agent-skills**: the heads, the tripwire, the rejected entries and the issues
  "What is already decided" lists.

- **The expectation sets**, found by `grep -rni "expectation"` over `path@agent-skills@content/`,
  `path@agent-skills@fragments/`, the design homes of every Component, the principles home `register@principle`
  and `path@agent-skills@README.md`, each hit read:
  - `path@agent-skills@content/skills/retrospective/SKILL.md`, the section
    `skill@knowledge-architect-retrospective@expectation-sets`, which holds the sets, and line 180,
    which judges a finding about how the owner works against it;
  - `path@agent-skills@content/skills/retrospective-intake/SKILL.md`, lines 129 to 136: kind d of a
    finding, "judged against that skill's expectation set, in
    `skill@knowledge-architect-retrospective@expectation-sets`, read whole at this check", and the
    `%%` comment citing `design@agent-skills@expectation-set-bounds-scope` and
    `issue@agent-skills@expectation-sets-for-the-installed-skills`;
  - `path@agent-skills@fragments/admission-evidence.md`, lines 30 to 33, a finding outside a skill's
    expectation set is no gap, by a pointer to the retrospective's section; hosted by the
    agent-configuration skill, the intake and `agent@knowledge-architect-agent-text-reviewer`, per
    `FRAGMENT_HOSTS` in `path@agent-skills@src/lib.rs`;
  - `path@agent-skills@content/skills/project-audit/SKILL.md`, line 237: how the owner works is
    outside the agentic-workflow axis, "which the retrospective judges against the expectation sets";
  - `path@agent-skills@README.md`, the sections "What it expects of you" and "What the setup skill
    expects of you", which restate the design and setup sets for the owner and cite
    `design@agent-skills@expectation-set-bounds-scope`;
  - the heads `design@agent-skills@expectation-set-bounds-scope`, which holds the decision;
    `design@agent-skills@shared-text-fragment`, whose sentence "The expectation sets stay behind a
    pointer, since the reader needs one skill's set, which varies per finding" the fragment rewrites;
    `design@agent-skills@intake-skill-home`, whose intake "points to the retrospective's expectation
    sets"; `design@agent-skills@outcome-over-display`, `design@agent-skills@workflow-axis-finding-standard`
    and `design@agent-skills@intent-through-goals-not-overrule`, which name the sets;
  - the principles home, `register@principle`, which holds no expectation; the primer's one hit,
    `primer@verify-before-relying`, is another sense of the word.
- **The agent-configuration skill's trigger**: its description, in
  `path@agent-skills@content/skills/agent-configuration/SKILL.md`, opens "MUST use before adding or
  editing the project's root CLAUDE.md, a scoped CLAUDE.md next to code, a project skill, or a
  project subagent definition, and after an install that changes the installed files"; its entry in
  `primer@installed-skills` reads "before editing a `CLAUDE.md`, a skill or an agent; after an
  install that changes the installed files".

**Outside the work:**

- **When a spec merges apart from its work**, the merge rule of
  `skill@knowledge-architect-planning@plan-reviews`: out of scope per
  `thread@bounded-path-by-scope@spec-merge-timing`. The misread issue stays open, narrowed to it by
  the harvest; it is not narrowed in the commit that adds this spec.
- **The touched-head rule on the full path**, `design@agent-skills@pre-harvest-conformance`: kept.
  The touched-head issue is narrowed to it by the harvest.
- **The questions of `issue@agent-skills@the-review-does-not-ask-whether-items-are-cited-where-they-bear`**:
  left open, per the search outcomes below.
- **Expectation sets for the other installed skills**: `issue@agent-skills@expectation-sets-for-the-installed-skills`
  stays open; this work converts the sets that exist and adds the workflow-wide expectation only.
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
`design@agent-skills@design-home-is-built-intent` (its argument; its text is rewritten, below),
`design@agent-skills@new-or-reshaped-head-needs-design`,
`design@agent-skills@record-searched-before-the-work`, `design@agent-skills@audit-repairs-the-whole-record`,
`design@agent-skills@split-issue-reenters-at-planning`, `design@agent-skills@splits-planned-before-work`,
`design@agent-skills@pre-harvest-conformance`, and `design@agent-skills@adopting-existing-docs`,
which stands: the first search graded it `conflicts`, since the test would class the move of an
adopting project's documents as a records fix; its own argument, that the move decides which
recorded decisions still hold, stands under the new test, so the bounded path names it as an
exclusion, per `thread@bounded-path-by-scope@one-bounded-path`.

The second discussion rests besides on `design@agent-skills@principle-standard`, which places
each new principle, `design@agent-skills@one-decision-per-head`, which defeats shape B,
`design@agent-skills@principles-read-at-grounding`, by which a design discussion here reads the
principles home, `design@agent-skills@behaviour-additions-need-real-use`, which the umbrella
principle sits beside, and `rejected@agent-skills@separate-expectation-sets-file`, which stays:
it rejected a file reached by pointers, and the fragment adds no pointer, per
`thread@bounded-path-by-scope@expectation-set-as-fragment`. `design@agent-skills@goals-bind`
stands: its sentence "The rival, a principle reversed only on the owner's word, is a goal by another
name" is answered by the umbrella principle changing the set by argument alone, per
`thread@bounded-path-by-scope@expectations-as-principles`. `principle@ask-by-reliance` stands: the
umbrella principle states how an expectation differs from an ask.
`design@agent-skills@shared-text-fragment` is rewritten where it says "The expectation sets stay
behind a pointer, since the reader needs one skill's set, which varies per finding", the session's
decision: the argument does not tell a pointer from a fragment, since the section a pointer reaches
holds every skill's set too, so the reader loads them all either way; the fragment removes the
pointer, whose cost is the one `primer@where-knowledge-goes` names, at the design moment
`thread@bounded-path-by-scope@agent-config-loaded-when-designing-instructions` adds
(`argument@bounded-path-by-scope@arg-46`).

Respected besides, each read against the design:

- `design@agent-skills@new-or-reshaped-head-needs-design`, whose argument is that "a one-sentence
  reversal is the change that most needs the discussion": no conflict, since the bounded path is a
  path of the design skill, so a reversal it makes still goes through the design skill's discussion.
- `design@agent-skills@plan-landing-is-not-tied-to-its-work`: where bounded work is found unbounded
  and the commits already on the branch change what the per-commit gate checks, the spec goes on a
  branch of its own from the main branch, is reviewed and merged, and the work's branch is rebased
  onto it; otherwise the spec is committed on the same branch, per
  `thread@bounded-path-by-scope@decision-met-in-planned-work`.
- `rejected@agent-skills@deliberation-in-the-searched-document`: on the bounded path, the draft the
  record search reads holds what the planning skill's draft holds, what the work is, what is
  decided, the threads as they stand, the design as proposed and the losing alternatives, and not
  the arguments; the full record of the deliberation is written into the commit message after the
  search, per `thread@bounded-path-by-scope@one-bounded-path`.

### Reversed or rewritten

Each head below is rewritten at the harvest under
`skill@knowledge-architect-decision-recording@reversal-check`. The texts that cite it, by
`cargo klarch show`, and those that restate its wording, by the grep of "What the work is" and by
`grep -rniE "in-change|bounded work|bounded path"` over the design homes, are listed with the step
or the harvest row that updates each. A text that cites the head and stays true is listed with
"stays true".

| head | what changes | texts the reversal repairs, and who repairs each |
| --- | --- | --- |
| `design@agent-skills@in-change-path` | the in-change path leaves; its record-in-the-commit-message rule passes to the bounded path, chosen by the test; the slug is renamed at harvest row 1 | the design skill, the primer and the fragment `head-entry-tests.md` (step 2); the planning, retrospective-intake and decision-recording skills, the decision-record reviewer, the fragments `head-shape.md` and `three-homes.md` and the crate README (step 3); `design@agent-skills@design-hands-off-to-planning` and `design@agent-skills@plan-records-the-exchange`, which cite it (harvest row 1); the design home's index, the README.md of `register@agent-skills@design` (harvest row 1); the misread issue, and `issue@agent-skills@a-tripwire-on-agent-behaviour-fires-where-this-project-cannot-see`, re-pointed to the renamed slug (harvest row 5) |
| `design@agent-skills@bounded-path-in-design` | the three conditions leave for the test; its argument that the class is known only after the grounding stays, with `rejected@agent-skills@separate-bounded-problem-skill` and `rejected@agent-skills@grounding-split-from-discussion` | the design skill and the primer (step 2); the retrospective skill and the crate README (step 3); `design@agent-skills@settled-means-recorded` and `design@agent-skills@record-searched-before-the-work`, which cite it (harvest row 1); the tripwire (harvest row 3); the two rejected entries (harvest row 2); `issue@agent-skills@an-issue-s-re-entry-point-is-read-by-no-review`, which says a re-entry point is read "before bounded work" (harvest row 5) |
| `design@agent-skills@settled-means-recorded` | a member a head's argument covers no longer ends on the bounded path by that alone: it can fail the contract half of the test; "the skill's section on bounded work" is renamed | the section `skill@knowledge-architect-design@bounded-work` (step 2); `rejected@agent-skills@trigger-judges-settled-design` and `rejected@agent-skills@design-load-unconditioned`, which cite it (stay true) |
| `design@agent-skills@design-hands-off-to-planning` | its sentence on the in-change path's draft names the bounded path | `skill@knowledge-architect-planning` scope note (step 3); `design@agent-skills@search-reads-the-draft` (harvest row 1) |
| `design@agent-skills@existing-heads-on-touch` | in every change no plan document plans, the bounded path's included, a touched head owes only what the change writes, moves or makes false, and each older debt opens an older-debt issue; its clause that a removed reference touches the head keeps its words, and such a touch owes what any touch owes (D2) | the touched-head rule of `path@agent-skills@fragments/head-shape.md` (step 4); `design@agent-skills@pre-harvest-conformance`, whose rival sentence describes "a change no plan document plans" (harvest row 1), and `rejected@agent-skills@conformance-in-the-harvest`, whose title says "as for a change no plan document plans" (harvest row 2); `design@agent-skills@attribution-replaces-quotation` (below); the touched-head issue (harvest row 5); `issue@check@core-heads-bundle-decisions-with-many-citing-sites`, whose re-entry point rests on a touch conforming the bundle (harvest row 5); `issue@agent-skills@the-review-cost-counts-are-not-compared-yet`, which cites it (stays true: see the search outcomes) |
| `design@agent-skills@attribution-replaces-quotation` | a quotation already in a head is converted on touch only on the full path, or where the bounded change writes that statement; the bounded path commits no transcript, so its commit message's attributions are the owner's only record | the planning skill's assembly bullet that cites it, and `path@agent-skills@fragments/head-ground.md`, lines 66 to 68 and its `%%` comment (step 3); `design@agent-skills@owner-words-kept-in-an-issue-on-request`, which lists it under `**Relies on:**`, its argument read again (harvest row 1); `design@agent-skills@committed-transcript`, which cites it (stays true) |
| `design@agent-skills@acceptance-criteria-in-the-document` | the acceptance criteria of the bounded path are in its commit message, as the in-change path's were, now for requested work too | the planning skill's section on acceptance criteria (step 3) |
| `design@agent-skills@plan-records-the-exchange` | its sentence on the in-change path names the bounded path: its commit message carries the same record, every thread with its proposer, its arguments on each side and the owner's rulings attributed | the design skill's bounded path (step 2) |
| `design@agent-skills@tripwire-recording-authority` | the commit that records the decision on the bounded path replaces the in-change path as where causes are judged | the decision-recording skill (step 3); `design@agent-skills@criterion-ruled-at-reopening`, `design@agent-skills@session-removes-an-excluded-tripwire` and `design@agent-skills@decisions-reported-to-the-owner`, which cite it (stay true) |
| `design@agent-skills@code-split-scout` | "the in-change path and bounded work dispatch none" names the bounded path; the scout is also dispatched once the test sends work to the full path after the search | loop step 1 of the design skill (step 2); `path@agent-skills@content/agents/code-split-scout.md` (step 3); `design@agent-skills@seed-review`, which says the scout runs before the seed review at the grounding (harvest row 1) |
| `design@agent-skills@verdicts-reach-the-conformance-review` | "on the in-change path and for bounded work" names the bounded path; the reviewer also contests the test's quotations | the review skill's design-conformance row and the design-conformance reviewer (step 3); `design@agent-skills@conformance-axis-owed-at-a-searched-merge` and `design@agent-skills@search-record-kept-per-occasion` (harvest row 1) |
| `design@agent-skills@transcript-of-a-design-discussion-alone` | the bounded path, now taken by requested work with unbounded rounds, commits no transcript; its argument names why a bounded-path discussion's words need none | the planning skill's bullet on the committed transcript, and `path@agent-skills@fragments/head-ground.md` (step 3); `design@agent-skills@discussion-record-apart` and `design@agent-skills@committed-transcript`, which cite it (stay true) |
| `design@agent-skills@design-home-is-built-intent` | decided and unbuilt design is in a plan document until it lands, except on the bounded path, which builds it in the change that decided it and records it in that change's commit message | `primer@intent-and-claims`, "Design that is decided and not built is in a plan document until it lands" (step 2); `path@agent-skills@content/skills/decision-recording/SKILL.md`, lines 24 and 25 (step 3) |
| `design@agent-skills@audit-outcomes` | a finding an issue records takes its outcome unless its entry holds a reason to wait | the fragment `finding-outcomes.md` and the project-audit skill (step 5); `issue@agent-skills@an-upstream-finding-stays-in-every-later-old-text-count`, whose quotations of the row "nothing" step 5 makes stale (step 5); `design@agent-skills@workflow-axis-finding-standard`, `design@agent-skills@tripwire-audit-axis`, `design@agent-skills@root-cause-repair`, `design@agent-skills@installed-fix-goes-upstream` and `design@knowledge-architect@workflow-findings-stay-here` cite it, and are read at harvest row 1 for a restatement of "no action"; `rejected@agent-skills@wrong-component-outcome-removed`, which cites it for the owner list (stays true) |
| `design@agent-skills@audit-passes-repeat-while-the-count-falls` | a violation left excludes only a finding whose issue holds a reason to wait | point 4 of the project-audit method (step 5); `issue@agent-skills@an-upstream-finding-stays-in-every-later-old-text-count`, which quotes point 4 (step 5); `design@agent-skills@convergence-count-scope` (harvest row 1); `rejected@agent-skills@audit-without-calibration-or-recheck`, which names it as the re-check, and `issue@agent-skills@no-check-compares-an-audit-pass-s-owner-list-count-with-the-previous-pass-s`, which cites it on the count of the owner list (stay true) |
| `design@agent-skills@expectation-set-bounds-scope` | the decisions move to the principles, the umbrella and one per expectation; the head keeps the delivery: one fragment hosted by the retrospective, the intake and the agent-configuration skills and the agent-text reviewer, the per-skill scope of edits, and the README's restatement for the owner; "only the design skill and the setup skill state a set" is corrected to the three sets; its sentence "The set scopes the owner's behaviour only" is corrected to the owner's behaviour and the project's shape, which its definition already names | the retrospective, intake and agent-configuration skills and `path@agent-skills@fragments/admission-evidence.md` (step 8); the two sections of `path@agent-skills@README.md` that cite it (step 8); `rejected@agent-skills@separate-expectation-sets-file` (stays true); `design@agent-skills@outcome-over-display`, `design@agent-skills@workflow-axis-finding-standard` and `design@agent-skills@intent-through-goals-not-overrule`, read at harvest row 7; `issue@agent-skills@expectation-sets-for-the-installed-skills`, which names the sets' home (harvest row 7) |
| `design@agent-skills@shared-text-fragment` | its sentence "The expectation sets stay behind a pointer, since the reader needs one skill's set, which varies per finding" turns false: the sets are a fragment | harvest row 7 |
| `design@agent-skills@intake-skill-home` | the intake hosts the expectations fragment instead of pointing to the retrospective's sets | harvest row 7 |
| `design@agent-skills@admission-rules-home` | the actors that reach the standard through the agent-configuration skill's trigger gain a design discussion that decides what an agent-facing text will instruct | the agent-configuration skill's description and the primer's entry (step 9) |
| `design@agent-skills@verifier-in-the-run` | the verifier marks known a draft only where the issue entry, read whole, holds a reason to wait | the three auditor agents (step 5); `design@agent-skills@one-run-pass` (harvest row 1); `design@agent-skills@workflow-auditor-agent` and `design@agent-skills@at-least-one-independent-verification`, which cite it, read at harvest row 1; the tripwires `tripwire@agent-skills@verifier-refutes-a-true-finding`, `tripwire@agent-skills@verifiers-wave-findings-through` and `tripwire@agent-skills@conforming-draft-wrong`, which watch the verifiers' refutations and samples, not the known mark (stay true, read at harvest row 3) |

The tripwire `tripwire@agent-skills@a-shortcut-decision-earns-a-head` did not fire: its firing
clause needs a later procedure to find on the main branch a bounded-path decision that passes an
entry test, and none was found. It leaves because its decision is reversed: the bounded path
writes and reverses heads, so a bounded-path decision that passes an entry test is the intended
case, and the premise it watches is gone. It leaves at harvest row 3, and the doubt of
`rejected@agent-skills@separate-bounded-problem-skill` that names it is judged at harvest row 2 on
that basis.

### Heads the work or its harvest touches without reversing them

Drawn from two searches: the heads `cargo klarch show` lists as citing each decision above, and
those `grep -rniE "in-change|bounded work|bounded path"` returns in the design homes of every
Component, keeping each whose text a step or the harvest will change; and, for the audit,
`grep -rniE "already records|issue entry records|marks? known|no action"` over the same homes. No
head outside agent-skills names the old courses or the old audit outcome: the two hits outside it,
both in `design@knowledge-architect@received-caught-slips-tallied`, say "already records" of an
issue that holds the rows of a tally, another subject. The session dispatched
`agent@knowledge-architect-design-record-auditor` on this list after this spec's commit; each head
its drafts found non-conformant, verified against the head's text and the commits its draft cites,
takes step 1.

- `design@agent-skills@structure-the-flow`: "bounded work already gets a single proposal. A path
  chosen by the cost of reversal, or by where the work lands" turns false.
- `design@agent-skills@derived-decision-proceeds-on-default`: its title and body name bounded work
  and "the bounded path's one message".
- `design@agent-skills@unruled-default-recorded-at-the-harvest`: "an in-change decision's default".
- `design@agent-skills@completeness-check-is-a-step-claim`: "on the in-change path, the change
  applies the test".
- `design@agent-skills@thread-slug-is-entry-id`: "message on the in-change path".
- `design@agent-skills@a-seed-and-its-citers-are-never-unrelated`,
  `design@agent-skills@search-record-kept-per-occasion` and `design@agent-skills@search-reads-the-draft`:
  each says "on the in-change path and for bounded work"; `design@agent-skills@search-reads-the-draft`
  also gains what the draft the search reads holds on the bounded path, as "What is already decided"
  says of `rejected@agent-skills@deliberation-in-the-searched-document`.
- `design@agent-skills@record-searched-before-the-work`: "for a design question and for bounded
  work alike, per `design@agent-skills@bounded-path-in-design`".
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
  commits no transcript, the session's default, which the owner approved in round 4.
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
- `tripwire@agent-skills@a-shortcut-decision-earns-a-head`, `fires`: its clause is not met; it
  leaves because its decision is reversed, above.
- `issue@agent-skills@sessions-misread-which-course-a-design-discussion-takes` and the touched-head
  issue, `touches`: narrowed by the harvest, to the spec-merge rule and to the full path.
- Second search, a searcher's item met outside its task: the reasons to wait lacked a `design` issue
  whose re-entry point is a later discussion; it is in the decided design.
- Second search, a searcher's item met outside its task: the audit's saved workflows count drafts
  marked known, so step 5 reaches them.
- First search, a searcher's item met outside its task: a bounded change of code that an open split
  issue names. The rule written at assembly to answer it was put to the owner as D1, and dropped at
  its default.
- `issue@knowledge-architect@command-output-is-not-declared-a-contract`, `touches`: where no README
  and no head states a Component's contract, the session states the contract it reads from the code
  as its own reading, as "The test" says.
- `issue@agent-skills@a-spec-worked-without-its-design-audit-missed-a-critical-gap`, `touches`: the
  spec written when bounded work is found unbounded gets its design audit as "Where a decision met
  during work lands" says.
- Third search, `design@agent-skills@goals-bind`, `conflicts`, `check-reversal`, with a question for
  the owner: whether the expectations are goals or principles. The owner ruled principles in round
  14, and the umbrella principle's clause that the set gains a situation on the owner's word left.
- Third search, `principle@ask-by-reliance`, `conflicts`, `check-reversal`: it stands; the umbrella
  principle states that an ask is a property the setup skill lists and verifies, and an expectation
  a situation no check can verify, of the owner's behaviour or of the project's shape.
- Third search, `design@agent-skills@admission-rules-home`, `conflicts`, `check-reversal`: rewritten
  with the member a design discussion, in the table above.
- Third search, `design@agent-skills@expectation-set-bounds-scope`, `conflicts`, `check-reversal`:
  rewritten, in the table above.
- The second search needed no wider scope than
  `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`, though its seed reviewer asked: the
  four changes to the draft after the first search, the one-branch condition, the exclusion of the
  move of an adopting project's documents, the scout's timing and F3, came from the first search's
  own verdicts on the entries it read, `design@agent-skills@in-change-path`,
  `design@agent-skills@adopting-existing-docs`, `design@agent-skills@code-split-scout` and
  `issue@agent-skills@texts-send-the-owner-more-than-the-closed-list`, and the first search graded
  the tripwire.

## Criteria

### One test chooses the path, judged at the moment the session chooses `##one-test-chooses-the-path`

Binding. Source: `goal@agents-get-a-complete-workflow`, since a session that cannot tell which
procedure applies follows the wrong one, and the misread issue. Satisfied by
`thread@bounded-path-by-scope@bounded-work-test` and `thread@bounded-path-by-scope@one-bounded-path`.

### The class can be contested from the record `##class-contestable-from-the-record`

Binding. Source: `primer@working-prose`: a qualitative claim offered as an argument is replaced by
its checkable form. Satisfied by `thread@bounded-path-by-scope@bounded-work-test`: the quotations
and the migration instructions in the message that states the class and the commit message, which the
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

```text
the bounded path          content/skills/design/SKILL.md, section "bounded work";
                          coined in content/PRIMER.md, section "coined terms"
the purpose head          content/skills/design/SKILL.md, section "bounded work"
adapt                     content/skills/design/SKILL.md, section "bounded work"
mechanical migration      content/skills/design/SKILL.md, section "bounded work"
an older-debt issue       fragments/head-shape.md, its touched-head rule
a reason to wait          fragments/finding-outcomes.md
recorded-by (draft field) content/agents/workflow-auditor.md, the fields of a draft
expectation-sets.md       fragments/, the expectations fragment
an expectation            fragments/expectation-sets.md
the full path             existing: content/skills/design/SKILL.md, section "decision authority"
```

The paths are under `path@agent-skills@content/` and `path@agent-skills@fragments/`.

The term "in-change path" leaves the primer's coined terms and every installed text.

## Decided design

### The test (#bounded-work-test)

After the grounding and its record search, the work is bounded when all of these hold:

1. **Function.** For each Component the work writes into, every statement of its purpose head stays
   true, and the change needs no new statement there. Where the Component has no purpose head, as in
   a project that recorded none, the session states the Component's function from its README and its
   code, as its own reading, in the message that states the class, for the owner to contest (P2).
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
without "decide how to" shows the work is not bounded. An observable change that no sentence of a
stated contract admits fails the test: the work takes the full path. Where no README and no head
states the contract, the session states the contract it reads from the code, as its own reading, for
the owner to contest, as P2 does for the function. The message that states the class, the one
message where after the search no thread has a surviving rival, and otherwise the round after the
search, carries the quotations, the instructions and these readings, and so does the commit
message; the owner and the design-conformance reviewer contest them.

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
- **The draft the record search reads** holds what the draft of
  `skill@knowledge-architect-planning` holds: what the work is, what is decided, the threads as they
  stand, the design as proposed and the losing alternatives, not the arguments, per
  `rejected@agent-skills@deliberation-in-the-searched-document`. The full record is written into the
  commit message after the search.
- **The record is in the commit message**: every thread with its proposer, its final state and its
  ground, the arguments on each side, the owner's rulings attributed, the rivals that lost with
  their reasons, every premortem cause with its outcome, its acceptance criteria, the test's
  quotations and migration instructions, and the lines of `generated-lines.md` of the grounding's
  search. It goes in the message of the commit that writes the decision's design entry, or, for a
  decision that earns none, of the commit that implements it, or, where neither exists, where
  `skill@knowledge-architect-review@what-review-leaves` puts a record carried by a message.
- **No plan document, no code-split scout, no plan reviews, and no committed transcript.** The
  decisions are recorded at the landing under `skill@knowledge-architect-decision-recording`, and
  the review before the merge reviews them, its design-conformance axis included. Decided and
  unbuilt design is in a plan document until it lands, except on the bounded path, which builds it
  in the change that decided it and records it in that change's commit message: the bounded path
  builds right after convergence, the gap the in-change path had with no rule. No rule covers a
  session ended before it wrote its decisions, on this path or the full path: that case is outside
  the workflow's expectations, per
  `thread@bounded-path-by-scope@sessions-end-between-pieces-of-work`, and the owner
  recovers it from the harness's transcript.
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
so a lost verbatim word costs little; the session ranked that cost, a default the owner approved in
round 4. Nearest rival: the current
two courses, chosen by the head count and by timing, defeated by instances 1, 3 and 7 of the misread
issue and by W1 of the tmp-cleanup retrospective.

### Where a decision met during work lands (#decision-met-in-planned-work)

- **Inside work a plan document plans**: it lands in that work, as
  `skill@knowledge-architect-planning@working-a-slice` says; the test is not applied, since the
  plan's review covered that work's scope.
- **Inside bounded work, a decision the work needs, where the work with that decision fails the
  test**: the classification was wrong. The session stops and reports it at the top of the turn as
  a material finding against the classification. The work moves to the full path:
  - the decision gets a record search of its own, per
    `design@agent-skills@record-searched-before-the-work`;
  - a plan document is written for the whole work, the decision included, a spec or a milestone as
    `skill@knowledge-architect-planning@spec-or-milestone` says, the current branch carrying it or
    its first slice, and goes through the plan reviews before the rest is built;
  - where the commits already on the branch change what the per-commit gate checks, the plan
    document goes on a branch of its own from the main branch, is reviewed and merged, and the work's
    branch is rebased onto it, per `design@agent-skills@plan-landing-is-not-tied-to-its-work`;
    otherwise it is committed on the same branch, and the code already written stays there;
  - the plan document lists the heads the branch's commits already touched, with those its remaining
    work will touch, and conforms them per `design@agent-skills@pre-harvest-conformance`, since the
    work is then planned;
  - it gets no separate design audit when the work continues in the session that wrote it, per the
    last paragraph of `skill@knowledge-architect-planning@working-a-slice`; otherwise point 2 of
    that section applies.

  No per-case choice of the owner keeps the work on the bounded path.
- **A decision the work does not need** goes where `primer@met-outside-the-task` sends it.
- **A decision no work implements** takes the bounded path, as above.

Argument: the owner's argument of round 2, that a decision the current work needs cannot land on a
separate branch (`argument@bounded-path-by-scope@arg-15`), and
`argument@bounded-path-by-scope@arg-17`; the per-case choice left on
`argument@bounded-path-by-scope@arg-20`.

### Older debts on the bounded path (#bounded-path-leaves-older-debts)

- In every change no plan document plans, the bounded path's included, a head the change touches
  owes only the statements the change writes, moves or makes false. Each older debt of the head is
  opened, in the same change, as an older-debt issue naming the head and the defect; the next pass
  of the design-record axis acts on it, per
  `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`. The owner's argument of round 1,
  that a debt older than the change is outside its scope, holds whatever path the change took.
- Older debts are found by whoever meets the head, the session or a reviewer; no dispatch of an
  auditor is owed.
- The clause of `design@agent-skills@existing-heads-on-touch` that a removed reference touches the
  head keeps its words, and that touch, like any, owes only the statements the change writes, moves
  or makes false (D2).
- On the full path, `design@agent-skills@pre-harvest-conformance` stands unchanged.
- A split signal over code the bounded work only touches opens a `design` issue, as
  `design@agent-skills@split-issue-reenters-at-planning` shapes it, since no audit reads code. A
  split issue the search grades `trigger-met`, because the bounded work changes its code, stays open:
  the bounded path does not owe the split (D1).
- A change that gives a Component a second reason to change fails the test already.

Argument: the owner's argument of round 1, that a bounded path made to split touched code or
documentation records might end up losing its bounded scope at review time
(`argument@bounded-path-by-scope@arg-4`), shape 2 of the touched-head issue
(`argument@bounded-path-by-scope@arg-12`), and the owner's argument of round 4 that the audit's
"no action" on a recorded finding might be the wrong instruction
(`argument@bounded-path-by-scope@arg-23`), which removed F1's ground; the session then returned to an
issue per debt.

### A project audit acts on a finding an issue records, unless the issue holds a reason to wait (#audit-acts-on-recorded-findings)

A finding an issue entry records takes no action only when the entry holds a **reason to wait**:

- the entry records the owner's deferral;
- its trigger, or a `design` issue's re-entry point, names an occasion other than a pass of this
  axis, and that occasion has not occurred;
- a pass of this audit, any pass from the first until the owner stops them, opened it for a finding
  it did not repair.

Otherwise the finding takes the outcome its axis gives it, and its repair closes the issue, in the
commit that applies the repair. A finding put to the owner keeps its issue open until the ruling;
the issue then closes with the repair, or is kept as the owner's deferral. The row "sent upstream" keeps its words, "a finding on the installed text that
the row "nothing" does not name", so a finding on the installed text that an issue records, with no
reason to wait, now takes "sent upstream". A finding on the kept list still takes no
action. Conditions:

- the verifier marks known a draft only where it has read the issue entry whole and found a reason
  to wait in it, since the issues listing shows none, per `design@agent-skills@verifier-in-the-run`;
- a finding of the re-check is no violation left only where its issue holds a reason to wait, per
  `design@agent-skills@audit-passes-repeat-while-the-count-falls`;
- the audit's saved workflows count as known the drafts so marked, and no other: they sum the field
  each verifier returns, so their code and their prompts do not change;
- the workflow auditor's drafter records the reference of the issue that records a finding, in a
  field `recorded-by`, and no longer marks it known; `known` is the verifier's mark;
- an older-debt issue's trigger is the next pass of the design-record axis, so the audit acts on it.

Argument: the owner's argument of round 4 (`argument@bounded-path-by-scope@arg-23`) and
`argument@bounded-path-by-scope@arg-25`. Nearest rival: the current outcome, "nothing" for every
recorded finding, which leaves each older debt until someone works its issue.

### Sessions end between pieces of work (#sessions-end-between-pieces-of-work)

A workflow-wide expectation, recorded as a principle and delivered in the expectations fragment:
**the owner does not end a session in the middle of its work.** Where one ends anyway, before the
work or its decisions are written, the owner recovers it, by resuming the session or from its
transcript. No text of the workflow and no check covers a decision that was never written, on any
path. It is the ground on which F2's clause on a session ended early was withdrawn.

Argument: the owner's arguments of rounds 6 and 7 (`argument@bounded-path-by-scope@arg-27`,
`argument@bounded-path-by-scope@arg-29`): the full path has the same gap between convergence and
the commit of its spec, and no rule can make a session write what it has not written. Nearest rival:
F2's clause on the bounded path, which would protect against a risk the full path already accepts
(`argument@bounded-path-by-scope@arg-28`).

### The umbrella principle (#workflow-designed-within-expectations)

A principle in the root's principles home, `**Constrains:**` `*`:

- The workflow and the checker are designed for the situations the expectations state. A design
  decision that adds an instruction or a check names the situation it serves, and no expectation
  contradicts that situation.
- A decision serving a situation outside them is rejected on this ground; the rejection names the
  expectation the situation contradicts, and the design-conformance review reads that rejection
  (Q1).
- The set gains or loses a situation by an argument of the form below, as any principle changes; no
  word of the owner alone changes it.
- An expectation differs from an ask of `principle@ask-by-reliance`: an ask is a property the setup
  skill lists and verifies; an expectation is a situation no check can verify, of how the owner
  drives sessions or of the project's shape, such as a design intent that is discoverable.

Argument: without it, the workflow and the checker can grow without bound in instructions and checks,
to cover every adversarial situation, environment and owner behaviour, the owner's argument of round
10 (`argument@bounded-path-by-scope@arg-33`). An expectation is admitted where the situation it rules
out is implausible and could be handled only by instructions out of proportion to it; a person who
put themselves in it on purpose would probably not pursue the goals the project serves; covering it
would cost every session and make the workflow less efficient at those goals. This argues for the
set's existence and states no scope on target projects, which is why the expectations are principles
and not goals, the owner's argument of round 14 (`argument@bounded-path-by-scope@arg-44`). Nearest
rival: the head `design@agent-skills@expectation-set-bounds-scope` alone, which binds one skill's
edits after a retrospective finding arrives, and would not have rebutted F2's clause before it was
proposed (`argument@bounded-path-by-scope@arg-32`).

### Each expectation a principle (#expectations-as-principles, #expectation-conversion-scope)

- Each expectation of the design skill's, the setup skill's and the review skill's sets becomes a principle of its own
  in the root's principles home, with its `**Constrains:**` list naming the Components it bounds and
  its argument stating what degrades where it does not hold. Where it rests on how the owner works,
  that is recorded as the owner's report, a premise a measurement can overturn, per
  `primer@design-heads`. The workflow-wide expectation of
  `thread@bounded-path-by-scope@sessions-end-between-pieces-of-work` is one too.
- `design@agent-skills@expectation-set-bounds-scope` is rewritten: the principles are the decisions'
  home; the installed text is their delivery to an installing project, which holds the installed
  text and not this repository's principles.
- The conversion is done in this branch.

Argument: the owner's point of round 10, that the searchers do not read a set held in a skill
(`argument@bounded-path-by-scope@arg-34`), and shape A of `argument@bounded-path-by-scope@arg-35`: a
record search reads every principle that constrains a Component its planned files touch, so each
expectation reaches every search whose work it bounds. Nearest rival: shape B, one principle holding
the whole set, defeated by `design@agent-skills@one-decision-per-head`, since each expectation answers
its own question and loses to its own rival. The conversion in this branch: a half-converted set would
grade designs against part of it and read as complete (`argument@bounded-path-by-scope@arg-37`); this
branch over a separate branch, the session ranking the cost of a half-converted record above this
branch's size, which no goal ranks, a default the owner approved in round 11. The review skill's
set, of one expectation, is converted with the two others, the session's decision: the thread's
argument, that the searchers must read the whole set, covers it
(`argument@bounded-path-by-scope@arg-47`).

### The agent-configuration skill at design time (#agent-config-loaded-when-designing-instructions)

The agent-configuration skill's description, and its entry in `primer@installed-skills`, gain the
moment "when a design discussion decides what an agent-facing text will instruct", so its admission
standard, the expectations included, is read before the instructions are chosen.
`design@agent-skills@admission-rules-home` gains that member among the actors that reach the
standard through the skill's trigger. No root CLAUDE.md line is written.

Argument: the owner's argument of round 11, that the standard is read when an instruction is written,
after the design chose it (`argument@bounded-path-by-scope@arg-38`); here the grounding reads the
principles, but an adopting project's design sessions read its own principles, and no design session
loads the retrospective skill (`argument@bounded-path-by-scope@arg-39`). The load is spent in the
discussions where the standard decides the outcome. Nearest rival: a root CLAUDE.md line, which
reaches no adopting project's design session through the installed text.

### The expectations as one fragment (#expectation-set-as-fragment)

The expectation sets, the workflow-wide expectation included, are one fragment,
`planned@agent-skills@fragments/expectation-sets.md`, with a row of `FRAGMENT_HOSTS`, hosted by the
retrospective skill, which applies it, the retrospective intake, the agent-configuration skill and
`agent@knowledge-architect-agent-text-reviewer`, which apply it through
`path@agent-skills@fragments/admission-evidence.md`, the session's decision for the reviewer
(`argument@bounded-path-by-scope@arg-48`). It
is not hosted by the design skill: a set inside the skill it bounds would be read on every use of the
skill, and an agent reading it would check the owner against a list, per
`design@agent-skills@expectation-set-bounds-scope`; here the design skill's sessions meet the
expectations as principles through the grounding.

Argument: the owner's proposal of round 12 (`argument@bounded-path-by-scope@arg-40`) and
`argument@bounded-path-by-scope@arg-41`: a fragment adds no pointer, so the reason of
`rejected@agent-skills@separate-expectation-sets-file`, a file that "adds one pointer and removes
none", does not reach it; a pointer read at design time is the one most likely skipped; each host
applies the set, so it pays nothing for loading it, per `primer@where-knowledge-goes`. Nearest rival:
the pointer to the retrospective's section, as today. The pointer's own argument in
`design@agent-skills@shared-text-fragment`, that the reader needs one skill's set, does not rank it:
the section it reaches holds every skill's set too, so the reader loads them all either way, and the
fragment removes the pointer's cost, the one `primer@where-knowledge-goes` names, at the design
moment of `thread@bounded-path-by-scope@agent-config-loaded-when-designing-instructions`
(`argument@bounded-path-by-scope@arg-46`), the session's decision.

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
| a decision met in bounded work, the work with it failing the test | the full path, with its own search and a plan document for the whole work, a spec or a milestone, the current branch carrying it or its first slice, or a branch of its own merged first where the branch's commits change what the per-commit gate checks |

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
- **A spec always, on the same branch** (lost to
  `thread@bounded-path-by-scope@decision-met-in-planned-work`, in the repair of the plan reviews):
  work that no longer fits one branch takes a milestone, per
  `skill@knowledge-architect-planning@spec-or-milestone`, and a commit that changes what the
  per-commit gate checks cannot precede its plan document, per
  `design@agent-skills@plan-landing-is-not-tied-to-its-work`.
- **The owner's per-case choice to stay on the bounded path** (withdrawn at F3, lost to
  `thread@bounded-path-by-scope@decision-met-in-planned-work`): the rival fails the work's own test,
  so it is no fork, per `goal@the-owner-decides`.
- **Older debts left to the next audit with no issue** (F1, lost to
  `thread@bounded-path-by-scope@bounded-path-leaves-older-debts` and
  `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`): the owner's argument of round 4,
  that the audit's "no action" might be the wrong instruction, made the issue the better carrier: it
  is listed by `cargo klarch issues`, and the audit acts on it.
- **The narrow touched-head rule on the bounded path alone** (lost to
  `thread@bounded-path-by-scope@bounded-path-leaves-older-debts`, in the repair of the plan reviews):
  a change that decides nothing would owe more than a bounded-path change that writes into a head,
  though a debt older than either is outside both scopes.
- **The reasons to wait without a design issue's re-entry point** (superseded within
  `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`): an audit would repair a `design`
  issue whose re-entry point is a later discussion, pre-empting it.

- **One principle holding the whole expectation set** (shape B, lost to
  `thread@bounded-path-by-scope@expectations-as-principles`): it bundles one decision per
  expectation, each with its own argument, which `design@agent-skills@one-decision-per-head` rules out.
- **The umbrella principle alone, the set left in the skill** (shape C, lost to
  `thread@bounded-path-by-scope@expectations-as-principles`): the searchers would still not read the
  set.
- **The expectations as goals** (shape G, lost to
  `thread@bounded-path-by-scope@expectations-as-principles`, on the owner's ruling of round 14): the
  set's argument is the argument for its existence, not a scope on target projects; a principle
  changed only on the owner's word is a goal by another name, per `design@agent-skills@goals-bind`.
- **The conversion in a separate branch** (lost to
  `thread@bounded-path-by-scope@expectation-conversion-scope`): the record would grade designs against
  part of the set until it lands.
- **A root CLAUDE.md line asking sessions to confront their additions with the expectations**
  (`thread@bounded-path-by-scope@no-root-line-for-expectations`, superseded by
  `thread@bounded-path-by-scope@agent-config-loaded-when-designing-instructions`): the trigger delivers
  the standard at design time through the installed text, which reaches an adopting project, and a
  root line would restate it.
- **The pointer to the retrospective's section** (lost to
  `thread@bounded-path-by-scope@expectation-set-as-fragment`): a pointer read at design time is the one
  most likely skipped. `rejected@agent-skills@separate-expectation-sets-file` stays, its reason not
  reaching a fragment.
- **The expectations fragment hosted by the design skill** (lost to
  `thread@bounded-path-by-scope@expectation-set-as-fragment`): read on every use of the skill, it would
  make an agent check the owner against a list.
- **F2's clause on a session ended early, on the bounded path** (lost to
  `thread@bounded-path-by-scope@sessions-end-between-pieces-of-work`): no rule can make a session write
  what it has not written, on either path.

## Readings

None: the work reads no external specification.

## Premortem

Run at the last checkpoint, in the reply to round 4, on the assumption that the work shipped and
failed:

| # | cause | thread it stresses | outcome |
| --- | --- | --- | --- |
| P1 | sessions stretch "a member of a listed kind" until a new capability passes as bounded, and the review before the merge accepts the quotation | `thread@bounded-path-by-scope@bounded-work-test` | named, for the harvest to judge as a tripwire: silent once the review passes, and a later review or audit would find it in the history |
| P2 | an adopting project has no purpose head, so the function half of the test has nothing to read | `thread@bounded-path-by-scope@bounded-work-test` | converted into a clause of the design: the session states the Component's function from its README and code as its own reading, in the message that states the class, for the owner to contest |
| P3 | older-debt issues pile up, since audits run only on the owner's word | `thread@bounded-path-by-scope@bounded-path-leaves-older-debts` | named, for harvest row 3 to judge against condition 3 of `skill@knowledge-architect-decision-recording@ruled-tripwires`: the count of issues is what the decision instructs, and `cargo klarch issues` shows them to the owner, so it is likely dropped |
| P4 | an audit repairs an issue that was deliberately waiting | `thread@bounded-path-by-scope@audit-acts-on-recorded-findings` | converted into a clause of the design: the reasons to wait |
| P5 | a late misclassification leaves a plan document written after part of its work, which its review can hardly change | `thread@bounded-path-by-scope@decision-met-in-planned-work` | named, for harvest row 3 to judge against condition 3: the decision accepts the cost, since the rest of the work is still reviewed, and the plan document goes first on a branch of its own where the commits change what the per-commit gate checks |
| P6 | a long bounded-path discussion loses the owner's verbatim words | `thread@bounded-path-by-scope@one-bounded-path` | dropped: it fails condition 3, since the decision endorses the absence of a transcript (F2) |

The second discussion's premortem, at its checkpoint in the reply to round 14:

| # | cause | thread it stresses | outcome |
| --- | --- | --- | --- |
| Q1 | a session rejects a needed instruction by declaring its situation outside the expectations without the argument | `thread@bounded-path-by-scope@workflow-designed-within-expectations` | converted into a clause of the design: a rejection names the expectation the situation contradicts, and the design-conformance review reads that rejection |
| Q2 | an expectation constrains too few Components, so a search that should grade against it never reads it | `thread@bounded-path-by-scope@expectations-as-principles` | named, for harvest row 7 to judge as a tripwire; the umbrella's `*` limits the damage, since every search still reads the bound itself |
| Q3 | an expectation converted as a principle fails the principle standard, its argument naming nothing that degrades | `thread@bounded-path-by-scope@expectations-as-principles` | a claim of step 7: each principle is judged by the design-record auditor briefed to check, before its commit |

## Acceptance criteria

None. Each decision here would show itself wrong only in later sessions' use of the installed text,
which is a tripwire's ground (P1, P3, P5, Q2), not a check the built text can apply; each check the built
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

- **Builds**: the conforming edits below, per
  `skill@knowledge-architect-planning@cutting-steps-and-slices`, each from a draft of the
  design-record auditor verified against the head's text and the commits it cites. The other nine
  touched heads conform. An edit that must write what the head's argument does not hold goes to
  `skill@knowledge-architect-design` first.
  - `design@agent-skills@structure-the-flow`: the clause "the owner argued it, as the owner's
    opinion, answering a proposed path that would bound a discussion to one decision met during a
    task" leaves; the argument stays on its premise. Kind: an argument attributed, removed.
  - `design@agent-skills@completeness-check-is-a-step-claim`: "the check the owner did not want
    lost" becomes "the completeness check"; the goal argument the head holds carries the rival's
    defeat. Kind: an owner's concern and approval cited as a ground, removed.
  - `design@agent-skills@pre-harvest-conformance`: "before the harvest on the owner's report: the
    design-record review cannot judge fairly ..." becomes "before the harvest: the design-record
    review cannot judge fairly ...", the judgement "often hard to do properly there" kept as the
    owner's report. Kind: an argument attributed as a report, the report kept.
  - `design@agent-skills@record-searched-before-the-work`, split, its sentences moved unchanged:
    `design@agent-skills@standing-entries-read-at-the-slice-audit`, what a slice's design audit lists of the standing
    entries and why its grounding reads none, and `design@agent-skills@no-search-before-other-work`, the absence of a
    search before other work; the head keeps one sentence pointing at each, and the sites that cite
    the absence, `path@agent-skills@docs/design/project-configuration.md` and
    `path@agent-skills@docs/design/reviews.md`, are re-pointed to `design@agent-skills@no-search-before-other-work`.
    Its sentence "The occasions are the owner's: ..." loses the attribution and keeps the "at least"
    floor, grounded on the goal the head cites (D3). Kind: a split that touches no word of the
    owner, and an intent cited as a ground.
  - `design@agent-skills@one-run-pass`, split: the session's verification of the report moves under
    `design@agent-skills@session-verifies-the-report`, with `rejected@agent-skills@session-rereads-every-draft`, and the
    head's title drops its clause on the reading after the run; the sites that cite the
    verification, audit-method.md and dispatching.md, are re-pointed. The two picks at forks cited
    "on the owner's word" are converted to the weak form, "which no goal ranks: the owner's ranking",
    with no costs added since the plan that carried them names none; "The shape is the owner's: ..."
    keeps its argument without the attribution. Kind: a split, forks' choices recorded with the
    provenance of their ranking, an argument attributed, removed.
  - `rejected@agent-skills@separate-bounded-problem-skill`: the sentences naming the owner as
    proposer and quoting the owner leave; the argument stays in the first sentence. Kind: a rejected
    design repaired in place.
  - `rejected@agent-skills@grounding-split-from-discussion`: "The owner raised it as a view to
    consider, uncertain, and withdrew it on the argument." leaves. Kind: a rejected design repaired
    in place.

  The drafts are in the session's scratch space and are not kept; this list is their record.
- **Claims**: each listed head conforms, and each head a split creates is judged by
  `agent@knowledge-architect-design-record-auditor` briefed to check, before step 1's commit; checked
  besides by `cargo klarch check`.
- **Fails alone on**: a conforming edit that changes a decision.

### Step 2: the bounded path in the design skill and the primer

- **Builds**: in `path@agent-skills@content/skills/design/SKILL.md`, the sections
  `skill@knowledge-architect-design@decision-authority` and `skill@knowledge-architect-design@bounded-work`
  rewritten to the decided design of the test, the bounded path, the decision met during work and
  the names; loop steps 1, 7 and 8, `skill@knowledge-architect-design@threads-and-states`,
  `skill@knowledge-architect-design@incumbent-evaluation` and the description re-pointed from the
  in-change path and bounded work to the bounded path. In `path@agent-skills@content/PRIMER.md`, the
  design skill's entry of `primer@installed-skills`, the coined terms, and the sentence of
  `primer@intent-and-claims` on decided and unbuilt design, rewritten as the row of
  `design@agent-skills@design-home-is-built-intent` says. The fragment
  `path@agent-skills@fragments/head-entry-tests.md`, which both texts include. The sections keep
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
  description, the fragments `three-homes.md` and `head-ground.md` with its `%%` comment, the
  in-change mentions of `head-shape.md`, `path@agent-skills@README.md`, and lines 24 and 25 of the
  decision-recording skill, rewritten as the row of `design@agent-skills@design-home-is-built-intent`
  says. The planning skill's sites are those of "What the work is" with those of the table "Reversed
  or rewritten". `path@agent-skills@fragments/head-ground.md` says that a full-path discussion's
  verbatim words stay in its committed transcripts, and that a bounded-path discussion's survive only
  as the commit message's attributions.
- **Claims**:
  - `grep -rniE "in-change" .claude/skills .claude/agents .claude/knowledge-architect .claude/workflows`
    returns nothing, and each line `grep -rniE "bounded work|bounded path"` returns over the same
    directories names the bounded path or the work it takes, checked by reading each hit;
  - the design-conformance reviewer's installed copy names the test's quotations and migration
    instructions among what it contests, checked by a reading;
  - the installed text names no other project, checked by
    `grep -rni thaum .claude/skills .claude/agents .claude/knowledge-architect .claude/workflows`
    returning nothing, and by a reading of each line
    `grep -rni thaum crates/agent-skills/content crates/agent-skills/fragments` returns, each in a
    `%%` comment, which the install strips. The crate README is out of this check: it is this
    repository's text, and line 75 names thaum as a project that uses the workflow.
- **Fails alone on**: a reviewer or a skill that still sends work to the in-change path.

### Step 4: older debts on the bounded path

- **Builds**: the touched-head rule of `path@agent-skills@fragments/head-shape.md` stated for each
  of its three cases: in every change no plan document plans, the bounded path's included, a
  touched head owes only what the change writes, moves or makes false, and each older debt opens an
  older-debt issue, of kind `deferred`, its trigger the next pass of the design-record axis; the
  removal clause as D2 rules; the full path's rule unchanged. The split rule of loop step 1 for code
  the bounded work only touches.
- **Claims**: the installed copies that deliver the fragment state the three cases as Builds says;
  the full path's rule is unchanged. Checked by a reading of each host's installed copy, the hosts found by
  `grep -rln "fragment:head-shape.md" crates/agent-skills/content`.
- **Fails alone on**: a bounded change that conforms an older debt, or leaves one with no issue.

The commit records why `issue@agent-skills@the-review-cost-counts-are-not-compared-yet` owes no
comparison here, as "The verdicts whose outcome changed something" says.

### Step 5: an audit acts on a finding an issue records

- **Builds**: `path@agent-skills@fragments/finding-outcomes.md`, its row "nothing" and the reasons to
  wait; point 4 of `skill@knowledge-architect-project-audit@audit-method` and the paragraph on a
  finding marked known in `skill@knowledge-architect-project-audit@agentic-workflow-axis`; the
  verifier's mark in the three auditor agents; in `path@agent-skills@content/agents/workflow-auditor.md`, the drafting
  instruction of lines 46 to 49 and the field of line 147, the drafter recording the issue's
  reference in a field `recorded-by` and `known` left to the verifier; the quotations of the row
  "nothing" and of point 4 in `issue@agent-skills@an-upstream-finding-stays-in-every-later-old-text-count`,
  and its mechanism, brought to the new rules. The audit's saved workflows do not change: they sum
  the field `known` each verifier returns.
- **Claims**:
  - every installed copy that delivers the outcome table names the reasons to wait, checked by
    `grep -rln "reason to wait" .claude/skills .claude/agents` returning the project-audit skill and the three auditor
    agents;
  - each auditor's verify brief marks known only a draft whose issue entry, read whole, holds a
    reason to wait, and the workflow auditor's drafter marks none known, checked by a reading of
    each agent;
  - the saved workflows are unchanged, checked by `git diff` over
    `path@agent-skills@content/workflows/` showing nothing.
- **Fails alone on**: an audit that repairs an issue deliberately waiting, or skips an older debt.

### Step 6: the umbrella principle and the workflow-wide expectation

- **Builds**: in the root's principles home, `register@principle`, the principle of "The umbrella
  principle", `**Constrains:**` `*`, and the principle of "Sessions end between pieces of work",
  `**Constrains:**` `*`, since it bounds what every Component builds, each written under
  `skill@knowledge-architect-decision-recording@principle-standard`, read whole, in the file of
  that home whose subject holds it.
- **Claims**: each principle passes the principle standard's deletion test and cites
  `principle@ask-by-reliance` where it states the distinction, checked by
  `agent@knowledge-architect-design-record-auditor` briefed to check, on each principle's text,
  before the step's commit; `cargo klarch check` passes.
- **Fails alone on**: a principle the auditor finds is a goal, a head or a list of members.

### Step 7: one principle per expectation of the design, setup and review sets

- **Builds**: one principle per bullet of the design skill's, the setup skill's and the review skill's sets of
  `skill@knowledge-architect-retrospective@expectation-sets`, in the root's principles home, each
  with its `**Constrains:**` list naming the Components it bounds, its argument stating what
  degrades where it does not hold, a fact about how the owner works attributed as the owner's report,
  and a citation of the umbrella principle; written under
  `skill@knowledge-architect-decision-recording@principle-standard`. Each relocates a decision the
  installed text already states and adds none.
- **Claims**: each principle passes the principle standard, checked by
  `agent@knowledge-architect-design-record-auditor` briefed to check, on each principle's text,
  before the step's commit (Q3); each bullet of the three sets has its principle, checked by a reading
  of the section against the principles home; `cargo klarch check` passes.
- **Fails alone on**: an expectation whose argument names nothing that degrades.

### Step 8: the expectations fragment

- **Builds**: `planned@agent-skills@fragments/expectation-sets.md`, holding the sets of
  `skill@knowledge-architect-retrospective@expectation-sets` and the workflow-wide expectation of
  "Sessions end between pieces of work", each argued from the side of an installing project, which
  holds none of this repository's principles; a placeholder line `{{fragment:expectation-sets.md}}`
  in the retrospective skill's section, in kind d of the intake's check, in place of its pointer and
  its instruction to read the section whole, in the agent-configuration skill's admission
  standard, and in `agent@knowledge-architect-agent-text-reviewer` beside its
  `{{fragment:admission-evidence.md}}`; a row of `FRAGMENT_HOSTS` in `path@agent-skills@src/lib.rs` naming the four installed
  copies; `path@agent-skills@fragments/admission-evidence.md`, lines 30 to 33, and the sections "What
  it expects of you" and "What the setup skill expects of you" of `path@agent-skills@README.md`,
  brought to the fragment and to the principles; the `%%` comments that cite
  `design@agent-skills@expectation-set-bounds-scope` updated with the text they explain. Then
  `cargo klarch install-agent-skills`.
- **Claims**: `cargo test -p knowledge-architect-agent-skills` passes, its tests holding the
  fragment's hosts; `grep -rl "The owner does not end a session in the middle of its work" .claude`
  returns the four hosts' installed copies and no other; the design skill's installed copy holds no
  expectation, checked by a reading.
- **Fails alone on**: a host that still reaches the sets by a pointer, or a fifth host.

### Step 9: the agent-configuration skill at design time

- **Builds**: the description of `path@agent-skills@content/skills/agent-configuration/SKILL.md` and
  its entry in `primer@installed-skills`, source `path@agent-skills@content/PRIMER.md`, gain the
  moment "when a design discussion decides what an agent-facing text will instruct". Then
  `cargo klarch install-agent-skills`.
- **Claims**: both installed copies name the moment, checked by
  `grep -rn "decides what an agent-facing text will instruct" .claude/skills/knowledge-architect-agent-configuration .claude/knowledge-architect`
  returning one line in each.
- **Fails alone on**: a design discussion on agent-facing text that does not load the skill.

### Step 10: the changelog entry

- **Builds**: entries in the `Next release` section of `path@agent-skills@CHANGELOG.md`, per
  `design@knowledge-architect@changelog-entries`, `design@knowledge-architect@entry-owning-component`
  and `design@knowledge-architect@versioning-policy`, read whole: the installed skills are the crate
  agent-skills' surface, so the entries go there alone. One **Workflow, patch** entry for the
  bounded path, its test and the paths' names, one for an audit acting on recorded findings, and one
for the expectations delivered as one fragment, with the agent-configuration skill loaded when a
design decides agent-facing text: a
  person watching agent sessions observes a requested change built with no plan document, an older
  debt opened as an issue, and an audit repairing a recorded finding. A **Migration** entry is owed
  only where a step renames a section slug of an installed skill, which a project's own text may
  cite; this spec keeps them. Then `cargo klarch index`, which writes the root CHANGELOG.md.
- **Claims**: `cargo klarch check` passes on the changelog's shape; the entries describe the net
  effect of steps 2 to 9, checked by a reading against "Decided design".
- **Fails alone on**: a check finding on the changelog.

### Step 11: the harvest

- **Builds**: every row of "Harvest", the losing alternatives of the second discussion judged at row
  2 with the others.
- **Claims**: each row is done, checked by `cargo klarch show` on each new or rewritten entry and by
  the review before the merge.
- **Fails alone on**: a harvest row left undone.

## Order rationale

- Step 1 before step 2: a head is conformed before the change that touches it.
- Step 2 before step 3: the other texts point at the bounded path the design skill defines.
- Step 3 before step 4: step 4 edits a fragment whose other mentions step 3 re-points.
- Step 4 before step 5: the older-debt issue's trigger is what step 5's audit acts on.
- Step 5 before step 6: the umbrella principle is written once the bounded path's text is built, so
  its first instance, F2's clause, is already withdrawn there.
- Step 6 before step 7: each expectation's principle cites the umbrella principle.
- Step 7 before step 8: the fragment delivers the decisions the principles hold.
- Step 8 before step 9: the trigger loads a standard that already holds the expectations.
- Step 9 before step 10: the changelog describes the net effect of steps 2 to 9.
- Step 10 before step 11: the harvest consumes the built text.

## Defaults awaiting the owner

### D1: a split issue graded `trigger-met` over code the bounded work changes stays open

Thread: `thread@bounded-path-by-scope@bounded-path-leaves-older-debts`. Default: the rule added at
assembly is dropped: such a split issue stays open, and the bounded path does not owe the split, in
the direction of the owner's argument of round 1 (`argument@bounded-path-by-scope@arg-4`). Rival:
the rule as assembled, a split the work needs landing as commits of the move alone before the work,
on the same branch, per `design@agent-skills@splits-planned-before-work`. Ruled: the owner approved
the default, after the plan reviews.

### D2: a removed reference touches a head, and owes what any touch owes

Thread: `thread@bounded-path-by-scope@bounded-path-leaves-older-debts`. Default: the clause of
`design@agent-skills@existing-heads-on-touch` that a removed reference touches the head keeps its
words, the owner's ranking; that touch, like any, owes only the statements the change writes, moves
or makes false. Rival: a removed reference owes the whole head's conformance, as today. The
touched-head issue's "What would close it" asks this word. Ruled: the owner approved the default,
after the plan reviews.

### D3: the occasions of the record search lose their attribution to the owner

Thread: `thread@bounded-path-by-scope@bounded-path-leaves-older-debts`, by step 1's conformance of a
head the work touches. Default: in `design@agent-skills@record-searched-before-the-work`, "The
occasions are the owner's" leaves, and the "at least" floor stays, grounded on
`goal@agents-work-without-drift`, which the head cites. Rival: the attribution kept. Ruled: the owner
approved the default, after the plan reviews.

## Harvest

| row | what it harvests | threads | home |
| --- | --- | --- | --- |
| 1a | the test, rewritten in place in `design@agent-skills@bounded-path-in-design`, whose slug still names its decision; its argument written without the attribution to the owner it holds today: `#bounded-work-test → bounded-path-in-design` | `thread@bounded-path-by-scope@bounded-work-test` | `register@agent-skills@design` |
| 1b | the one bounded path and its record in the commit message, rewritten from `design@agent-skills@in-change-path` under the slug `bounded-path-records-in-the-commit-message`, since the old slug names the losing rival; the old slug named beside the new reference; the names of the paths in the same head, since a name earns no head of its own: `#one-bounded-path → bounded-path-records-in-the-commit-message`, `#path-names → bounded-path-records-in-the-commit-message` | `thread@bounded-path-by-scope@one-bounded-path`, `thread@bounded-path-by-scope@path-names` | `register@agent-skills@design` |
| 1c | a new head, `bounded-work-found-unbounded-moves-to-the-full-path`, a slug that names the decision, not the case that stays as today: `#decision-met-in-planned-work → bounded-work-found-unbounded-moves-to-the-full-path` | `thread@bounded-path-by-scope@decision-met-in-planned-work` | `register@agent-skills@design` |
| 1d | `design@agent-skills@existing-heads-on-touch` rewritten in place: `#bounded-path-leaves-older-debts → existing-heads-on-touch` | `thread@bounded-path-by-scope@bounded-path-leaves-older-debts` | `register@agent-skills@design` |
| 1e | `design@agent-skills@audit-outcomes`, `design@agent-skills@audit-passes-repeat-while-the-count-falls` and `design@agent-skills@verifier-in-the-run` rewritten in place: `#audit-acts-on-recorded-findings → audit-outcomes` | `thread@bounded-path-by-scope@audit-acts-on-recorded-findings` | `register@agent-skills@design` |
| 1f | the other heads of the table "Reversed or rewritten", rewritten in place under the reversal check; the heads listed as touched, edited where their text names the old courses or the old audit outcome; the design home's index. Each head's title takes the points of the decision-record review on the thread titles, a title stating the rule with its limits and no account of the change | the threads of rows 1a to 1e | `register@agent-skills@design` |
| 2 | each losing alternative, judged by `skill@knowledge-architect-decision-recording@losing-alternatives`; the entry of the three conditions, where it is written, carries the evidence of W1 under Names, before row 5 narrows the misread issue, or the head of row 1a carries it; `rejected@agent-skills@separate-bounded-problem-skill`, whose doubt names the tripwire, judged on the tripwire's exit by reversal, and `rejected@agent-skills@grounding-split-from-discussion`, whose doubt this spec's commit re-points, rewritten or removed by the same tests, with no attribution to the owner; `rejected@agent-skills@conformance-in-the-harvest`, whose title says "as for a change no plan document plans", reworded | the threads of row 1 | `register@agent-skills@rejected` |
| 3 | the removal of `tripwire@agent-skills@a-shortcut-decision-earns-a-head`, its decision reversed; P1, P3 and P5 judged as tripwires by `skill@knowledge-architect-decision-recording@ruled-tripwires`, P3 and P5 against its condition 3; `tripwire@agent-skills@verifier-refutes-a-true-finding`, `tripwire@agent-skills@verifiers-wave-findings-through` and `tripwire@agent-skills@conforming-draft-wrong` read against the rewritten `design@agent-skills@verifier-in-the-run`; the commit message states every cause P1 to P6 with its outcome: P2 and P4 clauses of the design, P6 dropped on condition 3 | `thread@bounded-path-by-scope@bounded-work-test`, `thread@bounded-path-by-scope@bounded-path-leaves-older-debts`, `thread@bounded-path-by-scope@decision-met-in-planned-work` | `register@agent-skills@tripwire` |
| 4 | the commit message of step 4 reports no comparison for the review-cost counts, and that of step 11 reports `issue@agent-skills@the-review-does-not-ask-whether-items-are-cited-where-they-bear` left open | `thread@bounded-path-by-scope@bounded-path-leaves-older-debts` | the commit messages |
| 5 | the misread issue narrowed to the spec-merge rule, after row 2 carries the W1 evidence; the touched-head issue narrowed to the full path, its removal clause closed by D2; the issues that state the old courses as current, `issue@agent-skills@an-issue-s-re-entry-point-is-read-by-no-review`, `issue@agent-skills@a-deferred-trigger-brings-unrelated-work-into-a-design-at-a-bad-moment`, `issue@knowledge-architect@heads-stand-on-heads-they-do-not-cite` and `issue@agent-skills@the-application-judge-s-tripwire-reading-names-no-fact-against-the-standing-state-review`, reworded where they do; `issue@check@core-heads-bundle-decisions-with-many-citing-sites`, whose re-entry point rests on a touch conforming the bundle, reworded; `issue@agent-skills@a-tripwire-on-agent-behaviour-fires-where-this-project-cannot-see` re-pointed to the renamed slug; an issue that names a past in-change discussion keeps it | `thread@bounded-path-by-scope@spec-merge-timing`, `thread@bounded-path-by-scope@bounded-path-leaves-older-debts` | `register@agent-skills@issue`, `register@knowledge-architect@issue`, `register@check@issue` |
| 6 | the citations of this spec, in the misread issue and in `rejected@agent-skills@grounding-split-from-discussion`, rewritten so none dangles once the spec leaves | none | those entries |
| 7 | `design@agent-skills@expectation-set-bounds-scope` rewritten in place, the principles its decisions' home and the fragment its delivery; `design@agent-skills@shared-text-fragment` and `design@agent-skills@intake-skill-home` rewritten where they say the sets stay behind a pointer; `design@agent-skills@admission-rules-home` gaining the member a design discussion; `design@agent-skills@outcome-over-display`, `design@agent-skills@workflow-axis-finding-standard` and `design@agent-skills@intent-through-goals-not-overrule` read for the sets' home; `issue@agent-skills@expectation-sets-for-the-installed-skills` reworded where it names the sets' home; Q2 judged as a tripwire by `skill@knowledge-architect-decision-recording@ruled-tripwires`; the commit message states Q1 to Q3 with their outcomes. The principles themselves land in steps 6 and 7: `#workflow-designed-within-expectations`, `#sessions-end-between-pieces-of-work` and `#expectations-as-principles → register@principle` | `thread@bounded-path-by-scope@workflow-designed-within-expectations`, `thread@bounded-path-by-scope@expectations-as-principles`, `thread@bounded-path-by-scope@sessions-end-between-pieces-of-work`, `thread@bounded-path-by-scope@agent-config-loaded-when-designing-instructions`, `thread@bounded-path-by-scope@expectation-set-as-fragment` | `register@agent-skills@design`, `register@agent-skills@tripwire`, `register@agent-skills@issue` |

## Later consequences

- The merge of a spec apart from its work stays the misread issue's, narrowed: a later design
  discussion takes it.
- `issue@agent-skills@the-review-does-not-ask-whether-items-are-cited-where-they-bear` stays open
  for the next discussion on the review axes.
- The next pass of the design-record axis acts on the older-debt issues that changes no plan
  document plans open.
- The other installed skills gain expectation sets under
  `issue@agent-skills@expectation-sets-for-the-installed-skills`, each a principle and a part of the
  fragment.
- P1, P3, P5 and Q2, where the harvest keeps them, are read by the tripwire axis and the retrospectives.
