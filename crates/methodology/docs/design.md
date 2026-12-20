# Methodology design

The handbook tells contributors how to approach a task. This record
explains choices a maintainer might reconsider when improving it.
For observations from earlier projects and iterations see
`path@methodology@docs/grounding/workflow-experience.md`. The older
methods and their costs are context for these decisions. Their results
do not establish how often a new method will work.

## Delivering instructions

### Publish the introduction and handbook together `##root-introduction`

The reader arriving with no previous context needs the project's
purpose, a map of the work and enough information to choose a starting
point. Making discovery depend on a working build fails precisely when
someone needs setup instructions. A contributor also needs to see what
another session could read at a particular revision. A transcript alone
may show only fragments.

Publish one edition with navigation in AGENTS.md. Keep editable project
sources separate from generated files. Conversion from a partly managed
introduction requires recognizing the exact block we supplied. Markers
alone give no authority to replace edits. Preserve other prose, including
the whole document if the markers disappeared. After adoption the entire
generated directory belongs to the publisher so it can retire obsolete
paths.

### Let the reader select a method `##guidance-selection`

A discussion can alternate between investigation, design and recording.
A repair can reopen any of them. A tool selecting the next instruction
would need the agent to keep describing the situation in a second
representation. It could still miss a consequence the agent discovers
while working. Describe when each method helps and link to it from the
places that raise the question. Use references for deeper techniques
that only some work needs. Keep enough in the method to recognize the
problem before the reader knows the technique by name.

### Recognise when to investigate a design before judging its scope `##recognise-design-work`

A request can look settled because the owner suggested a solution.
A one-line repair can reverse a consequential choice. If a reader has
to decide the design is unsettled before consulting the method that
teaches that judgement, they may never reach it. The same difficulty
arises when the owner questions a design without requesting an edit.

Use the request or the impending change as the signal. Investigate to
establish scope. Consult design to decide what needs discussion and
recording to notice knowledge while the reasons are available. Reading
the methods costs time even for small work. Reuse them across related
actions and let the investigation determine how much work is warranted.
An investigation can also end in an explanation alone. A surprising or
costly result can call for recording even then.

### Extend a published method or add a project method `##project-additions`

A versioned catalog names documents independently of their private
headings. A project can add a local method, reference or worker brief,
or append text to an existing one. Keep the shared passage visible so a
local departure can explain when and why it applies. Project names and
fragment lookups have separate scopes to prevent accidental replacement.

Expand from declared inputs. Validate even unused fragments so a missing
name surfaces while the author remembers the edit. Bound expansion depth
and size because a short source can reproduce a large fragment many
times. Preserve fenced examples literally. An example demonstrating a
maintenance comment or substitution must survive its own assembly.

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
| Operation contracts | Meet the inputs and recovery conditions of an operation when choosing it. For example, resuming a worker requires identifying the earlier exchange. |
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

## Writing and testing methods

### Test an instruction by the act it changes `##instruction-admission`

Apply the same questions to changes in shared and local instructions,
including those that implement a recorded decision.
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

When reviewing an instruction, trace what the reader receives at the
point of action. Restating part of a standard across several methods
made them diverge. Prefer a shared source or a clear route back to the
argument. Verify an example against the procedure a reader would use.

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

## Dynamic answers

### Identify every range of a frozen answer `##bounded-answer`

A transport can remove the middle of a response. Give each unit its
ordinal, total count, byte interval and original length. Mark both ends
with the document digest, expected span, unit count, summary and payload byte counts, and
continuation or completion.
Distinguish a final part from a complete answer. A reader can spot gaps
and request the original range. Compare the whole page when received bytes
are available. Neither boundary markers nor a successful send prove receipt.

Bind a cursor to the serialized document. MCP currently supplies the
tool name as revision and the full rendered response as one unit.
A cursor distinguishes different answers, not identical results of two calls. A position
alone could silently combine two answers after a change. Prefer complete
units, splitting an oversized one at UTF-8 boundaries. Reject a budget
that cannot advance. Give the same cursor and a retry budget for one
character because larger offsets can grow the envelope. MCP holds the latest document per tool group.
After replacement use the underlying query or operation identifier to
recover the result. Repeating a launch could incur another charge.

### Bound both text and token estimates `##delivery-budget`

A harness may limit bytes independently of model context. Count the
entire rendered page against both limits. Default to 14,800 UTF-8 bytes
and 5,000 estimated tokens. The byte allowance follows an earlier
transport trial, recorded in the historical measurements above.
The token estimate is a separate precaution. Both budgets apply to the text
within the response. A transport may add its own framing.
Charge one token per three ASCII bytes rounded up and one per non-ASCII
byte. This deliberately leaves less room for multilingual text. A true
token count would need the specific model's tokenizer. These defaults
are provisional and callers can lower either limit for their transport.

## Working with owners and agents

### Choose the main session for judgement `##main-session-model`

Under `assumption@independent-engineering-judgement`, repeating a
direction everywhere is rarely the first remedy for an omission.
Check what reached the reader and whether they could recognize when
to act. Following a response format says little about the ability to
challenge a premise. Delegate bounded work within the worker's abilities
and verify the conclusions that matter.

### Routine operations can proceed without continuous approval `##routine-tool-permissions`

The owner assumes that adopting projects entrust routine work to agents
or arrange an environment where it can proceed independently. Requiring
a person to stay through every edit and test defeats the reduction in
supervision sought by `goal@extensive-agent-assistance`. See `assumption@routine-agent-access`. Leave tool permissions
and isolation to the project and harness. Permission to run a command
settles none of the decisions reserved by `goal@owner-direction-and-authority`.

### Reconcile a worker before releasing its checkout `##worker-lifetime-delivery`

Reusing a slot discards edits. A worker can return an answer while
another process is still using the slot. Keep process supervision and
lease reconciliation independent of report quality. The operator
provides isolation and accounts for processes outside the managed scope.
Recover the original operation before considering a new paid request.

**Relies on:**

- `design@methodology@routine-tool-permissions`
- `design@worktree-pool@release-relinquishes-the-slot`

### Verify claims in proportion to what depends on them `##at-least-one-independent-verification`

The owner reports recurring lapses in self-verification. Neither a
successful exit nor a report accepted by a parser proves accuracy or
coverage. Check source evidence before acting on a worker's consequential
claim.
The main session can do this. A wrong confirmation can cause a bad edit.
A wrong refutation can hide a defect. Examine doubtful dismissals as
well as accepted findings. An independent reading that adds no new claim
need not trigger another round of verification. Ask what remaining
uncertainty would change the decision.

### Decide which choices to discuss `##fork-choice-in-weak-form`

Distinguish a fact the agent can investigate, a choice the owner
reserved and an opportunity for participation. Reviewers in thaum
found a question that asked the owner to choose between a behaviour
the text required and one it forbade. Explain a conflict and ask about
reopening the commitment if there is reason to change it.

Delegation of a design choice does not by itself authorize an irreversible
act. An approval of an agent recommendation supplies neither additional
grounds nor a permanent reservation. Preserve the reason, the scope
and any express limits so a future session can challenge the choice
without casually reversing it on the next change of perspective.
A false premise discovered during implementation can undermine an
approval. Pause dependent work and reopen the affected choice. Obtain
a new ruling where the owner's intent or a reservation is at stake.
Timing alone changes neither discretion nor authority.

### Let the investigation determine how many alternatives to consider `##structure-the-flow`

Test even the claim that there is no plausible rival. An alternatives quota rewards
inventing weak options and makes the chosen shape look better without testing it.
A fixed round limit can close an unresolved question just as new evidence appears.
The owner can stop the discussion or redirect the effort.

Give a useful distinction a name when the discussion keeps returning
to it. Define each term by the question it answers and show how it
changes a choice. A table helps compare like things. Naming every
topic instead obscures distinctions between open questions, settled
choices and different ways to approach a single problem.

## Project knowledge

When deciding what binds a project, start with the subjects on goals.
When a discovery seems worth keeping, the next subjects explain how to
recognize its value, preserve the grounds of a choice and decide what
belongs together. The final subjects cover alternatives, warnings,
exact spellings and evidence a reader needs when triaging an issue.

### Keep goals open to better ways of reaching them `##goal-one-meaning-any-breadth`

A goal tells the project what to preserve even if a better implementation
becomes available. The reason for caring can be as important as the
commitment itself. A rigid sentence limit encouraged long sentences.
Use headings and lists to make the owner's meaning explicit. Keep an
example in the goal when it prevents a material misreading. Otherwise a
reader may mistake an illustration for a required solution.
Component boundaries can change without changing the project's purposes.

### Separate the commitment from its test `##what-shows-a-goal-met-is-design`

An observable test often settles how the project currently judges
progress. Making that test part of the goal can exclude a better
solution that meets the same need differently. Ask whether the owner
would still require the property in that case. For the evidence behind
the distinction see `path@methodology@docs/grounding/goal-standard.md`.

### Review purposes as a set `##review-goals-as-a-set`

Read the complete proposal against the owner's account and the work
it would guide. Earlier rounds kept finding defects in the previous
round's edits. Counting findings on old wording gave a useful diagnostic
but also encouraged rewriting goals as progressively more precise
specifications. Reopen a material ambiguity or missing purpose. Let
the owner judge the whole set without requiring a quota of clean rounds.

### Recognize what another contributor could miss or have to rediscover `##recognise-valuable-knowledge`

#### Why discoveries seem obvious afterwards

A contributor who has just solved a problem can read the solution with
the benefit of everything learned along the way. A newcomer sees only
the result. The owner observed sessions overlooking consequential
discoveries while preserving choices as minor as the name of a helper.
Asking for an inventory of decisions makes those small choices easy to
find and can miss discoveries that led to no change at all.

#### What a future task can reveal

Start with a future task. What would someone need to notice, understand
or establish to carry it out? Look back at surprises, assumptions the
owner supplied and explanations that took work to assemble. Decide what
understanding to carry forward before choosing its kind and home.
A helper's name is usually plain in the code. What a caller must know
to use it safely may be apparent only to the person who wrote it.

Consider a contributor changing cleanup after Git fails to add a worker
checkout. Discovering that a failing hook can leave a registered worktree
changes how they interpret the failure. Preserve that possibility and
its consequences where they will look for the cleanup contract. They can
then check how it applies to their revision. A test exercising cleanup
when Git created nothing may itself explain the separate behaviour it
protects. Both cases warrant attention even though only one may need
additional prose. See `design@worktree-pool@take-resets-slot` for the
distinction between a failed creation and a released slot.

#### What independent review adds

A reviewer who reconstructs the explanation has evidence about the work
it took. Ask which clues made the problem visible and which steps a later
reader could avoid. Even a correct implementation can benefit from an
explanation established during review.

### Preserve the reasoning that actually informed a choice `##grounds-for-a-choice`

#### How a plausible reason can mislead

The owner reports a particular risk when implementation settles a choice
left open in discussion. Asked afterwards for an argument, a contributor
can supply the first plausible one. The next reader may infer that someone
examined competing options and ruled them out. They may keep a weak
solution or reverse a sound one when that invented premise changes.

For example, knowing that callers can bypass command-line parsing explains
why invalid inputs need attention beyond the parser. It leaves open
whether the domain should make invalid combinations unrepresentable or
reject them at run time. Evidence for the first conclusion cannot settle
the second. See `design@knowledge-architect@a-refused-argument-combination-is-a-domain-type`.

#### Distinguishing original grounds from a new justification

Capture what mattered while the choice is open. Distinguish an owner
preference, an examined tradeoff, a tie and a question nobody considered.
Challenge a consequential choice made during implementation. If the
original grounds are unknown, explain what supports the choice today
and what remains uncertain. A plausible new argument can justify
retaining it today without establishing why it was first made.

Keep intended future behaviour in the plan until the tree supports the
claim. When an existing account conflicts with the implementation,
investigate which side needs correction.

### Organize by the question the reader brings `##partition-by-argument`

Independent reasons can still explain one subject. The owner observed
that forced splits often led to repeated text or excessive citations.
A search can then return only part of the tradeoff. Keep a coherent account together. Separate
subjects when readers can use them independently, when they have
different owners or when an explanation becomes difficult to navigate.
Name the scope precisely enough to let a reader judge relevance from
the heading.

### Explain a consequential alternative with the choice `##rejected-citation-direction`

Explain what made the alternative attractive, why it lost and what
might change that judgement. Keeping both parts together lets a reader challenge the decision
without first discovering a second register. In the 2026-12-10 inventory
of 29 design searches, grading neighbouring alternatives accounted for
about 5% of the words graded and 3 action verdicts among 985 alternatives.
This measures one selection method. It says little about the value of
explaining an alternative to someone reconsidering the choice. For a shared argument, choose the
subject where it can be maintained and link from other uses.

### Preserve signs of silent failure `##tripwire-admission-test`

A warning earns space when a plausible failure might otherwise go
unnoticed and a reader can act on its signal. Keep it with the affected
assumption or choice. Earlier watches often duplicated ordinary checks.
An arbitrary release horizon could expire without any opportunity to
observe the risk. An existing defect or a worthwhile investigation
belongs in an issue.

### Preserve exact names where the spelling is evidence `##plain-text-exceptions`

Use checked references for dependencies. A specimen of a spelling or a reported diagnostic
must keep the form under discussion. Replacing the specimen with a resolving reference
can erase the defect it demonstrates. Keep such examples distinguishable from routing.

### Keep the issue's verdict evidence before its supplement `##an-issue-supplement-holds-what-no-verdict-needs`

Searches can read many issues before deciding which bear on the task. Reproduction details
can wait until repair. A qualification capable of reversing a verdict must stay in the
main text, because a reader deciding whether to open the supplement otherwise misses it.

## Planning and implementation

### Maintain a working design until its knowledge has transferred `##plan-lifetime`

The working document lets participants check their understanding while
they can still change direction. Give a new reader a short path to what
is settled, why, what remains open and how to proceed. Long deliberations
once overwhelmed the readers assigned to inspect a plan. Keep detailed
surveys and supporting material reachable without making them the route
to the decision.

Choose how to land the work while planning it. A reviewed plan can
coordinate several independently useful changes. Requiring each stage
of a coupled refactor to stand alone can instead create temporary
interfaces and instructions with no lasting use. Name the integration
point and how to check the work as it progresses. Leave room for
implementation to invalidate an example or even a premise.

Keep a readable version available through the review that needs it.
Earlier briefs pointed to the parent of a deletion commit and lost
their target in a history edit. A separate retirement after review
avoids that dependency. Check for unresolved commitments, reasons
and observations that would otherwise leave with the plan.

### Keep responsibility with the main session `##session-carries-its-own-work`

A worker starting without context can pay much of the original
investigation cost again. Choose work whose result the main session
can verify without reconstructing the whole discussion. Supplying an
explicit boundary and checking the integration can make delegation
useful. Revisit the tradeoff if a growing context or repeated compaction
disrupts design. The cost of the earlier experiment is still uncertain.
See `issue@methodology@cost-of-implementation-delegation`.

### Identify preparation before the change `##module-split-guidelines`

Group code judged together against a contract, invariant, specification
or effect. A second subject can obscure what a reviewer must read.
Failure to read the whole file even when explicitly requested is another
signal. Default read limits vary. A line count cannot tell which code
needs to be considered together. See
`path@methodology@docs/grounding/module-split.md`.

Investigate the boundary in design. Once implementation has started,
a worthwhile restructuring can look unrelated to the immediate fix.
Separate preparation from behaviour changes when that helps a reviewer
tell which step introduced a regression. A pure move makes that
comparison easy. Requiring one even when the new boundary needs a small
refactor would force an artificial intermediate layout. In that case
explain the equivalence to check.
Check reachability and caller paths because a widened interface can
leave a build green.

### Give a component an independent purpose `##component-cut-grounds`

A project can give an independent knowledge domain, a separately
consumed capability or a required dependency boundary its own component.
A shared parent can own common decisions without code. A second reason
to change prompts investigation. A module may suffice when the parts
still serve the same purpose and readers need the same record. Charging
each internal variation its own register set and dependency edges makes
both implementation and knowledge harder to navigate. For Rust,
a crate boundary lets Cargo enforce dependency direction. A cycle
calls the cut into question. See
`path@methodology@docs/grounding/crate-boundaries.md`.

### Identify the consumer interface by use `##consumer-interface-argued-from-goals`

Record which commands, formats, documents and APIs serve the intended
consumers. Rust visibility also serves internal crate boundaries.
Promising stability for every public item would make splitting a crate
enlarge the consumer contract. The owner observed agents keeping
compatibility shims for unused items. Check what consumers actually
use, including re-export paths. Revisit the boundary at adoption or
a pin change when the intended use is unclear. See
`path@methodology@docs/grounding/rust-compatibility-policy.md`.

### Documentation lints follow definitions `##documentation-lints-asked-where-the-review-relies`

A re-export can make an internal crate's item part of the consumer
interface. Rust reports missing documentation at the definition. Apply
the lints there too or a reviewer relying on them can miss a public gap.

### Choose checks for the failures that matter `##no-security-axis`

Seek inputs that produce loss, panic or wrong answers under the stated
conditions. A security label alone would add little to that investigation.
A specific threat or unsafe boundary may need specialist scrutiny. Here
we forbid unsafe code. A project that allows it can require explanations
at each block, but no lint proves the explanation correct.

Distinguish a meaningful counterexample from a change that merely
breaks the build. Testing the presence of a line in a list rarely
adds to inspecting the generated result. A mutation helps when it
reveals whether a test distinguishes a plausible wrong result. Escalate
a requirement whose verification appears to require solving a much
harder problem, such as reconstructing a legal play history from an
arbitrary game state.

### Separate maintenance and test builds `##release-maintenance-build`

Building workspace tests can replace a maintenance binary when dependency
features differ. Windows refused replacement of the running gate command
in CI. Separate release and dev outputs avoid that collision while
keeping aliases usable from subdirectories.

### Measure workspace optimization locally and in CI `##workspace-opt-level-measured`

Time an edit, test build and suite at levels zero and one with separate
targets. Set the profile through the environment so nested Cargo runs
inherit it. Include automatic CI where used. Here level one shortened the
local iteration but lengthened CI on every tested system, cold and warm.
When those priorities compete, have the owner weigh them unless the
project already gives a basis for choosing.

## Investigation and review

### Revisit the question as the work changes `##record-searched-before-the-work`

An initial question cannot reveal every alternative a later design
revives. Recheck a changed premise even if the record is unchanged.
The owner once approved a proposal contradicting an unread decision.
Whole-register assignments also missed entries present before the search.

Give an investigator the actual question and a useful starting set.
A partition divides effort. It cannot certify relevance or completeness.
Use independent exploration to challenge what selection missed. A
complete reading remains useful for changing a classification across
the entire record. Split very large subjects along reader questions
and check interactions across the split.

### Keep the useful result of a search `##search-record-kept-per-occasion`

One earlier search produced over eight megabytes of output. Requiring
a second account of everything read would make the investigator a
recorder of process and still leave a reviewer to judge the result.
Preserve useful leads and evidence selectively. A transcript or journal
can help reconstruct what happened. Seeing what was returned cannot
establish what the reader understood.

### Select independent perspectives for the risk `##review-axes`

Earlier review axes grew one failure at a time. Choose complementary
questions before deciding how many readers to involve. Check both
whether the work respects the knowledge it used and what material it
missed. A cold reading asks whether someone can act from the plan.
Comparison with discussion asks whether the plan conveys what was
settled. Supplying the answers to the cold reader defeats the first
question. Treat independence as a condition of the assignment since
the same checkout can make history accessible.

Let reviewers explore files, history and evidence directly. When each
lookup went through main, one reviewer exhausted its attempts asking
for evidence. Another received only the combined patch and could not
verify attribution across commits. A passing test today cannot establish
that an earlier run happened. Give access to the relevant evidence and
state any limits on what can be checked. Routine gates belong with
the implementer. Reviewers choose focused experiments. An expensive
workspace run or paid delegation needs justification and authority.

### Check the account the owner received `##check-the-account-the-owner-received`

Start from what the owner saw. Compare it with the work, including
what happened to findings and decisions. Look for invented facts,
overstated approval, consequential actions left unexplained and useful
knowledge lost. Quoting an approval verbatim can still attribute the
agent's reasoning to the owner.

For long work inspect bounded parts while the discussion and evidence
remain available. Reconcile later changes and unresolved gaps before
integration. One reader asked to reconstruct a long refactor at the
end can miss an entire subject. Requiring a report on every clause
merely makes main perform the comparison again.

### Reassess the repair `##review-repair-appended-or-folded`

Check the original failure and new risks, including changes to the record.
In the first goals slice, retrospective observation W2 of 2026-11-11
attributed all eight record defects found on another pass to repairs
exempt from scrutiny. Ask the
original reviewer to reassess when their understanding of the concern
helps. Seek a fresh reading if the interpretation itself is in doubt.
A spelling correction rarely justifies repeating every earlier review.

### Check whether an audit is creating its own findings `##convergence-count-scope`

In one workflow audit, 30 of 38 findings in a pass concerned words
written on the audit branch. A declining count can reflect the scope
of the reading. A continuing stream of findings can reflect the repairs
themselves. Trace recurring problems to their cause, compare independent
readings of a disputed rule and check how proposed repairs interact.
Adding a qualification at each site can make the combined instructions
harder to follow. A shorter instruction can also add a duty. Discuss
substantial changes to what contributors must do with the owner.
Counting new instructions alone misses that distinction.
Use small investigations when they let the project
apply and reassess useful changes sooner.

### Route unexpected transcript data at discovery `##unrecognised-entries-reach-upstream`

Keep the report request with the diagnostic under
`design@transcript@transcript-format-tolerated-and-reported`.
Review accounts for missing evidence. A retrospective can carry a
checker defect to the owner for possible upstream submission without
exposing raw sessions. The owner preferred the risk of missing an
occasional notice to asking a dedicated question at every retrospective.

### Learn from selected experiences `##targeted-retrospectives`

The owner found that offering a retrospective at every merge with a
fixed questionnaire produced more reports than they could economically
investigate. Ask for concrete episodes that bear on a live question,
especially when trying a method before release. A question useful for one
experiment can stop with it. Preserve selected reports as received and
investigate related observations together when the question merits it.
This separates the original account from later interpretations and avoids
a standing obligation to audit every batch.
