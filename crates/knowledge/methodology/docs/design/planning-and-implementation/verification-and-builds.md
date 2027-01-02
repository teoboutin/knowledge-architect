# Verification and builds

Which mistakes deserve a check, whether a test would notice them, what a clean result leaves unread, and how builds and tests run.

## Documentation lints follow definitions `subject:documentation-lints-miss-re-exported-items`

### A clean entry crate can expose an undocumented item

A project turns on the documentation lints for the crate its users
depend on, and the check passes. That crate re-exports a type from an
internal one. The type has no documentation and nothing reports it.
Rust and Clippy look for missing documentation where an item is defined.
On cargo 1.99.1, a crate with `missing_docs` enabled reported its own
undocumented struct and stayed silent about the one it re-exported.
Clippy's checks for missing `# Errors` and `# Panics` sections behaved
the same way.

A project that relies on these lints for its consumer interface has to
enable them in the crates that define the items. Following the re-exports
finds those crates. Cargo applies the setting to a whole crate, so it
also covers public items no consumer uses. The project can accept that
or limit the scope with exceptions in the source.

### What does a clean result leave unread?

A lint can see that a section is absent. It cannot judge whether the
section tells a caller what survives a failure. Writing a caller from
the documentation alone exposes that. See
`design@methodology@consumer-interface-argued-from-goals`.

The handbook leaves the choice of lints to each project and none of our
review roles assumes they are enabled. We chose them for this
whole workspace, for reasons in
`design@knowledge-architect@every-crate-takes-the-workspace-lints`.

## Who looks for security problems? `subject:no-general-security-reviewer`

### Why have no general security reviewer?

A correctness reviewer already looks for accepted input that leads to
lost data, a panic or a wrong answer. Asking a second reader to look
for security problems in general would send them after many of the same
cases without saying who might cause them or what they could gain. The
owner also warned that treating every public surface as critical had
encouraged defences nobody needed.

A named threat changes the assignment. If the program acts on input
from someone who should not have its authority, describe that person,
what they can supply and what they must be unable to do. A reader with
the relevant expertise can then examine something definite. Commission
that reading for the change that needs it.

### Where does unsafe code fit?

This workspace forbids it, so the compiler settles the question. A
project that allows it can have a lint require an explanation at each
block. The lint establishes that somebody wrote one. Whether the
explanation covers every call a safe caller can make still needs a
reader. The correctness role asks for that examination.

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

Three guarantees are easy to confuse here. The loader can decode the file, its fields fit together,
or legal play can reach the position. The checks served the second and the promise was read as the third. The case gives no general reason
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

The owner reported a tendency to overengineer code with side effects
when reviews probed adverse conditions and mutation was compulsory.
Recognising a condition and refusing can serve better than working
through it, and some failures are acceptable. Their example was Git,
which can itself lose data under adverse conditions. They saw no reason
for a tool driving Git to be more conservative than Git. We read this
as an argument about conditions outside supported use. Work entrusted
to our tools in ordinary use still falls under
`principle@protect-project-work`.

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
This applies the independent perspectives of `design@methodology@each-review-question-gets-its-own-reader`.

## Which mistakes deserve verification? `subject:choosing-verification`

### The choice of question shapes the evidence

A contributor asked to demonstrate each claim can choose claims that
are easy to demonstrate. A test for a declaration and a mutation that
deletes it make a convincing pair even if the consumer never receives
the declared content. In c590b21c7 the only Rust change added a row to
a table inside the tests. The session still ran a mutation on the new
row, and an existing test for completeness caught it.

The owner recalls that requiring a mutation first helped. It made
people think twice about a doubtful test. A tool then made mutations
cheap while the method still asked for every claim to be verified. The
owner saw agents move on to odd targets, including Cargo.toml, without
asking what the answer was worth. Some of those had a purpose, such as
checking that test fixtures could not ship in a package. We have no
measure of how often the others happened. When a tool lowers the cost
of answering a question, look again at who decides that the question
matters. See `design@knowledge@automation-and-judgement`.

### What will the evidence be used for?

Contributors therefore start with a consequential mistake. Separate
the evidence that settles a particular edit from the protection a
future maintainer needs. Inspecting the assembled page can settle
today's addition. Exercising the assembly mechanism with a recognisable
addition can protect later changes without fixing the wording in place.

Once a test is worth maintaining, examine how it could pass despite
the mistake. See `design@methodology@testing-sensitivity`.

## Could a test pass with the mistake present? `subject:testing-sensitivity`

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

### Who else needs to observe the result?

If a test through the public interface cannot distinguish success
from a consequential failure, ask how a caller could tell them apart.
When a caller also needs that information, the awkward test may be
evidence of a missing result or diagnostic. An internal invariant
that callers never need to observe can instead justify a closer test.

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
the assertion and its inputs already settle it. Seeing a new test fail once is another matter, per `design@methodology@reasoning-behind-tests`. It is cheap, and the author is the
one person whose reading of that test cannot be trusted.

### Sensitivity depends on the experiment

A test can miss a defect because its driver never exercises it, the
observation hides it or the oracle accepts it. A shared error can
also make two computations agree. The distinction tells a developer
where to intervene. More inputs alone cannot fix a round trip whose
two sides share a wrong convention.

A change that merely breaks the build supplies no evidence that a
test can detect a plausible wrong result. The build probe must cover
the targets the test run will compile. The test must also run the code
that changed. A helper here once worked out the path of the binary for
itself. With `CARGO_BUILD_TARGET` set, it ran an older binary, and a
broken version survived 198 tests. The repair at 64d050636 uses the
path Cargo reports.

Teach targeted mutation when sensitivity is uncertain. The correctness reviewer asks each time whether a test would notice, and breaks the behaviour only if reading does not settle it. A surviving
mutation may expose an issue with the experiment itself. Sessions
missed an empty test selection despite a warning. The tool now refuses
it for `cargo test` and nextest and shows its evidence beside each
verdict, see `design@mutate@a-verdict-shows-its-evidence`. For other test commands
readers still need a way to confirm the selection. Have them investigate which boundary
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

### An author's faults resemble the cases they already considered

In the parser example the session had run mutations of its own and
missed the hidden check. The same thing happened when we changed how
squashing commits handles text encodings, in fecf832ea. The author had
worked through a list of deliberate faults. An independent reader then
found two mistakes the tests still allowed. In both, the fixture gave
two different commits the same role. Text attributed to the commit a
fixup names looked right because that commit was also the final target.

More faults tried against the same fixture could have missed both for
the same reason. Vary an identity that happens to coincide and the two
explanations separate. A reviewer who starts from the behaviour, before
reading which faults the author tried, has a better chance of noticing
the coincidence.

For what a maintainer changing that fixture needs to know, see
`design@methodology@reasoning-behind-tests`.

## What should outlive a verification experiment? `subject:reasoning-behind-tests`

A maintainer simplifying a test needs to know which distinctions the
fixture preserves. When squashing commits, the commit named by a fixup
and the final target can differ. Making them coincide lets a test pass
even if the implementation takes text from the wrong commit. Explain
why they must differ where the next editor might collapse them. See
`design@methodology@testing-sensitivity` for how the fault escaped.

### How an accurate recipe becomes misleading

Many tests here once carried the exact source edit used to probe them.
In fecf832ea, moving an encoding check meant that two recipes in
a neighbouring test file had to be rewritten to name the new location
and expression, while the assertions stayed as they were. Some quoted
expressions also matched their own comment, so the mutation tool found
two places to edit and refused. No command reports a quotation that has
left the source. On 10 November 2026 a reviewer wrote a script of twenty
lines that did, and found two. One recipe claimed a result the code no
longer gave. We build no command for it, since we no longer ask for recipes.

### Why ask an author to see each new test fail?

Reading a test seems to settle it, and its author reads what they meant to write. In three sessions of December 2026, in projects that use our tools, a new test passed without the code it was there for. Two came out because someone ran the test
without the repair. The third compared a saved state with an identical one. Advice for an author in doubt reaches nobody who has none, so Implement asks for one look at every new test. It asks for no record, since the records are what piled up as
recipes, and for no mutation of each claim, which agents had taken too far.

An author who goes on to plant mistakes chooses the ones they had in mind when they wrote the test, per `habit@agents@trusts-a-test-by-one-fault`. In one session the tests looked sound and missed 20 of 22 planted mistakes. So the text asks for two or
three that the author did not have in mind. That helps less than a reader who starts from the behaviour.

### Who needs to repeat the experiment?

For these history changes, the owner leaned towards finding the amount
of mutation testing appropriate. They opposed keeping the detailed
recipes in those test comments. A record of a particular run can help a
reviewer judge what was actually tested. When someone needs to repeat
it, keep enough detail to reproduce it. Neither use warrants requiring
a separate experiment for every claim about a change.

The recipes met a requirement we have withdrawn, and new tests beside
them still took the same form. See
`design@knowledge@experience-into-guidance` for examples that outlive
an instruction. On 25 December 2026 we removed them from all our code.
Keep the reason for a fixture beside the test, and leave out the record
of the run.

## How can a test undermine another run? `subject:test-resources`

### The assertion can be sound while the evidence is wrong

Two tests using the same output path can observe each other's results.
Here two runs sharing a target directory once failed each other's tests
because both copied files to fixed paths. One failed copy then broke a
shared lock for every later test. The repair is in 64d050636. A
previous run can also leave a file that lets a broken writer pass on
the next run. Even isolated directories can accumulate until unrelated
builds fail, as happened here. See
`design@knowledge-architect@scratch-removed-by-a-guard`. A mutation run
at such a moment reported the fault as caught when the disk was simply
full. See `design@mutate@a-verdict-shows-its-evidence`.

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

## Separate maintenance and test builds `subject:maintenance-program-runs-in-the-release-profile`

### The gates can try to replace themselves

A project runs its gates through a maintenance program. One of those
gates builds the tests of the whole workspace, which can include the
maintenance program itself. If that build enables different features in
a dependency, Cargo writes a different binary to the same path. Linux
lets the replacement happen unnoticed. Windows refuses to replace a
running program, and our gates failed there in CI.

The generated aliases run the maintenance program in the release profile.
The documentation, Clippy and test gates write to the development
profile's directory, so they leave the running program alone. A project
whose two builds agree never sees the failure. We still give every new
project the arrangement, since a later dependency could make the builds
differ and the resulting error says nothing about features.

### What the arrangement costs

An edit to the maintenance program or to a library it links needs a
release build. The project's own release settings apply, however slow.
The program also runs without debug assertions.

A separate target directory looks like a simpler answer. Cargo resolves
a relative `--target-dir` from the directory where the command starts, so
running the alias from a subdirectory would build a second copy there.

The separation holds while no gate builds the maintenance program in
release with different inputs. Look here first if a gate that does so
starts failing on Windows. The check and commits gates can invoke the
release build again. Cargo compares the inputs each time. A profile
override passed through `--config` only to the outer Cargo can force
a rebuild. So can an exported `RUSTC_BOOTSTRAP` that the gates remove
from child processes.

## Measure workspace optimization locally and in CI `subject:workspace-opt-level-measured`

### The faster choice depends on where the tests spend their time

Optimising a project's own crates makes every build after an edit
slower and can make the tests faster. A suite that spends its time
computing in the project's code can repay the slower build. The owner
reported a project where it did. A suite that mostly starts other
programs gains little. The answer can also change as a project grows,
so another project's result is a poor guide.

Dependencies are a simpler case. An edit in the workspace leaves them
built, so optimising them costs a longer first build and then helps
every run. New Rust projects start with optimised dependencies and
leave their own crates at Cargo's default.

### Two measurements can disagree

Time an edit inside a function body, the test build and one run of the
suite at levels zero and one, each with its own target directory. Set
the profile through the environment, since a Cargo started by a test
inherits the variable and would miss a `--config` option given to the
outer command. Include CI where a project uses it. CI may rebuild the
project's crates on every run and pay for the optimisation each time.

Here level one shortened the local iteration and lengthened the
Linux job of CI. We kept level zero.
`design@knowledge-architect@dev-builds-optimise-only-dependencies` holds that
comparison and says when to repeat it. Where the two disagree, somebody
has to choose between waiting at the desk and waiting for CI. Bring that
choice to the owner unless the project has already settled it.

### A suggestion, once in a while

Version 0.12 asked every Rust project to measure at each move of its pin. The owner had wanted that "it needs to be watched once in a
while", and called the tie to our releases "not optimal". The step disappeared with the old setup text on 17 December 2026,
without anyone deciding it. The page references/setup/tools.md now suggests the comparison in one paragraph. An obligation tied to our releases is what the owner had
found wanting. Nobody weighed another kind. Advice on slow programs in general is still missing, see
`issue@methodology@improving-performance-has-no-activity`.
