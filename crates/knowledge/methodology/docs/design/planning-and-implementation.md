# From discussion to working software

A plan carries enough understanding into implementation to guide the
next contributor. Changes to component boundaries, public interfaces or
test infrastructure can determine how the work should be divided before
implementation begins.

## Planning and implementation `group:planning-and-implementation-2`

### Maintain a working design until its knowledge has transferred `##plan-lifetime`

#### Keep a way back to the exchange

The working document lets participants check their understanding while
they can still change direction. Give a new reader a short path to what
is settled, why, what remains open and how to proceed. Long deliberations
once overwhelmed the readers assigned to inspect a plan. Keep detailed
surveys and supporting material reachable without making them the route
to the decision.

Question numbers let participants refer to one choice in a long
conversation. Putting the relevant numbers beside the subject in
the working document also helps someone find the exact exchange
when a qualification matters. A subject can emerge across several
rounds. Nearby answers can qualify or replace an earlier agreement.
Treat the numbers as search aids and keep the result understandable
when the transcript is unavailable. Checking a numbering scheme
could establish neither the scope of consent nor the meaning of the
answer. There is no prescribed syntax or separate audit of the numbers.

#### When can we preserve the conversation?

A new session may have the plan and its own journal but no access to
the exchange that shaped the plan. A final reply can omit an assurance
the owner received in a progress update. Keep intermediate messages in
the conversation selection. A transcript records what the harness
attributed to participants. It cannot certify what appeared on screen.
Tool activity can help verify a claim separately.

Use the end of substantial design work as the occasion to save the
exchange. An autonomous handoff makes that moment apparent. During
iteration the owner can signal that the session will end and leave
time to save it. An abrupt interruption can still leave gaps. There
is little reason to have contributors maintain a second transcript
throughout the discussion.

The history directory gives future investigators a place to search
across changes in plan layout, even for work without a plan. When the
exchange will be consulted alongside an active plan, keeping it with
that plan can spare readers a search through history. Preserve one
accessible copy and point subsequent reviewers to it.

#### Why can different parts of a plan need different treatment?

A document that helps participants compare proposals can still leave
an implementer guessing which proposal won. Conversely, specifying
the result of a trial in advance can give an untested guess the force
of an agreement. Ask which uses the document must support now. Helping
participants communicate, recover earlier reasoning, coordinate work,
act independently and evaluate the result can require different detail.

A trial may settle one interaction while leaving another open.
Agreement on the desired behaviour can coexist with evidence that
the prototype violates a requirement. Someone taking over needs
to know both before deciding what can safely build on the trial. A failed
premise can reopen a choice even during autonomous implementation.
Revise the affected explanation when its use changes. A single status
for the whole plan would hide these differences. Copying decisions
into a second execution document would give readers two accounts to
reconcile whenever the investigation changes direction.

#### How far can someone trust a living plan?

In the engineering knowledge plan, the proposed converter for a
directory of design areas remained easy to find after the owner
chose manual migration for recursive areas. The original trial still
explained what a move could lose. Deleting it would discard useful
evidence. Following it as a current instruction would keep a tool
the project had decided to retire. Compare the recording documents
across “Teach how to consolidate a living plan and reconcile the
record migration trials” in Git history.

Separate currency, authority and applicability. An accurate account
of a proposal can be current without conferring authority. A settled
choice can depend on a premise that no longer holds. Neither the file's
last edit nor a single status for the plan distinguishes these cases.

Try entering through the overview and through a passage found by
search. Repair both routes when they disagree. At handoff a short
statement identifying the comparison made and its limits can keep
unexamined material from inheriting confidence in a checked passage.
A date or a required status on every section could itself go stale.
Concentrate the comparison on what the next reader will depend on.

#### How much to settle before implementation

In this handbook redesign the owner found that seeing changes as
we discussed them deepened their understanding and informed the next
choice. Requiring that rhythm for a long implementation could tie up
the owner for days even after the consequential questions were settled.
Design can instead end with a reviewed plan that gives an agent the
reasons, limits, verification approach and discretion to proceed
independently. A trial can help establish just enough to prepare that
handoff. Choose according to what can still be learned together.

An omitted choice can reflect deliberate room for an experiment or
a gap that forces an implementer to decide policy. Explain why a
consequential question can wait, who will decide it and what will
settle it before work relies on the answer. Explaining every ordinary implementation freedom
would bury those boundaries. A designer can judge readiness by describing
the next undertaking to the person who will carry it out. Planning makes the dependencies and occasions
for deciding visible to whoever will act.

An implementer can have enough information even while the owner lacks
the understanding needed to influence the result. Check that opportunity
separately, as in `design@methodology@fork-choice-in-weak-form`.

#### When can others rely on the result?

A reviewed plan can coordinate several independently useful changes.
Explain how to integrate and check them as in
`design@methodology@execution-boundaries`. Leave room for
implementation to invalidate an example or even a premise.

Keep a readable version available through the review that needs it.
Earlier briefs pointed to the parent of a deletion commit and lost
their target in a history edit. A separate retirement after review
avoids that dependency. Check for unresolved commitments, reasons
and observations that would otherwise leave with the plan.

### What can disappear with a plan? `##retiring-plans`

#### The proposal can outlive the evidence against it

Two ventus retrospectives (protocol slice 1, December 1, 2026, W4
and backend protocol slice 3, December 4, 2026, W3) reported that
contributors followed instructions prepared during planning and
recorded behaviour that
the work had yet to deliver. Review caught both cases before merge.
See the archived analyses under docs/retrospective-reports at 1c59b37d8^.
A list of entries to produce can make agreement on an intention
look like evidence of implementation.

Preserve useful knowledge as it emerges. At retirement compare what
was settled, what the work established and what remains open with
the accounts people will use afterwards. This also covers a survey
that rules out the proposed work. Losing its grounds could lead a
future contributor to repeat the investigation. The plan can
explain the change of direction without editing old proposals to
look as though everyone knew the answer from the start. The
maintained design needs the reasons that still justify the solution.
When the direction changes, the occasion for removing a temporary
mechanism may never come. Reassess its purpose while the people
retiring the plan can still explain why it exists.

#### A repaired citation can conceal an invalid premise

Earlier execution instructions opened a question for each plan citing
one that retired. The owner had observed plans invalidating each
other when designed in advance. The risk extends to any explanation
or priority that assumes the promised result. A working link to a
narrower capability can even make that assumption more convincing.

Examine what the dependent work needs and compare it with the
outcome, including when another undertaking superseded the plan.
The old issue rule also protected the owner from having to redesign
one plan whenever another landed. Correcting a false premise can
leave the replacement decision open for the people responsible for
that work. Opening a separate issue helps
when a consequential question remains, while routine issue creation
would leave someone else to rediscover an answer already in hand.

### What can a contributor trust at handoff? `##plan-handoff`

#### A plan can be faithful and usable yet lead to a mistake

A cold reader exposes missing knowledge by trying to proceed without
the discussion. A transcript reader needs that discussion to detect
a changed commitment. Both can miss a mistaken technical premise
shared by everyone involved. Challenge that premise against the
project too. This distinction concerns the questions to answer.
A cold reader can also examine the technical case.

Technical feasibility leaves another question open. A sound change
can still violate a commitment that the participants overlooked.
Include that comparison in the plan reading. When the owner expects
autonomous work, a question returned while they can still settle it
can prevent an immediate stall at handoff. This favours early scrutiny
of consequential choices without making the owner wait for every
review to finish.

The remaining history commands illustrate the risk of leaving
commitments in supplementary material. The old porting instructions
combined an owner agreement to learn from a particular implementation
and its tests with procedures for a workflow we retired. Applying
everything would revive obsolete machinery. Discarding everything
would lose the benefit of the earlier investigation. The active plan
should carry what still governs and why, with the original exchange
available to resolve doubts.

#### A premise can fail before the next session

Earlier execution guidance (crates/methodology/src/guidance/execution.txt
at 0f0fe26db) called for an audit per slice. Audits caught both mistakes
in the proposal and later changes that invalidated it. See
`grounding@methodology@plan-audit-results`. The division
of work tells us little about when a consumer appears or a trial
disproves an assumption. Repeating an audit at each division risks
spending effort on settled questions while a new doubt waits.
Use the next action to identify what must hold and challenge doubtful
premises where an error would change the work.

A trial can disprove a standing claim before it leads to an
implementation. If an archive omits missed readings, a claim that
every export includes every scheduled row already fails. A claim
limited to the live export can still hold. Leaving both corrections
and proposals in the plan until delivery risks other contributors
continuing to rely on a false premise even if the feature is abandoned.

Planning covers picking up surveys and other work as well as code.
Implementation points out where the actual interface can overturn
the plan. Keeping the execution strategy in the plan itself, as in
`design@methodology@execution-boundaries`, lets both use the same
reasoning without another general execution procedure.

### Where should work divide? `##execution-boundaries`

#### A useful review can come before a useful installation

An independent reading of a parser can expose a wrong interpretation
before it spreads to a whole migration. Requiring a separately mergeable
change at that point can force the team to build an adapter whose only
consumer is the intermediate installation. Conversely, waiting for the
whole migration before examining the parser makes the same mistake
expensive to correct.

The owner identified this pressure when reviewing how we divided
milestones. The executable methodology trial kept an old installation
available while developing its successor. A live search exposed report
formatting problems before integration. See the observations in
`issue@knowledge-architect@when-should-a-refactor-share-one-branch`.
The trial shows that early scrutiny and a shared branch can coexist.
It also left over 7.5 million bytes of changes for integration,
with stale references still surfacing during the final reading.
Plan how to divide that reading and examine interactions while
the range is still manageable. The trial gives no general estimate
of the cost saved.

#### Which history serves the reader?

A reviewer needs a stable object while the author keeps working.
A committed checkpoint gives a managed worker that object and lets
another reader recover what was examined. Waiting for a polished
sequence before committing delays both recovery and early scrutiny.

For contribution, a reader may benefit from seeing a change alongside
its correction. Preserve the work documents that explain the path to
the result. A rewrite can leave the final tree unchanged and erase
every version of a retired plan. Retrieving the documents checks
preservation. Following the handoff separately checks whether the next
reader could still find them.

#### Let the plan explain which results unlock further work

Learning, dependencies, coordination, review, comprehension and
integration can justify different divisions. Trace who needs which
result and when before choosing commits and branches. A working
interface can let another contributor start even if no user can
benefit from the change yet. A useful early release can justify
extra transition work in a different project.

A contributor following a plan needs the strategy where it affects
their choices. The document's size and directory structure cannot
tell them which intermediate states can stand alone. Keeping work
together also delays feedback from other development. Identify when
to exercise the combined result even if the parts received scrutiny
individually.

A deliberate discrepancy can look like a defect to a successor.
Someone might switch a writer too early to match a reader that
already accepts a new format. Explain who needs the interval and
what would make the switch safe. Otherwise even a contributor who
preserves the discrepancy can miss when it stops serving its purpose.

### What can someone rely on while work is incomplete? `##unfinished-behaviour`

#### A marker can acquire the authority of a decision

The old development skill (v0.12.0, crates/agent-skills/content/skills/development/SKILL.md,
“Incompleteness is recorded, never encoded”) advised recording incompleteness without
encoding it. A refusal introduced to signal work still to come can
look like a deliberate guarantee. Removing it then seems to require
justifying a change of policy, even to someone finishing the work
in the same session. This is a risk identified in the earlier
reasoning. We have no established incident here showing its frequency.

A blanket prohibition would also discourage protecting users from an
answer they could mistake for complete. Ask what the behaviour achieves
today. An intention alone can stay in a plan. A check that stops a
caller acting on an incomplete inventory serves a present need.

#### The same stage tells different observers different things

In a consumer's game engine, an empty stage can establish where a
rule belongs in the execution order. Omitting it leaves that part
of the order untested. An internal trace can already demonstrate
that the engine reached the stage. Reporting an effect to a player
on that evidence alone would be false. The structure can endure
after the missing effects arrive. A test of the order remains useful
where a test requiring the stage to stay empty could obstruct progress.

This example draws on thaum's stubs-over-deferral principle in
docs/principles.md at that project's revision 53656088. A step
whose position is already observable need not emit a second marker
for an internal read. Adding a category to an enumeration can even
change which rules apply. Look for the specific property the new
structure would establish.

#### Give the next contributor a reason to reconsider

An adapter can remain necessary across releases while consumers
move independently. The point at which those consumers can switch
matters more than the chosen integration boundary. See
`design@methodology@execution-boundaries`. Planning explains
consequential transitions to people coordinating the work.
Implementation follows the behaviour to each observer and leaves
a local explanation where an editor could mistake a temporary
restriction for policy. Requiring a separate tracking entry for
every intermediate state would make ordinary unfinished work compete
for attention with the transitions someone actually needs to manage.

### When does a repair introduce a new decision? `##repair-decisions`

#### A repair can change what nobody thought to examine

An earlier review method sent changes to recorded decisions back to
reviewers while allowing changes in executable behaviour to pass
without further code review. The November 27, 2026 changelog checks
retrospective (W1) reports that a fresh reading of repaired or moved
code caught a writer silently dropping a crate's entries. The changelog
command retrospective (W1) reports five failures on accepted inputs
after a repair. See the changelog checks intake analysis under
docs/retrospective-reports at 1c59b37d8^ in this repository. The
v0.12.0 issue a-review-repair-that-changes-code-is-read-by-no-code-axis-again.md
under crates/agent-skills/docs/open-issues identifies eleven findings
addressed by that repair.
These reports establish
the possibility of consequential gaps. They give no failure rate.

A contributor trying to satisfy a reviewer can accept the suggested
repair without establishing the cause or noticing a new policy choice.
The reported observation, its explanation and the proposed remedy can
each be mistaken independently. Reproduce the effect where useful,
distinguish plausible causes and follow the proposed change through
other callers. A failed check or a conflict can present the same
problem. The scope of the change determines what needs examination.

The installer example includes a deliberate difference because a
discrepancy alone cannot establish a defect. Here a checkout can
convert line endings without invalidating generated text, while an
explicit write can aim for exact bytes. See
`design@check@generated-text-compared-without-line-endings`.
Trying identical files also distinguishes a writer that always writes
from one reacting to a difference in bytes.

#### Reach the contributor when the activity changes

The catalogue helps someone starting work. A contributor already
responding to a finding may still think of it as review after moving
from prose to a generator. See `design@knowledge@methods-together`.
Teach the transition at entry and point back to the applicable method
when acting on findings. A project can supply specialised methods we
cannot anticipate. Implementation teaches how to examine a repair.
Review judges how much earlier independent scrutiny still applies.

### Keep responsibility with the main session `##session-carries-its-own-work`

A worker starting without context can pay much of the original
investigation cost again. Choose work whose result the main session
can verify without reconstructing the whole discussion. Supplying an
explicit boundary and checking the integration can make delegation
useful. Revisit the tradeoff if a growing context or repeated compaction
disrupts design. The cost of the earlier experiment is still uncertain.
See `issue@methodology@cost-of-implementation-delegation`.

### Which operations should share an abstraction? `##function-boundaries`

#### Similar code can express independent knowledge

A display threshold and an instrument's detection limit can coincide.
Sharing one threshold then makes a presentation change capable of
altering the interpretation of archived measurements. The opposite
failure occurs when each renderer independently decides what counts
as missing. A change to one can leave two accounts of the same
measurement. Ask which answers must agree and try changing the
premise behind each one. Independent policies can still share a
mechanism such as converting units.

#### What does the reader have to reconstruct?

Two requests can affect a function because it coordinates their
results. Ask what a maintainer changing one must understand about
the other. Hiding a measurement rule in a renderer can defeat a
change even when the caller reads simply. Separating every step
can also hide the invariant a reader needs to see together.

Teach extracting an operation and mentally inlining it as complementary
experiments. An informative name, a useful contract or an independent
way to exercise a decision can justify even a single use. A wrapper
that repeats a comparison can add a jump without explaining anything.
Give the architecture reviewer the same experiments. Requiring a
defence of every local boundary would invite arguments about style
without identifying a consequence for readers or callers.

### Identify preparation before the change `##module-split-guidelines`

Group code judged together against a contract, invariant, specification
or effect. A second subject can obscure what a reviewer must read.
Failure to read the whole file even when explicitly requested is another
signal. Default read limits vary. A line count cannot tell which code
needs to be considered together. See
`grounding@methodology@review-scope`.

#### Why decide on preparation early?

Investigate the boundary in design. Once implementation has started,
a worthwhile restructuring can look unrelated to the immediate fix.
Postponement can make sense for each feature separately while leaving
the same obstacle in place for every subsequent feature.
Separate preparation from behaviour changes when that helps a reviewer
tell which step introduced a regression. A pure move makes that
comparison easy. Requiring one even when the new boundary needs a small
refactor would force an artificial intermediate layout. In that case
explain the equivalence to check.

#### What can a successful move conceal?

In 0ebccb3d3 private decoders in the Git module moved to a sibling
module with crate-wide visibility. Compare the declarations of
`nul_strings` before and after the move. The assessment in bd99f2577 explains
why the widening was harmless in that case. Only `Invocation` was
to run the process. Calling a decoder directly could bypass no such
restriction. A blanket ban on widening would treat that move as a
defect. Requiring child modules would also exclude siblings sharing
only operations already available to both.

Existing tests can exercise unchanged behaviour and existing clients
can keep their import paths while a new caller gains access to an
unchecked operation. Distinguish behaviour, reach and interface in
Implementation. Strongly prefer preserving reach. Keeping the same visibility
marker can change reach when the enclosing module changes. Conversely,
a private helper moved into a child can need parent visibility to
preserve access. A deliberate widening deserves examination on its
merits. Explain consequential changes where an editor could lose the
reason. Requiring a comment for every widened marker would also demand
explanations for ordinary moves that preserve exactly the same access.

### How can a designer find a useful separation of responsibilities? `##separating-responsibilities`

#### Work backwards from a decision

A designer can recognise that a routine mixes decisions and effects
yet have no idea where to separate them. Try making one decision
on paper. Missing facts reveal what the representation must preserve.
A second caller reveals which parts of the answer belong to the
decision even when the presentation changes. For example, a comparison
tool and a person reading a log both need to distinguish a delivered
reply from a clean exit without one.

Model, Input, Logic, Outcome and Render name perspectives on an
operation. Treating the names as implementation boundaries would
encourage copying the same information into successive wrappers.
One delivery judgement can simultaneously represent knowledge about
an attempt, result from interpreting its events and supply a later
decision. A distinct type earns its cost when it protects a distinction
or invariant that a shared representation would lose.

#### What do two callers need in common?

Two callers can present the same answer differently. They can also
make different decisions from the same observation. A status display
can report that delivery remains uncertain while a retry policy uses
that uncertainty to withhold another attempt. Giving each caller
its own way of inferring delivery risks contradictory answers. Sharing
the retry policy with the display would make presentation depend on
a choice it never needs to make.

#### How much machinery does an effect need?

A direct read and write can leave the decision independently testable.
When another decision depends on an external response, describing an
action and the event observed by a backend lets tests vary the response
without incurring the effect. For a paid launch, a proposed action and
a confirmed launch differ in precisely the way that matters after an
interruption. An explicit interaction protocol adds concepts to follow
and cannot establish which events a real backend can supply. Teach
the choice through both cases and keep real boundary checks visible.

## Components and consumer interfaces `group:components-and-consumer-interfaces`

### Give a component an independent purpose `##component-cut-grounds`

A component gives maintainers a place to follow a responsibility,
its design and its outstanding issues. A crate gives Rust callers a
dependency boundary. Tying the two decisions together can hide a body
of shared knowledge until someone needs a library, or force an interface
on code whose parts are best maintained together.

#### Try a shared change and a local one

Once a discussion reveals a concern under
`design@methodology@recognising-design-areas`, compare what two changes
require readers to understand and verify. Distinct responsibilities
inside one component may deserve a split. Several specialisations may
need a common parent with no code. For example, the provider commitments
in `design@harnesses@adapter-boundary` apply across adapters whose
invocations and evidence sources differ. A concern that cuts across
otherwise independent responsibilities can stay in a shared area.

Trace the implementation in return. Two apparently separate changes
can turn on the same invariant. Give the invariant a discoverable home
and examine whether a split would make it harder to preserve. One more
register set costs readers another place to search. A module can
suffice for a local implementation distinction.

#### How a reader finds the shared responsibility

An intermediate component groups nested components and holds their
shared knowledge. It has no Rust crate of its own. Making it a crate
solely to group the children would introduce a package, interface and
dependencies without a corresponding consumer need.

A maintainer starting in a child can otherwise miss the common design.
Look up the enclosing components when investigating a local change.
Conversely, an ancestor can hold material relevant only to a sibling.
Use the maps to recognise what matters to the question. A shared
principle may also apply outside the directory that holds its reasons.

#### What a crate adds

An independently consumed capability or a dependency direction Cargo
should enforce can warrant a crate even when maintainers need the same
knowledge. Test the proposed interface with an actual caller. A cycle
calls the cut into question. See
`grounding@methodology@workspace-examples`.

### Identify the consumer interface by use `##consumer-interface-argued-from-goals`

Record which commands, formats, documents and APIs serve the intended
consumers. Rust visibility also serves internal crate boundaries.
Promising stability for every public item would make splitting a crate
enlarge the consumer contract. The owner observed agents keeping
compatibility shims for unused items. Check what consumers actually
use, including re-export paths. Revisit the boundary at adoption or
a pin change when the intended use is unclear. See
`grounding@methodology@compatibility-exceptions`.

#### Why separate four questions?

Visibility tells us who can reach an operation. Intended audience
explains whose needs shaped it. Compatibility depends on promises
that may cover more than the known callers. Migration responsibility
depends on who can change each side and when. A permitted break can
still require a diagnostic and migration instructions for people who
cannot update their files themselves.

#### Which transition does the consumer face?

An adjacent commit can show an interface that no consumer ever saw.
Starting there can create needless adapters and miss the actual
upgrade. For example, a consumer moving from installed skills to a
handbook needs no migration between unpublished handbook layouts.
Use the last release for the ordinary comparison, then check for
longer support commitments and real deployments outside releases.
An internal adapter can still earn its cost if consumers must switch
at different times. Identify the dependency that will end its use.

#### What documentation does a caller need?

An internal caller needs to know whether a failed operation left
partial effects just as an external caller does. A contributor trying
to write retry logic can expose the missing promise even when every
documentation lint passes. Teach that exercise in Implementation.
Adopters choose their own lint policies. A project choosing them
should consider where the definitions live, as explained in
`design@methodology@documentation-lints-asked-where-the-review-relies`.

## Verification and builds `group:verification-and-builds`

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

For the choice of which failures deserve support see
`design@methodology@adverse-conditions`. For interpreting a mutation
see `design@methodology@testing-sensitivity`.

### When does another defensive check solve the wrong problem? `##adverse-conditions`

#### A valid counterexample can lead to the wrong repair

The owner describes work on thaum where loading a position required
rejecting invalid games. As the rules grew, reviewers found positions
the loader accepted that play could never produce. Each additional
check could exclude a real counterexample. Together they risked
reimplementing the game backwards, without establishing that every
accepted position had a legal history. For the uses the owner had
in mind, driving the game forward sufficed.

The owner cautions that this account may exaggerate the scale and
would have favoured removing the feature even without the validation
problem. They suspect both the wording of the goal and repeated
challenges from adversarial reviewers encouraged further checks.
This is a reason to teach reviewers to question the guarantee itself.
It does not establish how much either factor contributed.

The example separates decoding a representation, checking relationships
within it and establishing reachability. It gives no general reason
to abandon snapshot import. A position editor may depend on constructing
positions without a history. A replay system may lack the information
to reproduce a particular game. Rules can also change between
saving and loading. A response to one failure can break a separate
commitment to keep older files usable.

#### Who bears the cost of failure?

An implementer can overextend the contract by treating every possible
input as a use to support. Dismissing an unsupported input outright
can overlook damage to work entrusted to the program. Teach contributors
to establish how a failure arises, what must survive it and whether
the capability justifies the cost of those guarantees. Recovery can
itself destroy information. The choice depends on the affected users,
applicable obligations and what losses the project accepts.

A rare input can be explicitly supported. A common mistake can lie
outside supported use and still expose a mistaken assumption about
what users do. Some guarantees apply to both. For instance, excluding
an input from a Rust library's promised results cannot make it sound
for safe callers to trigger undefined behaviour with that input.
Give implementers and correctness reviewers the same distinctions so
they can challenge each other's interpretation of the boundary.

#### Give independent readers different ways to challenge the choice

A correctness reviewer can find a counterexample that separates two
guarantees. An architecture reviewer can trace why every change to
one operation forces another to reconstruct the same rules. Both
can reveal that the cost belongs to a promise few callers need.
Separating a demonstrated defect from a proposal to change the promise
lets the owner consider the latter without losing sight of the former.
This applies the independent perspectives of `design@methodology@review-axes`.

### What does a passing test tell a maintainer? `##testing-sensitivity`

#### The choice of question shapes the evidence

A contributor asked to demonstrate each claim can choose claims that
are easy to demonstrate. A test for a declaration and a mutation that
deletes it make a convincing pair even if the consumer never receives
the declared content. The owner observed tests of incidental details
and suspects that making mutation cheap amplified this incentive.
We have no measure of how often that happened.

Teach contributors to start with a consequential mistake. Separate
the evidence that settles a particular edit from the protection a
future maintainer needs. Inspecting the assembled page can settle
today's addition. Exercising the assembly mechanism with a recognisable
addition can protect later changes without fixing the wording in place.

#### Which boundary can reveal the mistake?

A helper can pass its tests while the application never calls it.
A test of the application can pass because a different layer removes
the input that would expose a library defect. Start with the intended
consumer and identify the earliest point where the mistake matters
and the result that consumer can observe.

An internal invariant may deserve a direct test even when the interface
conceals the distinction. Asking who else needs the information helps
authors decide whether to test inside the component or expose a useful
operation. Projects differ in what support they owe public callers.

#### When a passing suite deserves another look

A contributor confident in a passing suite may never act on advice
to try a mutation when in doubt. A deliberate behaviour change that
leaves the suite green gives the contributor something to investigate.
The difference can be intentional and free to vary.

In a trial, tests of a threshold comparison passed after restoring
the wrong sensor limit. The test with expectations drawn from the
sensor specification failed. Tests of the rule can legitimately
follow the configured value through recalibration. That dependence
also makes them poor evidence for the value itself. Teach the
distinction in Implementation and work through it in Test Oracles.
Requiring a mutation for either question would overlook cases where
the assertion and its inputs already settle it.

#### Sensitivity depends on the experiment

A test can miss a defect because its driver never exercises it, the
observation hides it or the oracle accepts it. A shared error can
also make two computations agree. The distinction tells a developer
where to intervene. More inputs alone cannot fix a round trip whose
two sides share a wrong convention.

A change that merely breaks the build supplies no evidence that a
test can detect a plausible wrong result. The build probe must cover
the targets the test run will compile.

Teach targeted mutation when sensitivity is uncertain. A surviving
mutation may expose an issue with the experiment itself. Two sessions
missed an empty test selection despite a warning. See
`issue@mutate@a-filter-that-matches-no-test-reads-as-survived`.
Give readers a way to confirm selection and investigate which boundary
owns the guarantee before deciding a check needs another test.

#### A guard can hide a second boundary

The retrospective on value checks while parsing (12 November 2026,
preserved before a973e5cb5) reports that rejecting bad names in the
command parser stopped a binary test reaching the tool's own check.
Removing the latter survived the suite. Two reviewers spotted the
gap. The repair exercised a name derived from PATH and a call in
process.

A test through a different caller can expose an obligation hidden
by the first guard. Automatically pinning the inner guard with a
private test would assume that obligation exists. It could also be
redundant. Teach readers to locate the promise and examine ways of
constructing the input before deciding what to protect.

#### Faults and scenarios overlap in both directions

One realistic input can expose several faults. Several scenarios
can all catch the same injected fault while exercising different
interactions. Requiring a unique mutation for each would favour
discarding useful inputs whenever the experimenter had yet to imagine
a fault specific to them. Keep mutation results tied to the faults
tried. Judge coverage of intended uses separately.

### How can a test undermine another run? `##test-resources`

#### The assertion can be sound while the evidence is wrong

Two tests using the same output path can observe each other's results.
A previous run can leave a file that lets a broken writer pass on the
next run. Even isolated directories can accumulate until unrelated
builds fail, as happened here. See
`design@knowledge-architect@scratch-removed-by-a-guard`.

#### Which part should every contributor learn?

Teach contributors writing tests to trace overlapping runs, a failed
assertion and an interrupted process. Each exposes a different limit
of the fixture. A unique path can prevent interference while leaking
space. A guard can clean up during unwinding yet leave files behind
when a process is killed.

Put those questions in Implementation where a contributor chooses
how to exercise the code. Keep the choice of Rust guard, naming
convention and lint in this project's principle. A contributor can
apply the same reasoning with a different framework or with a
resource that must be shared.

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
