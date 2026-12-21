# Verification and builds

## Documentation lints follow definitions `subject:documentation-lints-asked-where-the-review-relies`

A re-export can make an internal crate's item part of the consumer
interface. Rust reports missing documentation at the definition. Apply
the lints there too or a reviewer relying on them can miss a public gap.

## Choose checks for the failures that matter `subject:no-security-axis`

Seek inputs that produce loss, panic or wrong answers under the stated
conditions. A security label alone would add little to that investigation.
A specific threat or unsafe boundary may need specialist scrutiny. Here
we forbid unsafe code. A project that allows it can require explanations
at each block, but no lint proves the explanation correct.

For the choice of which failures deserve support see
`design@methodology@adverse-conditions`. For interpreting a mutation
see `design@methodology@testing-sensitivity`.

## When does another defensive check solve the wrong problem? `subject:adverse-conditions`

### A valid counterexample can lead to the wrong repair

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

### Who bears the cost of failure?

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

### Give independent readers different ways to challenge the choice

A correctness reviewer can find a counterexample that separates two
guarantees. An architecture reviewer can trace why every change to
one operation forces another to reconstruct the same rules. Both
can reveal that the cost belongs to a promise few callers need.
Separating a demonstrated defect from a proposal to change the promise
lets the owner consider the latter without losing sight of the former.
This applies the independent perspectives of `design@methodology@review-axes`.

## What does a passing test tell a maintainer? `subject:testing-sensitivity`

### The choice of question shapes the evidence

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

### Which boundary can reveal the mistake?

A helper can pass its tests while the application never calls it.
A test of the application can pass because a different layer removes
the input that would expose a library defect. Start with the intended
consumer and identify the earliest point where the mistake matters
and the result that consumer can observe.

An internal invariant may deserve a direct test even when the interface
conceals the distinction. Asking who else needs the information helps
authors decide whether to test inside the component or expose a useful
operation. Projects differ in what support they owe public callers.

### When a passing suite deserves another look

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

### Sensitivity depends on the experiment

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

### A guard can hide a second boundary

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

### Faults and scenarios overlap in both directions

One realistic input can expose several faults. Several scenarios
can all catch the same injected fault while exercising different
interactions. Requiring a unique mutation for each would favour
discarding useful inputs whenever the experimenter had yet to imagine
a fault specific to them. Keep mutation results tied to the faults
tried. Judge coverage of intended uses separately.

## How can a test undermine another run? `subject:test-resources`

### The assertion can be sound while the evidence is wrong

Two tests using the same output path can observe each other's results.
A previous run can leave a file that lets a broken writer pass on the
next run. Even isolated directories can accumulate until unrelated
builds fail, as happened here. See
`design@knowledge-architect@scratch-removed-by-a-guard`.

### Which part should every contributor learn?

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

## Separate maintenance and test builds `subject:release-maintenance-build`

Building workspace tests can replace a maintenance binary when dependency
features differ. Windows refused replacement of the running gate command
in CI. Separate release and dev outputs avoid that collision while
keeping aliases usable from subdirectories.

## Measure workspace optimization locally and in CI `subject:workspace-opt-level-measured`

Time an edit, test build and suite at levels zero and one with separate
targets. Set the profile through the environment so nested Cargo runs
inherit it. Include automatic CI where used. Here level one shortened the
local iteration but lengthened CI on every tested system, cold and warm.
When those priorities compete, have the owner weigh them unless the
project already gives a basis for choosing.
