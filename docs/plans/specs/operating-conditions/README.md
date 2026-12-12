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
- **inside the operating conditions**: a situation that no operating conditions head of the
  Component excludes. In a Component with no such head, every situation is inside.
- **intended use**: the uses the project's goals serve. In this repository, the intended use of a
  shipped tool is every use a target project may make of it under the conditions and the asks of
  `goal@serves-one-kind-of-project`; that no current target project makes a use is no ground to
  hold it outside, per that goal's last paragraph.
- **the floor**: what the code still owes outside its operating conditions, stated in the decided
  design of `thread@operating-conditions@outside-floor`.
- **the admission test**: the test by which a situation is added to a Component's operating
  conditions, stated in the decided design of `thread@operating-conditions@exclusion-admission`.
- **the centralise rule**: the rule of `thread@operating-conditions@centralize-or-issue`. Its design
  half: a case the code would handle at several sites gets a shape that handles it at one site. Its
  review half: a failure whose repair fits no one site becomes a `design` issue.
- **the conditions thread**: the thread a design discussion opens on its work's operating
  conditions, `thread@operating-conditions@target-projects`.
- **the triage**: the dispatcher's sorting of the adversarial review's failures, stated in the
  decided design of `thread@operating-conditions@review-scope`.
- **a shipped tool**: a command or a library of knowledge-architect that a target project runs,
  such as the checker's commands, `klarch history`, `klarch worktree`, `klarch transcript`,
  `klarch worklist`, `klarch init`, `klarch new-component`, the hand mutation `cargo x mutate` and
  the gates of `cargo x gates`, both through the maintenance crate a target project holds.
- **dispatcher**: the session that dispatched the adversarial reviewer and receives its report.
- **the head auditor**: `agent@knowledge-architect-design-record-auditor`, dispatched as a drafter
  on the heads the work touches at the writing of this spec.

## What the work is

What exists today at each site the work touches:

- `principle@workflow-designed-within-expectations` (`path@knowledge-architect@docs/principles/the-record-and-the-workflow.md`)
  bounds the installed instructions and the checker's checks by expectations on how the owner
  drives the sessions and on a project's shape. Nothing bounds the situations the code of a
  Component is designed to run in.
- `principle@a-tool-s-writes-lose-nothing-the-project-wrote` (`path@knowledge-architect@docs/principles/the-tools.md`)
  states no bound on the situations in which a tool's writes lose nothing.
- `agent@knowledge-architect-adversarial-reviewer`, from
  `path@agent-skills@content/agents/adversarial-reviewer.md`, attacks the scope its brief names and
  reports each survivor and each failure; its rule on which inputs make a finding is "An input the
  code refuses is no finding; an input it accepts and mishandles is." Its section
  `{{slug:how-to-report-adversarial}}` has it return a numbered list, then the attacks that found
  nothing, then what it met outside its scope.
- `skill@knowledge-architect-development@code-review-axes`, from
  `path@agent-skills@content/skills/development/SKILL.md`, dispatches the adversarial axis at each
  checkpoint, scoped per `design@agent-skills@adversarial-scoping`, each brief saying "nothing of
  what to find", and says nothing of how its failures are sorted: they take the outcomes of
  `skill@knowledge-architect-review@what-review-leaves`, repaired, an issue, or nothing with the
  reason.
- The loop of `skill@knowledge-architect-design@discussion-loop`, from
  `path@agent-skills@content/skills/design/SKILL.md`, names no occasion to discuss the situations a
  work's code is designed for; its step 2 is "Name the criteria".
- `skill@knowledge-architect-setup@asks-of-a-project` lists each ask of `principle@ask-by-reliance`,
  per `design@agent-skills@asks-stated-in-installed-text`.
- The fragments of the installed text are files of `path@agent-skills@fragments/`; the test module of
  `path@agent-skills@src/lib.rs` lists each with its hosts in `FRAGMENT_HOSTS`, and three tests read
  that list: `every_fragment_has_a_row_of_hosts` and `each_fragment_has_its_hosts` fail where a
  fragment and its row disagree, and `no_fragment_line_ships_outside_its_hosts` fails where a
  fragment's line ships outside its hosts.
- `design@agent-skills@shared-text-fragment` lists the fragments of the installed text; its list
  names five fragments of the rules on heads where `design@agent-skills@one-home-for-head-rules`
  names eight, and omits `path@agent-skills@fragments/principle-standard.md`, whose comment names the
  head as its delivery.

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
  `thread@operating-conditions@existing-guards`. A guard outside a future operating conditions head
  leaves by the reversal of its head, when a change touches its code.
- **No setup step and no ask of a target project's own code**: whether a target project states
  operating conditions for its code is its own choice, `thread@operating-conditions@envelope-principle`.
- **The reviewer's scope**, `design@agent-skills@adversarial-scoping`, stays as it is: the reviewer
  attacks everywhere, `thread@operating-conditions@review-scope`.
- **The bundling of `design@agent-skills@shared-text-fragment`**, which an issue recorded until
  the commit "[agent-skills] The head on a shared text fragment states the rule alone: its list of
  fragments leaves, and each fragment's own argument goes to the head of that fragment" closed it,
  stays deferred on
  the owner's word, to the next pass of the design-record axis of
  `skill@knowledge-architect-project-audit`; step 0 conforms the head's other defects only.
- `issue@agent-skills@whether-a-fragment-s-hosts-are-separate-sites-for-entry-test-2` stays open:
  the work writes no head that rests on its question, `thread@operating-conditions@shipping-form`.

## What is already decided

The decisions the design rests on and does not argue again:

- `principle@workflow-designed-within-expectations`: the sibling bound, on instructions and checks,
  kept as it is.
- `design@agent-skills@expectation-set-bounds-scope`: how the expectations ship, as one fragment
  hosted by the texts that apply it; the new fragment takes the same shape.
- `principle@ask-by-reliance`: an operating condition of a shipped tool is an ask of its second
  source, `thread@operating-conditions@guarantee-reading`.
- `design@agent-skills@asks-stated-in-installed-text`: the setup skill lists each ask, so it lists
  each operating condition of a shipped tool once a head states one.
- `principle@reviews-judge-by-the-writer-s-criteria`: the ground of the reviewer's reading of the
  operating conditions heads, `thread@operating-conditions@review-scope`.
- `principle@no-system-a-target-project-uses-is-excluded`: a limb of the admission test.
- `design@git@ref-writes-never-overwrite-another-writer`: a guard of one check at the one write
  site, the floor's model; unchanged, since no operating conditions head excludes the writer it
  argues from.
- `design@agent-skills@default-code-shape`: the shape of which
  `thread@operating-conditions@plan-then-write` is an instance.
- `design@check@fixes-after-a-full-check` and `design@create@init-asks-no-confirmation`: built
  instances of `thread@operating-conditions@plan-then-write`.
- `design@check@fix-exit-code-after-a-write`: an observed failed write is still reported, a clause of
  the floor.
- `design@agent-skills@split-not-needed-is-an-issue` and
  `design@agent-skills@split-issue-reenters-at-planning`: the `design` issue for work whose shape is
  still to be designed, with its re-entry point, of which the centralise rule's review half is a
  sibling.
- `design@agent-skills@host-lists-are-the-session-s`: the fragment's hosts are the session's choice,
  reported under "Decided".
- `design@agent-skills@shipped-text-cites-no-entry`: the fragment cites no entry of this repository.
- `design@knowledge-architect@skill-change-is-a-patch`: the class of the changelog entry.

The decisions the work rewrites, with every text that cites them:

- `principle@a-tool-s-writes-lose-nothing-the-project-wrote` gains one sentence: it holds within the
  operating conditions the writing Component states. No Component states any when the work lands,
  so no member of the rule's list changes. Its citing texts, as `cargo klarch show` lists them,
  cite the rule and not its scope, so none is repaired; step 4 reads each line again:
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
- `design@agent-skills@adversarial-scoping`, whose `%%` citations at
  `path@agent-skills@content/agents/adversarial-reviewer.md` and
  `path@agent-skills@content/skills/development/SKILL.md` step 0 re-points for the choice it moves.
- `design@agent-skills@shared-text-fragment`, whose list gains the new fragment.

The head auditor found the three touched heads non-conformant; step 0 brings them to the rules
before a step writes into them, writing no new argument and changing no word of the owner:

- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`: two bullets of "What the rule admits
  today", the slot bullet and the `worktree feature` bullet, restate clause by clause the shapes of
  `worktree-pool` heads, against "A principle describes no single built shape"; each is cut to the
  member and the kind of its write, every reference kept. The sentence "`init` removes it today and
  lists it as `fixed: removed`, against the rule" states the code's current state; it is dropped,
  the conflict and the pointer to
  `issue@create@init-outside-a-worktree-deletes-an-owned-file-silently` kept.
- `design@agent-skills@adversarial-scoping`:
  - its title omits the decision its body argues, no cap on the reviewer's running time; it is
    retitled "An adversarial reviewer's running time is bounded by its scope and by the tests it
    picks, never by a cap", slug unchanged; it keeps the scope, the overlap of scopes, the tests
    picked per mutation, the wider-suite run with its reason (a test outside the narrow run can
    catch the mutant), no cap, and the rival of a cap;
  - its sentence "The owner reported, from thaum, that scoping reduced the time a reviewer takes
    enough to fix its running time" is replaced by the owner's report as R6 of the milestone
    development-and-components gave it, which left the tree, as the commit "[plans] The
    milestone of the installed development skill, its review axes and the component skill" holds
    it: several reviewers, each on a smaller scoped set of the changes, told to run partial tests;
    the hedge on real use and the rival stay;
  - its choice that the reviewer picks its own mutations, with a brief that says nothing of what to
    find, moves to a new head after it in `path@agent-skills@docs/design/reviews.md`: "What an
    adversarial reviewer attacks within its scope is its own choice, never its brief's", id
    `adversarial-reviewer-chooses-its-mutations`, whose rival, a brief that names the mutations or
    the claims to attack, loses on "The author mutated what each claim is about; the survivors sit
    next to it", stated in the agent alone today; the two `%%` comments above cite it for that
    choice.
- `design@agent-skills@shared-text-fragment`: its list is brought true of the tree (the eight
  fragments of the rules on heads; `principle-standard.md`); "one rule written as a fragment from
  the start" loses "from the start", which tells how the fragment came to be; and the count "about
  35 tripwires" gains its provenance as
  `skill@knowledge-architect-decision-recording@head-shape` asks of a measurement, the commit that
  took it named by its subject. Its bundling stays deferred, as "Outside the work" says.

The record search of the discussion: [search/discussion-1.txt](search/discussion-1.txt). The
outcome of each of its verdicts whose action is not `none` is
`argument@operating-conditions@arg-60`.

## Criteria

### No instruction for a case judgement handles well enough `##only-needed-instructions-criterion`

Binding, from `goal@only-needed-instructions`. Met: `thread@operating-conditions@target-projects`
opens the conditions thread only for code that reads or writes state another actor can change;
`thread@operating-conditions@shipping-form` states the triage at one site; no setup step.

### Inside the operating conditions, nothing a tool guaranteed is lost `##no-loss-inside-the-conditions`

Binding, from `goal@agents-work-without-drift`. Met: `thread@operating-conditions@outside-floor`
changes nothing inside the operating conditions; `thread@operating-conditions@existing-guards`
removes a guard only by a reversal.

### A tool's writes lose nothing the project wrote, within the stated operating conditions `##lose-nothing-holds-within`

Binding, from `principle@a-tool-s-writes-lose-nothing-the-project-wrote`, a presumption. Met:
`thread@operating-conditions@envelope-principle` gives it one sentence;
`thread@operating-conditions@existing-guards` keeps every guard it lists.

### An ask has one of the two sources of `principle@ask-by-reliance`, and the setup skill lists it `##asks-by-reliance-criterion`

Binding, from `principle@ask-by-reliance` and `design@agent-skills@asks-stated-in-installed-text`.
Met: `thread@operating-conditions@guarantee-reading`; `thread@operating-conditions@target-projects`
asks nothing of a target project's own code.

### A reviewer judges by the writer's criteria `##writer-s-criteria`

Binding, from `principle@reviews-judge-by-the-writer-s-criteria`. Met:
`thread@operating-conditions@review-scope`.

### No system a target project uses is excluded `##no-system-excluded-criterion`

Binding, from `principle@no-system-a-target-project-uses-is-excluded`. Met:
`thread@operating-conditions@exclusion-admission`.

### What knowledge-architect covers is not narrowed by what current target projects do `##coverage-by-the-kind`

Binding, from the last paragraph of `goal@serves-one-kind-of-project`. Met: the name "intended use",
as Names defines it for a shipped tool.

### A guard kept outside the operating conditions costs one check at a site that already performs the operation `##one-check-guard`

Weighed, stated in the discussion. Met: `thread@operating-conditions@outside-floor`.

## New names, in one place

```text
crates/agent-skills/fragments/operating-conditions.md   new fragment: the rule, where operating
                                                       conditions are stated, the floor, the
                                                       admission test, the centralise rule's design half
FRAGMENT_HOSTS (crates/agent-skills/src/lib.rs)        existing: gains the row of the new fragment
{{slug:operating-conditions}}                          new section slug, "Operating conditions", in
                                                       the design skill and in the development skill,
                                                       hosting the fragment
"Outside the stated operating conditions"              new heading of the adversarial reviewer's report
"The situations code is designed for"                  new section of docs/principles/the-tools.md
code-designed-for-its-operating-conditions             new principle id, in that section
no-root-operating-condition                            new head id, docs/design/tools-and-workflow.md
shipped-tool-operating-condition-is-an-ask             new head id, docs/design/tools-and-workflow.md
adversarial-reviewer-chooses-its-mutations             new head id, crates/agent-skills/docs/design/reviews.md
adversarial-reviewer-reads-operating-conditions        new head id, crates/agent-skills/docs/design/reviews.md
exclusion-put-to-the-owner                             new rejected id, docs/rejected.md
reviewer-not-told-the-operating-conditions             new rejected id, crates/agent-skills/docs/rejected.md
```

The titles of the new heads are in the decided design of the thread each records.

## Decided design

### `thread@operating-conditions@envelope-principle`: code is designed for the operating conditions its Component states

A new principle in `register@principle`, in `path@knowledge-architect@docs/principles/the-tools.md`,
under a new section "The situations code is designed for", titled "Code is designed for the
operating conditions its Component states, and a repair that serves only a situation outside them
is not made", id `code-designed-for-its-operating-conditions`, `**Constrains:**` `*`. Its rule:

> Code is designed for the operating conditions its Component states, where it states any. A
> failure that only a situation outside them produces is no defect, and a repair that serves only
> such a situation is not made.

- Whether a project states operating conditions, and which, is the project's choice; with none
  stated, every situation is in scope.
- A Component states them in one head of its design home, written when a design or a triage first
  needs them, only where an entry test of
  `skill@knowledge-architect-decision-recording@what-earns-a-head` admits it
  (`thread@operating-conditions@envelope-home`).
- The principle's paragraphs hold the floor, the admission test, the design half of the centralise
  rule and the example of the plan then write shape, each stated as its thread's decided design below; and
  that it draws no line between a concurrent actor and an unusual state existing before a run,
  which each Component decides (`thread@operating-conditions@static-versus-concurrent`).
- It ships to target projects, in the fragment of `thread@operating-conditions@shipping-form`.
- Its argument is the one `principle@workflow-designed-within-expectations` makes for instructions
  and checks, carried to code: the situations an adversary, an environment or a concurrent actor
  can create have no limit, so without a bound the repairs grow with each one found.
- It cites `principle@workflow-designed-within-expectations` as its sibling, and keeps the two
  bounds apart: the expectations bound instructions and checks by the owner's behaviour and the
  project's shape; operating conditions bound code by the situations it runs in.
- Nearest rival: widening `principle@workflow-designed-within-expectations` to code. Defeated: that
  principle's expectations ship as a scope test for edits of the installed text and cover the
  owner's behaviour and the project's shape; operating conditions differ per Component and bound
  code.

`principle@a-tool-s-writes-lose-nothing-the-project-wrote` gains one sentence: the rule holds within
the operating conditions the writing Component states, per the new principle.

### `thread@operating-conditions@envelope-home`: one operating conditions head per Component, and none at the root

Each Component states its operating conditions in one head of its own design home. A new head of
absence in `path@knowledge-architect@docs/design/tools-and-workflow.md`, "No head of the root states
an operating condition shared by every tool", id `no-root-operating-condition`, records that no
head of the root states a condition shared by every tool.

- Nearest rival: a root head with the shared condition "while a command runs, no other process
  writes the refs, the index or the files it reads or writes". Defeated by the record: the worktree
  pool exists for concurrent agents (`design@worktree-pool@slot-lease`); `mutate` keeps an edit made
  during its run (`design@mutate@restore-by-comparison`) and a later run safe against a stray
  command (`design@mutate@hard-kill-leaves-the-command`); several agents may share one tree on
  disjoint files, which `issue@agent-skills@how-parallel-work-is-partitioned-among-agents` records
  as safe. A shared condition with one exception per tool is the per-Component shape written in one
  place, and it states bounds for Components no design or triage needed.
- Rival: one principle per condition. Defeated: a condition means something to one Component.

### `thread@operating-conditions@static-versus-concurrent`: decided per Component

The principle draws no line between a concurrent actor during a run and an unusual state that
exists before it. Each Component decides it in its operating conditions head. A static case is
usually covered by one refusal before the first write, which the floor keeps.

- Nearest rival: the principle excluding concurrent actors and keeping static states inside.
  Defeated on the owner's word, at L162 of transcript 1: no answer applies globally, and a static
  case is a check and an abort before anything is done.

### `thread@operating-conditions@outside-floor`: what is still owed outside the operating conditions

- No correct result, no recovery and no cleanup is owed.
- A guard is kept, or added, only where it is one check at a site that already performs the
  operation: a compare-and-swap of a ref, a read of the destinations before a batch of writes.
- A guard that needs special cases at more than one site, or an extra pass over the state, is not
  owed.
- A failure the code itself observes is still reported, by the exit code its command owes, as
  `design@check@fix-exit-code-after-a-write` does for a failed write: what is not owed is the
  detection of a situation the code cannot see.
- Nearest rival: "outside, nothing at all". Defeated: it drops the compare-and-swap, which costs the
  same call as a plain write, and gains nothing.

### `thread@operating-conditions@centralize-or-issue`: one site, or a design issue

- **Design half.** Where the operating conditions leave a case the code would handle at several
  sites, a shape that handles it at one site is looked for: by the design discussion, and by the
  session that writes the code. Plan-then-write is the example.
- **Review half.** A failure inside the operating conditions whose repair does not fit one site
  becomes an issue of kind `design`, per the table of kinds of
  `skill@knowledge-architect-issue-tracking`: the centralising shape is a design still to be made,
  as for a split not carried out, per `design@agent-skills@split-not-needed-is-an-issue`. Its "What
  would close it" names the centralising shape, and its re-entry point is the next design whose work
  writes the handling of that case: not "the next design of that code", which any edit meets, per
  `issue@agent-skills@a-deferred-trigger-brings-unrelated-work-into-a-design-at-a-bad-moment`.
- Where the centralising shape moves code that a change does not write between modules, it is a
  split, weighed as `design@agent-skills@moving-unwritten-code-is-a-split` says, and its issue takes
  the re-entry point `design@agent-skills@split-issue-reenters-at-planning` fixes.
- In this repository, the one site of a guard or of a centralising shape that is an operation in
  git's terms is the `git` library, per `principle@an-operation-in-git-s-terms-is-the-library-s`.
  This sentence goes in the principle alone, never in the fragment.
- The design half is in the fragment, which both skills host; the review half, with the triage
  table, is in the development skill alone, since the design skill applies no triage.
- Nearest rival: repairing in place at every site. Defeated: it is the shape the owner's report
  describes, special cases at several sites (`argument@operating-conditions@arg-30`).
- Rival: a `todo` issue, as work known and not designed, per
  `design@agent-skills@undesigned-work-is-an-issue`. Defeated: the work is not known until its
  centralising shape is designed, and a `todo` carries no re-entry point.

### `thread@operating-conditions@plan-then-write`: the principle's example

Pure functions return each write as a path and its bytes; one check of every destination; then
every write. A concurrent writer during the writes leaves a state not cleaned up, outside the
operating conditions. It is an instance of `design@agent-skills@default-code-shape`, and the
principle cites it as an example, never as an instruction of its own;
`design@check@fixes-after-a-full-check` is a built instance.

- Nearest rival: a default shape in the development skill for every command that writes more than
  one file. Defeated: `design@agent-skills@default-code-shape` already holds the logic pure and its
  side effects in a thin layer, of which the plan then write shape is that rule applied to writes, and the
  owner ruled at L162 that it serves as an example.

### `thread@operating-conditions@review-scope`: the reviewer reads the operating conditions and labels; the dispatcher triages

A new head after `adversarial-reviewer-chooses-its-mutations` in
`path@agent-skills@docs/design/reviews.md`: "An adversarial reviewer's brief names the operating
conditions heads of the Component it attacks, and the reviewer labels each failure they exclude
while it attacks everywhere", id `adversarial-reviewer-reads-operating-conditions`.

- The adversarial reviewer's brief names the operating conditions heads of the Component under
  attack, where it has one. The reviewer's scope is unchanged: it attacks everywhere.
- A failure that needs a situation an operating conditions head excludes goes in one line under the
  report's heading "Outside the stated operating conditions", naming the head, with no work on its
  reproduction beyond what found it. The heading comes after the numbered list and before the
  attacks that found nothing, in `{{slug:how-to-report-adversarial}}`.
- The operating conditions heads are no "what to find" in the sense of
  `adversarial-reviewer-chooses-its-mutations`: they name no mutation and no
  claim to attack, only the writer's criteria a failure is judged by.
- The dispatcher triages each failure; the rows are disjoint:

| the failure needs | outcome |
| --- | --- |
| a situation an operating conditions head excludes | nothing, citing the head, once the dispatcher has checked that the exclusion still matches the intended use; where it does not, the head is reversed |
| a situation inside the operating conditions, outside the intended use, whose repair needs more than one site | the situation is added to the operating conditions by the admission test, in a new head where the Component has none |
| a situation inside the operating conditions whose repair fits one site | repaired |
| a situation inside the operating conditions and inside the intended use, whose repair needs more than one site | a `design` issue, by the centralise rule's review half |

- The triage is stated in the development skill alone, in its section
  `{{slug:code-review-axes}}`, after the paragraph on scoping each adversarial reviewer, with its
  reason in a `%%` comment beside it: it has one site.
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
limb fails, the record ranks the outcome, so no fork reaches the owner: a situation inside the
intended use is never excluded, and its multi-site repair is a `design` issue; a situation outside
it whose cover fits one site is a guard the floor keeps, so it is repaired. This applies
`issue@agent-skills@texts-send-the-owner-more-than-the-closed-list`: a question the argument
settles is not put to the owner.

- A situation an actor reaches through an input the code accepts is excluded only where the
  operating conditions head argues the exclusion against `design@agent-skills@no-security-axis`,
  whose ground is that the adversarial axis covers every accepted input.
- It mirrors the admission test of `principle@workflow-designed-within-expectations`.
- Rival: every exclusion put to the owner. Defeated: it spends a ruling on each finding the test
  settles.

### `thread@operating-conditions@target-projects`: when operating conditions enter a project

- **At design.** Step 2 of the design skill's loop, "Name the criteria", opens the conditions
  thread where the work's code reads or writes state another actor can change: files, git refs,
  processes, the network; it opens there because the operating conditions bound what the proposals
  are judged against. The thread opens the question and fixes no answer, per
  `design@agent-skills@structure-the-flow`. Pure code opens none. The step points to the design
  skill's new section `{{slug:operating-conditions}}`, placed after its section
  `{{slug:when-to-split}}`.
- **At triage.** A failure the adversarial review reports can add a situation to the operating
  conditions, by the admission test.
- Stating operating conditions stays optional: no setup step, and no ask of a target project's own
  code.
- Rival: a thread in every design discussion. Defeated: for pure code it bounds nothing.
- Rival: a setup step asking each Component's operating conditions. Defeated: it asks the owner
  before any case is met.

### `thread@operating-conditions@shipping-form`: one fragment, hosted by the design and development skills

- `planned@agent-skills@fragments/operating-conditions.md` holds the principle's rule, that a
  Component states its operating conditions in one head of its design home, the floor, the
  admission test and the design half of the centralise rule, with the definitions of "inside" and
  "intended use" that the admission test needs, citing no entry, per
  `design@agent-skills@shipped-text-cites-no-entry`. It holds nothing particular to this
  repository.
- It is hosted by `skill@knowledge-architect-design` and `skill@knowledge-architect-development`,
  each in a section `{{slug:operating-conditions}}`, "Operating conditions": the design skill's after
  `{{slug:when-to-split}}`, the development skill's after `{{slug:code-review-axes}}`. Each applies
  the whole fragment, per `design@agent-skills@shared-text-fragment`: the design skill in the
  conditions thread; the development skill when the session writes code, which applies the design
  half of the centralise rule, and at the triage, which applies the rule, the floor and the
  admission test.
- The triage table and the review half of the centralise rule are in the development skill alone.
- `FRAGMENT_HOSTS` gains the row of the fragment and its two hosts.
- The fragment is a member of `design@agent-skills@shared-text-fragment`, which its argument covers:
  its list gains it, and its source's `%%` comment cites the head; no new head records the hosts.
- Rival: the principle in the primer. Defeated: every session would load it, and most never design
  such code or triage such a finding, the size cost `primer@where-knowledge-goes` counts.
- Rival: one host and a pointer from the other. Defeated: the pointer is followed at the moment of
  the triage, the cost the same section counts.

### `thread@operating-conditions@existing-guards`: no sweep

No operating conditions head is written by this work, and no guard is removed. A guard outside a
future operating conditions head is reversed through its head when a change touches its code,
citing that operating conditions head.

- Nearest rival: a sweep now, with an issue listing candidates. Defeated: it spends a review pass on
  code nobody is changing (`argument@operating-conditions@arg-21`), and the owner ruled no sweep at
  L162.

### `thread@operating-conditions@guarantee-reading`: an operating condition of a shipped tool is an ask of the second source

A new head in `path@knowledge-architect@docs/design/tools-and-workflow.md`, "An operating condition
of a tool knowledge-architect ships is an ask of the second source, stated by the tool's operating
conditions head and listed by the setup skill and the tool's README", id
`shipped-tool-operating-condition-is-an-ask`:

- An operating condition of a shipped tool meets the second source of `principle@ask-by-reliance`:
  a property of a target project the tool needs, where knowledge-architect ships no other mode that
  serves its absence, and without which the tool gives a wrong result.
- The tool's operating conditions head states it and holds it on its argument, and it reaches the
  owner under "Decided", as every decision of the agents does.
- The setup skill lists it among the asks, per `design@agent-skills@asks-stated-in-installed-text`,
  and the tool's README lists it among what a user must respect.
- Its intended use is bounded as Names says: by the conditions and the asks of
  `goal@serves-one-kind-of-project`, never by what current target projects do.
- It reads `goal@serves-one-kind-of-project` so: the guarantee holds as far as a project follows the
  asks, and an operating condition of a shipped tool is one of them, listed to the adopter. The
  rival reading, an operating condition that is no ask and bounds the guarantee unlisted, loses: a
  project that follows every ask would lose the guarantee without being told at adoption.
- What sets it apart from an expectation, the owner's argument: an expectation is how the owner
  drives the agents, or the shape of the project, which no agent can bring about; an operating
  condition of a shipped tool is how an agent uses that tool in a target project, which the agents
  doing the work can follow. So the sentence of `principle@workflow-designed-within-expectations` on
  asks, which speaks of an expectation, does not reach it.
- How the setup skill reads such an ask, which no check at adoption verifies, and which installed
  text delivers it to the agents that use the tool, since they are the ones who follow it, are
  decided by the design that writes the first operating conditions head of a shipped tool: this work
  writes none.
- Rival A′: each such condition reserved to the owner's word. Defeated on the owner's ruling at
  L517 of transcript 1: it needs a change of `goal@the-owner-decides` or a reversal of
  `principle@ask-by-reliance`.

The head is the root's: it binds the shipped tools of this repository, and the fragment, which ships
to target projects, holds none of it.

## Mapping tables

The work needs none.

## Losing alternatives

Each with the thread it lost to and the fact that decided it, as the decided design states:

- Widening `principle@workflow-designed-within-expectations` to code:
  `thread@operating-conditions@envelope-principle`.
- One principle per condition; a root head with a condition shared by every tool:
  `thread@operating-conditions@envelope-home`.
- A line between static and concurrent cases in the principle:
  `thread@operating-conditions@static-versus-concurrent`, on the owner's word.
- Nothing owed outside the operating conditions: `thread@operating-conditions@outside-floor`.
- Repairing in place at every site; a re-entry point at "the next design of that code"; a `todo`
  issue: `thread@operating-conditions@centralize-or-issue`.
- Plan-then-write as an instruction of its own: `thread@operating-conditions@plan-then-write`.
- The reviewer forbidden to attack outside the operating conditions; the reviewer not told:
  `thread@operating-conditions@review-scope`.
- Every exclusion put to the owner: `thread@operating-conditions@exclusion-admission`.
- A conditions thread in every design discussion; a setup step asking each Component's operating
  conditions: `thread@operating-conditions@target-projects`.
- The principle in the primer; one host and a pointer; a new agent-skills head recording the
  hosts: `thread@operating-conditions@shipping-form`.
- A sweep of existing guards now: `thread@operating-conditions@existing-guards`.
- An operating condition of a shipped tool reserved to the owner (A′); an operating condition that
  is no ask: `thread@operating-conditions@guarantee-reading`.

Which of them earn an entry of a `rejected` home is in the harvest, by the tests of
`skill@knowledge-architect-decision-recording@losing-alternatives`.

## Readings

The work reads no external specification.

## Premortem

| cause | thread it stresses | verdict |
| --- | --- | --- |
| Exclusions become an escape from real defects: a failure inside the intended use is excluded | `thread@operating-conditions@exclusion-admission` | named as a cause for the harvest to judge as a tripwire on the principle |
| The reviewer, told the operating conditions, stops attacking outside them | `thread@operating-conditions@review-scope` | named as a cause for the harvest to judge as a tripwire on `adversarial-reviewer-reads-operating-conditions` |
| The design skill's trigger matches nearly every tool, and the conditions thread is answered by rote | `thread@operating-conditions@target-projects` | named as a cause for the harvest to judge; the trigger lands as a comment at one site, so a tripwire would have no head to guard, and the standard drops it unless the harvest finds one |
| The `design` issues of the centralise rule are never re-entered | `thread@operating-conditions@centralize-or-issue` | named as a cause for the harvest to judge, beside `issue@agent-skills@a-split-issue-met-by-bounded-work-is-weighed-by-no-work` |
| An operating condition of a shipped tool never reaches an adopter | `thread@operating-conditions@guarantee-reading` | named as a cause, beside `issue@knowledge-architect@the-target-project-and-its-asks-are-stated-to-no-adopter` |
| The fragment's admission test drifts from the expectations principle's test | `thread@operating-conditions@shipping-form`, `thread@operating-conditions@envelope-principle` | named as a cause for the harvest to judge as a tripwire on the principle |

## Acceptance criteria

None: the work builds installed text and records, and no cause has an observable that only the
built code shows.

## Implementation sequence

### Step 0: the touched heads brought to the rules

Builds: the conforming edits of `principle@a-tool-s-writes-lose-nothing-the-project-wrote`,
`design@agent-skills@adversarial-scoping` and `design@agent-skills@shared-text-fragment` that "What is
already decided" lists; the new head `adversarial-reviewer-chooses-its-mutations`; the two `%%`
comments re-pointed to it. Each head the step creates or retitles is judged alone by the head
auditor, briefed to check, before the step's commit.

Claims: `cargo klarch check` passes; the auditor briefed to check finds each created or retitled head
conformant.
Fails alone on: a finding of that auditor.

### Step 1: the principle and the root heads

Builds: the principle `code-designed-for-its-operating-conditions` in a new section of
`path@knowledge-architect@docs/principles/the-tools.md`, holding the rule and the paragraphs the
decided design of `thread@operating-conditions@envelope-principle` lists, the git-library sentence
of the centralise rule among them, and none of this spec's account of the discussion; the sentence
added to `principle@a-tool-s-writes-lose-nothing-the-project-wrote`; the heads
`no-root-operating-condition` and `shipped-tool-operating-condition-is-an-ask` in
`path@knowledge-architect@docs/design/tools-and-workflow.md`; the rejected entry
`exclusion-put-to-the-owner`.

Claims: `cargo klarch check` passes with the new principle, whose `**Constrains:**` list is `*`.
Fails alone on: a finding of `cargo klarch check` on the principles home or the root's design home.

### Step 2: the fragment and its hosts

Builds: `planned@agent-skills@fragments/operating-conditions.md`; the section
`{{slug:operating-conditions}}` of the design skill and of the development skill, each hosting it;
the conditions thread at step 2 of the design skill's loop; the row of `FRAGMENT_HOSTS`; the
fragment source's `%%` comment citing `design@agent-skills@shared-text-fragment`, and the member
added to that head's list; `cargo klarch install-agent-skills`.

Claims: `each_fragment_has_its_hosts`, `every_fragment_has_a_row_of_hosts` and
`no_fragment_line_ships_outside_its_hosts` pass with the row, and one of them fails with the row
removed, shown with `cargo x mutate`.
Fails alone on: a failure of those tests, or of `cargo klarch check` on the installed copies.

### Step 3: the triage and the reviewer

Builds: the triage table, the review half of the centralise rule and the brief's operating
conditions heads in `skill@knowledge-architect-development@code-review-axes`; the reading of the
operating conditions heads and the heading "Outside the stated operating conditions" in
`agent@knowledge-architect-adversarial-reviewer`; the head
`adversarial-reviewer-reads-operating-conditions`; the rejected entry
`reviewer-not-told-the-operating-conditions`; `cargo klarch install-agent-skills`.

Claims: the three tests of step 2 pass; the agent-text axis of the review finds each added
statement admitted by `skill@knowledge-architect-agent-configuration@admission-standard`; the net
count of instructions is reported to the owner, per
`design@agent-skills@instruction-count-reported-to-the-owner`.
Fails alone on: a finding of the agent-text reviewer on the development skill or the reviewer.

### Step 4: the changelog and the harvest

Builds: the entry of the `Next release` section of `path@agent-skills@CHANGELOG.md`, a patch per
`design@knowledge-architect@skill-change-is-a-patch`; the read of each citing text of the rewritten
lose-nothing rule; `cargo klarch index`; the judgement of the premortem's causes.

Claims: `cargo klarch check` passes; `cargo x gates` passes.
Fails alone on: the changelog's shape finding, or a gate.

### Step 5: an item met at the writing of this spec

Builds: in a commit of its own, an issue of `register@transcript@issue`, of the kind
`skill@knowledge-architect-issue-tracking` gives it: `cargo klarch transcript list` reports the
attachment types `agent_ask_notice` and `critical_system_reminder`, met in other sessions of this
project, as values it does not recognise.

Claims: `cargo klarch check` passes.
Fails alone on: a finding of `cargo klarch check` on that issue.

## Order rationale

- Step 0 before step 1: a step writes only into heads that already conform, per
  `skill@knowledge-architect-planning@cutting-steps-and-slices`.
- Step 1 before step 2: the fragment states the principle's rule, so the rule's home lands first.
- Step 2 before step 3: the triage applies the fragment the development skill hosts.
- Step 3 before step 4: the changelog entry and the harvest describe the whole text that ships.
- Step 5 last: it bears on no step's decision, and any step could carry it.

## Defaults awaiting the owner

None.

## Harvest

The partition of the discussion's decisions into groups, each with its entry verdict, by the
partition step of `skill@knowledge-architect-planning@spec-contents`:

| group | threads | nearest rival defeated by premises of | entry verdict | home | step |
| --- | --- | --- | --- | --- | --- |
| the rule, where it is stated, the floor, the admission test, the centralise rule, no line between static and concurrent, the example | #envelope-principle, #outside-floor, #exclusion-admission, #centralize-or-issue, #static-versus-concurrent, #plan-then-write, the first sentence of #envelope-home | the principle's argument: its exceptions, parameters and delivery | a principle: every future design decision on its subject follows it | `register@principle`, `code-designed-for-its-operating-conditions` | 1 |
| the bound of the lose-nothing rule | #envelope-principle | the new principle | a rewrite of an existing principle | `principle@a-tool-s-writes-lose-nothing-the-project-wrote` | 1 |
| no root head states a shared operating condition | #envelope-home | the facts of the pool, `mutate` and shared trees, which the principle does not state | entry test 2, a decision about an absence | `register@knowledge-architect@design`, `no-root-operating-condition` | 1 |
| an operating condition of a shipped tool is a second-source ask, listed by the setup skill and the README | #guarantee-reading | `principle@ask-by-reliance` and `design@agent-skills@asks-stated-in-installed-text`, which the principle does not state | entry test 2: respected at every operating conditions head of a shipped tool | `register@knowledge-architect@design`, `shipped-tool-operating-condition-is-an-ask` | 1 |
| the brief names the operating conditions heads, the reviewer labels | #review-scope | `principle@reviews-judge-by-the-writer-s-criteria` | entry test 2: stated in the development skill's brief and in the agent | `register@agent-skills@design`, `adversarial-reviewer-reads-operating-conditions` | 3 |
| the fragment and its hosts | #shipping-form | `design@agent-skills@shared-text-fragment` | a member that head's argument covers | that head's list, and the fragment's `%%` comment | 2 |
| the triage table, the review half of the centralise rule | #review-scope, #centralize-or-issue | its one site | a comment at its code: one site | a `%%` comment in the development skill | 3 |
| the conditions thread at step 2 | #target-projects | its one site | a comment at its code: one site | a `%%` comment in the design skill | 2 |
| no sweep | #existing-guards | — | no entry: no text states it | the commit message | 4 |

The losing alternatives, by the tests of
`skill@knowledge-architect-decision-recording@losing-alternatives`:

| alternative | verdict | home |
| --- | --- | --- |
| every exclusion put to the owner | test 4: premortem cause 1 leaves a doubt that the session's exclusions serve every goal, and this is the shape a later session starts from | `register@knowledge-architect@rejected`, `exclusion-put-to-the-owner`, cited by the principle |
| the reviewer not told the operating conditions | test 4: premortem cause 2 leaves a doubt that a reviewer told them still attacks outside them | `register@agent-skills@rejected`, `reviewer-not-told-the-operating-conditions`, cited by `adversarial-reviewer-reads-operating-conditions` |
| every other alternative above | no test holds: each is refuted by an argument a reader derives again, with no measurement, no external reading and no doubt the premortem names | the deliberation |

The premortem's causes are judged at step 4 by
`skill@knowledge-architect-decision-recording@ruled-tripwires`: a tripwire of
`register@agent-skills@tripwire` or of `register@knowledge-architect@tripwire`, or dropped with its
reason.

## Later consequences

- The first design or triage that needs a Component's operating conditions writes its
  operating conditions head; for a shipped tool, the setup skill and the tool's README list each
  condition, and that design decides how the setup skill reads an ask no check verifies, and where
  the installed text that has an agent run the tool states the condition to that agent.
- A guard of `history`, `git`, `create`, `mutate` or `worktree-pool` that such a head excludes is
  reversed when a change touches its code.
