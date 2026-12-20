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
files available separately. A reviewer judging a brief needs the same
distinctions even if the brief never enters a handbook file.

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
