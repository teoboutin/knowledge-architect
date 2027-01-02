# Components and consumer interfaces

## Give a component an independent purpose `subject:component-cut-grounds`

A component gives maintainers a place to follow a responsibility,
its design and its outstanding issues. A crate gives Rust callers a
dependency boundary. Tying the two decisions together can hide a body
of shared knowledge until someone needs a library, or force an interface
on code whose parts are best maintained together.

### Independent change alone justifies too much

We once asked whether a piece of code had a second reason to change.
Nearly everything does. A dependency can need an upgrade on its own,
and so can any new function. The owner reported that sessions here and
in thaum kept proposing crates on that ground, then usually settled for
a module because a crate seemed out of proportion.

The question still helps when shaping a function or a module. For
a component, look for a responsibility whose decisions someone would want
to follow separately. A small routine copied between crates can change
independently and still leave a maintainer nothing to consult.

### Try a shared change and a local one

Once a discussion reveals a concern under
`design@methodology@recognising-design-areas`, compare what two changes
require readers to understand and verify. Distinct responsibilities
inside one component may deserve a split. Several specialisations may
need a common parent with no code. A parent can even outlive them. We removed
the programs that launched Claude Code and Codex and kept what we know about
both harnesses, since four other components rely on it. See
`design@knowledge-architect@component-without-a-crate`. A concern that cuts across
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
knowledge. A module boundary cannot supply the second, since a module
can use every dependency of its crate.

Test the proposed interface with an actual caller. If the two sides
turn out to need each other, reconsider the cut. Cargo refuses the cycle
except through development dependencies. There, a unit test links two copies of
the same library whose types are incompatible. See
`grounding@methodology@cargo-limits-path-dependencies-and-cycles`.

## Identify the consumer interface by use `subject:consumer-interface-argued-from-goals`

### Public in Rust can still mean internal to the project

Splitting a crate makes items public so that our own crates can call
each other. If every public item carried a promise of stability, the
split itself would enlarge what we owe consumers. The owner observed
agents keeping compatibility shims for items nobody used. One plausible
reason is that nothing told them which items a consumer was meant to
rely on.

Record which commands, formats, documents and APIs serve the intended
consumers, and check what consumers actually use, including re-export
paths. Revisit the boundary at adoption or a pin change when the
intended use is unclear.

A maintainer of the defining crate has a harder time. Nothing in that
crate says that a crate two levels up re-exports an item to consumers.
See `issue@methodology@re-exported-interface-items-are-hard-to-see-from-the-defining-crate`.

### When would a promise on every public item make sense?

Rust makes that promise and publishes the classes of breaking change it
still permits. See `grounding@methodology@rust-allows-some-breaking-changes-in-minor-releases`.
A project with many unknown users cannot establish which items they
rely on, and the wider promise spares it the attempt. A project whose
goals name its consumers and their uses can answer the question more
cheaply than it can maintain every item. Reconsider this if intended
consumers repeatedly turn out to depend on items we thought internal.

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

Inside the project, changing both sides together is usually cheapest.
An internal adapter can still earn its cost if two large parts must
switch at different times. Identify the dependency that will end its use.

### What documentation does a caller need?

An internal caller needs to know whether a failed operation left
partial effects just as an external caller does. A contributor trying
to write retry logic can expose the missing promise even when every
documentation lint passes. Implementation teaches that exercise.
Adopters choose their own lint policies. A project choosing them
should consider where the definitions live, as explained in
`design@methodology@documentation-lints-miss-re-exported-items`.
