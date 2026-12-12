# Agent skills design: Goals

## Goals

### A goal stays in its home, met or not yet met, and leaves only on the owner's word `##goal-lifecycle`

A goal is met or unmet, and stays in its goals home whether it is met or not yet met. The rule
and its reason are the owner's: a goal removed when it is achieved stops being checked, and can
stop being met without anyone noticing, so a goal leaves only when the owner abandons it, per
`goal@the-owner-decides`. A goal also leaves when the owner rules that it is no
purpose, scope or ranking, per `design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`:
that case is the session's, which follows from the three kinds, and it keeps the rule that a goal
leaves on the owner's word alone. The rule is the owner's, and the
goal-setting skill states it. A goal drafted to move what the project builds is
expected to be unmet when it is written, per `design@agent-skills@goal-drafted-to-move-the-tree`.

**Relies on:**

- `design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`

### A goal entry states an outcome, in a body with no bound on its length `##goal-entry-shape`

A goal is a heading stating an outcome as a sentence, with its slug, at the level `model` gives the
goal register, per `design@model@an-entry-is-a-heading-at-the-register-level`, and a body saying what
it means. It holds no measure, per `design@agent-skills@what-shows-a-goal-met-is-design`, and no
fixed block of cases, per `design@agent-skills@a-goal-carries-an-example-only-for-its-direction`.
What it may state is the goal standard's, per `design@agent-skills@goal-standard-rules`. The body has
no bound on its length, and names the members of a set in a list where it has several.

A session that argues from a goal applies the goal whole, so the words it reads cost that session
nothing, by the primer's rule on the size cost of agent-facing text; a goal pressed into few
sentences carries its sets in long ones, and long sentences read two ways, against the goal
standard's rule of one direction. The owner made this argument: the standard needs more than four
sentences to state what matters, the bound probably makes one reading harder to keep, and the
owner was fairly certain that a list makes some goals more readable. The measurement
behind it was taken on the drafts of this repository's 31 goals written under a bound of two to four
sentences, each of which then held a measure, as the review record added by the commit
"[agent-skills] A goal's body has no sentence bound, and the whole-set review runs in rounds the
owner answers" holds them: 9 goals broke the bound, and 51 of the 129 sentences of the 31 goals ran
over 40 words. The script that takes it again is in the message of the commit "[agent-skills]
Repairs of the review before the merge of the goal-standard branch". The nearest rival, a soft bound
such as "as short as the standard allows", gives a reviewer nothing to apply, and keeps the pressure
that produced the long sentences. Its rival with a fixed bound is
`rejected@agent-skills@goal-body-in-two-to-four-sentences`.

### A goal holds no fixed block of cases, and an example only where its statement alone would be read in the wrong direction `##a-goal-carries-an-example-only-for-its-direction`

A goal's body holds no list of what it requires, what it admits and what it rules out. Its prose
may carry an example where the statement alone would be read in the wrong direction; an example
shows a reading and binds nothing. The reach of a draft by layer is shown to the owner before the
ruling, per `design@agent-skills@goal-draft-shows-reach`, and is not kept in the goal.

A case written into a goal binds every later agent outright on a point that no argument and no
rival settled. Three of this repository's goals were rewritten without their cases as a test: one
became a design head, and in the two that stayed goals every case either repeated the statement or
closed a question of how much, which `design@agent-skills@goal-one-meaning-any-breadth` leaves to a
design head. The test covered two purposes and no scope. One of the two is a goal on a session that orchestrates
its work, which the goals home no longer holds, whose 11 cases a reader sorts again from
`git show cb8d5a22:crates/agent-skills/docs/goals.md`. The rewrites themselves are in no tree: the
plan document of the work that removed the cases, which
`git log --name-only -- docs/plans/milestones/goals-at-the-root/` finds, holds their result. The
owner agreed, on those rewrites, that what a goal admits and rules out case by case is design.

The rival, one or more "for instance" cases for each layer the goal has, written into the goal from
the boundary block the owner ruled on, `rejected@agent-skills@goal-carries-reading-examples`, kept
the cases so that the reading the owner ruled on is not lost when the review's record leaves. A
reading that a decision needs is stated by the head that derives a constraint from the goal, where
it is argued. The example stays because the owner, unsure, thought that such clauses make the
intent clearer to a later reader of the goal, which holds of a direction and not of a bound.

### Goals change only through the goal-setting skill `##goals-change-through-goal-setting`

The goal-setting skill runs at setup, when the owner states, rewords or abandons
a purpose, when a decision conflicts with a goal and the primer's rule sends the conflict to the
owner, and for the review of the whole goal set, on the owner's request, the review a pin move owes
across a version whose Migration entry names it included, per
`design@agent-skills@goal-set-review-in-goal-setting`.
An agent never edits a goal outside it, since a goal binds outright where a decision binds as a
presumption, per `goal@the-owner-decides`.

### A proper goal meets the rules of the goal standard, written once as a fragment that goal-setting and the goal reviewer host `##goal-standard-rules`

The goal standard is `path@agent-skills@fragments/goal-standard.md`. It reads a goal in three
layers and as a direction, and holds eight numbered rules, each argued in a head or here:

- rule 1, the three kinds, `design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`;
- rule 2, `design@agent-skills@goal-outcome-survives-empty-skeleton`, and its reading of a kind of
  interface, `design@agent-skills@interface-kind-is-a-goal-outcome-by-the-purpose-test`;
- rule 3, `design@agent-skills@goal-one-meaning-any-breadth`;
- rule 4, `design@agent-skills@goal-reach-is-what-the-owner-ruled-knowingly`;
- rule 6 and the layers, `design@agent-skills@requires-admits-rules-out`, with rule 6's
  ranking, `design@agent-skills@ranking-only-where-no-state-meets-both`;
- rule 5, `design@agent-skills@goal-holds-one-intent`;
- rule 7, `design@agent-skills@what-shows-a-goal-met-is-design`;
- rule 8, `design@agent-skills@no-goal-refines-another`, with the rule that the goals home cites
  only goals and the root's homes of registers, per `design@check@goals-home-cites-only-goals-and-root-homes`;
- a goal expected to be unmet, `design@agent-skills@goal-drafted-to-move-the-tree`.

Each rule's case, read in the goal histories of rootpoint, thaum and this repository, is a `%%`
comment beside it. The findings from other fields the rules lean on are
`path@agent-skills@docs/grounding/goal-standard.md`.

The drafter writes to it and the reviewer judges by it: goal-setting hosts it in
`skill@knowledge-architect-goal-setting@goal-or-not`, and the goal reviewer in
`agent@knowledge-architect-goal-reviewer@the-goal-standard`, per
`design@agent-skills@shared-text-fragment`. The primer hosts none of it, since only a drafter and a
judge of a goal apply it. The nearest rival, the standard written in goal-setting alone with the
reviewer briefed to read it, puts the reviewer's standard behind a read the brief must ask for,
which `rejected@agent-skills@one-generic-auditor-agent` records as uneven.

The goals bind outright and are the only statements assumed to come from the owner, who sets and
changes them, per `goal@the-owner-decides`, and agents work toward them over a long time, per
`goal@agents-work-without-drift`. The outcome the standard's rules pursue is a
goal that states what the owner intends, at the breadth the owner gave it, and that keeps its
meaning while the work moves toward it. So a goal
must not require or rule out what the owner never did, since every later agent applies it at its widest reading, and must not change
as the design under it changes, since only the owner changes it. In rootpoint's goal history, 9
changes over 7 commits, which `git log --follow -p -- docs/goals.md` in rootpoint lists, the drafting
step caught no defect: reviews or the session caught 4, the owner 3, a design discussion 2; in 3 of
its 4 cases of excess reach the excess was a conflict with a sibling goal. The mechanism is a phrase
the owner bounded by its context turned into a universal with no qualifier, read by the owner for
intent and not for what it rules out. The deliberations that read those histories, and that brought
the standard to the three kinds, are the plan documents of the work that built it, which
`git log --name-only -- docs/plans/` finds.

**Relies on:**

- `design@agent-skills@shared-text-fragment`

### A goal is a purpose the project exists for, a scope that bounds one, or a ranking between two, and any other statement is design `##a-goal-is-a-purpose-the-project-exists-for`

Rule 1 of the goal standard sorts a goal into three kinds, each with its test:

| kind | test |
| --- | --- |
| purpose | removed, some part of what the project provides, or is to provide, has no reason left to exist |
| scope | it bounds whom or what the purposes serve, and names the design it excludes |
| ranking | two purposes compete, and it says which comes first, across decisions |

Any other statement is design, whoever makes it. The owner's word enters design through the
weighing of a cost at a fork and through facts the owner holds, among a few more such ways the owner
did not list, and not through a goal on one decision, per
`design@agent-skills@heads-stand-on-argument`. A goal of the three kinds stays a way for the owner
to change a decision, as `goal@the-owner-decides` says. The purpose test admits
a purpose that nothing built serves yet, per `design@agent-skills@goal-drafted-to-move-the-tree`.

The argument is the owner's: a goal is what drives the project to exist, so that with every goal
removed nothing in the project would need to exist; and a statement that can rest on an argument is
better recorded as a decision, since a goal binds outright, is not questioned, and so does not
improve. The scope and the ranking are the session's addition, for the one class the purpose test
fails: removing a scope makes nothing lose its reason to exist. The owner found the three kinds
probably right, a purpose widening what the project is for and a scope reducing it. A standard
with no kinds admits a goal for each part of a project and a goal for each step toward another:
`design@agent-skills@goals-home-at-the-root-only` and `design@agent-skills@no-goal-refines-another`
hold the counts of each in this repository's goals.

A scope names the design it excludes, one that a purpose would otherwise argue for, in words that
keep their meaning under rule 2. A property of smallness with no named design is the owner's scope
control, exercised by what the owner asks for, or a quality argument a head makes against its own
rival. A scope is a goal of its own only where it means something without any one purpose, per
rule 5.

The rival, a goal as what the owner holds against an argument on cost, which the session drew from
the owner's earlier words, needs a ruling of the owner on each statement to tell a goal from a
decision; the purpose test needs none. The owner was not fully in favour of it, and uncertain that
it was the right answer.

### A goal keeps its meaning in the project emptied of its design and its code, and states an outcome, not a mechanism `##goal-outcome-survives-empty-skeleton`

Rule 2 of the goal standard: a goal states an outcome the owner intends, which keeps its meaning,
word for word, in the project reduced to an empty skeleton, every design head, document and line of
code removed. It may define what the project provides and then name it, and names no part whose
existence comes from a design choice, a Component included, per
`design@agent-skills@goals-home-at-the-root-only`. A sentence is a mechanism when, changed, the
project would still be for what the owner intends, and an outcome when the change would make it for
something else.

A goal that names a part as built binds the part, so a redesign rewrites goals only the owner may
change, against `goal@agents-work-without-drift`. A goal
keeps its sense in a project emptied of its design and its implementation, since goals are set
before both, and the sources of `path@agent-skills@docs/grounding/goal-standard.md` place stability
in a goal's level, a requirement being one way of achieving a goal. The nearest rival, a wording
with every word under the goal replaced by the same function, follows from the skeleton
test, which a reviewer applies directly by deleting the project and reading the sentence. Renaming
a command leaves the project for what the owner intends, so a kind of interface's exact form, a
command's name, a flag or a signature, is a decision, which makes a head where it is part of the
project's consumer interface, as `design@agent-skills@entry-test-1-reads-the-consumer-interface`
reads entry test 1, whatever its kind, per
`design@agent-skills@entry-test-1-covers-every-kind-of-interface`; its rival, a goal that states the exact form, binds a mechanism the owner may
see renamed. Whether the kind of interface itself is an outcome is
`design@agent-skills@interface-kind-is-a-goal-outcome-by-the-purpose-test`.

### A kind of interface is a goal's outcome where it passes the purpose test `##interface-kind-is-a-goal-outcome-by-the-purpose-test`

The outcome test of `design@agent-skills@goal-outcome-survives-empty-skeleton` reads against the
owner's intent: a project whose purpose is to provide a command line is for something else without
one, so a kind of interface is an outcome where it passes the purpose test of
`design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`. The nearest
rival, an absolute list of what a goal never names, rules out a kind of interface that passes the
purpose test.

**Relies on:**

- `design@agent-skills@goal-outcome-survives-empty-skeleton`
- `design@agent-skills@a-goal-is-a-purpose-the-project-exists-for`

### A goal's rule of one direction judges ambiguity, never breadth, and leaves a question of when, how much or by what means to design `##goal-one-meaning-any-breadth`

Rule 3 of the goal standard: every term has one meaning in the project, and a goal reads two ways
when two agents in the same situation, reading it, would move in different directions. A goal that
admits many shapes in one direction reads one way. A question it leaves open of when, how much or
by what means is no defect: a design head closes it, on its argument against a rival, and the goal
reviewer reports none, per `design@agent-skills@goal-finding-grades`.

The owner argued that a goal has no ambiguity without being narrowed, and reported that the reviews
tended to narrow goals to the shape that admits the owner's intent and nothing more; asking every
universal to name its set added a scope at each repair. ISO/IEC/IEEE 29148, read
in `path@agent-skills@docs/grounding/goal-standard.md`, keeps "unambiguous" apart from "appropriate",
the level of abstraction. The rival, every universal naming its set wherever it stands,
`rejected@agent-skills@goal-universal-names-its-set`, made each repair narrower than the last, and
the same clause kept only in what a goal requires or rules out still produced clauses that close a
question of how much.

A goal that closes a question of when, how much or by what means holds a detail decided with no
argument and no rival proposed, which then binds outright; the owner named that a major defect of
this repository's goals as they stood. Its cost, which the owner counts as what the rule is for: two
sessions may resolve an open point differently until a head settles it, and a head an agent can
reverse on argument settles it. The rule is the drafter's and the reviewer's: an agent that applies
a goal and finds it open gets no rule for resolving it, per
`design@agent-skills@no-instruction-for-a-goal-read-two-ways`, and reports the reading it takes,
per `design@agent-skills@a-goal-reading-is-reported`.

### A goal is read in three layers, and only one goal ruling out what another requires is a contradiction `##requires-admits-rules-out`

A goal is read as what it requires, what it admits and what it rules out. What it admits, it
neither asks for nor forbids. Rule 6: a goal that rules out what another requires contradicts it;
one that rules out what another only admits does not, and the exclusion holds; where two purposes
compete, a ranking says which comes first, per
`design@agent-skills@ranking-only-where-no-state-meets-both`. Admitting is not requiring: a goal
that rules out what another only admits leaves a state that meets both, which rule 6's sentence "No
state of the project meets one goal only by failing another" already held. The rival, two layers,
read an admitted case as a requirement, as an issue of the mutate Component read a goal that admits
a mutation of several files as unmet.

### A goal's reach is bounded by what the owner required or ruled out knowingly, not by the statements it is drawn from `##goal-reach-is-what-the-owner-ruled-knowingly`

Rule 4 of the goal standard: a goal requires nothing and rules out nothing the owner has not
required or ruled out knowingly, and what it admits, in the layers of
`design@agent-skills@requires-admits-rules-out`, needs no ruling. Where a goal generalises the
owner's statements, what the generalisation requires and rules out is shown to the owner before the
ruling. The rule allows the distillation goal-setting is for, a goal wider than each statement it is
drawn from: the defect it prevents is a reach the owner never saw, so the rival "no wider than the
owner's statement" forbids what the skill exists to do.

**Relies on:**

- `design@agent-skills@requires-admits-rules-out`

### Two purposes are ranked by a goal only where no state of the project meets both, always or under a condition `##ranking-only-where-no-state-meets-both`

Rule 6 of the goal standard: two purposes that compete, always or under a condition the project or
its use makes possible under which no state of the project meets both, are ranked by a goal of the
ranking kind, which `design@agent-skills@a-goal-is-a-purpose-the-project-exists-for` decides. A
condition under which some state meets both calls for no ranking: the design head
that reaches that state argues it against its rivals. A storage bound that a project's use reaches
competes with keeping every record, since no state keeps more than the bound holds; a removal of
part of a record does not compete with keeping the approvals given on it, since a state that keeps
the approval of a removed part meets both.

The test is the one `design@agent-skills@requires-admits-rules-out` applies to a contradiction,
whether some state meets both goals, applied under the condition. It is the divergence read in
`path@agent-skills@docs/grounding/goal-standard.md`: goals diverge when a condition possible in the
domain makes them jointly inconsistent. The rival, a ranking for any condition a use makes
possible, writes a ranking where a design meets both purposes, and that ranking binds outright a
question of by what means, which `design@agent-skills@goal-one-meaning-any-breadth` leaves to a
design head. In a ventus goal review, findings graded under rule 6 asked a ranking for cases one
design meets, such as a removal of part of a campaign against keeping its approvals; the message of
the commit "[agent-skills] A goal default answers a case by its layer alone, rule 6 asks a ranking only where no state meets both, and an approved default is no statement of the owner" keeps the case.

**Relies on:**

- `design@agent-skills@requires-admits-rules-out`
- `design@agent-skills@goal-one-meaning-any-breadth`

### A goal holds one intent, and two goals may share an aspect `##goal-holds-one-intent`

Rule 5 of the goal standard: two statements are two goals when each means something without the
other, and a qualifier or a domain belongs to the goal it qualifies, so a scope is a goal of its
own only where it means something without any one purpose. Two goals may share an aspect, which is
a finding of rule 6 only where the two cannot both be met. Its test is the head standard's rule on
an exception, not the test of reversing one part alone, which splits a rule from its exception, per
`rejected@agent-skills@head-split-by-independent-reversal`.

### A new or reworded goal is drafted to move what the project builds, and is expected to be unmet `##goal-drafted-to-move-the-tree`

A drafter never shapes a goal so that the project as it stands meets it, and the boundary block
states what the goal asks of future work. The owner argued that a new goal being unmet is the point, most of the time,
and that a reworded goal left unmet may even help, since a review is when the owner most likely
notices a misworded goal: a drafter
that shapes a goal so the tree meets it states the project as it is, and the goal drives nothing.
Google re:Work's guide to objectives, read in `path@agent-skills@docs/grounding/goal-standard.md`,
counts objectives always fully met as not ambitious enough. It derives from
`goal@the-owner-decides`: the owner states what the project is for, and a goal
shaped so that the tree meets it states what the project is.

### A goal states no measure: what shows it met, and how the project pursues it, are design decisions in heads that cite it `##what-shows-a-goal-met-is-design`

Rule 7 of the goal standard: a goal says nothing of what would show it met, of what the project
builds to pursue it, or of how the project learns from its use whether it is met. Each is a design
decision, in a head that cites the goal. No check reports a goal that no head cites:
a new goal is expected to be unmet, per `design@agent-skills@goal-drafted-to-move-the-tree`, and a
new project holds goals before any design. The owner refused such a check.

The measure is where a mechanism enters a goal. In this repository's goals, the measure of the goal
on a session that orchestrates its work, as `git show cb8d5a22:crates/agent-skills/docs/goals.md`
holds it, names the questions a retrospective asks; and the measure of the goal on the quality of
the code the workflow leads to, as `git show adc9fb9d^:docs/goals.md` holds it, requires three
properties of every unit a change edits, each departure argued. A mechanism stated in a goal binds outright and was argued against no
rival; stated in a head, it is argued, and a better argument reverses it. The owner holds that the
existence of such a mechanism, and its content, are design.

The rival, a measure in the goal on what the project builds,
`rejected@agent-skills@goal-measure-in-what-the-project-builds`, refused a measure kept apart from
the goal and revised by agents, as moving what shows a goal met out of the owner's statements. What
shows a goal met is a means to the owner's intent and not the intent, so an agent revising it on
argument revises no statement of the owner. Evidence from use as the measure,
`rejected@agent-skills@goal-measured-by-evidence-from-use`, stays refused as a rule of the standard.

Its cost: no text of a goal says when it is met, so whether merged work moved toward the goals or
against them is judged only where a head, a review or an audit asks. Which review and which audit
ask it is open, in `issue@agent-skills@audit-axes-beyond-the-design-record`.

**Relies on:**

- `design@agent-skills@goal-drafted-to-move-the-tree`

### No goal refines another: a statement grounded on a goal is a design head that cites it `##no-goal-refines-another`

Rule 8 of the goal standard: no goal states that it refines another. A statement grounded on
another goal is a design head, which cites that goal; a goal whose intent holds without the other
stands alone.

A statement derived from a goal is derived by an argument, so it is a decision: as a goal it binds
outright and is never argued again, and as a head a better argument reverses it. Of this
repository's 54 goals, 25 held a sentence stating a refinement, which
`git grep -c 'It refines' cb8d5a22 -- ':(glob)**/docs/goals.md'` counts per goals home, and 10 of
them named the widest goal of
the root, since the standard had the drafter of a Component's goal name a goal of the root. The
owner observed that the goals that refine another tend to be those closest to a design entry, and
added
that not every one is a shape grounded on the goal it names: such a goal keeps its place as a goal,
without the line. The rival, a refinement kept under a rule that it neither widens nor contradicts
the goal it refines, keeps a tree of goals whose lower levels state how the level above is reached.

### Goals live in the root's goals home alone, and no other Component and no location states one `##goals-home-at-the-root-only`

The installed text has every goal written in the goals home of the project's root, which may be a
directory of files by subject behind a README. No other Component and no location states a goal. A
Component's purpose is the statement of the design head that argues its existence, in the root's
design home, per `design@agent-skills@dependency-decision-home`, and creating or splitting a
Component needs a design argument and no goal-setting session.

A Component is a part whose existence comes from a design choice, which
`design@agent-skills@goal-outcome-survives-empty-skeleton` keeps out of a goal: a goal anchored in a
Component does not exist in the project emptied of its design, and moving code between Components
would move goals only the owner may change. Of this repository's 54 goals, 33 were goals of one
Component, which `git grep -c '^## ' cb8d5a22 -- ':(glob)crates/*/docs/goals.md' ':(glob)tools/*/docs/goals.md'` counts per goals home. The order is the goals, then a head that argues a split,
then the Component, so a redesign of the split touches no goal. The owner proposed it, on two
observations of this repository's Component goals: they were detailed enough to state design, and
several stated how their Component fits in the split.

Its costs, as the owner was told them, the owner counting the first as what the decision is for:
the owner does not
rule each Component's purpose, which an agent may reverse on argument and report; a session
working in one Component reads the root's goals that bear on it; and the checker's change breaks
every reference to a goal of a Component, so a project that stated such goals reviews its whole
goal set. The rival, every Component stating at least one goal,
is `rejected@agent-skills@a-goal-for-every-component`. A Component that may keep goals, but none
stating its place in the split, fails the same test of the skeleton.

**Relies on:**

- `design@agent-skills@goal-outcome-survives-empty-skeleton`

### No installed text tells an agent how to resolve a goal that reads two ways: the routing of every question decides it `##no-instruction-for-a-goal-read-two-ways`

No installed text gives an agent a rule of its own for resolving a goal that reads two ways. The
routing of `primer@question-authority` already decides the case: where an argument ranks the
readings, the session decides and reports the reading it took, per
`design@agent-skills@a-goal-reading-is-reported`; where none does and the readings move the
work in different directions, the question is the owner's, as a contradiction is. A conflict
between a proposal and a goal goes to the owner, per `primer@goals-bind`, which a case of
rootpoint's goal history showed working, and the goal reviewer reads a goal's readings before the
owner rules. The rival, a rule of resolution for an agent applying a goal that reads two ways, adds
a rule for a case the routing already decides, against
`goal@only-needed-instructions`.

### A goal draft shows each goal with its boundary block, its reach by layer and what it asks of future work `##goal-draft-shows-reach`

Goal-setting shows the owner each drafted goal with its boundary block: what the goal asks of
future work; for each layer it has, requires, admits and rules out, at least one case, and the cases
it reaches that the owner may not intend, those it only admits shown for information; each sibling goal it
touches with the relation, a conflict named as such; and each question of intent the reviewer
raised, with the case on which the readings differ. A contradiction is put at the top of the draft.
The block is not written to the goals home, and no case of it is kept in the goal, per
`design@agent-skills@a-goal-carries-an-example-only-for-its-direction`.

The block turns a goal's reach into cases the owner judges by intent, since a prose goal is easy to
approve without seeing what it rules out, and the owner reported approving rootpoint's goals in a
rush, trusting proposals that read well. Whether a case was meant is a question of intent, so the
rival, the repaired draft shown alone with the reviewer as the only reader of reach, leaves the
reviewer a question it cannot rule on. It serves `goal@the-owner-decides`, and
`goal@design-with-agents-as-counterparts`, under which the owner meets each
proposal with its consequences established.

### The owner's statements go to the goal reviewer whole, not into the display of a draft `##goal-owner-statements-go-to-the-reviewer`

The owner's statements are given to the reviewer whole and are not shown beside each drafted goal,
since an intent spread over several statements is carried by the distilled goal, and a short
quotation beside it carries little of it and can misstate it.

### A finding on a goal's reach lists its cases and asks the owner, and a goal is narrowed only on the owner's word `##reach-finding-asks-not-narrows`

The goal reviewer reports the cases a goal reaches in what it requires or rules out that the owner's
statements do not cover, and puts them to the owner. A case it only admits is no finding and holds no review open, and
is still shown to the owner in the boundary block, since the owner asked to see the full list of what
a goal admits that may not be the owner's intent. The drafter
keeps the wording by default, and drafts a narrower one only on the owner's word, showing what the
narrowing rules out. The owner argued that once a wording is approved, what it rules out becomes the
owner's word for every later agent, noticed or not, and that a goal's reach is worth showing because
it surfaces effects wider than the owner intended. The rival, a narrower wording as the default
repair, rules out cases the owner never ruled out, which the next round reports as a new reach. It
derives from `goal@the-owner-decides`: the owner states what the project is
for, and a wording narrowed without the owner's word states what the owner did not.

### A fresh goal reviewer reads every version of a goal draft before the owner rules, in a draft, a whole-set and a merge mode `##goal-reviewer-agent`

`agent@knowledge-architect-goal-reviewer` edits nothing in the project's tree and hosts the goal
standard. In draft mode,
goal-setting dispatches it before every ruling of the owner, on the whole batch of new and reworded
goals, every relevant statement of the owner verbatim whether or not the drafter drew on it, and
the root's goals home, `register@goal`, a goal written outside it being a finding, and again on each
repaired or reworded version, so the version shown is a version reviewed. In whole-set mode it reads
the root's goals home and gives every goal's boundary block material, on which the owner judges rule 4. In merge mode it is the goals axis of the review before
a merge, per `design@agent-skills@goals-axis-in-the-review-before-a-merge`. Each mode's own checks
fire only on the input its brief carries, so one fragment serves three modes. How it grades is
`design@agent-skills@goal-finding-grades`, and when its reviews stop
`design@agent-skills@goal-review-stops-on-old-wording`.

It is fresh, never a fork, because the drafter is anchored on its own reading: in rootpoint and
thaum a draft's excess reach went unnoticed by the drafter and the owner alike, which is the nearest
rival, the drafter checking its own draft, refuted. It reads every statement of the owner, not only
those the drafter drew on, so a statement the drafter left out still reaches the check of a part
dropped. The owner reported, unsure, that the goals of a project's root which refine no other stay in the
tens, which is every goal of a project since none refines another, and that one agent reads at
least 100 goals when it does only that; no rule splits a larger set
before evidence asks for one: the review of the whole goal set splits a set into clusters for each
reviewer's focus, per `design@agent-skills@whole-set-rounds`, not for one agent's reach. It serves
`goal@the-owner-decides`, under which the owner sets and changes the goals: the
owner rules each goal with what it requires and rules out shown by a reader apart from the drafter.

### The goal reviewer grades each finding by what it changes in an agent's act, beside the route that says who answers it `##goal-finding-grades`

Each finding carries a route, `settled`, which the drafter repairs, `intent`, a question only the
owner answers, or `contradiction`: a statement of the owner that conflicts with a goal or with
another statement, a part of the statements a draft drops or turns around without showing it, or a
goal ruling out what another requires, which the drafter never resolves alone. Each also carries a
grade, from a table in the agent's definition with a row for each finding of the standard:
`blocks`, a finding that changes what agents do against the standard or against the owner's
statements; `asks`, a question the owner rules on; `minor`, a finding that changes no agent's act.
The owner argued that, with `minor` as the only grade, more grades of gravity might help the
reviews converge.

A finding of rule 5, two intents in one goal, is `minor`: the owner argued that such a
finding does not change what an agent does in the project, and that no overlap at all between goals
is probably out of reach.

The findings of the kinds, of a measure and of a refinement are graded by who settles them:

- a goal that is no purpose, scope or ranking is `blocks`, routed `intent`: it binds outright what
  an argument should settle, and whether anything the project provides would lose its reason to
  exist without it is the owner's to say;
- a goal outside the root's goals home, and a measure, are `blocks`, routed `settled`, since
  `design@agent-skills@goals-home-at-the-root-only` and
  `design@agent-skills@what-shows-a-goal-met-is-design` decide them;
- a clause that closes a question of when, how much or by what means, and a statement that a goal
  refines another, are `asks`, routed `intent`: whether the clause is part of the purpose, and
  whether the intent holds without the other goal, are the owner's;
- a question a goal leaves open of when, how much or by what means is no finding, per
  `design@agent-skills@goal-one-meaning-any-breadth`.

A term with two meanings in the project is `blocks` where the report names the act an agent taking
the other meaning would take, and `minor` otherwise. Rule 3 has such a word defined or replaced in
either case, a `settled` repair; a second sense that moves no agent changes no act, which is what
`minor` means, and a grade fixed by the row whatever the act fed the stop findings that changed
nothing. That `minor` finding is none on what a goal binds, which is never `minor`, as the last
paragraph of this head says: a second sense that moves no agent changes nothing the goal binds.
The rival, `asks`, sends the owner a question that no intent of the owner answers.

The evidence is the review of thaum's whole goal set at its pin move to knowledge-architect 0.10.0,
by that project's retrospective report, not re-measured here: a line the reporting session added
to each brief, "Plausible misreading:", naming that act, read "none" or "low" for all ten `blocks`
findings on old wording of one round, and the rounds stopped only once thaum's owner counted the
findings that named one. The message of the commit "[agent-skills] The goal reviewer grades a
two-sense term `blocks` only where the report names the act the other sense would produce" keeps
that evidence. The owner took in the generic part of that "Plausible misreading:" line, in the
grading shape the session built, per `goal@generic-tools-and-procedures-are-shipped`, so that a
term with no plausible misreading does not block the rounds.

A departure from words the owner approved as a default of the drafter is `asks`, routed `intent`,
never a contradiction of a part of the owner's statements dropped. An approval approves the idea and
the direction, not the wording, per `design@agent-skills@ruling-read-by-its-direction`, and an
approval of the session's default is no ground, per `design@agent-skills@heads-stand-on-argument`,
so the default's words state no intent of the owner that a contradiction would guard; a departure
that relaxes the approved position is still a question the owner rules, which `asks` is. The rival,
a contradiction graded `blocks`, counted the move of procedures out of a ventus batch's goals to
design, after its owner asked for that move, as a blocking finding against the owner; the message of
the commit "[agent-skills] A goal default answers a case by its layer alone, rule 6 asks a ranking only where no state meets both, and an approved default is no statement of the owner" keeps the case.

No finding on what a goal binds is `minor`, since a `minor` finding does not reach the owner as a
question of intent. A draft-mode review of goals that held a measure, recorded in
`git show 0d2668e8^:docs/goal-reviews/2026-10-31-review-before-merge.md` flagged the reason
requirement of `goal@only-needed-instructions` only as unmeasured, `minor`; the goal
was written with that requirement, and a later branch removed it on the owner's word that it was
wrong and missed when the owner read the drafts.

**Relies on:**

- `design@agent-skills@goals-home-at-the-root-only`
- `design@agent-skills@what-shows-a-goal-met-is-design`
- `design@agent-skills@goal-one-meaning-any-breadth`

### A goal review stops at its first round, from the second on, with no blocking finding left on the wording the previous round read `##goal-review-stops-on-old-wording`

A goal review in rounds, in draft mode and over the whole goal set alike, stops when a round from the
second on reports no `blocks` finding on old wording, the words the previous round read and no repair
or rewording of the owner changed since, whatever the finding's route, or when the owner says so.
From the third round on, where a round's `blocks` findings on old wording are no fewer than the
previous round's, and from the second round on, where every `blocks` finding on old wording is a
`contradiction`, the session puts the stop to the owner instead of running another round. The
findings of the round that stops go to the owner beside the goals, unrepaired. Where the owner stops
the rounds after a round's repairs, the owner's stop prevails: the session tells the owner that those
repairs are unreviewed, and the goals axis of the review before the merge,
`agent@knowledge-architect-goal-reviewer` in its merge mode, reads them. The version each round
read is kept in the conversation for a batch of three goals or fewer and in the record for a larger
one. The stop bounds what a review of goals costs, the rounds its reviewers run and the questions
the owner answers at each, a cost no goal ranks.

- **It counts old wording** because each round's repairs write new wording, in which the next round
  finds defects at least as readily, per `design@agent-skills@convergence-count-scope`. In this
  repository's review of the whole goal set after the standard's revision, 25 of round 3's 28
  `blocks` and `asks` findings were on wording round 2's repairs wrote; a stop that waits for new
  wording to be clean does not stop. A rewording of the owner writes new wording as a repair does,
  and the rounds after it go on with the same count. The rival, a count started again at each
  rewording of the owner, cannot stop before its second round, so it costs a round per rewording,
  and nothing argues that a reviewer finds defects in words the owner wrote less readily than in
  words a repair wrote.
- **It counts `blocks` findings alone**, the grade that changes what an agent builds, per
  `design@agent-skills@goal-finding-grades`; an `asks` finding goes to the owner beside the goals.
  The owner leaned to a stop that probably asks `blocks` findings to reach zero, and said that use
  would show whether zero is reachable. In the same review, the `blocks` findings on old wording
  went from 3 at round 2 to 1 at round 3, and the owner stopped the rounds by word after round 3's
  repairs, so that review does not show zero reached.
- **One round with no `blocks` finding is weak evidence that none remain.** The grounding,
  `path@agent-skills@docs/grounding/goal-standard.md`, supports a stop that counts only the findings
  that change what is built, set in advance, and adds that, if the rate of one inspection pass
  transferred to goal reviews, which is an assumption, one round with no blocking finding is weak
  evidence that none remain. The stop does not claim that no defect remains: it ends the rounds, the
  owner rules with the last round's findings beside the goals, and the goals axis of the review
  before the merge reads the goals again before they reach the main branch, the second reading
  that a stop on several rounds with no `blocks` finding would buy with more rounds.
- **It counts every route.** A `blocks` finding routed `intent` or `contradiction` goes to the
  owner. While no repair changes its wording, as when the owner's answer keeps the wording, it
  stays on old wording and keeps the count from falling, so the stop goes to the owner, who holds
  its answer. A stop that counted the `settled` findings alone would end a review with a blocking
  question of the owner's still open. Where every `blocks` finding on old wording is a
  `contradiction`, the stop goes to the owner from the second round: the session resolves no
  contradiction alone, so no repair of the batch clears one, and a further round reports it again
  at the cost of its reviewers, for a comparison the standing contradiction already decides. A
  contradiction left out of the count, the rival, would let the rounds stop with it unanswered, as
  a stop on the `settled` findings alone would.
- **The stop goes to the owner when the count does not fall**, which gives the owner's intent that a
  review of goals stops after a few rounds a mechanism with no fixed count of rounds, which nothing
  measured would set. The comparison applies from the third round, since the first round sorts no
  wording, so the second round has no earlier count on old wording to compare with.
- **The owner's stop after a round's repairs prevails over another round**, since the rule admits
  the owner's word as a stop, and a further round run against it would override the owner. The
  repairs are named as unreviewed so that the owner rules knowing it, and the merge mode reads the
  goals a branch adds or changes, so no repair reaches the main branch unread.
- **One rule serves both modes**, since both review goals by the same reviewer in rounds whose
  repairs write new wording; two stops for one kind of review gave the session two rules to apply to
  one moment.

A draft-mode review with no stop does not end. One batch of reworded goals went through five
draft-mode reviews, with 8, 10, 6, 6 and 6 findings, each round's repairs or the owner's answers
bringing new findings; and the one goal of a new Component went through five draft-mode reviews,
the owner twice shown a version no review had read. The owner reported, of the review of the whole
goal set, that its non-convergence came in part from the corrections of earlier rounds, which had
unforeseen effects applied together, and that a review of one goal or a few converged more reliably,
which the one goal reviewed five times in draft mode does not support. The rivals: a stop on no
`blocks` finding over all wording, `rejected@agent-skills@goal-review-stop-over-all-wording`, held
open by the wording each round writes; and a stop of the whole-set review at a fifth of the first
round's count, `rejected@agent-skills@goal-review-stop-at-a-fifth`.

The corpora of these measurements are in the history. The five-round cases are recorded in the
closed issue that
`git log --diff-filter=D -- crates/agent-skills/docs/open-issues/a-goal-the-draft-review-read-was-reworded-again-for-a-defect.md`
finds. The counts of the review of the whole goal set are in its record, which
`git log --diff-filter=D --name-only -- docs/goal-reviews/` lists as
`path@elsewhere@docs/goal-reviews/2026-11-03-goal-standard.md`; the goals it ruled are those of
the commit "The goals the owner ruled at the end of the review of the whole goal set, under the
revised standard".

**Relies on:**

- `design@agent-skills@convergence-count-scope`
- `design@agent-skills@goal-finding-grades`

### A goal's wording proposed in another activity is ruled as its own item, never inside a batch approval of other items `##goal-edit-ruled-alone`

A goal's wording that a plan's default, a review's repair, an audit's item or a design discussion
proposes is drafted under `skill@knowledge-architect-goal-setting@drawing-out-intent` as its own
item, with its boundary block, and the owner's word on a batch of other items never covers it. The
planning skill's `skill@knowledge-architect-planning@plan-reviews`, the review skill's
`skill@knowledge-architect-review@what-review-leaves` and the design skill's
`skill@knowledge-architect-design@threads-and-states` each restate it in one sentence with the
pointer. In thaum, a goal reworded as a plan's default was approved in one word with the plan's
other defaults and set the goal against another; a review caught it only after the ruling. So the
rival, the review row alone, catches a batched goal edit only after the approval it rides on. It
serves `goal@the-owner-decides`.

### The review of the whole goal set runs inside goal-setting, by the goal reviewer, not as an axis of the project audit `##goal-set-review-in-goal-setting`

`skill@knowledge-architect-goal-setting@whole-set-review` reviews every goal of a project, on the
owner's request, and the owner schedules the review that a pin move across a version whose Migration
entry names it owes, per `design@agent-skills@owed-audit-waits-for-the-owner-s-schedule`. It follows
goal-setting's methodology, a fresh reviewer and goals ruled by the owner, since the owner rules on
every goal before it merges, so an audit's split between repairs that merge on the session's word
and items put to the owner has nothing to split. The owner argued that an activity is its
methodology, not the scope of what it reads: two activities that follow different methodologies are
two, and are not bundled in one skill, per `design@agent-skills@one-skill-per-activity`. The review
shares means with the audit, rounds of fresh reviewers, a committed record and a stop on a count,
per `design@agent-skills@whole-set-rounds`; its methodology stays goal-setting's because no goal
merges from the review on the session's word: the owner rules on every goal of the set before the
branch merges, where an audit's settled repairs merge on the session's word. That argument defeats
the rival, a fourth axis of the project audit with its saved workflow,
`rejected@agent-skills@goal-set-review-as-an-audit-axis`.

**Relies on:**

- `design@agent-skills@one-skill-per-activity`

### The review of the whole goal set holds no check of the consumer scope: an existing project meets it at its pin move, through the Migration entry asking for its consumer interface head `##consumer-scope-met-at-pin-move`

The goal reviewer's whole-set mode raises no finding for a goal set that does not say whom the
project serves, with what service and under which conditions, the questions goal-setting's first
step asks. An existing project, whose goals were drafted before that step asked them, meets them at
its pin move: the release that ships the consumer interface rule carries a Migration entry asking
each project to write its consumer interface head, or heads, from its goals, and writing that head
reads the goals for the consumers they name; where they name none, the work goes to goal-setting,
where the first step asks the questions. Without that head the code-claims reviewer and the status
line have no record to read, per `design@agent-skills@consumer-interface-recorded-in-heads`, so the
entry is owed anyway,
and it is an occasion whose own work needs the goals read, as `design@agent-skills@audit-triggers`
admits. It is a decision about an absence, which no text states, so it earns its head by entry
test 2.

The nearest rival adds that check to the whole-set review, triggered at the pin move. It lost on two
grounds: it predicts a behaviour no session has been seen to have, a consumer interface argued from
a goal set too thin to support it, which `design@agent-skills@behaviour-additions-need-real-use`
leaves to an issue rather than an instruction; and a Migration entry naming the whole-set review has
every adopting project run a review of its whole goal set for one question, the trade
`design@agent-skills@audit-triggers` refuses for the default criteria of a Component. On
goal-setting's first step, the owner reported judging that a project's goals answering these questions is not very critical, since goals
naturally tend to cover them, while a project must still be told that its goals need to answer
them, which that step does; the same judgement weighs against the rival. The design this decision did not keep:
`rejected@agent-skills@consumer-scope-check-in-whole-set-goal-review`.

**Relies on:**

- `design@agent-skills@consumer-interface-recorded-in-heads`
- `design@agent-skills@audit-triggers`

### The review of the whole goal set runs in rounds the owner answers, over a record committed in docs/goal-reviews/ `##whole-set-rounds`

Each round dispatches together one goal reviewer per set of goals that touch each other, in draft
mode, and one in whole-set mode; the sets give each reviewer a cluster to read against every rule,
which is focus, not a bound on what one agent reads; the session writes the repairs and its defaults
in the goals home of the working tree, and puts every question of intent and every contradiction to
the owner in one message, the next round waiting for the answer. The record, one file
`docs/goal-reviews/<YYYY-MM-DD>-<subject>.md`, holds each round's counts per reviewer, rule,
grade, route and old or new wording, outcomes and defaults, the
owner's answers verbatim and each round's boundary blocks, from that round's reviewers; it is
committed each round with the round's drafts, and every brief names it. It is committed with the
owner's last answers before the goals the owner ruled last are written, and the commit that writes
them, or a later commit of the same branch, deletes it. The rounds stop by the rule of
`design@agent-skills@goal-review-stops-on-old-wording`, over the `blocks` findings of every reviewer
of the round; the round that meets the stop writes no repair, and its findings go to the owner beside
the goals, so the goals the owner reads are the goals a round reviewed, and the boundary blocks of
that round alone describe them. The owner then rules on the goals as the tree holds them, with those
blocks, per `design@agent-skills@goal-batch-ruled-in-the-tree`. The primer's knowledge table carries the
record's row for every project.

The owner proposed the procedure's six steps from what this repository's own review of its 31
goals showed. The session added the whole-set reviewer in every round, the boundary blocks in the
record, the open questions named in every brief from the first round on, and the rule that the
round meeting the stop writes no repair. The record of that review is in the history of its branch,
`git log --diff-filter=D --name-only -- docs/goal-reviews/`. Rounds the session ran on its own
defaults, with no answer of the owner between them, did not converge, 91 then 88 findings, and set
defaults against the owner's approved words, which only a later round caught. The counts fell only
once the briefs named the questions already open. The whole-set reviewer, run beside the set
reviewers, alone found two conflicts between goals of different homes. The record is committed
because the owner's words stay verbatim only in a deliberation record, and a session's scratch
space, the nearest rival, is lost to the next session. For the same reason the owner's last answers
are committed in the record before a commit deletes it: a commit message attributes a decision to
the owner and does not quote the owner, per `skill@knowledge-architect-decision-recording@head-shape`, so a record deleted by the commit
that records the owner's last ruling holds the last answers in no tree. The record of a pass of a project audit keeps
the same order, per `skill@knowledge-architect-project-audit@record-of-an-audit`; the rival, the
last answers written by the commit of the ruled goals and the record deleted by a later one, costs
the same two commits and gives two records of the owner's rulings two orders. It is not the ledger
`rejected@agent-skills@ledger-written-during-discussion` rejects: a stale ledger of a discussion is
corroborated by the conversation alone, while each round's reviewers read this record against the
tree and report an open question it misstates, and the owner answers it each round. The set
reviewers found most of the findings, and the whole-set reviewer the conflicts across homes. It
serves `goal@the-owner-decides`: every question of intent and every
contradiction reaches the owner, who rules on the goals.

### A goal-setting batch of more than three goals is drafted and ruled in the tree, three or fewer in the conversation `##goal-batch-ruled-in-the-tree`

A batch of three goals or fewer is drafted in the message and ruled by slug. A larger batch is
written in the goals home of the working tree, its source marks, its boundary blocks and the
reviewer's findings in a record of `path@knowledge-architect@docs/goal-reviews/`, and the owner
rules on the batch as the tree holds it, naming each goal dropped or reworded. The owner argued that
a larger batch is read more readily in the tree, and found ruling by slug inconvenient for the 31
goals of this repository's review; the session generalised it, ruling on each goal by slug costing
the owner more than it checks for any larger batch; the owner's word on the batch is still an
explicit word, so no goal is accepted by silence. The threshold is the session's reading of the
owner's bound of two or three goals, at its upper end. The rival, a tree draft still ruled slug by
slug, keeps the cost the owner named and adds nothing that a goal named on the ruling does not give.
The cost it weighs is the owner's time in ruling, which no goal bounds. It is stated in
`skill@knowledge-architect-goal-setting@drawing-out-intent`,
`skill@knowledge-architect-goal-setting@whole-set-review` and the primer's knowledge table.

### The drafts of a goal batch ruled in the tree are committed each round, so the commit of the owner's last answers records the ruling `##goal-batch-drafts-committed-each-round`

A batch ruled in the tree, per `design@agent-skills@goal-batch-ruled-in-the-tree`, has each round's
drafts committed on the branch with the record, and the commit that writes the owner's last answers
into the record records the ruling, before the goals the owner ruled last are written, per
`design@agent-skills@whole-set-rounds`. That commit always changes a file, where the commit that
writes the goals can change none when the owner rules the batch as drafted, and a record carried by
a message rides on a commit that changes a file, per
`design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`. Which commit records
the ruling follows from the committed drafts: its rival, the goals' commit, loses only because the
drafts are already committed, so the two statements are one decision.

The drafts are committed each round because the goal reviewer runs the checker's commands, and a
subagent that does gets a worktree detached at a commit, never the live tree, per
`skill@knowledge-architect-review@review-invariants`: only a commit gives a round's reviewers the
drafts. A commit also keeps the tree clean between rounds, so no git operation of the review runs
beside uncommitted drafts, and it lets the record's commit cite a drafted goal by a reference that
resolves there. The nearest rival, the drafts left uncommitted and read in the live tree by a
draft-mode reviewer, which edits nothing in the tree, keeps the tree dirty for the whole review, and leaves the
record no form of a drafted goal that both its commit and the tree accept. The drafts written in the
record rather than in the goals home lose the checker's rules on a goals home over them, per
`design@check@goals-home-cites-only-goals-and-root-homes`. A committed draft the owner has not ruled on is not yet
a goal: the goals axis of the review before the merge reports each goal edit of the range whose
ruling no commit message records, per `design@agent-skills@goals-axis-in-the-review-before-a-merge`,
so no unruled draft reaches the main branch unreported. Committed drafts leave a session a move
that obeys both the record committed each round and the check that every reference of a commit
resolves, per `design@agent-skills@no-two-installed-instructions-contradict`. It is stated in
`skill@knowledge-architect-goal-setting@drawing-out-intent` and
`skill@knowledge-architect-goal-setting@whole-set-review`.

**Relies on:**

- `design@agent-skills@goal-batch-ruled-in-the-tree`
- `design@agent-skills@whole-set-rounds`
- `design@knowledge-architect@a-record-rides-on-a-commit-that-changes-a-file`
