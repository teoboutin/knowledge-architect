# Rust's compatibility policy: semver for every public item, with documented exceptions

Findings established outside this project on how Rust declares the breaking changes it allows in a
minor release, which `design@methodology@consumer-interface-argued-from-goals` names as the shape
of its nearest rival: semver for every public item, with documented exceptions. The project
implements neither RFC. Each finding was read in the primary text at the URL it names, on
2026-12-06.

## Which breaking changes may a minor release of Rust make? `subject:rust-allows-some-breaking-changes-in-minor-releases`

### RFC 1105, "API evolution"

https://rust-lang.github.io/rfcs/1105-api-evolution.html

- **Not every breaking change is major.** "So, this RFC proposes that all major changes are
  breaking, but not all breaking changes are major."
- **Adding a public item breaks code, and is minor.** "Note that adding new public items is
  currently a breaking change, due to glob imports." It is minor because the code it breaks could
  have been written otherwise: "This is considered a minor change because under the principles of
  this RFC: the glob imports could have been written as more explicit…".
- **The principle of a minor release.** "The basic design of the policy is that the same code should
  be able to run against different minor revisions", and "Minor changes should require at most minor
  amounts of work upon upgrade."

### RFC 1122, "Language semver"

https://rust-lang.github.io/rfcs/1122-language-semver.html

- **A minor release may break code to fix the compiler.** "This RFC proposes that minor releases may
  only contain breaking changes that fix compiler bugs or other type-system issues."
- **Underspecified semantics.** "This may cause some existing code – and in particular existing
  unsafe code – to break or become invalid."
- **A design defect, rarely.** "In rare cases, it may be deemed a good idea to make a breaking change
  that is not a soundness problem or compiler bug, but rather correcting a defect in design." "Such
  cases should be rare."

### The README of `find-msvc-tools`, a published crate marked internal

Read in the local cargo registry, version 0.1.17 of the crate, on 2026-12-06; it grounds the
clause of an internal crate's status line on its changes, in development guidance:

> This crate is maintained by the library team, primarily for use by the `cc`
> crate and not intended for external use (except as a transitive dependency).
> This crate may make major changes to its APIs or be deprecated without
> warning.

### What the findings show

Rust keeps every public item under semver and lists, in these RFCs, the classes of breaking change
a minor release may still make. Neither RFC admits a change made because a public item serves no
intended consumer: each exception is a class of change, a glob import broken by a new item or a
compiler or design defect fixed, never a class of items left outside the promise.
