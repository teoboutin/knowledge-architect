# Components and consumer interfaces

## Give a component an independent purpose `subject:component-cut-grounds`

A component gives maintainers a place to follow a responsibility,
its design and its outstanding issues. A crate gives Rust callers a
dependency boundary. Tying the two decisions together can hide a body
of shared knowledge until someone needs a library, or force an interface
on code whose parts are best maintained together.

### Try a shared change and a local one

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

### How a reader finds the shared responsibility

An intermediate component groups nested components and holds their
shared knowledge. It has no Rust crate of its own. Making it a crate
solely to group the children would introduce a package, interface and
dependencies without a corresponding consumer need.

A maintainer starting in a child can otherwise miss the common design.
Look up the enclosing components when investigating a local change.
Conversely, an ancestor can hold material relevant only to a sibling.
Use the maps to recognise what matters to the question. A shared
principle may also apply outside the directory that holds its reasons.

### What a crate adds

An independently consumed capability or a dependency direction Cargo
should enforce can warrant a crate even when maintainers need the same
knowledge. Test the proposed interface with an actual caller. A cycle
calls the cut into question. See
`grounding@methodology@workspace-examples`.

## Identify the consumer interface by use `subject:consumer-interface-argued-from-goals`

Record which commands, formats, documents and APIs serve the intended
consumers. Rust visibility also serves internal crate boundaries.
Promising stability for every public item would make splitting a crate
enlarge the consumer contract. The owner observed agents keeping
compatibility shims for unused items. Check what consumers actually
use, including re-export paths. Revisit the boundary at adoption or
a pin change when the intended use is unclear. See
`grounding@methodology@compatibility-exceptions`.

### Why separate four questions?

Visibility tells us who can reach an operation. Intended audience
explains whose needs shaped it. Compatibility depends on promises
that may cover more than the known callers. Migration responsibility
depends on who can change each side and when. A permitted break can
still require a diagnostic and migration instructions for people who
cannot update their files themselves.

### Which transition does the consumer face?

An adjacent commit can show an interface that no consumer ever saw.
Starting there can create needless adapters and miss the actual
upgrade. For example, a consumer moving from installed skills to a
handbook needs no migration between unpublished handbook layouts.
Use the last release for the ordinary comparison, then check for
longer support commitments and real deployments outside releases.
An internal adapter can still earn its cost if consumers must switch
at different times. Identify the dependency that will end its use.

### What documentation does a caller need?

An internal caller needs to know whether a failed operation left
partial effects just as an external caller does. A contributor trying
to write retry logic can expose the missing promise even when every
documentation lint passes. Teach that exercise in Implementation.
Adopters choose their own lint policies. A project choosing them
should consider where the definitions live, as explained in
`design@methodology@documentation-lints-asked-where-the-review-relies`.
