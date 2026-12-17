---
kind: deferred
---
# A project cannot use an unreleased change to a shipped tool through a Cargo patch

## Summary

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

A target project that needs a change to a tool knowledge-architect ships before the next release has
no installed way to build against a branch of knowledge-architect, such as a `[patch.crates-io]`
naming that branch. It builds its improvement as a tool of its own meanwhile, per
decision “upstream-tool-loop”.

## Details

### What

A patched build of the checker carries the version of the branch it was built from. Every binary
refuses a project whose pin it does not satisfy, per decision “exact-pin”, and accepts a
binary only when its version equals the `check` library's, per
`design@check@installed-binary-version-check`: so a patched build runs only where the project's
`checker-version` names the branch's version, which no release of it may hold yet. Neither escape
serves: a pin with a pre-release suffix is refused by the manifest's parse, and the sentinel
`"self"` is accepted only by a binary built from the tree that holds the pin.

### Why it matters

A consumer waiting for a release keeps a tool of its own that duplicates the shipped one, and the
improvement reaches the shipped tool only when the next release lands.

### Trigger

The intake here of a received retrospective workflow file whose finding reports that a consumer
needed a change to a shipped tool before the next release, and that a tool of its own did not serve:
deciding that finding's outcome is the work of designing the co-development path.
