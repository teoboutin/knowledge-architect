# Choose implementation and verification techniques `##implementation-practice`

Phase 5. Author implementation guidance and a testing reference alongside
the architecture reference. Link tools by the question they answer.
Keep standalone gates and mutation testing useful outside this workflow.

## Builds

### Implementation (Q432–436)

Help the implementer understand what to accomplish and preserve, realize
the design in the actual project, respond to discoveries that challenge
it, verify the result and leave the project understandable for continued
development. These responsibilities apply with or without a written plan.

Consider new and preserved behaviour, invariants, failure handling,
operating limits and quality properties. Make expectations explicit where
that helps people coordinate or verify the change. Requiring a written
inventory for every edit can encourage an agent to invent a claim merely
to have something to test.

Distinguish intent, a design choice and its reasons, suggested implementation
and illustrative examples. Check proposals against real callers. Existing
code establishes what happens today. Tests express expectations whose
grounds may themselves need examination. When they disagree, investigate
which understanding needs correction before forcing one to match another.

Recognize design work arising during implementation. Adapt an unsuitable
example while preserving the agreed intent. When a premise fails or several
materially different solutions emerge, apply the relevant design techniques
and judge owner involvement for that choice. Preserve reasons while they
are available. An unresolved question can remain open without interrupting
independent work.

#### Experience informing verification and review (Q436)

The owner recalls routine Rust edits triggering the full implementation
procedure and tests being suggested for incidental details. In commit
c590b21c7 the only Rust change added a fragment and its hosts to a table
inside the tests. The commit reports changing the new filename and
observing an existing completeness test fail. This demonstrates that test
caught the mismatch. It leaves open what repeating the experiment for
each new row would add. The example does not establish that the general
completeness test was redundant or that a new test was added for this row.

The owner also described growth in validation of imported game states.
Thaum's engine rejection record for the untrusted state reader reports
327 refusal sites across 30 files. Checking relationships between fields
could not establish that some legal play reached the board. Some consumers
assumed it had. Tests could instead drive games and fuzzing could start
from logs. Removing the import surface changed which guarantees were
needed while preserving useful invariant checks. The owner's account
suggests that the goal wording and repeated adversarial findings encouraged
continued expansion. The counts alone cannot establish that cause.

When findings accumulate at a boundary, examine whether the capability
still serves a real use, whether its promise is feasible and whether
another representation can establish the needed property directly. Judge
unexpected inputs against actual operating conditions, caller expectations,
consequences and independent guarantees. Consider refusal or accepting a
known limitation as well as supporting recovery. In particular, distinguish
loss of deliberately disposable state from loss of work entrusted to a tool.
A public interface alone implies no particular security guarantee.
For a Git wrapper, establish what Git itself promises under the same
conditions and what additional reliance the wrapper invites. Even loss
under adversarial conditions can be an accepted limitation where those
conditions are excluded and the wrapper adds no stronger promise. Explain
the exposure when it could surprise an ordinary caller.

#### Choosing verification for a purpose (Q437–441)

Help the implementer reason through these questions. They guide judgement
without requiring a written answer per edit.

1. What property matters, and why?
2. Under which circumstances must it hold?
3. What could cause it to fail?
4. How can we establish that it holds?
5. What additional confidence would an automated regression test provide?
6. How can we establish that the test detects the intended failure?

Distinguish inspecting a particular edit from testing a general behaviour.
A contributor can read a new table row, run the existing completeness
check and inspect the assembled output. A new test that repeats the row
might only require updating two copies during the next legitimate change.

The owner recalls mutation testing initially discouraging weak tests.
Making targeted mutation easier while requiring evidence for each claim
may have encouraged low-value experiments. This is a proposed explanation
for the observed choices. Two historical examples illustrate why the
file extension alone says little. Commit d04705b91 reports changing a
package include list to ship test fixtures. Commit 64d050636 reports a
development dependency that escaped detection and a subsequent test for
the dependency rule. Distinguish whether the rule matters, whether the
check can detect its violation and whether repeating the experiment for
another change would teach us anything.

Teach establishing guarantees by construction in the architecture
reference. For instance, driving a legal sequence establishes how a state
was reached. The appropriate representation depends on what consumers
actually need. Where a constraint is difficult to encode, consider how
to detect its violation at a meaningful point in the computation.

For an adverse condition, consider supporting it, recovering, refusing,
accepting a limitation or removing the capability. Check which guarantees
still apply and what the user stands to lose. When fixes repeatedly
reconstruct missing history or defend against conditions no intended use
produces, both implementers and reviewers should question the capability,
its promise and the underlying goal. Surface a doubtful goal to the owner.

#### Designing useful oracles (Q442–446)

Teach the distinction in the implementation method. A driver brings the
system into a situation. An oracle judges some property of the result or
state. When a defect escapes, ask whether the tests failed to reach the
situation or failed to recognize what happened. Another example using
the same incomplete check can miss the same defect.

| Approach | Question | Example |
| --- | --- | --- |
| Prevent by construction | Can the representation or interface exclude the defect? | Derive a game state through legal play. |
| Detect through observation | What could reveal a violation wherever it occurs? | Compare an incrementally updated view with a fresh projection. |
| Exercise through testing | Which executions would expose it? | Vary the actions that change what each player can see. |

These approaches can reinforce one another. For example, after a player
loses sight of an entity, replay the delivered updates and compare the
result with the view computed from current state. Reuse this check across
scripted games and generated sequences. Compare at the points where the
views should agree. A final comparison alone can miss a transient error.
Agreement cannot establish that the projection itself implements the
visibility rules correctly. Test those rules independently.

Use targeted mutation when the answer could change confidence or the
verification strategy. Replace blanket mutation requirements for changed
logic. Check that the selected test ran against the intended change and
failed for the relevant reason. For a surviving mutation, examine whether
the driver reached it, whether its effect was observable, whether the
oracle could detect it and whether the distinction matters. Reconsider
the property itself before prescribing another test.

Give the first testing reference particular depth on reusable oracles,
invariants, testable interfaces, verification scopes, complementary
techniques and targeted mutation. Include worked examples and explain
how to find candidate oracles, assess independence, choose a comparison,
control cost and reproduce failures. Retain the broader investigation
in `issue@methodology@testing-infrastructure-guidance`.

#### Sharing engineering experience and evaluating oracles (Q447–450)

The owner wants a central place to keep useful engineering techniques
for reuse across current and future projects. Keep a technique available
as a reference when it helps with a particular problem. Teach it in the
method itself when it changes how contributors ordinarily approach the
activity. For example, separating drivers from oracles can change the
first question an implementer asks about an escaped defect. Worked
strategies for designing reusable oracles deserve depth in the reference.

| Dimension | Question to ask |
| --- | --- |
| Property | Which violations can the check recognize, and what could still be wrong when it passes? |
| Reach | Which situations and executions actually exercise the check? |
| Independence | Which mistaken assumptions or computations could affect both the implementation and the expected answer? |

Choose where an oracle can observe the most relevant executions. An
inexpensive invariant at an operation boundary can catch errors across
many callers. A component can check consistency across its data. Run costly
reconstruction or an independent reference implementation in test infrastructure.
For example, compare an index against a reconstruction from journal entries.
Regenerating a handbook with the same assembler checks currency while sharing
any misunderstanding of the assembly rules.

Exercise important oracles themselves. Supply a deliberate violation and
a nearby legitimate case. Where constructing the violation directly
would bypass the mechanism under examination, introduce a plausible
fault and check that the intended oracle detects it.

#### Feasibility in the documentation model (Q450 investigation)

Distinguish a bad document from a bad representation of that document.
Two definitions of one identifier are a project defect. Keeping both
sites so the checker can diagnose them is correct model behaviour.
Silently losing one during indexing would be a model defect.

The test-only Project helper in `path@model@src/model/project.rs`
already constructs heading entries from declarations. It produces source
documents from which the production readers derive their indexes. The
disk and memory comparison in `path@model@src/model.rs` checks records,
edges and incoming citations for two components using the same local id.
The three helper tests and that comparison passed during this investigation.
The comparison catches differences between input paths. Shared scanning
can still give both readers the same wrong answer. The tests also check
specific expected sites and links independently.

Start with these fixtures when evolving typed entries. Try deriving
expected identities and citation destinations from the inputs supplied
to the helper before rendering, then comparing them with observations
from the reader. Include missing targets and duplicate sites. Limit the
comparison to properties the fixture declares. Free prose can introduce
additional references, and a model assembled from documents lacks parts
of a checkout's listing. Avoid demanding that all test fixtures represent
complete projects.

The existing design permits a focused experiment without reopening the
whole model. Reconsider its interfaces if a useful check cannot observe
the necessary facts. Defer a general validator or new construction API
if it would require substantial additional work. Keep concrete findings
and outstanding opportunities with the model work.

#### Code clarity and maintainability (Q451–455)

Organize logic around meaningful operations. A caller can express one
operation through subordinate operations at comparable levels of
abstraction. Look for an independent meaning, a useful testing boundary
or details that distract from understanding the caller. A trivial layer
of indirection can make the reader's work harder.

When designing a component boundary, compare responsibilities, the
knowledge needed to understand each subject, independent reasons to
change, what callers must know and which properties can be verified
separately. Account for the cost of following a shared invariant across
the proposed boundary.

| Reader's question | Likely home |
| --- | --- |
| What does this operation do? | Names, types and structure |
| What must a caller know? | API documentation |
| Why does this mechanism work? | Nearby explanation |
| Why was this approach chosen? | Local explanation or shared design record |
| Which project-wide considerations matter? | Principles, assumptions and decisions |
| How did it evolve? | History |

Improve nearby code directly when it makes the intended change simpler,
safer or clearer. Separate preparatory work that deserves independent
examination. Preserve newly discovered opportunities that would
substantially divert the undertaking. Keep preparation already chosen
during design in scope.

#### Structural preparation before implementation (Q453, Q456–460)

The owner reports that leaving a split to an implementer often prevents
it from happening. Once the scope is settled, moving existing code can
look like a substantial unrelated change. The earlier skill suite's
decision on splits planned before work, in the development design record
before 25ec38900, gave the same reason. It also distinguished a needed
split from an opportunity worth revisiting. The previous scout identified
signals while the design session made the decision.

For example, `issue@model@resolver-rs-is-past-one-read` records occasions
when a documentation pass, a correctness change and a localized change
to path printing each left the split for later. The issue also identifies
a large enum whose variants, handling and explanations change together.
This illustrates repeated deferral without establishing that splitting
this particular file would help.

Examine structural suitability during architecture design, while the
scope can still change. Ask how well the existing organization would
accommodate the intended result. Compare concrete alternatives. A split
can separate independent responsibilities. Consolidating scattered logic,
removing an unnecessary abstraction or changing an interface can serve
the same purpose. Consider what a reader would have to follow across
each proposed boundary.

A separate investigator can help uncover an overlooked boundary. Choose
that technique when useful. Neither a fixed size threshold nor a report
on every affected file settles the decision. Revisit it when implementation
reveals circumstances the design missed.

Include necessary preparation in the scope before dependent work begins.
If an improvement is worthwhile but better undertaken separately, preserve
it as work to schedule, potentially through the roadmap. Carry forward
why it is worthwhile and what affects its timing. Revisit the judgement
when the grounds change. Avoid reopening it simply because a later
implementer encounters the same file.

Keep substantial preparation independently reviewable. Prefer doing it
before the behaviour change that depends on it. Let the plan choose a
suitable division. A pure move can make an unchanged body easy to compare.
A small behaviour-preserving refactor can instead extract shared logic
and adapt its callers together. Identify what should stay the same and
how a reviewer can check that. For example, commit 575adc116 consolidated
document construction and reports comparing the filesystem and memory
readers before and after the extraction.

#### Organizing changes for readers (Q461–465)

| Purpose | What a useful history enables |
| --- | --- |
| Preserving progress | Recovering work after interruption or loss. |
| Presenting changes | Understanding and judging the proposed changes. |
| Historical investigation | Establishing how the project reached its current state. |

Choose commit boundaries by asking what a reader can usefully judge
together. A checkpoint that saved an experiment may obscure the eventual
change. A failed approach that exposed a limitation can help a later
investigator understand why the implementation took a different direction.

Examples of questions that suggest useful divisions follow. Several can
be easier to answer together.

| Change | Reader's question |
| --- | --- |
| Structural preparation | What should remain equivalent, and how can I check it? |
| Behaviour | What should differ, and does it differ as intended? |
| Verification | Would this detect the relevant mistakes? |
| Knowledge record | Does this explain the consequential choices faithfully? |
| Removal | What established that this was unnecessary? |

For instance, keep a regression test with the fix when reading them
together explains the defect. Introduce tests before a refactor when
running them on the original code helps establish equivalence.

Strongly prefer independently usable intermediate commits. Keeping a
revision buildable often makes it useful for investigation and bisection.
Decide separately whether the full suite should pass there and which
checks to run. A test demonstrating a defect before its repair can be
worth presenting even though it fails. Consider the cost and value of
maintaining intermediate states for this undertaking. Respect stronger
project requirements and meet the integration requirements on the
resulting branch.

Choose whether to fold repairs or append corrections according to what
helps readers, within the project's rules for shared history. Preserve
useful discoveries when reorganizing changes. Explain the change, its
motivation and what helps assess it in the commit message. Include
verification details when informative. Avoid a routine account of the
development process. Preserve reasoning future work needs in the
knowledge record even when the commit message explains it too.

#### Interfaces and compatibility (Q466–470)

| Concept | Question |
| --- | --- |
| Visibility | Who can technically access this interface? |
| Intended audience | Who is expected to use it? |
| Compatibility commitment | What can those users expect to remain true across changes? |
| Migration responsibility | Who adapts existing uses and data? |

Make intended consumer interfaces discoverable. Let the project decide
how to communicate this distinction. For example, publishing a Rust crate
can be necessary for distributing a dependency. Its public items can
serve internal callers, while a different crate exposes selected types
to consumers through re-exports.

During design, identify the compatibility commitments wherever the two
sides can evolve independently. Include commands, configuration, generated
documents and data written by earlier versions. A project can update all
its source code together and still need to read years of existing files.
Investigate callers and representations during implementation. Look for
uses a repository search could miss. Verify the transition from the
consumer's side.

Prefer changing both sides together when practical. A temporary adapter
can simplify migration when several consumers need to move independently.
Identify what would let the project retire it.

Include a worked Rust example in the architecture
reference. Trace an internal type through re-exports, identify what a
downstream caller can rely on, document that contract and exercise it
through the supported path. Defer a broader Rust API guide.

## Claims

A contributor can choose what to establish, where to observe it and
which failure would undermine the result. A one-line registry edit need
not manufacture a claim or a mutation. A boundary whose guarantee cannot
be established can return to design.

## Fixtures

Use the composable project fixtures from the register transition, the
shared handbook generator and an external effect with an uncertain result.
Try a defect outside the reach of an otherwise sound oracle. Compare a
plausible mutation with one that merely rewrites a filename.

## Audit subjects

Review the old implementation procedure, code review briefs, guidance
on tests and structural preparation and how gates and mutations are
presented to adopters. Keep the testing reference focused on established
techniques with useful examples.

## Fails alone on

A passing test or killed mutation may establish the wrong property.
Ask an independent reader which realistic error could still pass.

## Premises that expire

Revisit the test strategy when the operating conditions, architecture
or meaningful consequences change. Recheck linked tool examples.
