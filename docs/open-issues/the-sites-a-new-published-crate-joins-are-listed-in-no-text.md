---
kind: design
---
# The sites a new published crate joins by hand are listed in no text, and each plan lists them again

## Summary

A crate added under crates/ joins lists of the workspace's crates written by hand in code, tests,
workflows and documents. No text lists those sites, so each plan that adds a crate lists them again
from its writer's memory, and its design audit finds the sites the list missed. Two entries hold
some sites; the rest, and the absence of one list, are this entry's.

## Details

### What

The sites the two most recent design audits found missing from their spec's list, as their commit
messages name them:

- the design audit of slice 2 of the milestone on per-crate changelogs, the slice that created
  `cargo-reader`, commit "[plans] Slice 2's design audit: the Component is named `cargo-reader`,
  the crate joins every hand-written list, and the scope of its one reader is stated", item 2: the
  `dirs`, `libraries` and `packages` lists of `path@cli@src/main.rs`, the `cargo clean` line
  `path@testing@tests/binary.rs` asserts, the table of the root README's "Repository layout", and
  in `path@knowledge-architect@.github/workflows/release.yml` the verify job's loop and the publish
  step's comment;
- the design audit of slice 1 of the history milestone, commit "[plans] The design audit of slice 1
  of the history milestone: `spelled` left unpublished, every history command refusing
  `GIT_INDEX_FILE`, `commit_of` for the caller's revisions, the merge refusal read from raw
  parents, the added blobs read per commit, and the lists a new crate joins completed", item 14:
  the header comment of the workspace's `Cargo.toml`, the `include` key
  `path@testing@tests/package_include.rs` requires, `repository.workspace = true`, and the comment
  above the publish loop of the release workflow.

Instances: the four sessions `issue@knowledge-architect@the-publish-order-is-spelled-by-hand`
records (the release of 0.9.0, the slice that created `git`, the last two slices of the Component
split); the slice that created `cargo-reader`, P1 of the project file
2026-11-27-knowledge-architect-cargo-reader-slice, whose spec listed seven sites and whose audit
found four more; slice 1 of the history milestone, above. Six pieces of work in all.

Already held elsewhere: the release workflow's loops and the head that spells the publish order, by
`issue@knowledge-architect@the-publish-order-is-spelled-by-hand`; `repository.workspace = true`, a
check no tool runs, by `issue@check@no-check-holds-that-the-changelog-crates-share-one-repository`.
This entry's own sites include `main` in `path@cli@src/main.rs`, which names each library the binary
links in one row of its list `linked` and reads its three lists from those rows, and three sites of
`path@testing@tests/binary.rs`: two tests that spell the packages and the directories again in the
output they expect, and the tests of the refusal of a foreign build, which seed each linked crate
by name.

Suspected mechanism, in one sentence: each site lists the crates for its own reason, and nothing
that a session adding a crate reads names them together.

The shapes:

- a list of the sites, each with the command that finds it, in the text a session adding a crate
  loads, P1's proposal; it is itself a hand-written list, the kind of text whose drift the instances
  record, and the history slice's audit found three sites P1's list did not name;
- each list derived from one source, as
  `issue@knowledge-architect@the-publish-order-is-spelled-by-hand` proposes for its sites, and as
  `main` reads its three lists from its rows; it
  leaves the README's table, the workspace's header comment and the `include` key;
- a test that every crate under crates/ appears at each site, which
  `issue@knowledge-architect@the-publish-order-is-spelled-by-hand` rules out for its four sites
  only, since a comparing test keeps each list written by hand.

Re-entry point: a design discussion under `skill@knowledge-architect-design` raised by the next
plan that adds a crate under crates/.

### Why it matters

In each instance the design audit or the review found the missing sites before the merge, at the
cost of an audit finding and a change to the spec; a site no audit reads, such as a comment, goes
stale with no finding, and a list that drifted in the release workflow stops a release part-way,
against `goal@agents-work-without-drift`.

### What would close it

The discussion picks a shape for the sites the two entries above do not hold, or rules that the
design audit's finding is the accepted cost, with the reason; the shape is built on a branch of its
own.
