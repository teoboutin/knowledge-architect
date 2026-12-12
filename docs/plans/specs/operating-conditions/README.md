# Code is designed for the operating conditions its Component states, and an adversarial review's repairs stay inside them

## Status and audience

This spec is the plan of the work that bounds what a Component's code is designed for by the
operating conditions the Component states, ships that rule to target projects, has the design skill
open a thread on a work's operating conditions, and has the development skill triage the
adversarial review's failures against them. It leaves the repository when its work lands, as
`skill@knowledge-architect-plan-execution@plan-document-leaves` says.

- It is written for a session that did not witness the design discussion that produced it.
- Where it and a design home disagree on a point its section "What is already decided" does not
  list as reversed or rewritten, the design home wins, and the disagreement is a defect of this
  spec.
- Every name it uses is defined under Names or New names, or exists in the tree.
- Where the owner's word is awaited, `skill@knowledge-architect-plan-execution@working-a-slice` says
  what waits.
- The discussion spans one session, which begins at the owner's message opening with "I would like
  to discuss something about adversarial reviews." Its transcript is in
  [transcripts/1.txt](transcripts/1.txt), the generated lines of its record search in
  [search/discussion-1.txt](search/discussion-1.txt), and its threads and arguments in
  [deliberation](deliberation.md).
- This spec is merged alone, before its work begins, per
  `skill@knowledge-architect-planning@plan-reviews`; the work is one branch after it.

## How the work is done

By `skill@knowledge-architect-plan-execution`.

## Names

- **operating conditions**: the situations a Component's code is designed to work under, stated by
  the Component in one head of its design home. Always written in full: the bare word "conditions"
  names the conditions of a target project in `goal@serves-one-kind-of-project`.
- **operating conditions head**: the one head of a Component's design home that states its
  operating conditions. No Component has one when this work lands.
- **the floor**: what the code still owes outside its operating conditions, stated in the decided
  design `thread@operating-conditions@outside-floor`.
- **the admission test**: the test by which a situation is added to a Component's operating
  conditions, stated in the decided design `thread@operating-conditions@exclusion-admission`.
- **the triage**: the dispatcher's sorting of the adversarial review's failures, stated in the
  decided design `thread@operating-conditions@review-scope`.
- **a shipped tool**: a command of knowledge-architect that a target project runs: the checker's
  commands, `klarch history`, `klarch worktree`, `klarch init` and `klarch new-component`, and the
  hand mutation, `cargo x mutate`.
- **dispatcher**: the session that dispatched the adversarial reviewer and receives its report.

## What the work is

What exists today at each site the work touches:

- `principle@workflow-designed-within-expectations` (`path@knowledge-architect@docs/principles/the-record-and-the-workflow.md`)
  bounds the installed instructions and the checker's checks by expectations on how the owner
  drives the sessions and on a project's shape. Nothing bounds the situations a Component's code is
  designed for.
- `principle@a-tool-s-writes-lose-nothing-the-project-wrote` (`path@knowledge-architect@docs/principles/the-tools.md`)
  states no bound on the situations in which a tool's writes lose nothing.
- `agent@knowledge-architect-adversarial-reviewer`, from
  `path@agent-skills@content/agents/adversarial-reviewer.md`, attacks the scope its brief names and
  reports each survivor and each failure; its one rule on scope is "An input the code refuses is no
  finding; an input it accepts and mishandles is."
- `skill@knowledge-architect-development@code-review-axes`, from
  `path@agent-skills@content/skills/development/SKILL.md`, dispatches the adversarial axis at each
  checkpoint, scoped per `design@agent-skills@adversarial-scoping`, and says nothing of how its
  failures are sorted: they take the outcomes of
  `skill@knowledge-architect-review@what-review-leaves`, repaired, an issue, or nothing with the
  reason.
- The loop of `skill@knowledge-architect-design@discussion-loop`, from
  `path@agent-skills@content/skills/design/SKILL.md`, names no occasion to discuss the situations a
  work's code is designed for.
- The fragments of the installed text are files of `path@agent-skills@fragments/`; the test module of
  `path@agent-skills@src/lib.rs` lists each with its hosts in `FRAGMENT_HOSTS`, and its tests
  `every_fragment_has_a_row_of_hosts` and `each_fragment_has_its_hosts` fail where a fragment and its
  row disagree.

The evidence that the instructions are needed, per
`design@agent-skills@behaviour-additions-need-real-use`, is the owner's report in the discussion's
first message: in code with a large untrusted surface, the repairs an adversarial review asks lead
to special cases handled at several sites, slower code, and possibly less robust code in the
intended use. The measured instances are the holder heads of `history`, such as
`design@history@a-holder-reaches-the-commits-through-no-backup-ref`, which handle symbolic refs into
the backup prefix and locked worktrees whose directory was removed, and the rival guard recorded in
`design@history@reword-refuses-no-range-another-ref-points-into`, which would have refused every
reword of a branch reviewed in the pool. The mechanism, in one sentence: a review finding's outcomes
have no "outside the intended use", so each failure from an accepted input is repaired at the site
where it was found.

Outside the work:

- **No operating conditions head is written for any Component**, and no existing guard is removed:
  `thread@operating-conditions@existing-guards`. A guard outside a future operating conditions head leaves by the reversal of its
  head, when a change touches its code.
- **No setup step and no ask of a target project's own code**: whether a target project states
  operating conditions for its code is its own choice, `thread@operating-conditions@envelope-principle`.
- **The reviewer's scope**, `design@agent-skills@adversarial-scoping`, stays as it is: `thread@operating-conditions@review-scope`.
- `issue@agent-skills@whether-a-fragment-s-hosts-are-separate-sites-for-entry-test-2` stays open:
  the work writes no head that rests on its question, `thread@operating-conditions@shipping-form`.
- Two items met at the writing of this spec land on the work's branch in commits of their own, per
  `primer@met-outside-the-task`, since they bear on no decision of the work:
  - three defects of `design@agent-skills@shared-text-fragment` that the head auditor reported,
    added to the details of `issue@agent-skills@the-shared-text-fragment-head-bundles-its-members`,
    whose trigger reads the head whole: its member list says "five fragments by act" where
    `design@agent-skills@one-home-for-head-rules` names eight, and omits
    `path@agent-skills@fragments/principle-standard.md`; its count "about 35 tripwires" names no
    command and no corpus; and "from the start" tells how the fragment came to be;
  - an issue of `register@transcript@issue`: `cargo klarch transcript list` reports the attachment
    types `agent_ask_notice` and `critical_system_reminder`, met in other sessions of this
    project, as values it does not recognise.

## What is already decided

The decisions the design rests on and does not argue again:

- `principle@workflow-designed-within-expectations`: the sibling bound, on instructions and checks,
  kept as it is.
- `design@agent-skills@expectation-set-bounds-scope`: how the expectations ship, as one fragment
  hosted by the texts that apply it; the new fragment takes the same shape.
- `principle@ask-by-reliance` and the sentence on asks of
  `principle@workflow-designed-within-expectations`: an operating condition of a shipped tool is a
  situation and no ask, `thread@operating-conditions@guarantee-reading`.
- `principle@reviews-judge-by-the-writer-s-criteria`: the ground of the reviewer's reading of the
  operating conditions heads, `thread@operating-conditions@review-scope`.
- `principle@no-system-a-target-project-uses-is-excluded`: a limb of the admission test.
- `design@git@ref-writes-never-overwrite-another-writer`: a guard of one check at the one write
  site, the floor's model; unchanged, since no operating conditions head excludes the writer it
  argues from.
- `design@agent-skills@default-code-shape`: the shape of which `thread@operating-conditions@plan-then-write` is an instance.
- `design@check@fixes-after-a-full-check` and `design@create@init-asks-no-confirmation`: built
  instances of `thread@operating-conditions@plan-then-write`.
- `design@check@fix-exit-code-after-a-write`: an observed failed write is still reported, a clause of
  the floor.
- `design@agent-skills@host-lists-are-the-session-s`: the fragment's hosts are the session's choice,
  reported under "Decided".
- `design@agent-skills@shipped-text-cites-no-entry`: the fragment cites no entry of this repository.
- `design@knowledge-architect@skill-change-is-a-patch`: the class of the changelog entry.

The decisions the work rewrites, with every text that cites them:

- `principle@a-tool-s-writes-lose-nothing-the-project-wrote` gains one sentence: it holds within the
  operating conditions the writing Component states. No Component states any when the work lands,
  so no member of the rule's list changes. Its citing texts, as `cargo klarch show` lists them,
  cite the rule and not its scope, so none is repaired; the harvest step reads each line again:
  `register@create@design`, `register@create@rejected`, `path@create@src/command.rs`,
  `register@git@design`, `register@history@design`, `path@history@src/replay.rs`,
  `path@history@tests/replay.rs`, `path@model@docs/design/changelogs.md`,
  `path@model@src/changelogs/refusal.rs`, `path@model@src/tree.rs`, `register@mutate@design`,
  `register@worktree-pool@design`, `path@knowledge-architect@docs/design/reaching-main.md`, the
  issues `issue@create@init-outside-a-worktree-deletes-an-owned-file-silently`,
  `issue@history@the-printed-undo-overwrites-an-ignored-file`,
  `issue@mutate@a-repeated-text-cannot-be-replaced-at-one-of-its-occurrences` and
  `issue@worktree-pool@a-free-slot-whose-tracked-files-differ-from-its-head-is-never-cleaned`, and
  `milestone@plans@history-commands`.

The heads the work or its harvest touches without reversing or rewriting them, drawn from
`cargo klarch show` on each decision the work changes and the citing heads it lists:

- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`, which the work also rewrites above.
- `design@agent-skills@adversarial-scoping`: the reviewer's brief gains the operating conditions
  heads of the Component under attack; the scope stays.

`design@agent-skills@shared-text-fragment` is not touched: the new fragment is a member its argument
covers, and its source's `%%` comment cites the head, as
`path@agent-skills@fragments/default-code-shape.md` does; the head's list is not edited. The head's
bundling is `issue@agent-skills@the-shared-text-fragment-head-bundles-its-members`, which the owner
deferred to the next pass of the design-record axis of
`skill@knowledge-architect-project-audit`, and the work keeps that deferral.

`agent@knowledge-architect-design-record-auditor`, dispatched as a drafter at the writing of this
spec, found both touched heads non-conformant; step 0 brings them to the rules before a step writes
into them:

- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`: two bullets of "What the rule admits
  today", the slot bullet and the `worktree feature` bullet, restate clause by clause the shapes of
  `worktree-pool` heads, against "A principle describes no single built shape"; each is cut to the
  member and the kind of its write, every reference kept. The sentence "`init` removes it today and
  lists it as `fixed: removed`, against the rule" states the code's current state; it is dropped,
  the conflict and the pointer to `issue@create@init-outside-a-worktree-deletes-an-owned-file-silently`
  kept.
- `design@agent-skills@adversarial-scoping`: its title omits the decision its body argues, no cap on
  the reviewer's running time; it is retitled "An adversarial reviewer's running time is bounded by
  its scope and by the tests it picks, never by a cap", slug unchanged. Its choice that the reviewer
  picks its own mutations, with a brief that says nothing of what to find, is a decision of its own
  whose rival's defeat the head does not state ("The author mutated what each claim is about; the
  survivors sit next to it", stated in the agent alone); it moves to a new head after it in
  `path@agent-skills@docs/design/reviews.md`, id `adversarial-reviewer-chooses-its-mutations`. Its
  attribution is restored to the owner's report, R6 of the milestone `development-and-components`, which left the tree,
  as the commit "[plans] The milestone of the installed development skill, its review axes and the component skill" holds it: several reviewers, each on a smaller scoped set of the changes, told to run
  partial tests; and the reason of the wider-suite run is stated: a test outside the narrow run can
  catch the mutant.

The record search of the discussion: [search/discussion-1.txt](search/discussion-1.txt).

## Criteria

### No instruction for a case judgement handles well enough `##only-needed-instructions-criterion`

Binding, from `goal@only-needed-instructions`. Met: `thread@operating-conditions@target-projects` opens the conditions thread
only for code that reads or writes state another actor can change; `thread@operating-conditions@shipping-form` states the
triage at one site; no setup step.

### Inside the operating conditions, nothing a tool guaranteed is lost `##no-loss-inside-the-conditions`

Binding, from `goal@agents-work-without-drift`. Met: `thread@operating-conditions@outside-floor` changes nothing inside the
operating conditions; `thread@operating-conditions@existing-guards` removes a guard only by a reversal.

### A tool's writes lose nothing the project wrote, within the stated operating conditions `##lose-nothing-holds-within`

Binding, from `principle@a-tool-s-writes-lose-nothing-the-project-wrote`, a presumption. Met:
`thread@operating-conditions@envelope-principle` gives it one sentence; `thread@operating-conditions@existing-guards` keeps every guard it lists.

### An ask has one of the two sources of `principle@ask-by-reliance` `##asks-by-reliance-criterion`

Binding, from `principle@ask-by-reliance`. Met: `thread@operating-conditions@guarantee-reading`; `thread@operating-conditions@target-projects` asks
nothing of a target project's own code.

### A reviewer judges by the writer's criteria `##writer-s-criteria`

Binding, from `principle@reviews-judge-by-the-writer-s-criteria`. Met: `thread@operating-conditions@review-scope`.

### No system a target project uses is excluded `##no-system-excluded-criterion`

Binding, from `principle@no-system-a-target-project-uses-is-excluded`. Met: `thread@operating-conditions@exclusion-admission`.

### A guard kept outside the operating conditions costs one check at a site that already performs the operation `##one-check-guard`

Weighed, stated in the discussion. Met: `thread@operating-conditions@outside-floor`.

## New names, in one place

```text
crates/agent-skills/fragments/operating-conditions.md   new fragment: the rule, the floor, the
                                                       admission test, the centralise rule's design half
FRAGMENT_HOSTS (crates/agent-skills/src/lib.rs)        existing: gains the row of the new fragment
{{slug:operating-conditions}}                          new section slug, in the design skill and in
                                                       the development skill, hosting the fragment
"Outside the stated operating conditions"              new heading of the adversarial reviewer's report
code-designed-for-its-operating-conditions             new principle id, in docs/principles/the-tools.md
```

## Decided design

### `thread@operating-conditions@envelope-principle`: code is designed for the operating conditions its Component states

A new principle in `register@principle`, in `path@knowledge-architect@docs/principles/the-tools.md`,
under a new section "The situations code is designed for", id
`code-designed-for-its-operating-conditions`, `**Constrains:**` `*`. Its rule:

> Code is designed for the operating conditions its Component states, where it states any. A
> failure that only a situation outside them produces is no defect, and a repair that serves only
> such a situation is not made.

- Whether a project states operating conditions, and which, is the project's choice; with none
  stated, every situation is in scope, as before the work.
- It ships to target projects, in the fragment of `thread@operating-conditions@shipping-form`.
- Its argument is the one `principle@workflow-designed-within-expectations` makes for instructions
  and checks, carried to code: the situations an adversary, an environment or a concurrent actor
  can create have no limit, so without a bound the repairs grow with each one found.
- The example it cites is `thread@operating-conditions@plan-then-write`.
- It cites `principle@workflow-designed-within-expectations` as its sibling, and keeps the two
  bounds apart: the expectations bound instructions and checks by the owner's behaviour and the
  project's shape; operating conditions bound code by the situations it runs in.
- Nearest rival: widening `principle@workflow-designed-within-expectations` to code. Defeated: that
  principle's expectations ship as a scope test for edits of the installed text and describe the
  owner; operating conditions differ per Component and bound code.

`principle@a-tool-s-writes-lose-nothing-the-project-wrote` gains one sentence: the rule holds within
the operating conditions the writing Component states, per the new principle.

### `thread@operating-conditions@envelope-home`: one operating conditions head per Component

Each Component states its operating conditions in one head of its design home, written when a
design or a triage first needs it, and only where an entry test of
`skill@knowledge-architect-decision-recording@what-earns-a-head` admits it. No head of the root
states a condition shared by every tool.

- Nearest rival: a root head with the shared condition "while a command runs, no other process
  writes the refs, the index or the files it reads or writes". Defeated by the record search: the
  worktree pool exists for concurrent agents (`design@worktree-pool@slot-lease`); `mutate` keeps an
  edit made during its run (`design@mutate@restore-by-comparison`) and a later run safe against a
  stray command (`design@mutate@hard-kill-leaves-the-command`); agents share one tree on disjoint
  files (`issue@agent-skills@how-parallel-work-is-partitioned-among-agents`). A shared condition with
  one exception per tool is the per-Component shape written in one place, and it states bounds for
  Components no design or triage needed.
- Rival: one principle per condition. Defeated: a condition means something to one Component.

### `thread@operating-conditions@static-versus-concurrent`: decided per Component

The principle draws no line between a concurrent actor during a run and an unusual state that
exists before it. Each Component decides it in its operating conditions head. A static case is
usually covered by one refusal before the first write, which the floor keeps.

### `thread@operating-conditions@outside-floor`: what is still owed outside the operating conditions

- No correct result, no recovery and no cleanup is owed.
- A guard is kept, or added, only where it is one check at a site that already performs the
  operation: a compare-and-swap of a ref, one read of every destination before a batch of writes.
- A guard that needs special cases at more than one site, or an extra pass over the state, is not
  owed.
- A failure the code itself observes is still reported, by the exit code its command owes, as
  `design@check@fix-exit-code-after-a-write` does for a failed write: what is not owed is the
  detection of a situation the code cannot see.
- Nearest rival: "outside, nothing at all". Defeated: it drops the compare-and-swap, which costs the
  same call as a plain write, and gains nothing.

### `thread@operating-conditions@centralize-or-issue`: one site, or a design issue

- At design, where the operating conditions leave a case the code would handle at several sites,
  the discussion looks for a shape that handles it at one site; `thread@operating-conditions@plan-then-write` is the example.
- At review, a failure inside the operating conditions whose repair does not fit one site becomes an
  issue, per `skill@knowledge-architect-issue-tracking`: of kind `design` where the centralising
  shape is still to be designed, and `todo` where it is known, per
  `design@agent-skills@undesigned-work-is-an-issue`. Its "What would close it" names the
  centralising shape, and its re-entry point is the next design whose work writes the
  handling of that case. The re-entry point does not name "the next design of that code", which any
  edit meets, per `issue@agent-skills@a-deferred-trigger-brings-unrelated-work-into-a-design-at-a-bad-moment`.
- Where the centralising shape moves code between modules, it is a split, weighed as
  `design@agent-skills@moving-unwritten-code-is-a-split` says.
- In this repository, the one site of a guard or of a centralising shape that is an operation in
  git's terms is the `git` library, per `principle@an-operation-in-git-s-terms-is-the-library-s`.
- The design half is in the fragment, which both skills host; the review half, with the triage
  table, is in the development skill alone, since the design skill applies no triage.
- Nearest rival: repairing in place at every site, the shape the owner's report describes.

### `thread@operating-conditions@plan-then-write`: the principle's example

Pure functions return each write as a path and its bytes; one check of every destination; then
every write. A concurrent writer during the writes leaves a state not cleaned up, outside the
operating conditions. It is an instance of `design@agent-skills@default-code-shape`, and the
principle cites it as an example, never as an instruction of its own;
`design@check@fixes-after-a-full-check` is a built instance.

### `thread@operating-conditions@review-scope`: the reviewer reads the operating conditions and labels; the dispatcher triages

- The adversarial reviewer's brief names the operating conditions heads of the Component under
  attack, where it has one. The reviewer's scope is unchanged: it attacks everywhere.
- A failure that needs a situation an operating conditions head excludes goes in one line under the
  report's heading "Outside the stated operating conditions", naming the head, with no work on its
  reproduction beyond what found it.
- The dispatcher triages each failure:

| the failure needs | outcome |
| --- | --- |
| a situation inside the operating conditions, with a repair at one site | repaired |
| a situation inside, where the repair needs more than one site | a `design` issue, per `thread@operating-conditions@centralize-or-issue` |
| a situation an operating conditions head excludes | nothing, citing the head, once the dispatcher has checked that the exclusion still matches the intended use; where it does not, the head is reversed |
| a situation no operating conditions head covers | repaired, or the situation is added to the operating conditions by the admission test |

- The triage is stated in the development skill alone, in its section on the review axes for code,
  with its reason in a `%%` comment beside it: it has one site.
- Ground: `principle@reviews-judge-by-the-writer-s-criteria`: a reviewer that does not know the
  writer's operating conditions reports, as findings, failures the writer's criteria exclude, and the
  next round raises them again.
- Rival: the reviewer forbidden to attack outside the operating conditions. Defeated by the owner's
  argument, which the owner gave as not certain, that a real defect could be found there, and that a
  head can exclude a case meant to be covered; and by the session's, that only a report of such a
  failure shows either.
- Rival: the reviewer not told, the dispatcher alone labelling. Defeated by the principle above.

### `thread@operating-conditions@exclusion-admission`: when a situation is added to the operating conditions

A situation is added to a Component's operating conditions where both hold:

1. it is outside the intended use; a situation that a system a target project uses produces in
   ordinary use is never outside it, per `principle@no-system-a-target-project-uses-is-excluded`;
2. covering it needs handling at more than one site, or an extra pass over the state.

The session argues such an exclusion and records it in the operating conditions head. Where one
limb holds and the other does not, and no goal or decision ranks repairing against excluding, the
choice is a fork for the owner; where one ranks them, it is argued, per
`issue@agent-skills@texts-send-the-owner-more-than-the-closed-list`.

- A situation an actor reaches through an input the code accepts is excluded only where the
  operating conditions head argues the exclusion against `design@agent-skills@no-security-axis`,
  whose ground is that the adversarial axis covers every accepted input.
- It mirrors the admission test of `principle@workflow-designed-within-expectations`.
- Rival: every exclusion put to the owner. Defeated: it spends a ruling on each finding the test
  settles.

### `thread@operating-conditions@target-projects`: when operating conditions enter a project

- **At design.** The design skill's loop, at step 2, opens a thread on the work's operating
  conditions where the work's code reads or writes state another actor can change: files, git
  refs, processes, the network. The thread opens the question and fixes no answer, per
  `design@agent-skills@structure-the-flow`. Pure code opens none.
- **At triage.** A failure the adversarial review reports can add a situation to the operating
  conditions, by the admission test.
- Stating operating conditions stays optional: no setup step, and no ask of a target project's own
  code.
- Rival: a thread in every design discussion. Defeated: for pure code it bounds nothing.
- Rival: a setup step asking each Component's operating conditions. Defeated: it asks the owner
  before any case is met.

### `thread@operating-conditions@shipping-form`: one fragment, hosted by the design and development skills

- `planned@agent-skills@fragments/operating-conditions.md` holds the principle's rule, the floor, the
  admission test and the design half of the centralise rule, citing no entry, per
  `design@agent-skills@shipped-text-cites-no-entry`. It is hosted by
  `skill@knowledge-architect-design` and `skill@knowledge-architect-development`, each in a section
  `{{slug:operating-conditions}}`: the design skill applies it in the conditions thread, the
  development skill at the triage. Each applies the whole fragment, per
  `design@agent-skills@shared-text-fragment`.
- The triage table and the review half of the centralise rule are in the development skill alone.
- `FRAGMENT_HOSTS` gains the row of the fragment and its two hosts.
- The fragment is a member that the argument of `design@agent-skills@shared-text-fragment` covers,
  recorded by the `%%` comment of its source citing the head; the head's text is not edited, and no
  new head of the agent-skills design home is written.
- Rival: the principle in the primer. Defeated: every session would load it, and most never design
  such code or triage such a finding, the size cost `primer@where-knowledge-goes` counts.
- Rival: one host and a pointer from the other. Defeated: the pointer is followed at the moment of
  the triage, the cost the same section counts.

### `thread@operating-conditions@existing-guards`: no sweep

No operating conditions head is written by this work, and no guard is removed. A guard outside a
future operating conditions head is reversed through its head when a change touches its code,
citing that operating conditions head.

### `thread@operating-conditions@guarantee-reading`: an operating condition of a shipped tool, in knowledge-architect

In this repository alone, an operating condition of a shipped tool is argued by the tool's
operating conditions head, which reaches the owner under "Decided" as every decision of the agents
does, and the tool's README lists it among what a user must respect. It is a situation, and no
ask: the sentence of `principle@workflow-designed-within-expectations` "An expectation is no ask of
`principle@ask-by-reliance`: an ask is a property of a target project that the setup skill lists and
verifies, and an expectation is a situation that no check can verify" holds of it, since no check
verifies that no other process writes a tool's refs. The owner's ruling at L517, transcript 1,
declined A′, a reservation to the owner's word, which needed a goal change or a reversal; the
label "second-source ask" was the session's reading of `principle@ask-by-reliance`, which the owner
confirmed, and it gives way to that sentence, per `primer@owner-word-premise`. A searcher's verdict
named the sentence before the ruling, and the session missed it. This paragraph
goes in the new principle's text, not in the fragment: the fragment ships to target projects,
whose own code's operating conditions are their own.

## Mapping tables

The work needs none.

## Losing alternatives

- Widening `principle@workflow-designed-within-expectations` to code: lost to `thread@operating-conditions@envelope-principle`.
- One principle per condition: lost to `thread@operating-conditions@envelope-home`.
- A root head with a condition shared by every tool: lost to `thread@operating-conditions@envelope-home`, on the record search.
- A line between static and concurrent cases in the principle: lost to `thread@operating-conditions@static-versus-concurrent`,
  on the owner's word that no answer applies globally.
- Nothing owed outside the operating conditions: lost to `thread@operating-conditions@outside-floor`.
- Repairing in place at every site: lost to `thread@operating-conditions@centralize-or-issue`.
- A re-entry point at "the next design of that code": lost to `thread@operating-conditions@centralize-or-issue`.
- Plan-then-write as an instruction of its own: lost to `thread@operating-conditions@plan-then-write`.
- The reviewer forbidden to attack outside the operating conditions: lost to `thread@operating-conditions@review-scope`, on the
  owner's argument.
- The reviewer not told, the dispatcher alone labelling: lost to `thread@operating-conditions@review-scope`, on
  `principle@reviews-judge-by-the-writer-s-criteria`.
- Every exclusion put to the owner: lost to `thread@operating-conditions@exclusion-admission`.
- A conditions thread in every design discussion: lost to `thread@operating-conditions@target-projects`.
- A setup step asking each Component's operating conditions: lost to `thread@operating-conditions@target-projects`.
- The principle in the primer; one host and a pointer: lost to `thread@operating-conditions@shipping-form`.
- A new agent-skills head recording the hosts and the triage: lost to `thread@operating-conditions@shipping-form`.
- A sweep of existing guards now: lost to `thread@operating-conditions@existing-guards`.
- Each operating condition of a shipped tool reserved to the owner (A′): lost to `thread@operating-conditions@guarantee-reading`,
  on the owner's ruling.

## Readings

The work reads no external specification.

## Premortem

| cause | thread it stresses | verdict |
| --- | --- | --- |
| Exclusions become an escape from real defects: a failure inside the intended use is excluded | `thread@operating-conditions@exclusion-admission` | named as a cause for the harvest to judge as a tripwire |
| The reviewer, told the operating conditions, stops attacking outside them | `thread@operating-conditions@review-scope` | named as a cause for the harvest to judge as a tripwire |
| The design skill's trigger matches nearly every tool, and the conditions thread is answered by rote | `thread@operating-conditions@target-projects` | named as a cause for the harvest to judge as a tripwire |
| The `design` issues of `thread@operating-conditions@centralize-or-issue` are never re-entered | `thread@operating-conditions@centralize-or-issue` | named as a cause for the harvest to judge, beside `issue@agent-skills@a-split-issue-met-by-bounded-work-is-weighed-by-no-work` |
| An operating condition of a shipped tool, listed in its README, never reaches an adopter | `thread@operating-conditions@guarantee-reading` | named as a cause, beside `issue@knowledge-architect@the-target-project-and-its-asks-are-stated-to-no-adopter` |
| The fragment's admission test drifts from the expectations principle's test | `thread@operating-conditions@shipping-form`, `thread@operating-conditions@envelope-principle` | named as a cause for the harvest to judge as a tripwire |

## Acceptance criteria

None: the work builds installed text and records, and no cause has an observable that only the
built code shows.

## Implementation sequence

### Step 0: the touched heads brought to the rules

Builds: the conforming edits of `principle@a-tool-s-writes-lose-nothing-the-project-wrote` and of
`design@agent-skills@adversarial-scoping` that "What is already decided" lists, and the new head
`adversarial-reviewer-chooses-its-mutations`; each head the step creates or retitles is judged alone
by `agent@knowledge-architect-design-record-auditor`, briefed to check, before the step's commit.
The edits write no new argument and change no word of the owner.

Claims: `cargo klarch check` passes; the auditor briefed to check finds each created or retitled head
conformant.
Fails alone on: a finding of that auditor.

### Step 1: the principle

Builds: the principle `code-designed-for-its-operating-conditions` in
`path@knowledge-architect@docs/principles/the-tools.md`, with the paragraph of `thread@operating-conditions@guarantee-reading`, and the sentence added to `principle@a-tool-s-writes-lose-nothing-the-project-wrote`.

Claims: `cargo klarch check` passes with the new principle, whose `**Constrains:**` list is `*`.
Fails alone on: a finding of `cargo klarch check` on the principles home.

### Step 2: the fragment and its hosts

Builds: `planned@agent-skills@fragments/operating-conditions.md`; the section
`{{slug:operating-conditions}}` of the design skill and of the development skill, each hosting it;
the thread of `thread@operating-conditions@target-projects` at step 2 of the design skill's loop; the row of `FRAGMENT_HOSTS`;
the fragment source's `%%` comment citing `design@agent-skills@shared-text-fragment`;
`cargo klarch install-agent-skills`.

Claims: `each_fragment_has_its_hosts` and `every_fragment_has_a_row_of_hosts` pass with the row,
and one of them fails with the row removed, shown with `cargo x mutate`.
Fails alone on: a failure of those tests, or of `cargo klarch check` on the installed copies.

### Step 3: the triage and the reviewer

Builds: the triage table and the brief's operating conditions heads in
`skill@knowledge-architect-development@code-review-axes`; the reading of the operating conditions
heads and the heading "Outside the stated operating conditions" in
`agent@knowledge-architect-adversarial-reviewer`; the sentence of
`design@agent-skills@adversarial-scoping` that the brief names the operating conditions heads;
`cargo klarch install-agent-skills`.

Claims: the agent-text axis of the review finds each added statement admitted by
`skill@knowledge-architect-agent-configuration@admission-standard`; the net count of instructions is
reported to the owner, per `design@agent-skills@instruction-count-reported-to-the-owner`.
Fails alone on: a finding of the agent-text reviewer on the development skill or the reviewer.

### Step 4: the changelog and the harvest

Builds: the entry of the `Next release` section of `path@agent-skills@CHANGELOG.md`, a patch per
`design@knowledge-architect@skill-change-is-a-patch`; `cargo klarch index`; the harvest below.

Claims: `cargo klarch check` passes; `cargo x gates` passes.
Fails alone on: the changelog's shape finding, or a gate.

## Order rationale

- Step 0 before step 1: a step writes only into heads that already conform, per
  `skill@knowledge-architect-planning@cutting-steps-and-slices`.
- Step 1 before step 2: the fragment states the principle's rule, so the rule's home lands first.
- Step 2 before step 3: the triage applies the fragment the development skill hosts.
- Step 3 before step 4: the changelog entry and the harvest describe the whole text that ships.

## Defaults awaiting the owner

None.

## Harvest

| what | thread | home | mapping |
| --- | --- | --- | --- |
| the principle | `thread@operating-conditions@envelope-principle`, `thread@operating-conditions@static-versus-concurrent`, `thread@operating-conditions@outside-floor`, `thread@operating-conditions@centralize-or-issue`, `thread@operating-conditions@plan-then-write`, `thread@operating-conditions@exclusion-admission`, `thread@operating-conditions@envelope-home`, `thread@operating-conditions@guarantee-reading` | `register@principle`, one new entry | #envelope-principle -> the new principle; #static-versus-concurrent, #outside-floor, #centralize-or-issue, #plan-then-write, #exclusion-admission, #envelope-home, #guarantee-reading -> paragraphs of it |
| the bound of the lose-nothing rule | `thread@operating-conditions@envelope-principle` | `principle@a-tool-s-writes-lose-nothing-the-project-wrote`, one sentence | |
| the fragment and its hosts | `thread@operating-conditions@shipping-form` | the `%%` comment of the fragment's source, citing `design@agent-skills@shared-text-fragment`, whose text is unchanged | |
| the reviewer's reading | `thread@operating-conditions@review-scope` | `design@agent-skills@adversarial-scoping`, touched | |
| the triage, the conditions thread | `thread@operating-conditions@review-scope`, `thread@operating-conditions@target-projects` | a `%%` comment at each site, and the commit message | |
| no sweep | `thread@operating-conditions@existing-guards` | the commit message | |
| the premortem's causes | each named above | judged at the harvest by `skill@knowledge-architect-decision-recording@ruled-tripwires`: a tripwire of `register@agent-skills@tripwire` or of `register@knowledge-architect@tripwire`, or dropped with its reason | |

Whether each group passes an entry test is judged at the harvest, by the partition step of
`skill@knowledge-architect-planning@spec-contents`.

## Later consequences

- The first design or triage that needs a Component's operating conditions writes its
  operating conditions head, and, for a shipped tool, lists them in its README.
- A guard of `history`, `git`, `create`, `mutate` or `worktree-pool` that such a head excludes is
  reversed when a change touches its code.
