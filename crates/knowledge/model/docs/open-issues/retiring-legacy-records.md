---
kind: task
---
# Remove legacy record support around the release of 0.13

The owner plans to remove `legacy-records` completely once 0.13 is out, and
doubts how useful the mode is even now. This repository still declares it.
Without it, `migration` lists 294 of our design subjects with no internal
heading and nothing else, counted after PR 179. Thaum has yet to upgrade.

The owner is also considering its removal before that release. They will
migrate other projects on a long-lived branch that recovers past knowledge
and brings the record into good shape, and may recommend the same in the
changelog. Such a migration needs no mode. They recommend ignoring the `commits`
check on that branch and squashing it before the merge. One question remains
there. `commits` reads the parent of the squashed commit, in the old format,
with definitions that would leave with the mode. Try it. We migrate our own
record that way first, in `plan@plans@record-migration`. Its Q1491 asks how, since
without the mode a missing heading hides broken citations and closes the design of
the whole component to `show`.

Before the mode goes, `check` has to say what to do with an old rejected.md or
tripwires.md. Today it tells the reader to move an entry to the goals or delete
it. Once the entry ids are gone the file passes, and nobody learns that its reasoning
was meant to move into the designs. Say that these registers retired and where
their content belongs.

Our mock projects no longer use the mode. The tests that need it open the
window in a copy, through `with_old_records` and `open_migration_window` in
`path@testing@tests/support/mod.rs` and a second `open_migration_window` in
`path@testing@tests/checks_over_mocks.rs`, and can go with it. Unit tests of the model
and the checker still set it one by one. About 200 more parse a manifest
without a `handbook`, which is the layout of 0.12.0. The largest groups are the
tests of references, of entities and of the resolver. Check which of them mean
that layout. Check how callers will examine historical
commits that still opt in, and what an adopter upgrading across several
releases would need.

Separate the installed Claude reader from other migration support.
A review here found that the version 0.12.0 tag stopped on the manifest
and five later historical samples stopped on layout before checking
document citations. The legacy installation tests instead start with
a current layout. Does any adopter actually keep the old installation
after converting the layout? Also test whether reading the parent of
the first migrated commit still needs the old definitions to check
its message.
