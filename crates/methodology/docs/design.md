# Design

## Delivery

### Identify every range of a frozen answer `##bounded-answer`

A transport can remove the middle of a response. Give each unit its
ordinal, total count, byte interval and original length. Mark both ends
with the document digest, expected span, unit count, summary and payload byte counts, and
continuation or completion.
Distinguish a final part from a complete answer. A reader can spot gaps
and request the original range. Compare the whole page when received bytes
are available. Neither boundary markers nor a successful send prove receipt.

Bind a cursor to the full artifact, including the input revision. A position
alone could silently combine two answers after a change. Prefer complete
units, splitting an oversized one at UTF-8 boundaries. Reject a budget
that cannot advance. Give the same cursor and a retry budget for one
character because larger offsets can grow the envelope. The caller must expose the full artifact for recovery.

### Bound both text and token estimates `##delivery-budget`

A harness may limit bytes independently of model context. Count the
entire rendered page against both limits. Default to 14,800 UTF-8 bytes
and 5,000 estimated tokens based on the transport probes in the plan.
Charge one token per three ASCII bytes rounded up and one per non-ASCII
byte. This deliberately leaves less room for multilingual text. A true
token count would need the specific model's tokenizer. These defaults
are provisional and callers can lower either limit for their transport.

## Guidance

### Select within an activity and role `##guidance-selection`

A main session can decide how to route a question. A searcher needs the
question field and evidence, without the main session's routing duties.
Bind the audience before applying observed conditions or explicit topics.
Return an error for an unavailable topic. A caller can recover a missed
trigger without broadening the worker's assignment. Retain the source and
reason for each selection or exclusion for inspection outside the brief.

Select common requirements first and append matching project additions in
declaration order. A fixed sequence of activity phases would hide a duty
that returns after review. Evaluate current observations each time.
Include the inputs and entire project source revision in the document
identity so changing an inactive condition also expires old cursors.
Transport limits alone leave the selection unchanged.

### Version the project targets `##project-additions`

Use a tracked source with versioned activity and role names. A directory
mirroring a particular harness installation would bind the project to its
layout. Private headings can move without breaking a project addition.
Keep public retrieval topics distinct from record citations. The project
pin selects behaviour, while durable rationale belongs in the record.

Accept text, alternative triggering conditions and shared fragments.
Strip maintenance comments before expansion. Reject indented or fenced
comments to avoid leaking notes or silently deleting example content. Validate all targets and
fragments, including unused ones. Deferring a stale name until activation
could hide a missing requirement for months. Restrict references to named
fragments in the same source. This avoids reading arbitrary files or
accidentally injecting local configuration. Reject cycles and bound depth
and expansion because repeated references can multiply a small input.

### Preserve the configured workflow across environments `##configured-workflow`

Apply the project's pinned methodology together with its additions.
An outside skill or instruction may fill a gap. It cannot silently
displace an applicable project requirement. Otherwise two sessions with
different personal configurations could produce different obligations
from identical project inputs. A user-level worktree preference once
conflicted with the project's pool rules. The owner gave project rules
precedence where they spoke. Report an actual conflict with a binding
harness constraint to the main session for resolution.

Distinguish four sources of requirements.

| Source | What to follow |
| --- | --- |
| Project requirements | Respect owner reservations, repository rules and operating conditions. |
| Shared instructions | Investigate before action, involve owners in consequential choices, preserve useful knowledge, verify results and obtain independent scrutiny. Choose techniques according to risk. |
| Operation contracts | Meet the inputs and recovery conditions of an operation when choosing it. For example, managed merge review needs session evidence. |
| Mechanical integration checks | Pass the checks the project requires, whichever techniques supplied the work. |

Turning a useful technique into a universal requirement makes exceptions
accumulate as different tasks expose its limits. A one-issue branch can
receive meaningful independent scrutiny directly. Requiring a managed
operation there would make assembling its evidence part of every such
change. The existence of a ledger entry alone establishes nothing about
the quality of the investigation.

A failed operation still needs reconciliation. Check for running workers,
preserve their results and disclose any remaining gap. Use another approach
when it can meet the responsibility safely. A project's explicit requirement
for a specific method still applies.

### Derive review assignments from observations `##review-axes`

For managed review derive the assignments from the supplied scope. Require the main
session to explain the observed facts, omissions and boundary coverage.
A path can establish that a Rust file changed. It cannot establish that
a decision was made and lost. Always include an independent consistency
reader, and add project responsibilities without dropping built-in ones.

Separate transcript assembly from review of the resulting plan. At
integration examine the transcript again after the other outcomes.
The former catches missing instructions before they bias other readers.
The latter checks what became of findings and owner decisions per
`design@methodology@transcript-review-last-before-merge`.
A closing reviewer cannot substitute for a missing initial pass.

Reviewers choose their own counterexamples, history lookups and focused
experiments in their disposable slot, under the isolation the project
arranges per `design@methodology@routine-tool-permissions`. The implementer still runs routine
verification before review. When each lookup went through main, a
code-claims reviewer exhausted its attempts asking for evidence, and
a consistency reviewer given only the combined patch left per-commit
attribution unverified. A passing test today cannot show that an
earlier run happened, so a claim about that run needs that run's
evidence. A probe the host prevents stays a reported gap for main to
supply. A workspace-wide expensive run or further paid dispatch needs
an assignment that warrants its cost. Cold and specification-first
readers are told to avoid discussion, search reports and history that
reconstructs the solution. Their shell can reach these, so that boundary
relies on the reader's conduct.

**Relies on:**

- `design@methodology@transcript-review-last-before-merge`
- `design@methodology@routine-tool-permissions`

### Test an instruction by the act it changes `##instruction-admission`

The executable methodology applies one admission test to every proposed
change of behaviour, including an act required by a recorded decision.
The record can settle why a check is needed. It cannot settle whether
every reader needs another instruction. A release step requiring a
version check received opposing readings on this distinction. Treating
a recorded step as exempt would admit the same behavioural rule on
one surface and challenge it on another.

Name the act or essential fact lost without the text. Show how the
failure arises, including what can go wrong by following the instruction
itself. Compare with leaving it to judgement, changing the existing
wording or automating a check. Count the cost each time the instruction
is delivered. Keep a qualification only when a plausible reading or
known mechanism would otherwise lead to a materially different act
that ordinary judgement cannot reliably correct. For example, a module
move can make a symbol reachable by more callers while preserving a
passing build. Preserve reach as part of the move's contract. This
same test applies to a destructive cleanup or a lost record. A separate
exception for code changes would miss both. Listing every imaginable
mishap defeats `principle@economy-of-delivery`.

The staged check can stand on the defect it catches before commit.
Common guidance and additive project instructions need a clear conflict
rule so that a local addition cannot silently remove a duty. Neither
needs an exemption. Keep the arguments that future changes could defeat.
A one-off motivation or rewrite alone earns no permanent design entry.
The installed comparison suite retains its earlier standards until cutover.

### Match evidence to the claim `##evidence-scope`

A harness probe can establish a mechanical fact about a particular
version, such as a tool being listed. A direct observation of a basic
action can establish that under the supplied instructions a worker did
or omitted that action on this occasion. Keep the setup, event and
limitations. A successful read says nothing about the quality of the
judgement that follows. Neither observation estimates a success rate.

Judge work quality from real use. A synthetic assignment graded by its
finished result depends both on how well the assignment represents
real work and on the grading judgement. Repetition alone cannot repair
an unrepresentative task. This restriction leaves room for deterministic
tests of assembly, delivery and state transitions with invented input.
Reasoned arguments, primary external sources and direct observations
can support a change without a prior incident. Separate the predicted
consequence from an observed one. Retain the evidence on which a lasting
decision depends.

## Project entry

### Own only an exact introduction at the root `##root-introduction`

Agents need the project's command and the boundary of required work even before
they know how to reach the tools. Put the entry instructions first in AGENTS.md.
Route directly to session guidance so repository conditions arrive before work
starts. Name the optional operations separately. Listing previous Work through
orient can help recovery but carries no information a new task must supply.
Consult the activity on entry and revisit it when conditions change. Interleaving
two familiar activities does not by itself warrant another read.

Share one comparison between setup and checking. Accept the exact opening block
with LF or CRLF and preserve subsequent project bytes. A surviving marker elsewhere,
including a duplicate or a block with an outdated command, requires investigation.
The marker alone never grants permission to replace text. If both markers have
disappeared, treat all text as project prose and propose a prefix in the preview.

## Who carries the work

### Write for a frontier main session `##main-session-model`

The owner expects a frontier model to follow complex instructions through
long tasks and rarely miss a simple instruction such as reading a named
file before editing. This is a working assumption about the intended reader.
It gives no measured success rate. Avoid repeating a direction at every
possible entry point on speculation alone. Investigate actual omissions,
including whether the reader received the direction when needed.

Design discussions require this level of judgement. Tracking the requested
format alone gives no assurance that the agent challenged a premise or kept
every unsettled point open. A smaller model can take a bounded assignment
within its abilities. Responsibility for using its conclusions stays with
the main session under `design@methodology@at-least-one-independent-verification`.

### Routine operations can proceed without continuous approval `##routine-tool-permissions`

The owner assumes that adopting projects entrust routine work to agents
or arrange an environment where it can proceed independently. Requiring
a person to stay through every edit and test defeats the reduction in
supervision sought by `goal@extensive-agent-assistance`. See `assumption@routine-agent-access`. Leave tool permissions
and isolation to the project and harness. Permission to run a command
settles none of the decisions reserved by `goal@owner-direction-and-authority`.

### Reconcile a worker before release and name host limits at adoption `##worker-lifetime-delivery`

A report can arrive while a command it started still runs, and an
earlier session removed worktrees still in use after a dispatcher
returned. Release lets the next take discard the slot under
`design@worktree-pool@release-relinquishes-the-slot`, so main review
and grounding guidance carry the reconciliation. An unfinished reply,
timeout, cancellation, missing terminal evidence or surviving process
keeps the lease. Main inspects the attempt, establishes that activity
stopped, releases the take and starts a fresh operation, since
`design@orchestration@worker-invocation` keeps the failed launch. Replaying a
paid launch to recover a report is never the route. The common worker
brief carries the worker's own duty to finish or report what still runs.

Setup names host isolation and supervision as checks the adopter makes
directly. Setup cannot establish how long later commands run, and a
host can run detached processes outside the worker's process group.
General containment would need platform-specific supervision outside
project investigation, and `design@methodology@routine-tool-permissions`
leaves isolation to the project and harness. Setup also explains that each launch is paid and
that workers run shell commands with writes to their scratch and slot.

**Relies on:**

- `design@methodology@routine-tool-permissions`
- `design@orchestration@worker-invocation`
- `design@worktree-pool@release-relinquishes-the-slot`

### Independently verify claims the work acts on `##at-least-one-independent-verification`

The owner reports frequent lapses in self-verification. Before relying on
a worker's conclusion have another session inspect the source evidence.
The main session can do this itself or delegate the check. A successful
exit and a report accepted by the parser establish neither accuracy nor
coverage. Independent branch review covers the main session's own claims.

One independent check suffices unless the activity gives a reason for more.
A verdict alone introduces no new claim requiring another verifier. A new
account of what a repair changed does. A wrong confirmation can lead to
an edit immediately. A wrong refutation can lose a finding, so sample
refutations where the audit requires it. Preserve a decision to leave a
confirmed problem alone for the owner to see. Review the boundary if a
verified claim proves wrong or repeated verification buys no new evidence.

## Directing and recording work

### Keep owner judgements distinct from source evidence `##owner-rules-at-a-fork`

A session answers what a binding source settles. It challenges a mistaken premise and
returns unresolved rankings and irreversible acts to the owner. An answer to a proposal
carries only the scope and grounds actually given. Treating delegation as separate authority
let an irreversible correction through during review of the proposed procedure. A weaker
main agent following more forms still has to recognise these cases.
See `rejected@methodology@every-thread-closed-by-argument`,
`rejected@methodology@owner-reading-answer-put-back`,
`rejected@methodology@design-skill-for-weaker-models`,
`rejected@methodology@delegated-decision-state`.

### Let the investigation determine how many alternatives to consider `##structure-the-flow`

Test even the claim that there is no plausible rival. An alternatives quota rewards
inventing weak options and makes the chosen shape look better without testing it.
A fixed round limit can close an unresolved question just as new evidence appears.
The owner can stop the discussion or redirect the effort.

The original August 2026 four-turn probe with Opus 5, Sonnet 5 and Haiku 4.5
is evidence about specific actions only. The Haiku run reproduced the table,
introduced states outside the declared set and dropped open threads. A valid-looking
format cannot stand in for following the procedure. The original account is in
the retired agent-skills README. Draw no comparative quality ranking from this
scripted task, per `design@methodology@evidence-scope`.

### Preserve attribution at the point where it matters `##attribution-replaces-quotation`

Record the ranking that settles a fork and qualify reported facts. Keep the primary exchange
available for checking the plan. A quote alone leaves the implementer to reconstruct its
scope, and an approval of the result need not endorse the argument. A working draft helps the owner follow a long discussion and gives both
participants a place to examine the emerging design. It can go stale.
Check disputed intent against the original exchange. Requiring a ledger
of thread states on every turn adds a second task and cannot establish
the truth of what was entered.
See `rejected@methodology@owner-words-quoted-in-head`,
`rejected@methodology@ledger-written-during-discussion`,
`rejected@methodology@head-cites-every-owner-ruling`,
`rejected@methodology@owner-words-verbatim-in-plan-items`.

### Choose the bounded route after grounding `##bounded-path-in-design`

Choose a direct change when the outcome and consequences are sufficiently clear.
A small change transferring a choice to consumers may need substantial discussion.
A larger mechanical edit may leave every judgement in place. Ask whether
planning would help coordination or preserve a difficult handoff. A settled
change can still yield knowledge worth keeping.
See `rejected@methodology@every-decision-through-design-skill`,
`rejected@methodology@member-routed-by-approval-scope`,
`rejected@methodology@bounded-by-three-conditions`,
`rejected@methodology@in-change-path-by-timing`.

### Keep knowledge a later developer cannot recover cheaply `##record-gate`

The cost of rediscovery includes obtaining measurements again. Keep a reason in the
project when a likely reversal would lose it and the available files and commands do
not show why the rival lost. Commit messages preserve less frequently needed rationale.
Reapply this test when updating the record. Copying an instruction in many places costs
every reader and leaves competing versions after an edit.
See `rejected@methodology@directive-hand-copied-wherever-delivered`,
`rejected@methodology@decision-lined-in-the-commit-that-writes-its-head`.

### Put the placement tests at the act of recording `##one-home-for-head-rules`

Use recording guidance whenever work decides which reasons belong in heads. Call it from
other activities. Every producer, including a repair during review, can face the same choice.
Restating the tests separately had already led to inconsistent versions.
See `rejected@methodology@directive-hand-copied-wherever-delivered`.

### Check the consequences of reversal `##entry-test-1-reads-function-and-contract`

Give a retained reason a head when reversing its decision changes a Component's function
or contract. A forced mechanical edit alone can be large while leaving every decision to
the same party. A small change that transfers judgement to consumers changes the contract.

### Count sites governed by one reason `##entry-test-2-counts-the-sites-of-one-reason`

A retained reason belongs in a head when it governs several sites or an absence.
A citation counts only when the argument using it depends on that decision. Counting
every mention would reward duplicate text. An unwritten site may never be built.
At one site a local comment keeps a reason next to the change.
See `rejected@methodology@entry-test-for-unbuilt-work`.

### Split decisions by independent reasons to change `##partition-by-argument`

Keep parameters and exceptions with their rule. Separate arguments when a common set
of premises no longer defeats all rivals. Splitting on every distinct implementation
choice obscures which changes require revisiting the same evidence.
See `rejected@methodology@head-split-by-different-nearest-rivals`,
`rejected@methodology@head-split-by-independent-reversal`.

### Name the decision within its actual scope `##title-misleads-bar`

Use a truthful title distinguishing the rule from its closest rival. Keep detail in the
argument. A title listing today's instances misleads the next reader adding a member.
A plan thread can lead to several decisions, so it cannot supply their permanent identity.
See `rejected@methodology@title-states-built-instance`,
`rejected@methodology@title-tests-of-reach-and-full-scope`,
`rejected@methodology@thread-slug-is-entry-id`.

### Cite a rejected alternative from the decision it challenges `##rejected-citation-direction`

Keep only likely rediscoveries with a non-obvious defeat or grounds for reconsideration.
An argument can depend on several decisions and change independently. A citation from
each decision brings the rival back into view when that decision changes. A discussion
thread can contain both an adopted part and a discarded part.
See `rejected@methodology@every-losing-thread-recorded`.

### Reassess stale entries before preserving or removing them `##session-removes-an-entry-that-fails-its-tests`

Apply the same tests at deletion as at admission. Keeping an obsolete entry because it
already exists distorts later searches. Return removals resting on owner rankings,
reserved reports or remaining doubt to the owner. Report settled removals for correction.

### Preserve exact names where the spelling is evidence `##plain-text-exceptions`

Use checked references for dependencies. A specimen of a spelling or a reported diagnostic
must keep the form under discussion. Replacing the specimen with a resolving reference
can erase the defect it demonstrates. Keep such examples distinguishable from routing.

### Keep the issue's verdict evidence before its supplement `##an-issue-supplement-holds-what-no-verdict-needs`

Searches can read many issues before deciding which bear on the task. Reproduction details
can wait until repair. A qualification capable of reversing a verdict must stay in the
main text, because a reader deciding whether to open the supplement otherwise misses it.

## Planning and verification

### Match the plan to its landing units `##spec-and-milestone`

Use one plan shape across branch arrangements. A plan can itself organise changes
and explain why they land together or separately. Keep shared constraints at the
level where they can be understood and link to details needed for individual steps.
A separate step plan or repeating the milestone in each slice creates another authority
that the next design change must update. Keep unscheduled leads in issues. A roadmap
can order them without precommitting their solution.
See `rejected@methodology@spec-plus-detailed-plan`,
`rejected@methodology@no-roadmap`,
`rejected@methodology@milestone-holds-every-slice-design`,
`rejected@methodology@slice-spec-alone-as-audit-work`.

### Review the plan before implementation and remove it after harvest `##plan-lifetime`

Seek early challenge where implementation would make reversal expensive.
A separate plan merge is one way to do that. Identify needed moves and conformance work before dependent
changes. Review the surviving record with the plan still available as evidence and remove
it separately. Otherwise a final omission can disappear with its source.
See `rejected@methodology@conformance-in-the-harvest`,
`rejected@methodology@plan-document-deleted-with-its-harvest`,
`rejected@methodology@plan-landed-with-its-work-or-alone`.

### Reopen a defeated premise whenever it surfaces `##late-execution-gap`

A correction after audit can invalidate an approved thread just as an audit finding
can. The timing supplies no authority to rewrite the basis of approval. Preserve
unaffected work, hold dependent changes and seek an explicit ruling or reopen
design. This closes the earlier conflict between immediate correction of a false
technical claim and re-examination of what the owner had approved on that basis.

### Watch for silent failures of a premise `##tripwire-admission-test`

A step claim tests the implementation. An acceptance criterion names an observable
defeat of a decision at a later step or landing. Keep a longer watch when evidence can
surface only in later work, with a specific place to read it and a grounded threshold.
The agent applies these tests and reports exclusions. A firing reopens the decision
with the owner. Requiring a ruling for each candidate would charge the owner for
mechanical misses and failures already exposed by a gate.
See `rejected@methodology@owner-rules-each-tripwire`,
`rejected@methodology@recurrence-of-slips-fires`,
`rejected@methodology@owner-rules-each-criterion`,
`rejected@methodology@criteria-as-they-stand`,
`rejected@methodology@criteria-removed`.

### Review the transcript after resolving other findings `##transcript-review-last-before-merge`

Managed merge review reserves a closing transcript pass. For direct review,
scale the comparison to the exchange and the consequences of misrepresenting it.
An initial reading can recover missing commitments before dispatch. Only the closing
pass can compare the exchange with how the session disposed of the findings. Check
for omitted work or knowledge, invented facts or overstated owner direction, and
actions the owner should have been told about. Report discrepancies with evidence.
Repeating every clause makes the main session perform the comparison again.
See `rejected@methodology@transcript-reviewer-reports-every-clause`.

### Check repairs against the scope actually changed `##review-repair-appended-or-folded`

Append repairs unless the project's history rules require folding. Correct a wrong
surviving message in place. Recheck the original failure and any new risks, including repairs to the
record. Seek further independent scrutiny where a repair changes the substance.
A mechanical spelling correction rarely justifies repeating every earlier review. In the first goals slice, the 2026-11-11 W2 observation attributed all eight
record defects found on another pass to otherwise exempt repairs. Neither change
that triggered the pass had defects.

### Give adversarial reviewers the operating conditions `##reviewer-reads-touched-texts-whole`

Have reviewers of agent-facing text read each touched instruction in context. A local
edit can be unreachable, contradict an earlier duty or prescribe judgement at the wrong
moment. Give adversarial readers the actual operating conditions too. An invented setting
can make an impossible failure look actionable.
See `rejected@methodology@reviewer-not-told-the-operating-conditions`.

### Route findings by who can act on them `##met-outside-the-task-outcomes`

A mention in chat leaves a project defect undiscoverable in the next session. Repair
settled local errors or keep an issue with its grounds. Handle private machine facts
locally. A report about shared instructions needs intake against the affected version
before it becomes a project issue. Only the owner can authorise sending it.
See `rejected@methodology@finding-reported-not-recorded`,
`rejected@methodology@retrospective-finding-straight-to-issue`,
`rejected@methodology@owner-rules-each-intake-finding`.

### Count caught slips separately from silent failures `##caught-slips-named-by-instruction`

A corrected lapse says something about delivery even when the work landed correctly.
Group occurrences by instruction and version. Counting them as unresolved failures
inflates the work owed. Discarding them hides repeated misses at the same point.
The growth decision for repeated workflow audit passes addresses the interaction of
repairs accumulated across a whole corpus. Intake has evidence from a particular use.
See `rejected@methodology@recurrence-of-slips-fires`,
`rejected@methodology@growth-held-in-every-activity`,
`rejected@methodology@caught-slip-kept-as-finding-by-its-cause`,
`rejected@methodology@caught-slips-left-uncounted`.

## Intent, authority and goals

### A ruling holds while its premise holds `##fork-choice-in-weak-form`

Keep the alternatives and costs behind a choice so a later session can
tell whether a new fact or argument actually resolves the fork. Replaying a
known cost gives no reason to reverse a ranking. Where the source defeats
a technical premise, correct it and report the change. Where it defeats
the basis of an intent ruling, return the contradiction to the owner.
Only the owner changes goals. A choice between mechanisms does not acquire
the force of a goal through approval. See
`rejected@methodology@fork-choice-reversed-only-by-the-owner` and
`rejected@methodology@owner-intent-entry-test`.

### Expectations bound instruction changes `##expectation-set-bounds-scope`

Check a proposed instruction against the situations the workflow serves,
including how the owner drives a session. An imaginable lapse outside those
expectations could justify an unlimited number of extra instructions.
Apply `principle@judge-failures-in-context` when deciding what
to cover. Put the necessary operational assumptions in the guidance where
agents act on them. Adopting projects lack this repository’s principles.

### Give a goal one meaning at any breadth `##goal-one-meaning-any-breadth`

A root goal survives removing the implementation. A Component’s purpose
instead changes with its boundary. Putting goals there made a redesign
move owner intent. See `rejected@methodology@a-goal-for-every-component`.
Clarify genuine ambiguity. Insisting on a named set for every universal
progressively narrowed goals in the owner’s experience. A fixed sentence
count encouraged longer sentences. Show the owner cases that test reach,
keeping an example in the goal only to prevent a wrong reading. Otherwise
a reader can take a proposed solution as binding. See
`rejected@methodology@goal-universal-names-its-set`,
`rejected@methodology@goal-body-in-two-to-four-sentences` and
`rejected@methodology@goal-carries-reading-examples`.

### Design decides what shows a goal met `##what-shows-a-goal-met-is-design`

Earlier measures prescribed the questions a retrospective asked and three
properties of each edited unit. Including those mechanisms in goals bound
them without weighing alternatives. Decide the mechanism and evidence in
design so better evidence can change either while preserving the outcome.
A new project can state goals before it has any design or evidence of use.
See `rejected@methodology@goal-measured-by-evidence-from-use` and
`rejected@methodology@goal-measure-in-what-the-project-builds`.

### Review the whole goal draft against owner intent `##goal-review-stops-on-old-wording`

Give the owner the complete draft and bring unresolved readings back for
their judgement. Reviewers compare the draft against the owner's reasoning.
They can use examples to distinguish conflicting interpretations. A boundary
report per goal can drive progressively more specification even when the owner
wants direction. Preserve context and major choices without requiring round counts.
See `rejected@methodology@goal-set-review-as-an-audit-axis`.

In this repository’s
whole-set review after revising the standard, 25 of 28 blocking or asking
findings in round three concerned round two’s edits. Blockers on unchanged
wording fell from three to one before the owner stopped. This supports
separating edits from unchanged wording and leaves reaching zero unproved.
Reassess substantive edits and decide what another round could establish.
See `path@methodology@docs/grounding/goal-standard.md`,
`rejected@methodology@goal-review-stop-over-all-wording` and
`rejected@methodology@goal-review-stop-at-a-fifth`.

## Components and Rust development

### A Component owns decisions and needs an independent boundary `##component-cut-grounds`

Separate a decision domain beyond the holder’s purpose, a capability a
second consumer needs alone or code a dependency boundary must exclude.
A second reason to change can justify a module. Alone it would make every
local variation pay for its own record and dependency edges. Map each
Component holding Rust code to one crate so Cargo can enforce its boundary.
A cycle calls the cut into question. A shared parent can own common
decisions without code. See `path@methodology@docs/grounding/crate-boundaries.md`
and `rejected@methodology@module-directory-component`.

### Split a module where review needs a different reference `##module-split-guidelines`

Group code judged together against a contract, invariant, specification
or effect. A second subject can obscure what a reviewer must read.
Failure to read the whole file even when explicitly requested is another
signal. Default read limits vary, and line counts cannot show whether
a cut separates code that must be judged together. See
`path@methodology@docs/grounding/module-split.md` and
`rejected@methodology@module-split-at-a-size-threshold`.

### Keep a move separately verifiable `##move-lands-in-move-only-commits`

A move mixed with behaviour changes makes review reconstruct which edits
were necessary for relocation. Preserve visibility and caller paths in
passing move-only commits before dependent work so a failure in the move
can be distinguished from a failure in the change it enables.

### Goals identify the intended consumers `##consumer-interface-argued-from-goals`

Record in design which concrete commands, formats, documents and APIs
serve the consumers and uses the goals identify. Rust visibility also
serves internal crate boundaries. Promising stability for every public
item would make splitting a crate enlarge the consumer contract. Include
re-exports at the paths consumers use. See
`path@methodology@docs/grounding/rust-compatibility-policy.md` and
`rejected@methodology@semver-for-every-public-item`.

### Recheck consumer scope on adoption and pin moves `##consumer-scope-met-at-pin-move`

Writing or verifying the consumer record tests whether the goals identify
who needs each part and for what use. Take missing intent to goal-setting.
Requiring a whole-set review for this one question spends the effort even
when the existing goals answer it. Reconsider if review lets an interface
pass on insufficient goals. See
`rejected@methodology@consumer-scope-check-in-whole-set-goal-review`.

### Documentation lints follow definitions `##documentation-lints-asked-where-the-review-relies`

A re-export can make an internal crate’s item part of the consumer
interface. Rust reports missing documentation at the definition. Apply
the lints there too or a reviewer relying on them can miss a public gap.
See `rejected@methodology@documentation-lints-on-the-recorded-crates-alone`.

### Test accepted inputs on the adversarial axis `##no-security-axis`

Adversarial review already seeks accepted inputs causing loss, panic or
wrong answers within operating conditions. A separate security axis for
those failures would duplicate it. Setup also requires unsafe code to be
forbidden or confined to justified exceptions with undocumented blocks
flagged. Lints can require a justification without proving its correctness.
These checks give no general assurance of security.

### Run maintenance commands in release `##release-maintenance-build`

Building the workspace tests can replace the maintenance binary when
dependency features differ. Windows refused replacement of the running
gate command in CI. Separate release and dev outputs avoid that collision
while keeping aliases usable from subdirectories. See
`rejected@methodology@maintenance-crate-in-the-dev-profile` and
`rejected@methodology@maintenance-crate-in-a-target-directory-of-its-own`.

### Measure workspace optimization locally and in CI `##workspace-opt-level-measured`

Time an edit, test build and suite at levels zero and one with separate
targets. Set the profile through the environment so nested Cargo runs
inherit it. Include automatic CI where used. Here level one shortened the
local iteration but lengthened CI on every tested system, cold and warm.
Only the owner can weigh those costs when the measurements disagree.
See `rejected@methodology@local-iteration-alone-chooses-the-opt-level`.

## Division of work and grounding

### Keep responsibility with the main session `##session-carries-its-own-work`

Require independent judgement where the activity depends on a separate
reading. Otherwise leave delegation to the session. A survey can deliver
a result without transferring the design. For interdependent implementation
a brief can cost nearly as much as the work and still omit context. The
owner observed unexpected behaviour under a general division of labour
and a faster slice with only the required dispatches. Repeated grounding
and verification were suspected costs. Keep the tradeoff with context
growth in `rejected@methodology@work-divided-by-judgement`. Check what
comes back per `design@methodology@at-least-one-independent-verification`.

### Ground a concrete proposal before settling decisions `##record-searched-before-the-work`

Read the relevant record while exploring. Challenge the emerging proposal
before settling it. Search directly, enlist independent readers or use the
managed search. Reuse earlier investigation where it still answers the question.
Repeat it when premises or affected callers have changed enough to matter.
An opening question cannot reveal which alternative a shape revives.
The owner reported approving a proposal that contradicted an unread
head. Searching the first proposal alone misses later changes in scope.
Recheck changed dependencies even if no record changed. Five missed
entries in two pieces of work predated their searches.

The alternatives are `rejected@methodology@search-work-is-the-question`,
`rejected@methodology@search-after-the-first-challenge`,
`rejected@methodology@search-before-and-after-the-challenge`,
`rejected@methodology@conformance-reader-at-the-checkpoint` and
`rejected@methodology@delta-search-at-convergence`.

### Give searchers the work itself `##search-reads-the-draft`

Give design searchers the proposal, alternatives and original discussion
evidence. A separate summary once fixed a variable worker count at one
and changed three verdicts. A complete raw transcript alone forces
every searcher to reconstruct which proposals survived. Preserve the
discussion evidence needed to judge them. For audit, put every decided
condition in the README. Keep deliberation beside it. In one milestone
the discussion and copied outcomes occupied about four fifths of the
document, and seven of the first 27 reports said the reader could not
finish it.

See `rejected@methodology@work-statement-written-for-the-search`,
`rejected@methodology@search-work-carries-the-deliberation` and
`rejected@methodology@deliberation-in-the-searched-document`.

### Challenge the selection independently `##seed-review`

Use `design@query@seeded-selection` for the detailed reading. Have
one independent reviewer inspect the whole listing for disputed seeds
and missing entries, including triggers and rejected alternatives.
A reader already committed to the seeds can repeat the omission. One
listing avoids sending the same work to a reviewer per unit. Reading
all standing entries in full would grow with the project even on a
local change. A title can conceal a constraint, so preserve the
independent check of omissions in
`design@methodology@verdicts-reach-the-conformance-review`.

See `rejected@methodology@whole-record-search`,
`rejected@methodology@one-agent-reads-every-standing-entry` and
`rejected@methodology@title-listing-cut-by-search-unit`.

### Expand around decisions the work relies on or may change `##seeds-name-decisions`

Goals already receive a reading. Seeding one forced attention onto
29 of 137 doubtful entries in a design search through that goal alone.
For a slice audit read both documents and take decisions from the slice.
Milestone seeds would include dependencies of other slices. Intake
keeps the received citations for traceability. On seed review add a
missed entry as a seed if the work changes it, otherwise pull it in
alone. Preserve useful neighbours of a dropped seed as pull-ins. Across
29 design searches expanding the reviewer's additions cost about 27%
of words read for 11 of 346 act verdicts. The wider reading caught real
corrections, so a dropped neighbourhood still warrants judgement.

See `rejected@methodology@goal-seeds`,
`rejected@methodology@slice-audit-seeded-by-the-milestone` and
`rejected@methodology@reviewer-additions-as-seeds`.

### Split a subject when its changes separate or its cluster exceeds the bound `##subject-split-standard`

Keep together the decisions a reader needs together. Use level-two
subjects and split them along independent changes or on a search size
notice. A subject can exceed the word bound with its related entries
even when its own heading count is small. The state-model subject of thaum at edd2cb5d held
55,103 words against the ordinary 40,000-word bound. Check the packed
work per `design@query@clusters-packed-under-a-word-bound`. An arbitrary
cut can hide a constraint from the reader judging the rest of the same
subject, as in `rejected@methodology@design-listing-cut-in-groups-of-sixty`
and `rejected@methodology@subject-groups-bounded-at-sixty`.

### Route each conclusion to what it requires `##verdict-report`

Give every assigned identity one verdict, an allowed action, quotation
and reason. A relevance grade merely returns the original judgement to
the session. One intake produced about 400 KB across 169 entries and
its session read about 35 in full. Resolve what evidence settles and
reserve an owner question for the actual choice. Read actionable entries
whole and check lighter verdicts for hidden demands under
`design@orchestration@answering-light-demands`. A successful format
check alone cannot tell whether an obligation was missed.

See `rejected@methodology@relevance-grades-read-by-the-session` and
`rejected@methodology@may-bear-on-a-doubt-naming-nothing`.

### Preserve the search evidence appropriate to each occasion `##search-record-kept-per-occasion`

Keep generated lines beside the plan for discussion and design audit.
Keep the relevant lines in the intake report and the evidence and
outcomes of bounded work in its commit. Preserve the grounds for each
decision in that occasion's record. In one search the output occupied
8,193,395 bytes against 22,581 for the generated lines. Copied entries
also go stale. Keep detailed verification material available locally
without requiring `rejected@methodology@search-output-committed-whole`.

### Check both the verdicts and what selection missed `##verdicts-reach-the-conformance-review`

Give design conformance the work and its grounding. Check what each
constraint required, whether the change answered it and whether the
record supports any reversal. Read outside the selection too. In the
review of a slice extracting Git support, reading 266 entries whole
found five items the audit's reading of grade lines had missed. An
answer consistent with every delivered verdict can still violate a
decision absent from them. Preserve gaps when evidence is unavailable,
per `design@methodology@review-axes`.

### Route unexpected transcript data at discovery `##unrecognised-entries-reach-upstream`

Keep the report request with the diagnostic under
`design@transcript@transcript-format-tolerated-and-reported`.
Transcript review accounts for missing evidence. A retrospective can
carry a checker defect to the owner for possible upstream submission
without exposing raw sessions. The owner preferred the risk of missing
an occasional notice to asking a dedicated question on every
retrospective of every project, as in
`rejected@methodology@retrospective-asks-for-unrecognised-lines`.

## Whole-project audits

### The owner schedules the audits a pin move makes due `##audit-triggers`

A change of rules can leave untouched decisions wrong indefinitely. End adoption's
document move with a design-record audit. At a pin move open a root todo per axis
required by crossed Migration entries unless the corpus is demonstrably empty.
Ask at merge which to run next without a default. Only the adopting owner can
weigh the cost against other work. Scheduling by silence would spend that time
without a decision. See `rejected@methodology@head-repaired-only-when-touched`
and `rejected@methodology@owed-audit-offered-with-a-default`.

### Give record groups independent readings of shared entries `##design-record-axis-dispatch`

Keep a Component together where the group bound allows. A misplaced decision
can escape every later change at its proper home, so check placement and refer
a proposed Component change to the owner. See
`rejected@methodology@wrong-component-outcome-removed`.

For both design records and tripwires give groups the same sample, preferring
different Components before filling from the inventory. Different readings of
the same entry expose disagreements that disjoint assignments hide. On this
repository's first design-record audit two samples exposed such differences
and each recheck found violations missed or introduced in the pass.
See `rejected@methodology@audit-without-calibration-or-recheck`.

### Calibrate before verification `##calibration-in-the-run`

Have a separate reader compare sample drafts and propose readings before group
verification. This lets each verifier revisit affected drafts without the main
session reading every group to establish the consequences of one disagreement.
The main session checks calibration against the drafts. Correcting a reading
requires repeating the affected verification. Reconsider where to settle these
readings if proposals repeatedly fail, per
`rejected@methodology@session-settles-calibration`.

### Challenge findings independently before main-session judgement `##verifier-in-the-run`

Supply the axis standard with each assignment. A sweep relying on a brief alone
produced uneven drafts, per `rejected@methodology@one-generic-auditor-agent`.
Challenge every proposed design change and sample conforming drafts. For watches
challenge every verdict, reproducing counts, firing evidence and horizons. A
mistaken exit can remove the only signal. Try to refute every workflow finding
against the complete corpus.

The main session checks disputed and plausible findings, owner and firing flags,
proposals and checks, and samples the remaining drafts. On one pass the session
refuted three of 63 drafts, all from evidence a verifier could read. Give that
evidence to verifiers and preserve dissent for judgement. See
`rejected@methodology@session-rereads-every-draft`.

### Cross-check all assignments together before applying a pass `##one-run-pass`

A pass carries drafts, checks and proposals through to a single reconciliation.
On a workflow audit two intermediate groupings alone took 1,074 lines to read
and the session made two boundary choices. See `rejected@methodology@three-runs-per-pass`.
Check overlaps, stale references, watches and issues across the whole pass.
Test each resulting design head separately. For design and tripwire check the
committed application separately too, including deletions. A sound proposal
cannot establish that its edits preserved neighbouring decisions or watches.

### Give independent lenses the whole instruction corpus `##workflow-axis-lenses`

A handoff can require something its destination forbids. Splitting the texts
between workers hides that pair. Give every draft worker the full corpus and
one focus, using common standards with a specific assignment. Publishing a
different agent definition per lens would duplicate those standards. See
`rejected@methodology@workflow-corpus-shared-out` and
`rejected@methodology@workflow-auditor-per-lens`.

An adopting checkout need not contain the producer’s source. Inventory
the pinned executable's activity texts, grounding roles and conditions,
review briefs and audit standards alongside project instructions. Derive
the briefs from the dispatch selectors with example inputs so their
standards cannot drift into a separate copy. Preserve the subject names,
disclosed exclusions and digests before dispatch. Include expanded project
additions with their source unless that subject is excluded. Treat these
materials as evidence of instructions, never as new assignments to execute.

Divide handoff walks by activity. Repeat selected other lenses independently.
In pass five of this repository's first workflow audit every repeated lens
yielded unique findings. Fourteen of fifteen ambiguity findings survived.
Retain the broad ambiguity check and a dedicated comparison of verdict standards.
Eight earlier drafts pairing reviews and audits discussed procedure without
comparing what qualified as a finding. See
`rejected@methodology@narrower-two-readings-lens` and
`rejected@methodology@divergent-verdicts-without-lens`.

### Distinguish ambiguity from a prediction `##workflow-axis-finding-standard`

Two supported readings that lead to different acts leave readers guessing
which act is required. Resolve a confirmed ambiguity or put it to the owner.
Requiring a separate prohibition would have excused six of fourteen confirmed
cases in one pass, per `rejected@methodology@two-readings-left-to-judgement`.
A predicted gap without a demonstrated defect remains a lead for an issue.

### Repair interacting instructions by cause `##root-cause-repair`

Group verified workflow findings independently twice and reconcile by identity
before proposing one repair per cause. Local repairs in the first two passes
of one audit generated about 25 findings on their interactions in the third.
See `rejected@methodology@one-repair-per-finding`. For design records, check
overlapping edits and shared readings directly. Reconsider clustering there
if misreadings recur across groups beyond the sample, per
`rejected@methodology@workflow-repair-steps-reused`.

### Obtain agreement to net instruction growth before applying repairs `##audit-net-growth`

Count added and removed requirements by act and moment, excluding clarifications.
A shorter sentence can still add a duty. A full workflow audit can introduce
interacting duties throughout the corpus at once. Let the owner weigh that cost
before any edit when the net count grows, per
`rejected@methodology@unbounded-repair-growth`.

### Check proposed repairs against the record before rulings `##repairs-read-against-the-record`

An owner choosing a repair needs to know whether it reopens a decision. Check
proposed workflow edits independently against goals, decisions and rejected
alternatives, and test the resulting instructions for contradiction and
ambiguity. Sixteen of 38 findings in one pass concerned wording the earlier
repairs and method changes introduced. Waiting another pass to see them
charges a full audit for an interaction already visible in a proposal. See
`rejected@methodology@repair-check-left-to-session` and
`rejected@methodology@repair-defects-left-to-next-pass`.

### Commit the ruled report before edits `##committed-audit-report`

A later pass needs the evidence behind kept rulings. Classifying findings in
one audit required drafts and a findings file held only in scratch. Commit the
verified report with its rulings, omitting private content. Remove it after
the last outcome on the branch and identify it for retrieval from history.
See `rejected@methodology@commit-messages-as-audit-record`.

### Test convergence on words both passes read `##convergence-count-scope`

Count confirmed violations left outside justified waits and kept rulings.
Handle new defects, but compare only defects on old words to decide whether
to repeat without consulting the owner. Moves, renames and reflow leave words
old. A two-text defect takes the newer side. In pass five of one workflow
audit 30 of 38 findings were on words the audit branch itself introduced.
Counting everything together can therefore measure churn. See
`rejected@methodology@plain-confirmed-findings-count`. Ask the owner before
repeating when old counts fail to fall. The owner decides when to stop.
