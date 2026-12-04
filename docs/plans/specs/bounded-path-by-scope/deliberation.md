# The threads and arguments of the spec on one bounded path, chosen by the scope of the change

## Threads

### The work is bounded when each Component it writes into keeps its function and no dependent adapts, within one branch `##bounded-work-test`

Proposed by the agent in the reply to round 1, as its draft of the criterion the owner proposed in
round 1. Final state: approved, in round 5. Arguments: `argument@bounded-path-by-scope@arg-1`,
`argument@bounded-path-by-scope@arg-3`, `argument@bounded-path-by-scope@arg-5`,
`argument@bounded-path-by-scope@arg-6`, `argument@bounded-path-by-scope@arg-7`,
`argument@bounded-path-by-scope@arg-8`, `argument@bounded-path-by-scope@arg-9`,
`argument@bounded-path-by-scope@arg-14`, `argument@bounded-path-by-scope@arg-16`,
`argument@bounded-path-by-scope@arg-21`, `argument@bounded-path-by-scope@arg-24`,
`argument@bounded-path-by-scope@arg-26`. Shape: the README's Decided design, "The test". In round 2
the owner agreed with the shape, except that "adapt" had to be defined so that it is not the same as
a change of the public API; the reply to round 2 gave the definition. In round 4 the owner said there
was nothing to contest in the reply to round 3, which the agent read as covering the definition and
the one-branch condition, and held the thread presumed-settled to the checkpoint; the owner confirmed
the whole checkpoint table in round 5. The P2 clause was added at the premortem. Harvest: row 1, the
rewrite of `design@agent-skills@bounded-path-in-design`; row 3, P1.

### One bounded path replaces bounded work and the in-change path, chosen by the test `##one-bounded-path`

Proposed by the owner in round 1. Final state: approved. Arguments:
`argument@bounded-path-by-scope@arg-2`, `argument@bounded-path-by-scope@arg-10`,
`argument@bounded-path-by-scope@arg-13`, `argument@bounded-path-by-scope@arg-19`,
`argument@bounded-path-by-scope@arg-21`. Shape: the README's Decided design, "One bounded path".
The owner agreed in round 2. F2, in the reply to round 3, reopened it: the bounded path commits no
transcript; F2 was the session's default, which the owner approved in round 4, the session having
ranked its cost, which no goal ranks. The clause on a session ended early, which F2's default
had withdrawn, rests since the second discussion on
`thread@bounded-path-by-scope@sessions-end-between-pieces-of-work`, on the owner's argument of round
6 that the full path has the same gap (`argument@bounded-path-by-scope@arg-27`). The
completions of the reply to round 3 (one branch, the exclusion of the move of an adopting project's
documents, the scout's timing) were confirmed with the checkpoint table in round 5. Harvest: row 1,
the rewrites of `in-change-path`, now `design@agent-skills@bounded-path-records-in-the-commit-message`, `design@agent-skills@bounded-path-in-design`
and the heads they reach; row 2.

### A decision met during work lands in planned work as today, and moves bounded work to the full path on the same branch when it fails the test `##decision-met-in-planned-work`

Proposed by the agent in the reply to round 1. Final state: approved. Arguments:
`argument@bounded-path-by-scope@arg-11`, `argument@bounded-path-by-scope@arg-15`,
`argument@bounded-path-by-scope@arg-17`, `argument@bounded-path-by-scope@arg-20`. Shape: the README's
Decided design, "Where a decision met during work lands". The owner's argument of round 2 defeated
the clause that moved such a decision to a branch of its own; the agent withdrew it in the reply to
round 2, and the owner agreed to the revised shape in round 3. F3, in the reply to round 3, removed
the owner's per-case choice and added the decision's own record search; the owner agreed in round 4.
Harvest: row 1; row 3, P5.

### On the bounded path a touched head owes only what the change writes, moves or makes false, and each older debt opens an issue `##bounded-path-leaves-older-debts`

Proposed by the owner in round 1, shaped by the agent in the reply to round 1 as shape 2 of the
touched-head issue. Final state: approved, in round 5. Arguments:
`argument@bounded-path-by-scope@arg-4`, `argument@bounded-path-by-scope@arg-12`,
`argument@bounded-path-by-scope@arg-18`, `argument@bounded-path-by-scope@arg-22`,
`argument@bounded-path-by-scope@arg-23`, `argument@bounded-path-by-scope@arg-25`. Shape: the README's
Decided design, "Older debts on the bounded path". The owner agreed in round 2. The repair of the
plan reviews widened the rule to every change no plan document plans, on the owner's argument of
round 1 that a debt older than the change is outside its scope, which holds whatever path the change
took; the removal clause of `design@agent-skills@existing-heads-on-touch` is D2 of the README. F1, in the reply to
round 3, proposed opening no issue and leaving the debts to the next audit, since a project audit
takes no action on a recorded finding; the owner argued in round 4 that the audit's outcome instruction
might be the wrong one, and the agent then returned the thread to an issue per debt, of kind
`deferred`, its trigger the next pass of the design-record axis, resting on `thread@bounded-path-by-scope@audit-acts-on-recorded-findings`.
A rule for a split issue the search grades `trigger-met`, added at assembly from
`design@agent-skills@splits-planned-before-work` to answer a searcher's item, was put to the owner
after the plan reviews as D1 of the README, and dropped at its default, which the owner approved. Harvest: row 1, the
rewrite of `design@agent-skills@existing-heads-on-touch`; row 3, P3; row 5, the touched-head issue.

### The paths are named the bounded path and the full path `##path-names`

Proposed by the agent in the reply to round 1. Final state: approved, the owner having agreed in
round 2 and the first search having found nothing against it. Arguments:
`argument@bounded-path-by-scope@arg-10`. Shape: the README's Decided design, "Names". Harvest: row 1.

### The merge of a spec apart from its work stays out of scope `##spec-merge-timing`

Proposed by the agent in the reply to round 1. Final state: approved, the owner having agreed in
round 2 and the first search having found nothing against it. Arguments: none beyond its proposal,
that the owner's proposal does not cover it. Shape: the README's Decided design, "The merge of a spec
apart from its work". Harvest: row 5, the misread issue narrowed to it.

### A project audit acts on a finding an issue records, unless the issue holds a reason to wait `##audit-acts-on-recorded-findings`

Opened on the owner's argument of round 4, shaped by the agent in the draft and in the reply to
round 4 after the second search. Final state: approved, in round 5. Arguments:
`argument@bounded-path-by-scope@arg-23`, `argument@bounded-path-by-scope@arg-25`. Shape: the README's
Decided design, "A project audit acts on a finding an issue records". The second search added the
reason to wait of a re-entry point naming another occasion. Harvest: row 1, the rewrites of
`design@agent-skills@audit-outcomes`, `design@agent-skills@audit-passes-repeat-while-the-count-falls`
and `design@agent-skills@verifier-in-the-run`.

### The owner does not end a session in the middle of its work, and a session ended anyway is the owner's to recover `##sessions-end-between-pieces-of-work`

Opened in the second discussion, on the owner's arguments of rounds 6 and 7, and proposed by the
agent in the reply to round 7 as a bullet of the design skill's expectation set. Final state:
approved. Arguments: `argument@bounded-path-by-scope@arg-27`,
`argument@bounded-path-by-scope@arg-28`, `argument@bounded-path-by-scope@arg-29`,
`argument@bounded-path-by-scope@arg-30`, `argument@bounded-path-by-scope@arg-45`. Shape: the
README's Decided design, "Sessions end between pieces of work". The owner agreed in round 8; the
agent held it presumed-settled until the third search had run; under
`thread@bounded-path-by-scope@expectations-as-principles` it moved from the design skill's set to a
workflow-wide expectation, recorded as a principle. The owner confirmed it with the checkpoint table
in round 15. It is the ground on which F2's clause on a session ended early was withdrawn, per
`thread@bounded-path-by-scope@one-bounded-path`. Harvest: row 7.

### The workflow is designed for the situations its expectations state, and a design that adds an instruction or a check names the situation it serves inside them `##workflow-designed-within-expectations`

Opened on the owner's question of round 9, proposed by the agent in the reply to round 9 as a
principle. Final state: approved, in round 15. Arguments: `argument@bounded-path-by-scope@arg-31`,
`argument@bounded-path-by-scope@arg-32`, `argument@bounded-path-by-scope@arg-33`,
`argument@bounded-path-by-scope@arg-43`, `argument@bounded-path-by-scope@arg-44`,
`argument@bounded-path-by-scope@arg-45`. Shape: the README's Decided design, "The umbrella
principle". The owner's argument of round 10, that without it the workflow and the checker can grow
without bound, replaced the agent's draft argument. The draft's clause that the set gains a
situation "on the owner's word" left after the third search, on the owner's ruling of round 14 that
the expectations are principles. The distinction from `principle@ask-by-reliance` was added from the
third search. Premortem Q1 added the clause that a rejection names the expectation. The owner
confirmed the checkpoint table in round 15. Harvest: row 7.

### Each expectation is a principle of its own, and the installed text delivers the set `##expectations-as-principles`

Proposed by the agent in the reply to round 10, as shape A, answering the owner's point of round 10
that the searchers do not read the set. Final state: approved. Arguments:
`argument@bounded-path-by-scope@arg-34`, `argument@bounded-path-by-scope@arg-35`,
`argument@bounded-path-by-scope@arg-43`, `argument@bounded-path-by-scope@arg-44`,
`argument@bounded-path-by-scope@arg-47`. Shape: the README's Decided design, "Each expectation a
principle". The owner agreed to shape A in round 11.
The third search put to the owner whether the expectations are principles or goals; the owner ruled
in round 14 that they are principles, the set's argument being the argument for its existence and no
scope on target projects. The owner confirmed the checkpoint table in round 15. Harvest: row 7.

### The conversion of the existing expectation sets is done in this branch `##expectation-conversion-scope`

Proposed by the agent in the reply to round 10, as its default against a separate branch. Final
state: approved, in round 11. Arguments: `argument@bounded-path-by-scope@arg-37`. Shape: the
README's Decided design, "Each expectation a principle", and step 7. A fork: this branch over a
separate branch, the session ranking the cost of a record half-converted until a later branch lands
above the size of this branch, which no goal ranks; the owner approved that default in round 11.
Harvest: none beyond row 7.

### The agent-configuration skill is loaded when a design discussion decides what an agent-facing text will instruct `##agent-config-loaded-when-designing-instructions`

Proposed by the owner in round 11, shaped by the agent in the reply to round 11. Final state:
approved. Arguments: `argument@bounded-path-by-scope@arg-38`,
`argument@bounded-path-by-scope@arg-39`, `argument@bounded-path-by-scope@arg-43`. Shape: the
README's Decided design, "The agent-configuration skill at design time". The third search graded
`design@agent-skills@admission-rules-home` `conflicts`, `check-reversal`; the agent answered that
the head gains the member, the thread's own decision. The owner confirmed the checkpoint table in
round 15. Harvest: row 7.

### The expectation sets are one fragment hosted by the texts that apply them `##expectation-set-as-fragment`

Proposed by the owner in round 12, shaped by the agent in the reply to round 12. Final state:
approved. Arguments: `argument@bounded-path-by-scope@arg-40`,
`argument@bounded-path-by-scope@arg-41`, `argument@bounded-path-by-scope@arg-42`,
`argument@bounded-path-by-scope@arg-46`, `argument@bounded-path-by-scope@arg-48`. Shape: the README's
Decided design, "The expectations as one fragment". The owner ruled in round 13 that it needs no
search of its own; the agent noted that the third search, then running, read both entries it
touches, `design@agent-skills@expectation-set-bounds-scope` as a seed and
`rejected@agent-skills@separate-expectation-sets-file` as a pull-in, and neither verdict bore
against it. The owner confirmed the checkpoint table in round 15. Harvest: row 7.

### No root CLAUDE.md line asks sessions to confront their additions with the expectations `##no-root-line-for-expectations`

Proposed by the agent in the reply to round 10, answering the owner's suggestion of round 10 of a
root CLAUDE.md line. Final state: superseded by
`thread@bounded-path-by-scope@agent-config-loaded-when-designing-instructions`, in the reply to
round 11. Arguments: `argument@bounded-path-by-scope@arg-36`, `argument@bounded-path-by-scope@arg-38`,
`argument@bounded-path-by-scope@arg-39`. Shape: the README's Losing alternatives.

## Arguments

### Bounded work is work that changes no advertised function, which correlates with little design `##arg-1`

Round 1, the owner. Bears on `thread@bounded-path-by-scope@bounded-work-test`. The owner proposed
defining bounded work as work that changes no advertised functionality, in the sense of the effects
the project achieves rather than of API compatibility, unrelated to how many decisions are taken
though correlated with it: where no such function changes, little design is likely decided, and what
is decided is local, so a reviewed plan can be skipped. The owner's examples: a bug fix, with the
reserve that a design defect can have a wide scope; a dependency update; a fix of documentation or
of another record; a test case; a port to another platform; a small user option of low impact; a
visual adjustment of an interface.

### The two short paths may be one, keeping the record search, since the change and its effect are contained `##arg-2`

Round 1, the owner. Bears on `thread@bounded-path-by-scope@one-bounded-path`. The owner proposed
that the in-change path and bounded work may be the same, triggered on the same conditions; that
the record search stays in both, being smaller since the previous work; and that a plan can be
skipped because the change is small and its effect contained, the reviews before the merge covering
the rest.

### A maintenance Component can bear on the whole design while facing no consumer, so the criterion is the overall function `##arg-3`

Round 1, the owner. Bears on `thread@bounded-path-by-scope@bounded-work-test`. The owner judged the
criterion of consumer-facing functionality flawed: a maintenance Component, such as the test harness
of another project of the owner, can bear on the project's design as a whole without facing any
consumer. The owner proposed instead the overall function a Component achieves in the project as
the criterion, with a change of surface-level behaviour as a flag that the work may not be bounded,
and a short record search still warranted to verify the property.

### A bounded path made to split touched code or records may lose its bounded scope at review `##arg-4`

Round 1, the owner. Bears on `thread@bounded-path-by-scope@bounded-path-leaves-older-debts`. The
owner argued that the bounded path should not be made to split the code it touches or various
documentation records, or it might end up losing its bounded scope at review time.

### No record describes a Component's overall function, and surface-level behaviour read literally covers every change `##arg-5`

Round 1, the owner. Bears on `thread@bounded-path-by-scope@bounded-work-test`. The owner was unsure
how to apply the criterion: no kind of record was meant to describe a Component's overall function,
and surface-level behaviour read literally would include almost every change, since a change that
changes no behaviour at all is hardly a change. The owner's message ends mid-sentence, on an example
case; the agent assumed the end was the test-harness case and said so.

### The record already shows the diagnosis: the head-count test misclassified two of three uses, and the timing test is misread `##arg-6`

The reply to round 1, the agent. Bears on `thread@bounded-path-by-scope@bounded-work-test` and
`thread@bounded-path-by-scope@one-bounded-path`. Verbatim: "The current bounded test is "no decision
earns a head". In the 3 bounded uses that W1 of the tmp-cleanup retrospective counted, it was wrong
twice. Each time only the review before the merge caught it. The in-change path is chosen by *when
the work began*. Sessions misread that test (instances 1, 3 and 7). Instance 7 already records the
view that the choice is "more about the size and the scope of the change"."

### A record of a Component's function exists: the root head that argues its existence `##arg-7`

The reply to round 1, the agent. Bears on `thread@bounded-path-by-scope@bounded-work-test`. Verbatim:
"The primer's knowledge table gives "what a Component is for" a home: the root design head that
argues the Component exists. This repository has one per crate". The README holds each Component's
contract.

### The purpose head alone is too coarse: a whole new command leaves it true `##arg-8`

The reply to round 1, the agent. Bears on `thread@bounded-path-by-scope@bounded-work-test`. Verbatim:
"A whole new `klarch` query command leaves `query-crate` true, yet you would probably not call it
bounded. The test needs a second part." The second part is the contract.

### The rivals: the head-count test, and the criterion with no record anchor `##arg-9`

The reply to round 1, the agent. Bears on `thread@bounded-path-by-scope@bounded-work-test`. Verbatim:
"Nearest rival: keep the current "no head earned" test. Your argument and the 2-in-3 count defeat
it." and "Second rival: your criterion with no record anchor, judged by the session alone. It fails
the checkability criterion."

### One path removes the misreadings, the third condition and the tripwire's premise, at the cost of heads checked only before the merge `##arg-10`

The reply to round 1, the agent. Bears on `thread@bounded-path-by-scope@one-bounded-path` and
`thread@bounded-path-by-scope@path-names`. Verbatim: "A reply with an argument no longer throws the
work off the path. That removes the two readings of instance 5.", "The third condition (no second
shape) goes. This answers `the-open-space-test-may-admit-every-problem`.", "The tripwire
`a-shortcut-decision-earns-a-head` loses its premise." and "The bounded path may now write and
reverse heads, and only the review before the merge checks them." The agent proposed the names
"bounded path" and "full path", the term "in-change path" leaving the primer's coined terms.

### A decision met in planned work lands there; a record-only decision takes the bounded path, since a plan carries work `##arg-11`

The reply to round 1, the agent. Bears on `thread@bounded-path-by-scope@decision-met-in-planned-work`.
Verbatim: "A decision met inside work that a plan document plans: my default is that it lands in that
work, as it does today." and "A record-only decision, which no work implements: my default is that it
takes the bounded path whatever the test says, since a plan document carries work, per
`design-home-is-built-intent`." The same reply also proposed moving a decision met in unplanned work
that fails the test to a spec and a branch of its own, which `argument@bounded-path-by-scope@arg-15`
defeated.

### Older debts: shape 2 of the touched-head issue, applied where its cascade happens `##arg-12`

The reply to round 1, the agent. Bears on `thread@bounded-path-by-scope@bounded-path-leaves-older-debts`.
Verbatim: "A touched head owes only the statements the change writes, moves or makes false. Each
older defect gets an issue entry. This is shape 2 of the touched-head issue, applied to the case
where that issue says the cascade happens.", "A module-split signal over code the work only touches
opens an issue." and "A change that gives a Component a second reason to change already fails
#bounded-work-test, so that case is consistent."

### This change is itself not bounded, and takes the full path `##arg-13`

The reply to round 1, the agent. Bears on `thread@bounded-path-by-scope@one-bounded-path`. Verbatim:
"This change is not bounded under either the old test or the new one, because it changes what the
design skill does for every project. It takes the full path: a spec, then its build."

### "Adapt" is not a change of the public API: a mechanical migration keeps the work bounded `##arg-14`

Round 2, the owner. Bears on `thread@bounded-path-by-scope@bounded-work-test`. The owner agreed
with the shape of the test, but asked that what "adapt" means in the contract part be defined so
that it is not the same as the public API: the public API can change in some ways in bounded work,
such as a function changing location or name or an enum gaining a variant, which make a consumer
migrate mechanically rather than adapt to changed behaviour.

### A decision the current work needs cannot land on a separate branch `##arg-15`

Round 2, the owner. Bears on `thread@bounded-path-by-scope@decision-met-in-planned-work`. The owner
argued that a decision met in unplanned work that fails the test cannot land in a separate branch
when the current work needs it. The owner doubted the case arises in practice, describing it as a
decision found late while implementing a slice, which the work needs in order to land, and judged
that, if it does, the clause as written causes a significant problem. The reading that such a
decision is planned work is the agent's, in `argument@bounded-path-by-scope@arg-17`.

### Adapt is a change of behaviour or of a choice; a mechanical migration leaves the dependent no choice `##arg-16`

The reply to round 2, the agent. Bears on `thread@bounded-path-by-scope@bounded-work-test`. Verbatim:
"A dependent **adapts** when it must change what it does: its behaviour, or a choice of its own. A
**mechanical migration** is a change in which every edit a dependent must make follows from the
change alone and leaves the dependent no choice. A migration that is mechanical keeps the work
bounded, even if it breaks the build." On the enum: "The test is whether the new arm's body can be
written from the change's own description." On checkability: "For each break a dependent meets, the
commit message states the migration as an instruction, such as "rename X to Y". If that instruction
can't be written without "decide how to…", the work was not bounded."

### Planned work keeps its decisions; bounded work found unbounded moves to the full path on the same branch `##arg-17`

The reply to round 2, the agent. Bears on `thread@bounded-path-by-scope@decision-met-in-planned-work`.
Verbatim: "Moving the decision to "a branch of its own" works only for a decision the current work
can land without. Splitting it out is the wrong default." Inside planned work, "The test is not
applied there, because the plan's review already covered that work's scope." Inside unplanned bounded
work: the session stops and reports a material finding, "the work moves to the full path **on the
same branch**", a spec is written for the whole work and reviewed before the rest is built, and the
code already written stays. "The default is the spec, because the guard was skipped on a
classification that has just proven false." The cost: "the spec is written after part of its work
exists. Instance 6 of the misread issue showed a spec written after its work has little left for the
cold-implementer review to change. Here only part of the work exists, so the review still judges the
rest."

### F1: an audit takes no action on a recorded finding, so issues for older debts would be skipped `##arg-18`

The reply to round 3, the agent, from the first search. Bears on
`thread@bounded-path-by-scope@bounded-path-leaves-older-debts`. Verbatim:
"`design@agent-skills@audit-outcomes` says that when an issue entry already records a finding, the
project audit takes no action on it. So if each bounded change opened an issue per older defect, the
design-record audit would skip exactly those defects" and "`design@agent-skills@audit-repairs-the-whole-record`
already makes the audit the repair of the whole record, and the audit reads every head anyway." Its
default, no issue and the debts left to the next audit, lost to `argument@bounded-path-by-scope@arg-23`;
its other clause, that a split signal over code the work only touches still opens a `design` issue
"because no audit reads code", stands.

### F2: the bounded path commits no transcript, and the commit message carries the rulings attributed `##arg-19`

The reply to round 3, the agent, from the first search. Bears on
`thread@bounded-path-by-scope@one-bounded-path`. Verbatim: "The bounded path commits no transcript of
its discussion." and "There is no home for a transcript without a plan document. Default: accept it.
The commit message carries the owner's rulings, attributed, as
`design@agent-skills@plan-records-the-exchange` requires of the in-change path. The argument is that
the test keeps the effect inside one Component's function, so a lost verbatim word costs little.
This weighs a cost no goal ranks, so it is yours to rule on." The owner agreed in round 4.

### F3: the per-case choice fails the work's own test, so it is no fork; the decision gets its own search `##arg-20`

The reply to round 3, the agent, from the first search. Bears on
`thread@bounded-path-by-scope@decision-met-in-planned-work`. Verbatim: "That rival fails the test the
work itself decides, so it is not a defensible shape and not a fork (`goal@the-owner-decides`, via
`issue@agent-skills@texts-send-the-owner-more-than-the-closed-list`)." and "the decision met mid-work
gets a record search of its own before the spec's plan reviews, as
`design@agent-skills@record-searched-before-the-work` requires". The owner agreed in round 4.

### More than one branch takes the full path; the move of an adopting project's documents stays planned; the scout follows the test `##arg-21`

The reply to round 3, the agent, from the first search. Bears on
`thread@bounded-path-by-scope@one-bounded-path` and `thread@bounded-path-by-scope@bounded-work-test`.
Verbatim: "across branches, decided design that is not yet built needs a home, and
`design@agent-skills@design-home-is-built-intent` names the plan document as that home. So a large
port, for example, is a milestone even if it changes no Component's function.", "`design@agent-skills@adopting-existing-docs`
argues the move decides which recorded decisions still hold. That head stands, and the bounded-path
text names it as an exception." and "When the test sends work to the full path, the scout is
dispatched then. Each signal it reports opens a thread with its own search, under the existing
rule."

### The two triggered issues are decided without changing the work `##arg-22`

The reply to round 3, the agent. Bears on
`thread@bounded-path-by-scope@bounded-path-leaves-older-debts` and
`thread@bounded-path-by-scope@one-bounded-path`. Verbatim: "Our decisions are argued from scope, not
from counts of review rounds. An older debt is outside the change's scope however many rounds it
would cost, and the plan review is dropped because the effect is contained. So no comparison is owed,
and the commit records why." and, of the issue on whether items are cited where they bear, "Its
questions don't bear on the class check we add, so it is left open". The owner said in round 4 that
there was nothing to contest.

### The audit's outcome may be the wrong instruction: an audit should act on such a finding `##arg-23`

Round 4, the owner. Bears on `thread@bounded-path-by-scope@audit-acts-on-recorded-findings` and
`thread@bounded-path-by-scope@bounded-path-leaves-older-debts`. Answering F1, the owner judged that
the audit's outcome instruction might be the wrong one, finding it odd for an audit not to take the
opportunity to act on such a finding. In the same message the owner agreed to F2 and F3.

### "Nothing to contest" read as covering the definition of adapt and the one-branch condition `##arg-24`

The reply to round 4, the agent. Bears on `thread@bounded-path-by-scope@bounded-work-test`. Verbatim:
"I read it as also accepting #bounded-work-test, with "adapt" defined as a change of behaviour or a
choice the dependent must make, and the one-branch condition. That reading leaves the thread
presumed-settled until the convergence checkpoint, where you confirm it or correct it." The owner
confirmed the checkpoint in round 5.

### The audit acts on a recorded finding unless its entry holds a reason to wait, a re-entry point naming another occasion included `##arg-25`

The reply to round 4, the agent, from the second search. Bears on
`thread@bounded-path-by-scope@audit-acts-on-recorded-findings`. The search found three heads to
rewrite: `design@agent-skills@audit-outcomes`, `design@agent-skills@audit-passes-repeat-while-the-count-falls`
and `design@agent-skills@verifier-in-the-run`, the last because "That listing cannot show a reason to
wait, so the verifier now reads the issue entry itself." The gap: "my list of reasons to wait missed
a `design` issue whose re-entry point is a later discussion. An audit that repaired it would pre-empt
that discussion." And: "An older-debt issue from the bounded path names "the next pass of the
design-record axis" as its re-entry point, so the audit acts on it." The sites the draft missed:
"the three saved audit workflows, which count drafts marked known."

### The premortem's causes, no acceptance criteria, and a spec rather than a milestone `##arg-26`

The reply to round 4, the agent. Bears on every thread. The causes P1 to P6 are the README's
Premortem. Verbatim: "No acceptance criteria. Each decision here would show itself wrong only in
later sessions' use, which is a tripwire's ground, not a check the built text can apply." and "This
is a **spec**: one branch, with no design session needed between steps." The owner confirmed the
table, the presumed-settled threads included, in round 5.

### The gap F2's clause answered exists on the full path too `##arg-27`

Round 6, the owner. Bears on `thread@bounded-path-by-scope@sessions-end-between-pieces-of-work` and
`thread@bounded-path-by-scope@one-bounded-path`. In the same message the owner approved D1 and D2 at
their defaults. On F2, the owner argued that the same would apply if a session on the full path ended,
for whatever reason, before the spec is written.

### A rule only on the bounded path protects against a risk the full path accepts `##arg-28`

The reply to round 6, the agent. Bears on `thread@bounded-path-by-scope@one-bounded-path`. Verbatim:
"The full path has the same gap between convergence and the commit of the spec, and no rule covers it
there either. A rule only on the bounded path would protect against a risk the full path already
accepts."

### No rule can make a session write what it has not written; recovery is the owner's `##arg-29`

Round 7, the owner. Bears on `thread@bounded-path-by-scope@sessions-end-between-pieces-of-work`. The
owner argued that the gap is not a lack of rule: no rule can make a session write the plan document,
or a decision it has taken, before it has written it. The owner proposed making it an expectation of
the workflow that sessions are not ended in the middle of their work, recovery, where one is, being
ensured by the human owners driving the agents, by resuming the session or recovering what they can;
nothing inside the workflow or the checker can cover such cases.

### The expectation sets are the record's home for such an assumption `##arg-30`

The reply to round 7, the agent. Bears on
`thread@bounded-path-by-scope@sessions-end-between-pieces-of-work`. Verbatim: "The record has a home
for exactly this kind of statement: `skill@knowledge-architect-retrospective@expectation-sets`", "Its
entries are not rules for the owner. They bound what counts as a defect of a skill", the proposed
bullet, "**The owner does not end a session in the middle of its work.** Where one ends anyway,
before the work or its decisions are written, the owner recovers it: by resuming the session, or from
its transcript. No text of the workflow and no check can cover a decision that was never written.",
and "The withdrawn clause from F2 gets its ground here: it's not that the bounded path needs no
rule, but that no rule can do this on any path." The owner agreed in round 8, approving D3 in the
same message.

### The workflow may need a principle that it is designed under the expectation set `##arg-31`

Round 9, the owner. Bears on `thread@bounded-path-by-scope@workflow-designed-within-expectations`.
The owner asked which head exists on the expectation set, and judged that a design principle might be
needed stating that the workflow is designed under that set, which narrows the situations it is
expected to work in.

### The existing head is narrower: one skill, and only after the fact `##arg-32`

The reply to round 9, the agent. Bears on
`thread@bounded-path-by-scope@workflow-designed-within-expectations`. Verbatim:
"`design@agent-skills@expectation-set-bounds-scope` ... "An installed skill's scope is bounded by a
stated expectation set, which the retrospective carries."", "**It is not about one skill.** It holds
on the bounded path, the full path, a review or an audit alike." and "**It must bind every design
decision, not only retrospective findings.** It would have rebutted the F2 clause *before* it was
proposed". The agent's draft argument, that a rule for an outside situation cannot be followed or
grows the text for every session, was replaced by `argument@bounded-path-by-scope@arg-33`.

### Without the principle, instructions and checks grow without bound `##arg-33`

Round 10, the owner. Bears on `thread@bounded-path-by-scope@workflow-designed-within-expectations`.
The owner argued that the principle matters because without it the workflow or the checker can grow
indefinitely in instructions or checks, to cover an unbounded number of adversarial situations,
environments and owner behaviours.

### The set must reach the searchers, and a design is confronted with it `##arg-34`

Round 10, the owner. Bears on `thread@bounded-path-by-scope@expectations-as-principles` and
`thread@bounded-path-by-scope@no-root-line-for-expectations`. The owner proposed that the principle
be the main home of the set itself, since otherwise the searchers do not get the set in their work
list and cannot judge a design against it; the owner was unsure of the shape, each expectation being
probably its own decision. The owner suggested that the act a reader takes on the principle is to
confront the design with the set, and that the root CLAUDE.md might also instruct sessions to
confront their additions with it.

### Shape A, one principle per expectation, against one principle for the set and the umbrella alone `##arg-35`

The reply to round 10, the agent. Bears on `thread@bounded-path-by-scope@expectations-as-principles`
and `thread@bounded-path-by-scope@workflow-designed-within-expectations`. Verbatim: "A record search
reads every principle in the scope of the Components the planned files touch. Each expectation then
reaches every searcher whose work touches those Components", "The installed retrospective section
keeps delivering the sets to installing projects, since a project holds the installed text and not
this repository's principles.", of shape B "It bundles about ten decisions, each with its own
argument, which `design@agent-skills@one-decision-per-head` rules out.", of shape C "The searchers
would still not read the set, so your second point would stay unmet.", and of the umbrella's text "A
design decision that adds an instruction or a check names the situation it serves, and that situation
is inside the expectation set."

### A root line would restate what the search and the admission standard deliver `##arg-36`

The reply to round 10, the agent. Bears on
`thread@bounded-path-by-scope@no-root-line-for-expectations`. Verbatim: "A session already meets the
expectations at both points where it adds something", a design decision through the design skill's
search, and "An instruction is judged by the admission standard of the agent-configuration skill,
which already reads the expectation sets". `argument@bounded-path-by-scope@arg-38` found the second
point late.

### A half-converted set would grade designs against part of it `##arg-37`

The reply to round 10, the agent. Bears on `thread@bounded-path-by-scope@expectation-conversion-scope`.
Verbatim: "Your second point only holds once the set is whole in the record. A half-converted set
would grade designs against part of it, and read as if it were complete.", "The conversion relocates
decisions that already exist and adds none." and "That weighs scope against a period of incomplete
record, which no goal ranks, so it is yours to rule." The owner agreed to shape A with the default in
round 11.

### The admission standard is read when an instruction is written, after the design chose it `##arg-38`

Round 11, the owner. Bears on
`thread@bounded-path-by-scope@agent-config-loaded-when-designing-instructions` and
`thread@bounded-path-by-scope@no-root-line-for-expectations`. The owner argued that a gap remains:
the agent-configuration skill is read when an instruction is written, not when deciding which
instructions will be written, so the design step may not have the admission standard before it; the
owner proposed that the skill gain an activation clause for designing agent instructions.

### Shape A covers this repository, not an adopting project, so the trigger is needed there `##arg-39`

The reply to round 11, the agent. Bears on
`thread@bounded-path-by-scope@agent-config-loaded-when-designing-instructions`. Verbatim: "Loop step
1 of the design skill reads the principles home whole before the first round.", "It does not cover
an adopting project. Its design sessions read its own principles. The installed expectation sets stay
in the retrospective skill, which no design session loads." and "**Cost:** a design discussion about
workflow text also loads that skill. That is the case where its standard decides the outcome, so the
load is spent where it applies."

### The agent-configuration skill reaches the set by a pointer `##arg-40`

Round 12, the owner. Bears on `thread@bounded-path-by-scope@expectation-set-as-fragment`. The owner
observed that the agent-configuration skill points to the retrospective skill for the set, and
proposed that the set be a fragment.

### A fragment adds no pointer, and inlining serves the design-time read `##arg-41`

The reply to round 12, the agent. Bears on `thread@bounded-path-by-scope@expectation-set-as-fragment`.
Verbatim: "`rejected@agent-skills@separate-expectation-sets-file` rejected a file of its own
*reached by pointers*, because "the file adds one pointer and removes none". A fragment adds no
pointer: the build inlines the set into each host.", "A pointer read at design time is the one most
likely to be skipped.", "**Hosts:** the retrospective, the intake and the agent-configuration skill,
the three texts that apply the set. It is not inlined into the design skill." and "each host applies
the set, so by the primer's rule a host that applies a statement pays nothing for loading it."

### The fragment changes and reverses nothing, so it needs no search of its own `##arg-42`

Round 13, the owner. Bears on `thread@bounded-path-by-scope@expectation-set-as-fragment`. The owner
ruled that no further search was needed, judging that the thread changes and reverses nothing. The
reply to round 13 grounds it on the third search's selection, which held both entries the thread
touches.

### The third search: goals or principles, the asks, and the admission standard's readers `##arg-43`

The reply to round 13, the agent, from the third search. Bears on
`thread@bounded-path-by-scope@expectations-as-principles`,
`thread@bounded-path-by-scope@workflow-designed-within-expectations` and
`thread@bounded-path-by-scope@agent-config-loaded-when-designing-instructions`. On
`design@agent-skills@goals-bind`, graded `conflicts`: "My draft of the umbrella said the set "gains a
situation on the owner's word". By that head, this makes the expectations goals in disguise.", with
two shapes, P, principles argued, the default, and G, goals of whom the workflow serves. On
`principle@ask-by-reliance`: "an ask is of what a *project holds*, its files and its declarations,
and the setup skill lists and checks each one. An expectation is of how the *owner drives sessions*,
which no check can verify." On `design@agent-skills@admission-rules-home`: "#agent-config-loaded-when-designing-instructions
adds a design discussion to that list, so the head is rewritten with that member."

### The expectations are argued: implausible situations that only excessive text could cover, outside the goals `##arg-44`

Round 14, the owner. Bears on `thread@bounded-path-by-scope@expectations-as-principles` and
`thread@bounded-path-by-scope@workflow-designed-within-expectations`. The owner ruled that the
expectations are principles, and argued why the set exists: an expectation enters where an
adversarial situation is noticed that the workflow could not handle without excessive instructions,
that is not plausible, and that can be argued to lie outside the nominal situations the workflow must
work in, since a person who put themselves in it on purpose would probably not pursue the goals the
project serves; covering it would make the project less efficient at its goals. The owner stated
that this is the argument for the set's existence, not a scope on target projects.

### The premortem of the second discussion, and no acceptance criteria `##arg-45`

The reply to round 14, the agent. Bears on every thread of the second discussion. The causes Q1 to Q3
are the README's Premortem. Verbatim: "No acceptance criteria, for the same reason as before." The
owner confirmed the checkpoint table, the presumed-settled thread included, in round 15.

### The pointer's argument in the fragment head does not tell a pointer from a fragment `##arg-46`

The amendment after the second discussion, the session's decision. Bears on
`thread@bounded-path-by-scope@expectation-set-as-fragment`. `design@agent-skills@shared-text-fragment`
says "The expectation sets stay behind a pointer, since the reader needs one skill's set, which
varies per finding". The section a pointer reaches holds every skill's set too, so the reader loads
them all either way, and the argument ranks neither. The fragment removes the pointer, whose cost is
the one `primer@where-knowledge-goes` names: the reference resolved, the location found and the
target read, and the risk that the session acts from memory instead, paid at the design moment
`thread@bounded-path-by-scope@agent-config-loaded-when-designing-instructions` adds. The head's
sentence is rewritten at harvest row 7.

### The review skill's set is converted with the design and setup sets `##arg-47`

The amendment after the second discussion, the session's decision. Bears on
`thread@bounded-path-by-scope@expectations-as-principles`. The section
`skill@knowledge-architect-retrospective@expectation-sets` holds a third set, the review skill's, of
one expectation: "A branch spans one session, or a few within a day or two." The thread's argument,
that the searchers must read the whole set, covers it: a set converted without it would grade
designs against part of it, as `argument@bounded-path-by-scope@arg-37` says. It is a member the
argument covers, so it is recorded directly.

### The agent-text reviewer applies the sets, so it hosts the fragment `##arg-48`

The amendment after the second discussion, the session's decision. Bears on
`thread@bounded-path-by-scope@expectation-set-as-fragment`. `agent@knowledge-architect-agent-text-reviewer`
hosts `path@agent-skills@fragments/admission-evidence.md`, per `FRAGMENT_HOSTS` in
`path@agent-skills@src/lib.rs`, whose lines 30 to 33 say a finding outside a skill's expectation set
is no gap: the reviewer applies the sets, as the agent-configuration skill and the intake do, the two
other hosts of that fragment. By the thread's own rule, a fragment hosted by the texts that apply it,
the reviewer is a fourth host. No other installed text hosts that fragment.
