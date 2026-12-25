# Implementation when the evidence changes

Q1163–1166 settled how to recognise new choices during repairs.
Q1179–1182 cover test selection and sensitivity. Q1183–1186 cover adverse
conditions. Q1187–1190 cover interfaces and caller documentation.
Q1191–1195 cover structural preparation. Q1196–1200 cover functions. Keep review responsibilities in view when judging what
should be taught to the implementer.

## 1. When a repair becomes new work

What changed after someone examined the work? A rebase conflict,
a failed check or an owner's new request can have the same effect as a
review finding. In the changelog-command case in the issue below, the
first repair answered eleven findings. Reassessment found five new
failures on accepted inputs and eight surviving mutations. In another
project an owner request changed a hot path after review. We know of
no defect there. We do know the earlier reading could not cover it.

The current method connects a mistaken snippet to design and asks
authors to verify repairs. The risk is when someone believes they are
doing neither design nor a new piece of implementation. They are
“just addressing a comment”. The earlier authoring discussion under
*Does a lead at startup reach a repair hours later?* describes this
delivery problem. A project can add a Rust standard, yet someone
working on prose can start changing the generator without opening it.

At v0.12.0 compare the development and review skills with
crates/agent-skills/docs/open-issues/a-review-repair-that-changes-code-is-read-by-no-code-axis-again.md.
Repair of a decision entry could trigger another review while a change
to executable behaviour escaped it. The issue reports actual new
failures when code was re-examined. See also 1c59b37d8^ under
docs/retrospective-reports, the November 27 changelog checks report.
In that account a second examination after substantial rewrites found
loss of entries. The selection of those cases gives no defect rate.

Executable guidance tried a fresh pass, then differentiated substantial
repairs from direct checks. Compare b6ce331ed^ and 5f883f650^ under
crates/methodology/src/guidance/review.txt. Today's review and Contribute
retain reassessment. Make the risk recognisable where the repair starts.
A project-local check in our hosted integration procedure cannot teach
an adopting project how to notice the change of activity.

### Q1163–1166 · A repair can introduce an engineering decision

Separate the observation, explanation and proposed repair. Keep the
installer example and distinguish outcomes according to what the
investigation reveals. Point to applicable methods and standards
when the activity changes, including while acting on a finding.
See `design@methodology@repair-decisions`.

The [independent review](material/implementation/repairs.md) examined
all eight method descriptions and the published repair guidance.
We added a control with identical files, included intentionally
different behaviour and clarified how to recognise an unsettled
policy even when working alone. The examples are reasoning exercises.

### Method selection after Q1166

The catalogue now names external investigation, repairs and plan
retirement. The review raised whether every documentation edit needs Implementation,
which assignments need Author, whether intermediate readings need
Contribute and where to cue transcript review after design.

### Q1167–1171 · Which activity does the edit involve?

Implementation covers engineering changes. A documentation edit alone
uses Recording even inside code. Keep in-code guidance available to
implementers. Separate integration from intermediate review and standing
instructions from one-off assignments. Mention issues in Recording and
transcript review at the conclusion of Design. Revisit reference
descriptions by testing what someone could recognise before learning
the technique. See `design@methodology@method-occasions`.

The [review of the revised catalogue](material/implementation/occasions.md)
tried documentation, worker assignments and integration. We distinguished
changing a runnable assertion from checking displayed help, pointed
from Contribute to repair guidance and clarified the route for handing
over implementation. Six reference descriptions now name occasions
for consultation. No released edition of this catalogue needs migration.
When attaching project additions, check which readers will actually
open the method. Here Recording supplies a check of published text
even for someone who never opens the Rust addition.

### Earlier draft of the transition into a repair

> A finding tells you where to look. Recover the intended behaviour and
> try the example before adopting the suggested fix. What else can the
> repair change? If it takes you into code, a task-specific method or a
> component you have not been working in, get its applicable guidance
> before editing. Check both the original failure and what now passes
> through the changed path. If the repair only corrects a label, verify
> it directly. If it adds a new path or policy, obtain independent
> scrutiny of what the earlier reading could no longer cover.

In review beside the response to findings ask what new choice a fix
introduces. In implementation beside the advice on adapting a design,
show how to investigate that choice and point to planning when resuming
work. Reuse governing methods already in context.

### An example that grows under examination

A reviewer reports that an installer rewrites a file even though a
checker accepts it. The report proposes applying the checker's
normalisation everywhere. First compare what bytes each party promises
to preserve. Reproduce the discrepancy with equivalent line endings.
Now try a substantive local edit alongside the line ending difference.
Could normalisation hide material the user expected to keep?

| What we learn | What follows |
| --- | --- |
| The command prints the wrong path but chooses the right file. | Correct the message, inspect both paths and check the report against the result. |
| A reader and writer differ on the same established equivalence. | Fix the shared decision or its use. Exercise the other caller and ask whether previous independent coverage still reaches it. |
| Two reasonable interpretations differ about preserving edits. | Return to design. Ask what is generated, what is entrusted to us and which outcomes the owner accepts. |
| Another unrelated feature forces another exception to the same guard. | Ask whether enforcing the promise costs more than the capability is worth. Could we remove it? Reopen a doubtful commitment with the owner. |
| There is a second defect in an unrelated installer. | Preserve a reproducible issue or lead while the evidence is available. Expand the current work only if its soundness depends on it or the scope changes. |

The line-ending distinction has a precedent in dc08f98f9. The branching
example is illustrative. A changed diagnostic and an altered overwrite
policy do not deserve the same review cost. An unsupported input can
still expose data loss in a supported path. Trace the consequence before
invoking an operating assumption.

## 2. What would distinguish a real mistake?

### Q1179–1182 · Which mistakes would we notice?

See `design@methodology@choosing-verification` for the old requirement
and `design@methodology@testing-sensitivity` for interpreting experiments.
Implementation teaches driver, observation, oracle and independence
through byte order. The reference uses several inputs with one client
comparison. The owner emphasised that each scenario need not expose
a unique fault. The author of the mutations can simply have missed an
important difference. Keep the Cargo exercise with the mutation technique.
See Q1183–1186 below for deciding which guarantees deserve support.

### Why deleting mandatory mutation was only part of the change

Compare v0.12.0 crates/agent-skills/content/skills/development/SKILL.md
lines 175–256, the adversarial reviewer, and development.txt at
0f0fe26db. The old reasoning made a test demonstrate its sensitivity.
That was an answer to tests which ran but could accept the defect.
The owner's hypothesis at Q436–446 is that cheap mutations and accounting
for every claim encouraged inventing claims easy to demonstrate. A test
can pin a line of configuration without protecting any intended use.

By 5f883f650^ the guidance already let a reader inspect a simple edit
and reserve mutation for genuine doubt. It still taught caller duties,
the mechanism excluding a state and how to support performance claims.
The later handbook cut more than the compulsion. Compare today's
*Choose verification for a purpose*, the oracles reference and what is
available only as local instructions. Bring specific reasoning back
without demanding an inventory of claims for each commit.

### Walk one edit through distinct questions

| Question raised by a new handbook procedure | Evidence that speaks to it | A false shortcut |
| --- | --- | --- |
| Was the intended row added? | Inspect the declaration and destination. | A test duplicating the spelling. |
| Does the intended reader see the procedure? | Generate a project with and without its override. Read the actual page. | The source file exists. |
| Does replacement still include the shared procedure? | Use distinct markers and check both inclusion and absence. | Assert only that local text occurs. |
| Does this make agents integrate correctly? | Examine how readers act in real contributions and why. | Infer judgement quality from green assembly tests. |

This branch's recent integration work supplies an example. The shared
and local texts can both say something sensible but direct different
operations. Test which text reaches the reader. Two passages supposed to
appear together can still give conflicting instructions. Ask a reader
to try the assembled procedure with two concurrent sessions in mind.
For the adopter handbook use the import example. A test can distinguish
two error codes. A scientist may need to judge whether the report
misrepresents what was measured.

### A short technical exercise for the oracle reference

At the study revision I ran both commands from the workspace. Both exited
successfully. The first ran zero tests. The second ran one.

    cargo test -p knowledge-architect-methodology --lib only_explicit_procedures_cross_fragment_scopes -- --exact
    cargo test -p knowledge-architect-methodology --lib handbook::tests::only_explicit_procedures_cross_fragment_scopes -- --exact

This probes Cargo selection. No mutant was applied. A misspelt or
short name with `--exact` can make a mutant appear to survive regardless of
the test. The tool refuses that since December 2026.
The current reference already asks for confirmation. Show how to do it.
Narrow the run to the target containing the test. Look for its full
name beside `ok` on an unmodified run. A workspace prints counts per
binary. Inspect
the modified run for the same selection and trace the first relevant
failure. A build failure or unrelated setup error establishes little
about the oracle. A successful command establishes even less if it
reached no test. A tool improvement may serve this better than a louder
warning. General commands can lack test counts, so avoid promising a
universal detector. The issue reports two misses despite a warning.
Consider refusing a known empty baseline or at least displaying the
command's final lines with the verdict.

For a real survivor, first see whether the wider suite detects it. If
not, ask whether the driver reaches the fault, whether the fault changes
anything observable, whether the oracle sees the difference and whether
that difference matters. Try a nearby mistake outside the author's
original example. The historical account in 7ec5d40b9 describes
independent reviewers finding survivors after author checks. That report covers two units of work elsewhere. A second reader
may imagine a fault outside the author's assumptions.

### Trial of the published mutation example · Q1181

In a disposable Git repository create a Rust library called simulation.
Declare a view module. Give it a hide function that passes a mutable
boolean to revoke, which sets it to false. In the module's tests start
with true, call hide and assert that the value is false. Name the test
loses_visibility. Commit the source before the experiment.

We tried the oracle reference command using the branch's release binary
directly. Both versions built, with unused code warnings after mutation.
The full name selected one passing test on the original. The same test
failed on the visibility assertion after removing the call, giving
a caught verdict. Changing only the exact filter to the short name
selected zero tests twice and yielded SURVIVED. In each trial the
source matched the committed file afterwards.

This confirms the selection hazard with an actual mutation. The tiny
example says nothing about the reliability of a real projection oracle.

### Independent reading of the verification guidance

The [Instructions reviewer](material/review/testing-sensitivity.md)
tried “Choose verification by the mistakes a future change could
introduce” in an adopter project and a test crate. Widening only
the test command let a build error masquerade as detection. We now
explain how to match the probe to the command. The reviewer also
identified a lost question about escaped defects and the missing
historical basis for examining guards. We restored both, clarified
the scope of the Rust example and updated the open mutation issue.
The tool still judges command status alone.

### Try an allegedly unreachable state

First ask which uses need the guarantee and whether the boundary
should admit this input at all. The independent reading of this draft
found a concrete example at a973e5cb5^ under docs/retrospective-reports,
2026-11-12-knowledge-architect-value-checks-while-parsing.md. After the
command parser began rejecting a bad name, no test supplying it through
that parser reached the tool's own check. Deleting the latter survived
the suite. Two adversarial readers spotted the gap. A name from PATH
and an in-process call offered ways around the parser.

| Why would it never occur? | What could defeat that belief? | What to try |
| --- | --- | --- |
| Construction rules it out. | An unchecked constructor or deserialisation bypasses the rule. | Trace all creation boundaries. Test any conversion which can reject input. |
| An earlier guard rejects it. | A second entry point bypasses that guard. | Test the refusal at the boundary that owns it and look for another route. |
| Today's callers happen to avoid it. | A caller uses another legal combination tomorrow. | Decide the actual contract and exercise it at the relevant interface. |
| The project explicitly accepts the limitation. | An intended use depends on the disputed behaviour. | Bring that case back to design. Explain residual failure to affected callers. |

If two guards overlap, deleting the inner one may survive every public
test. That can mean redundancy, an untested alternative caller or a
deliberate second boundary. Adding a private test automatically would
prejudge which explanation holds. Prefer observing the interface a real
consumer has. If no caller needs the observation, consider a focused
internal test before expanding the public surface.

### Q1183–1186 · When a guarantee deserves reconsideration

Implementation uses a configuration import to separate occurrence,
obligations and value, then compares five possible responses. The
game example shows how individually sound fixes can leave the central
question unanswered. Correctness examines the promise still in force.
Architecture traces the cost of maintaining it as the system evolves.
See `design@methodology@adverse-conditions`.

The [Instructions reviewer](material/review/adverse-conditions.md)
examined “Question costly guarantees while protecting existing
commitments”. The original process stopped without a report. The
resumed reviewer repeated the interrupted experiment on a fresh
clone. The report describes a guard that passed two suites yet
prevented opening an older presentation. The worker's experimental
patch and probe remain local to the operation, outside this archive.

We restored detectability as a condition for refusal. Check the
response against other promises, including older saves after rule
changes. We also kept the owner's qualifications in the rationale
and made the Architecture reviewer's route back to the owner explicit.

### Sometimes the property is wrong

In the owner's game-state example, parseability, consistency of related
fields and reachability through a legal history are different guarantees.
A growing list of rejection checks can leave the strongest promise
unmet. Compare accepting a limited supported input, recovering, refusing
a detectable condition, explicitly accepting a limitation and removing
the import capability. If users can supply a legal play sequence,
constructing a state that way can eliminate the inverse problem. Ask
whether they actually need mid-game import. The owner's experience is
a warning about an unchecked goal. It establishes no general theorem
about reachability or the correct interface for other games.

Q442–450 also distinguish an oracle's strength from the cases it reaches.
A reusable check on every generated state can find broken internal
relationships without establishing that each transition obeys the rules.
Try one known violation and a legitimate near neighbour against an
important oracle. For a speed claim use comparable workloads and measure
the affected path. A changed algorithm alone cannot establish elapsed
time. The older requirement attached this to declared critical paths.
The available record gives little reason to require a project-wide list.

## 3. What should the next editor or consumer inherit?

### Q1191–1195 · Choosing and verifying a module boundary

See `design@methodology@module-split-guidelines`. Decide on preparation
during design, arrange independent examination in the plan and compare
behaviour, reach and interface when carrying it out. Prefer preserving
reach, allowing deliberate changes. A file that readers cannot examine
as a whole deserves investigation. A line count cannot decide a split.

We tried the architecture reference layouts with a minimal Rust 2024
program. A report calling the importer's read function got the same
value in all three. Calling the decoder directly failed with E0603
in the original and child layouts and succeeded with the crate-visible
sibling. This tests access alone. The units example illustrates why it
could matter. The earlier Git move is evidence of widening, with no
claim that anyone misused the additional access.

The [Instructions reviewer](material/review/module-boundaries.md)
examined “Weigh module splits and verify behaviour, reach and interfaces
through moves”. The earlier assessment of the Git example explained
why the wider access was harmless. We restored that reasoning, clarified
the split and preparation advice and moved general guidance outside
the section about moves. The reader also showed how probing a stale
path or missing a re-export can make a compile failure misleading.

### Q1196–1200 · Functions and shared knowledge

Implementation and Architecture review now try independent changes
and compare extraction with inlining. The report example in the
architecture reference illustrates choosing a level of detail.
See `design@methodology@function-boundaries` for the distinction
between a shared rule and coincidentally similar operations.

At v0.12.0 compare the installed code shape reviewer and the development
design subject on one reason to change. Its useful question was whether
two plausible changes were entangled. Touching the same function can
be ordinary coordination. A formatter choosing whether a reading counts
as missing instead of receiving that answer can couple presentation
with the interpretation of measurements.

The archived implementation practice discussion at 3cf8078f3^,
Q451–455, also describes extracting a meaningful operation even for
one caller. Try the reverse experiment too. Inline a helper in thought.
What would a reader have to understand or verify again? Contrast a
helper that names a domain rule with one that merely restates a lookup.
Consider teaching these comparisons to reviewers without requiring
a justification for every helper.

### Local Rust guidance following Q1200

Readers now use Implementation directly. The repository guide keeps
the prohibition on recursive gates, verification of CI and delivered
guidance, and the current constraint on checker changes until we revisit
the commits gate. Tool defects already stay here under the project guide.

- The scratch directory principle explains ownership and recovery after
  interrupted tests. The design distinguishes attempted cleanup from
  observed results.
- The mutation manual and Implementation teach how a checkout or rebuild
  can invalidate an experiment. The xtask README identifies the local inputs.
- Keep the pointer to the checker literal exception while the checker
  question about source citations remains open.
- The project handbook lists a dedicated reference for adding published crates.

On Linux outside GitHub Actions, piping xtask gates to cat produced
stage statuses 2 and 0. Bash reported 0 by default and 2 with pipefail.
The gate refused both runs. Setup now teaches how to detect hidden failures.
The local guide still explains how to collect a report.

### Is a Cargo configuration mutation worth running?

The release alias test inspects the text directly. Removing the flag
showed the assertion noticed that edit. Reading the assertion or trying
a sample can settle that question without changing the project's build.
In contrast, an earlier checkout identity experiment supplied a conflicting
environment value and removed the force setting. The suite then failed.
That comparison tested whether the protection mattered in use.

Look up the commits beginning “The alias `x` runs the maintenance crate”
and “Six reviewers read the checkout tie” for the original trials.
The inherited alias trial behind the worktree warning established a risk
when relying on Cargo's effective configuration. It supplies no reason
by itself to require a configuration mutation. For possible delivery at
the command see `issue@mutate@a-mutation-of-a-manifest-leaves-the-lock-file-rewritten`.

### Independent reading of the function and local guidance changes

The [instructions reviewer](material/review/functions-and-local-guidance.md)
tried an interrupted mutation that broke the gates crate. A saved xtask
executable succeeded where the Cargo alias could no longer build. The
xtask instructions now cover transitive dependencies and direct includes.
A separate Cargo trial confirmed that only the nested project inherited
an environment setting from an outer configuration.

Setup now gives a Bash example and distinguishes worker shells from
the main session. The reviewer observed a successful pipeline after
a failed first command in a managed worker. During cleanup the reviewer
also targeted every process matching a particular sleep command. We
do not know whether this interrupted another session. The shared review
instructions now explain how to restrict cleanup to one's own child.

We clarified the scope of checker sources and the release procedure's
pointers. Sharing advice now asks about dependency costs. Two callers
can need consistent behaviour while requiring independent builds.

### Before coding

Two operations now change independently but both rewrite the same
state. Decide in design whether to isolate the state transition, join
scattered logic or give one boundary ownership of the effect. Compare
a change local to one operation with a change to the shared invariant.
If a split makes the invariant harder to follow, keeping the code
together can win. The record in planning-and-implementation.md under
the methodology component gives signals the adopter cannot see there.

The owner at Q453–460 identified a timing problem. If the first question
about splitting arrives during implementation, even valuable preparation
will repeatedly be deferred. Put a justified refactor in the plan with
what must remain equivalent and how someone can check. Make the result
independently readable. A behaviour-preserving extraction can do more
than moving lines. Schedule an improvement already judged
worthwhile. Revisit its merit if the grounds change. For a possibility
still in doubt, keep the conditions that would make it worthwhile. No automatic split by size.

### Q1187–1190 · What does the consumer rely on?

Implementation introduces the four questions in
`design@methodology@consumer-interface-argued-from-goals`. The
architecture reference carries the Rust re-export example. Use the
last release as the starting point for upgrades and changelogs, account
for other users, and prefer changing internal callers together.
Try writing a caller from the documented contract. We kept workspace
lint selection local and corrected its rationale.

The [Instructions reviewer](material/review/consumer-interfaces.md)
tried “Identify the consumer upgrade path and document what callers
can rely on” against our model crate. When reviewing the changelogs,
check migration claims involving DesignRegister, DesignHeading and
DesignSubject against v0.12.0. Distinguish changes affecting previously
released interfaces from changes only to these newer types.

We corrected the remaining lint rationale for the binary maintenance
tool and the gates example. Recording reaches a changelog-only editor.
Implementation now explains when a permitted break can call for
diagnostics and migration instructions.

### At an interface change

Separate visibility, intended users, compatibility promises and who
adapts callers. Compare 4bdc45021 with Q466–470 and the later migration
discussion. The earlier prohibition on internal shims gave way at Q469
to a preference for coordinated change. An adapter may let two large
subsystems migrate independently. Remove it once both have switched.
If a local helper has three callers all changing together,
what would a compatibility wrapper protect? If there is no such use,
change the callers together. If a released consumer reads stored files,
check the actual commitment. A transition can require preservation,
a diagnostic or explicit migration advice. Identify when a temporary
adapter can leave. Speculative converters can add maintenance and
runtime costs and make lossy changes look safe. The project's current 0.x tradeoffs do not define
every adopter's policy.

Try using a function from its public description. Can a caller predict
state changes, limits, failure, panics and what remains usable after
failure? Keep a local explanation where an editor might remove a
necessary guard. Keep costly reasons in the design subject. A temporary
refusal for unfinished work can later look like permanent policy. Give
the reason near the code where needed. See
[Planning](planning.md) Q1151–1154 for the agreed treatment of
temporary restrictions, including those with no issue. Distinguish the caller's current
contract from the hoped-for extension.

### Study findings before Q1190

At the study revision docs/design/build-and-tests.md under documentation
lints says setup requires these lints on certain consumer crates. The
shipped setup reference does not make that demand. We can retain a
local lint policy and teach useful caller documentation irrespective of
whether we recommend the lint to adopters. Q1190 corrected that claim. Avoid reinstating an instruction solely
to make an old rationale true.

Q461–465 separated preserving progress, presenting changes for review and
leaving history for a later investigator. A checkpoint useful for backup
may be a poor unit for a reader. Strongly prefer usable intermediate commits, especially
buildable states. Decide separately when the whole suite should pass. Leave the exact folding and history procedure to the
later Contribute discussion. Preserve the claims that explain a change,
including what remained uncertain, without copying a proof log into
every message.

### Suggested discussion order

- I2. Try the selection example and the hidden guard. How much reasoning
  should be in the method before consulting the oracle reference?
- I3. Try a change used by another crate but never released. Which
  structural and interface choices belong before coding, which at the
  point of use and which in a local standard?

Read against the archived implementation-practice chapter at 3cf8078f3^,
Q26–32 and Q432–470, the repair case in authoring.md, and the proposed
disposition of existing principles in [the relocation trial](recording-foundations.md). The worked examples
are teaching proposals. Only the Cargo comparison above is a new test.

## Reports from this work

The [historical investigation](material/implementation/history.md) compared preparation, testing and response to change
across earlier methods and the study revision identified in the plan
README. A fresh reader then [challenged the working proposal](material/implementation/critique.md).
The critique addresses an earlier draft. Use the discussion above to
see which objections changed the proposal.

## Lead for compatibility and release work

Compare with the last released version before deciding what a consumer
must migrate or writing a changelog entry. A difference from the previous
commit can affect our working tree while never reaching a consumer.
Identify any actual deployment or commitment outside releases separately.

For example, the split of handbook context between project.md and
introduction.md happened before this handbook shipped. The released
upgrade starts from installed skills. Describing a migration from an
intermediate generated handbook would invent work for consumers.

When returning to local release methods, recover the previous tag to
candidate comparison in .claude/skills/klarch-release/SKILL.md at
v0.12.0 and the changelog reviewer it names. Revisit the accumulated
Next release entries against the shipped baseline then.

For this release, describe the redesign as a whole in one major
workflow entry. A project deciding how to upgrade needs a different
division of the material. Keep migration instructions separate by
subject so someone converting plans can follow that procedure without
also sorting through changes to the handbook or custom registers.

## Sanitising code comments

The comments of all our code were revised on 25 December 2026. What
follows is the discussion that led there.

Reopen this with the owner after integrating the migration. Compare
`design@methodology@reasoning-behind-tests`, the delivered Implementation
advice and the [smoke experiments](smoke-test.md#what-did-the-tests-distinguish).
The existing suggestion to revise recipes as tests are touched is one
approach. The owner considers cleanup important. Discuss its extent and
timing, including when evidence of verification belongs beside code.

A reason for choosing an unusual fixture can keep the next editor from
destroying the distinction a test observes. A record of which source
edit made that test fail last Tuesday answers a different question.
It may be useful in a review or a historical investigation. Kept beside
code it can become stale, or teach a later agent that every nearby
test needs the same experiment and commentary.

Compare a few real comments. Which reasoning belongs beside the code?
When is a reproducible procedure valuable enough to maintain, and who
would use it? What evidence can stay with work reports or in history?
Would editing as we go leave a misleading pattern in too many examples?
Decide the reach of cleanup separately from guidance for new comments.

Preserving evidence of a useful check supplies no reason to manufacture
claims or run a check for each claim. Choose verification for the
consequences of a plausible mistake and what the result would establish.
