# How contributors find and use instructions

Readers need to recognize when a method applies before they can use
what it teaches. A change suggested during review can raise a design
question even though the reader started out assessing a finding.
Authors need to see the combined instructions a reader will receive. The first group explains how shared and local material
reach readers. The second examines what deserves a place in that material
and what observations can tell us about its effects.

## Delivering instructions `group:delivering-instructions`

### Publish the introduction and handbook together `##root-introduction`

The reader arriving with no previous context needs the project's
purpose, a map of the work and enough information to choose a starting
point. Making discovery depend on a working build fails precisely when
someone needs setup instructions. A contributor also needs to see what
another session could read at a particular revision. A transcript alone
may show only fragments.

Let the project speak first. A newcomer needs to know whose work
the page describes before reading examples shared by unrelated projects.
Introduce the vocabulary of the record before the methods use it.
Demonstrate the first lookup with the goal register. Choosing a particular
goal would make the introduction change as goals move and leave a new
project with no example until it has a goal. A register lookup also
teaches the reader how to get an actual citation from this project.

Give readers a way to start without knowing the responsible component.
For example, someone investigating a truncated listing may suspect
the query tool while an existing issue explains how an agent read
the result. Offer the project-wide issue search at entry. Teach
filtering and its limits at diagnosis, where it can save a reader
from losing part of a long listing to a tool's output limit.

Publish one edition with navigation in AGENTS.md. Keep editable project
sources separate from generated files. Conversion from a partly managed
introduction requires recognizing the exact block we supplied. Markers
alone give no authority to replace edits. Preserve other prose, including
the whole document if the markers disappeared. After adoption the entire
generated directory belongs to the publisher so it can retire obsolete
paths.

#### Which revision should a review example name?

A new repository can have a local main and no remote. A preview
against origin/main then fails before the contributor sees the
assignment. Generate the comparison argument from the manifest base
alongside the project command. Where the declaration is absent, use
main in the example because setup creates that branch. Keep the
choice of an earlier checkpoint visible for intermediate reviews.

A comparison revision can name a remote-tracking ref. Procedures for
starting work and advancing a local branch have their own reasons
to name a local ref. Stripping a prefix would also misinterpret a
local branch whose name contains a slash.

#### Which parts should reach an assigned reader?

A reviewer needs the intended use and standards of the project. An
investigator needs to recognise the right register or component before
choosing where to look. Neither should have to rediscover the project
layout or infer that instructions to start a new contribution belong
to someone else. Directing every worker to the whole root page and
copying that page into every role both expose them to the same problem.

Share project.md between the root and all published roles. Keep
main-session directions in introduction.md. Assemble the shared
knowledge guide, tool entry point, project map and method and reference
catalogues from the same sources. Resolve handbook links at each
destination. Leave each role's purpose and reading order first.

Repeating context in generated files increases diffs when the map
changes. It lets owners inspect what workers receive, including local
additions, without recreating a launch. A separate maintained
introduction for workers could drift. Reconsider how much to include
if catalogue growth starts hiding the assignment or truncating briefs.

### Let the reader select a method `##guidance-selection`

A discussion can alternate between investigation, design and recording.
A repair can reopen any of them. A tool selecting the next instruction
would need the agent to keep describing the situation in a second
representation. It could still miss a consequence the agent discovers
while working. Describe when each method helps and link to it from the
places that raise the question. Use references for deeper techniques
that only some work needs. Keep enough in the method to recognize the
problem before the reader knows the technique by name.

#### When does a contributor need the method again?

A summary can preserve the result of an investigation and lose the
conditions for involving the owner, or omit a project addition at the
end of a chapter. Ask contributors to work with the full applicable
methods in context. After compaction, recover what is missing for the
activities that continue. Elapsed time alone tells us little about
what the harness has retained. Resuming with the same full context
requires no restoration.

A switch of activity can add a method without displacing another.
Requiring a fresh read on every switch would repeatedly deliver the
same chapters during iterative design.

#### Can a reader use the chapter in full?

A contributor can consult several chapters as the need arises. The
risk within one chapter is different. A reader can miss a truncation notice and lose the
qualification that makes an instruction safe to apply. Even the last
line can survive a cut in the middle. The examples in
`grounding@methodology@handbook-file-reads` depend on the tool,
edition and text. A single size rule would both reject readable
chapters and give false confidence about others. Use 30 KB of published
text as an occasion to look for a useful split. At that size even a
single chapter approaches the observed Claude Bash preview threshold,
although it can still fit comfortably in a direct read. Teach readers
to check the ranges they received and recover missing text. This also
covers additions an author of a shared method could never anticipate.

Keep the occasion visible before the reader needs to choose a method.
Teach enough in the method to handle an ordinary case, including a
worked example where a distinction is difficult. Put deeper help
where a reader who recognises the special case can follow it. Test
the assembled chapter through likely reading tools. Cutting the
example to fit one tool can leave a complete but unusable chapter.

An activity can be optional to start and carry responsibilities once
undertaken. Setting up a project involves choices about its operation
even if nobody needs the details of configuring a particular CI host.
That distinction makes setup a method and the host instructions
reference material.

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

#### What does it cost to recognise a small change?

A shortcut for apparently small changes would ask a newcomer to
recognise the consequences before learning where to look for them.
We accept the initial reading cost even when investigation confirms
a trivial repair. The owner reports that routinely loading substantial
instructions worked well in earlier Claude sessions. That experience
supports trying this scope here, with no assurance about other readers.

General engineering competence can produce a plausible reason for an
existing mechanism. Several reasons may fit it equally well and imply
different choices when the mechanism changes. The owner reports losing
important reasoning across two refactors here. For example, a shorter
method can keep every action yet lose the example that taught someone
when to question the action. By the time the replacement works, the
occasion to notice that loss may have passed. This is why Recording
belongs alongside investigation and design from the outset.

Evaluate the cumulative cost separately from whether a reader receives
one chapter intact. A session can have ample space and still lose the
middle of a tool result. After compaction a summary can retain the
decision while losing the example that shows when to reopen it.
Restore missing methods and reuse complete current readings. See
`grounding@methodology@handbook-file-reads` for the measured cost
and the limits of transcript evidence.

### How does someone recognise which chapter to open? `##method-occasions`

#### Describe the situation before the reader knows the technique

A contributor wondering whether a test would notice a mistake can
recognise that question without knowing the term “oracle”. A catalogue
that names only the technique asks a newcomer to supply the connection
that an experienced contributor has learned. Give an occasion for
consulting each reference too. References offer deeper help as needed.

#### Avoid bringing in a whole procedure through a shared word

An early reading of an experiment needs Review. Triggering Contribute
on every request for independent scrutiny also brings the project's
integration procedure into the discussion. Likewise a one-off search
assignment needs a question and evidence routes. Author earns its
place when shaping instructions that will govern future assignments.

A documentation change can require verification even when it touches
no executable behaviour. Recording reaches that reader and can teach
how to check an explanation and present a change of meaning. Keep
guidance about documenting code and citing its reasons in Implementation
where an engineer changing behaviour needs it. File location alone
cannot distinguish editing a comment from altering a test. Local file
standards still apply. Keep a route from Contribute to the repair
guidance because an integration conflict can turn into a code change
after the contributor has finished implementation.

The catalogue in a worker role can tell someone that a method exists.
It gives no assurance that they will open the chapter containing a
project addition. Trace the reader’s route to the actual instruction
before relying on that addition or copying its contents into the role.

The catalogue alone can miss someone who has already begun work.
See `design@knowledge@methods-together`. At the close of design,
point to transcript review even for a discussion that leaves only a
record. Someone who sees no code change may never think to prepare
a contribution for review.

### Extend a published method or add a project method `##project-additions`

A versioned catalog names documents independently of their private
headings. A project can add a local method, reference or worker brief,
or append text to an existing one. Keep the shared passage visible so a
local departure can explain when and why it applies. Project names and
fragment lookups have separate scopes to prevent accidental replacement.

As references accumulate, let authors group them under a subject
such as testing. A worked solution and a general technique can answer
related questions. Putting all examples in one directory would split
them apart. The published path gives human readers that organisation
while each description in the catalogue lets a newcomer recognise
the occasion without guessing the directory. Reserve references/project/
for local pages so shared paths cannot claim that space.

Expand from declared inputs. Validate even unused fragments so a missing
name surfaces while the author remembers the edit. Bound expansion depth
and size because a short source can reproduce a large fragment many
times. Preserve fenced examples literally. An example demonstrating a
maintenance comment or substitution must survive its own assembly.

### Replace a procedure without giving contributors two incompatible instructions `##procedure-replacement`

#### Why an addition can arrive too late

A project integrating through a host may require a pull request before
main moves. A reader following local integration could already have
advanced main before reaching an appended exception. At the same time
the project may want exactly the usual way of starting work. Preserve
the common workflow across projects (`goal@common-development-workflow`)
by replacing one whole procedure at a time.

| Choice | What can vary | What remains shared |
| --- | --- | --- |
| Concurrent work | How to obtain a task's checkout | Other sessions can start here and work independently. |
| Integration | Which base and checks establish readiness, where and how changes land and how to clean up | Verify before final review, cover the actual result, respect delegated authority and establish the outcome before retirement. |

#### Where a contributor needs the distinction

Give isolation instructions before the first edit. Two branches alone
still leave concurrent sessions sharing working files and an index.
Linked worktrees let a session keep its build and changes separate.
Assume setup has established the first commit and target ignore rule.

A new project can start with one contributor and no remote or CI.
Use local main for integration in that setting. Warn at entry about
the limit of this default. Separate clones on one machine can accept
divergent changes just as easily as clones on different machines.
Linked worktrees share main but another session can advance it during
review. Check the base before final review to avoid reviewing work
about to change. Check again at integration and fast-forward only.
A rebase can invalidate a review even when the conflict looks mechanical.
A failed push may leave integration complete locally and publication
uncertain. Preserve the contribution until the outcome is known.

#### Keep local changes deliberate

The bundle declares replaceable names separately from private helpers.
A project opts in by name. Resolve its procedure with project helpers
and then assemble at the shared destination so links and commands refer
to the delivered page. Reject unknown replacements. A spelling mistake
could otherwise silently restore the procedure the project must avoid.

Keep occasions and shared responsibilities outside the replaceable text.
Per-step switches could mix assumptions about who advances main and which
revision was verified. Replacing the whole procedure costs the project
upstream improvements to that text. Use an addition for an extra check
when the original instructions still apply.

### Preserve the configured workflow across environments `##configured-workflow`

Apply the project's pinned methodology together with its additions.
An outside skill or instruction may fill a gap. It cannot silently
displace an applicable project requirement. Otherwise two sessions with
different personal configurations could produce different obligations
from identical project inputs. A user-level worktree preference once
conflicted with the project's pool rules. The owner gave project rules
precedence where they spoke. Report an actual conflict with a binding
harness constraint to the main session for resolution.

#### What happens when a local instruction differs?

Appending an addition preserves every word of the original method.
It can still reverse what a reader does. The design recorded this
risk when guidance was delivered on demand. In the move to handbook
editions the reference still asked authors to identify the advice a
local passage replaced, but the distinction between replacing advice
and removing a duty disappeared from the account. A check comparing
generated text with its source would pass in either case.

An extension can recommend a different technique. Someone adapting
review to a scientific project might ask a specialist to examine a
calculation directly. Waiving independent scrutiny for calculations
already covered by tests would change the responsibility itself. An
owner can deliberately depart from the workflow. Surface the conflict
while it can be resolved and make the departure visible. A durable
instruction can otherwise silently change the workflow for every
subsequent session. A standing departure needs to identify the owner's
ruling and its scope where later readers encounter the conflict. Keep
one-time exceptions local to the occasion.

Explain responsibilities, guidance and capabilities in the introduction
so readers can interpret the catalogue before choosing a method. Group
essential responsibilities in the method where they apply. An addition
can group its own requirements separately because it follows the shared
text. An explicit requirement retains its force outside such a heading.
For instance, keep independent review as a direct instruction at entry.
Using it only as an example of a responsibility risks making it look
optional. An imperative in an example or a suggested technique should
leave the choice of technique open. Selecting a tool still commits the caller to that tool's
operating conditions.

#### What must be visible before choosing a technique?

A list of required readings tells contributors where to look. Someone
can read every chapter and still miss an obligation if the chapters
leave its force unclear. Name the shared responsibilities together
at entry, including reporting consequential choices and remaining
uncertainty to the owner. A reader looking only at a list of review
and reporting duties could take verification and preservation to be
optional. Leave the choice of technique with the contributor where
the project has no further requirement.

#### Which requirements can arise together?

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

## Writing and testing methods `group:writing-and-testing-methods`

### When does an author need help deciding what to teach? `##authoring-occasion`

A project extending the handbook can publish a perfectly valid addition
that tells agents to do something unnecessary. By the time the author
looks up how to declare a fragment, the design discussion may already
have made that choice. Make authoring a method discoverable from the
task and from design. Keep the mechanics of editing and regenerating
files available separately. A reviewer judging a reusable brief
needs the same distinctions even if it lives outside the handbook.
The method commissioning an individual assignment gives criteria
for that task. See `design@methodology@method-occasions` for the
difference in scope.

A managed reviewer can start with a role and an assignment alone.
An earlier comparison of the authoring and audit instructions found
that a rule based on predicted behaviour could be admitted by an author
while an auditor encountering the same need first would open an issue.
The old skill gave both a common standard. Its value survives a change
in what evidence we accept. An audit or retrospective proposing a
change needs the same authoring method as the person editing the file.

Give the reviewer the authoring method and the delivered text.
See `design@methodology@independent-judgement` for what to keep
separate while that reviewer forms a judgement.

#### What can look like a harmless transfer?

A release procedure may require checking a version. The author still
has to decide who needs instructions about that check. A tool might
already reject the wrong version. A reviewer might need to know why
the version matters without having to repeat a check. Apply the same
standard to shared instructions and project additions. Compare what
the intended reader receives using the distinctions in
`design@knowledge@learning-from-our-own-use`.

### Preserve the reason for an instruction when its effect is hard to see `##instruction-rationale`

#### What an editor can recover

A successful instruction can remove the very observations that would
explain why it exists. An editor may see a run of successful sessions
and find the warning unnecessary. An instruction deliberately left out
leaves even less evidence that anyone considered the problem.

| What we want to recover | Software implementation | Agent methodology |
| --- | --- | --- |
| What the solution does | Inspect the code and execute it | Read the instructions and observe sessions |
| What problem motivated it | Sometimes apparent from implementation and tests | Frequently invisible in the resulting instructions |
| Why it takes this particular shape | Sometimes recoverable from technical constraints | Often depends on accumulated experience with agents |
| What happens if we remove it | Potentially demonstrated through tests | May require numerous real sessions before the consequences surface |
| Why an alternative was abandoned | Sometimes recoverable through experiments | Previous experience can be expensive or impossible to reproduce |

These are tendencies. A workaround in code can be just as opaque. When
applying `design@methodology@recognise-valuable-knowledge`, ask what the
next editor would have to establish again in this domain. Even one
apparently redundant phrase can carry a distinction learned over many
iterations.

#### Why a test for the words can miss the loss

The owner highlighted an asymmetry. A change to tested code can
expose a broken expectation immediately. Dropping a qualification
from an instruction can leave generation and every test green.
The consequences may surface only in a later session. That gives
particular value to comments pointing to the purpose of the wording,
even for a phrase that looks easy to rewrite.

The owner anticipated that agents might propose pinning the wording
in tests. Their objection was that updating an expected string adds
little difficulty to an ill-considered removal while burdening every
justified rewrite.

Even checking the sentence in the intended chapter can miss a new
exception elsewhere. For example, an exemption for fixes suggested
by a reviewer could defeat the instruction to investigate repairs
during review. The contributor acting on the finding now has two
conflicting directions. See `design@knowledge@shared-premises` for
a similar limitation of checking quotations.

Test mechanical behaviour where the text is evidence for it.
For example, the assembly test in
`path@methodology@src/handbook/tests.rs` looks for words supplied by
a fixture to check that a fragment reached the assembled destination.
To judge a change of meaning, take the situation that motivated the
instruction and read what the intended participant would now receive.

#### What to leave for whom

Give the reader the explanation needed to apply the method. Leave a
`%%` comment beside wording whose local purpose an editor might miss.
For example, the introduction names repairs during review because finding
a defect can look like settling its remedy. An editor shortening the
sentence might reasonably think “any change” already covers that case.

Use source comments to point from a passage to the design that governs
it. A maintainer can start at the sentence under discussion and follow
the checked citation straight to the argument. Going the other way,
someone reconsidering the design can find affected passages through
incoming references. Place the pointer where its scope is clear. One
can serve a section whose paragraphs address the same problem.

Keep the wider problem and reasoning in the design register when they
should survive replacement of the wording or the whole method. A comment
can disappear with the very passage being reconsidered. Here the wider
question is how to recognise the need for design before judging scope,
covered by `design@methodology@recognise-design-work`.

Distinguish observations of what happened under particular instructions,
our explanation of how those instructions might have contributed, and
the engineering judgement behind the response and its accepted costs.
A plausible mechanism can guide a choice while remaining uncertain.
Preserve that uncertainty when revisiting the choice.

### How can a reader construct a result they can already recognise? `##teaching-a-method`

A reviewer can point out that a test requires running an expensive
process. Telling the implementer to make the decision logic testable
may leave them exactly where they started. They can see the problem
without knowing how to separate the decision from the effect.

#### Give the reader an operation to try

Start from what the intended reader can reasonably know. A developer
may understand the programming language and still need a suggestion
for a different representation. Treating the requested operation as
data gives them a design they can try. Feeding a failure back to
the decision logic gives them a way to examine the result.

The same problem arises when an author asks an investigator to verify
a premise without indicating which observations could distinguish the
credible explanations. A judgement may need the considerations that
change the answer. A creative task may need a way to generate an
alternative. Teaching a way forward can broaden the choices available
to the reader while leaving the decision to them.

#### Which distinctions need to travel with the method?

Keep the contrasts between a desired outcome, a criterion, a warning,
a method and an example together in the authoring method. A reader
deciding whether an instruction gives enough help needs to see how
all five could describe the same problem. The comparison across kinds
of work then helps the author apply the lesson beyond code design.
These examples illustrate how to help. Requiring all five elements in
each instruction would create a new writing procedure even for a
reader who needs only the name of a command.

Keep the presentation examples available both here and in the working
prose reference through a shared fragment. Someone drafting a review
report needs no introduction to maintaining agent configuration.
Someone writing a method needs the relationship between grouping and
applicability directly, as explained in
`design@knowledge@presentation-and-meaning`.

#### Can the reader diagnose the failure in the example?

Try the failure the instruction is meant to explain. In handbook
generation, a missing edit can survive a check of the source declaration.
A declared fragment can have no page that includes it. Editing a
published page directly can lose the edit during the very operation
intended to verify it. Put that warning before generation and follow
the text through inclusion to the page the reader receives.

#### What might a reader generalise from an example?

An author who illustrates light verification with a catalogue entry
knows that only a label changed. A reader can infer that all catalogue
edits deserve light verification. A detection limit in the same row
can change the interpretation of measurements without changing the
displayed catalogue at all. See `design@methodology@testing-sensitivity`.

Varying the consequence while keeping the edit similar reveals what
the example left implicit. Moving the reasoning to a different setting
tests whether the reader could recognise it without the original cue.
These comparisons help the author choose what to explain. Publishing
every trial increases reading cost and can suggest a closed list of
solutions. A familiar operation may need only its deciding condition.

A worked case earns space when a difficult distinction or construction
would otherwise remain obscure. A reader who recognises the setting
may also carry forward a premise the author has silently changed.
Examine the relationship between passages before deciding which to keep.

| What returns? | What a reader can reasonably infer | How to examine it |
| --- | --- | --- |
| One continuing case | Earlier facts and choices still hold. | Follow them through the later passage. Explain what changed if the conclusion now differs. |
| A familiar setting | A familiar detail might still determine the answer. | Supply the deciding premise locally. Someone examining an imported copy may still need to find out what the original export contained. |
| The same lesson | There is a further difficulty to work through. | Try removing the illustration. What would the reader have to work out that the first encounter left unexplained? |

The difference matters when a repeated solution starts to look like
a general obligation. A project migrating its own documents can decide
to repair them by hand. A team shipping a file writer to people who
install readers separately may need a transition period. Presenting the
second situation as the next step of the first gives the local project
a compatibility problem it may never face.

#### When repairs to examples keep recurring `tag:warning`

A case can teach its author something worth keeping even when publishing
the case adds little for the reader. Each published example also commits
us to keeping its facts correct and making clear where its conclusion
applies. An invented setting leaves room for indefinitely many extra
conditions that would change the answer.

Watch for successive reviews spending more effort qualifying examples
while the teaching stays the same. Reconsider how often we use examples
across the handbook if that pattern recurs. Try giving the deciding
condition directly. Keep the worked case with the design or investigation
when it explains how we learnt the lesson.

Ask whether the objection changes what a reader could reasonably do
in the situation described. A short list of review assignments can
look complete and silently excuse transcript review for a small change.
Restore the governing condition there. If the objection needs a new
premise outside the stated scope, extending the story to cover it can
obscure the very distinction the reader needs.

#### How can an author practise leaving a choice open?

Give the author a draft to edit. An instruction to match an earlier
calculation can quietly turn a suggested verification technique into
a promise to reproduce errors. Show how to separate the commitment,
the choice of technique and the question the project has yet to
settle. Then change the commitment and show how that affects the
wording. See `design@knowledge@precision-and-discretion`.

The point of the example is the change an author makes to the text.
An implementer confronting the error needs different help, such as
how to find an independent oracle. Sharing the distinction between
activities does not by itself justify sharing the whole passage.

### How should authors decide what to teach? `##instruction-admission`

An author can respond to every omission with another reminder. An
auditor trying to control growth can remove explanations because they
contribute no additional step. Both can leave a reader less able to
make the next decision. Give authors and reviewers the same questions
about need, contribution and delivery from
`design@knowledge@value-of-guidance`. Use them to examine a choice
in context. Asking for an answer per clause would split contributions
that depend on each other and demand paperwork even for a routine edit.
Admission here means deciding what to offer, where and with what force.

#### What can explain a missing action?

A design subject left unchanged may still be accurate. Establish the
consequence first. Where something important was lost, follow what the
reader received before changing the instructions.

| Possible gap | Why the distinction changes the response |
| --- | --- |
| Knowledge | Someone unaware of a constraint needs the fact or a way to find it. |
| Activation | Someone familiar with the constraint may miss the occasion to apply it. Help them recognise the situation in time. |
| Interpretation | Someone who read the passage and acted can still have understood a different obligation. Show how the readings diverge. |
| Capability | Someone who understands the obligation may need a technique or a tool to fulfil it. |
| Conformance | Someone who understood and could act may still omit the action. Look for competing demands or an opportunity to simplify the work. |

Trace delivery first. A rule absent from a worker's brief cannot be
clarified for that worker by rewriting the dispatcher's method alone.
When the words do arrive, the arrangement itself can suggest a different
reading, as in `design@knowledge@presentation-and-meaning`.

One omission can fit several explanations. The authoring method uses
one running example so a reader can compare them without changing the
observed result. An additional reminder can worsen the competition for
attention. A tool that exposes dependencies can remove the need to
reconstruct them, even when the instructions were clear.

A reminder can help when the occasion is hard to notice and the reader
will encounter the reminder at that moment. Verify the premise. In one
intake nine of ten reports from this repository for work begun after
a restatement still reported a lapse in checking commit messages. See
`issue@methodology@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`.
Those reports give reason to question the sufficiency of restatement.
They cannot establish which readers saw it or how often sessions in
general miss the check.

#### What justifies intervening before an incident?

A module move can make a symbol reachable by more callers while leaving
the build green. That mechanism can justify teaching someone to check
reachability without claiming that anyone has broken it. A technique
for constructing an independent test oracle can be useful even to a
team whose current tests are effective. Waiting for a failure would
withhold an engineering opportunity. Claims about actual improvements
remain subject to `design@methodology@evidence-scope`. Teach extension authors to
distinguish receiving an instruction, acting on it and improving the
result. Each requires different evidence.

Weigh the stated operating conditions, likelihood where known and
consequences against the cost of the intervention. Include what could
go wrong if readers follow the proposed rule. An imaginable mishap
alone gives little reason to restrict the choices of every reader.

The v0.12.0 agent-skills design on how installed text changes reports
that 34 edits to one revision of designing-together produced ten
interaction defects, nearly all between rules scripting one exchange.
One skill gives a reason to examine interactions, not an estimate of
their frequency elsewhere. When several rules prescribe responses to
similar situations, try an occasion where two apply together. Could
the reader satisfy both? Could one shared explanation of the choice
replace several prescriptions?

For a proposed caveat, try the ordinary reading without it. Would a
competent reader see the danger in time? A build can hide a change
in visibility. A successful cleanup can conceal an unintended deletion.
The reason to explain a hidden consequence applies in either domain.
A general warning about every possible mistake can obscure just the
case the reader would miss.

#### Who applies the reasoning?

Use the authoring method for shared and local guidance, including
changes arising from audits, review or retrospective reports. A release
step requiring a version check received opposing readings on whether a
recorded decision settled the need for an instruction. Exempting a
recorded step lets an author bypass the question that an auditor
would ask of the same words. Respect the decision. Separately establish
who needs help carrying it out and whether a tool could provide the
check directly.

Compare what readers receive together before and after the change.
Restating a standard in several methods can let their criteria diverge.
See `design@methodology@partition-by-argument` for the different
measurement criteria once given to an author and a reviewer.
A shared source or a clear route to the standard can preserve agreement.
Removing a duplicate from a worker brief can also remove the only copy
that reaches the worker. Follow the actual route and try the example
against the procedure available there. See
`design@methodology@independent-judgement` for how a reviewer can
challenge the author's case.

### Match evidence to the claim `##evidence-scope`

A project can change what its agents receive and observe a change in
what they do. To decide whether to recommend that change elsewhere,
separate three claims.

| Claim | Useful evidence | Limit |
| --- | --- | --- |
| Harness behaviour | Probe a mechanism under controlled conditions. | Other configurations or versions can differ. |
| Instruction following | Observe whether the agent takes the specified action. | One response establishes neither reliability nor quality. |
| Engineering quality | Examine the consequences in real project work. | Other differences between projects can explain the result. |

Keep the setup, event and limitations. A harness can list a tool the
worker never uses. A worker can read an entire method and still reach
a poor decision. Conversely a reviewer may find no defect because the
change was sound. Counting findings alone would reward false alarms.

#### What can a trial establish?

Judge work quality from real use. A synthetic assignment graded by its
finished result depends both on how well the assignment represents
real work and on the grading judgement. Repetition alone cannot repair
an unrepresentative task. This restriction leaves room for deterministic
tests of assembly, delivery and state transitions with invented input.
Reasoned arguments, primary external sources and direct observations
can support a change without a prior incident. Separate the predicted
consequence from an observed one. Retain the evidence on which a lasting
decision depends.
