# From discussion to working software

A plan carries enough understanding into implementation to guide the
next contributor. Changes to component boundaries, public interfaces or
test infrastructure can determine how the work should be divided before
implementation begins.

## Planning and implementation `group:planning-and-implementation-2`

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

## Components and consumer interfaces `group:components-and-consumer-interfaces`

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
