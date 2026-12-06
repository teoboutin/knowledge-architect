---
kind: deferred
---
# Whether a manifest key declaring a Component internal, with a check refusing a changelog entry in it, is built for every project

## Summary

A project records which of its Components are internal in design heads alone, per
`design@agent-skills@consumer-interface-recorded-in-heads`, and nothing mechanical keeps a changelog
entry out of an internal Component's changelog. The rival that head weighs, a key of the manifest
declaring a Component internal with a check refusing a changelog entry in its changelog, stays an
open question until a shipped changelog procedure is designed.

## Details

### What

- The shape: a key of the manifest, such as `consumer-interface = false` on a Component's
  declaration, and a check of the `changelog` family that reports an entry under `Next release` in
  the changelog of a Component the key declares internal.
- The ranking today: `design@agent-skills@consumer-interface-recorded-in-heads` ranks heads alone
  above it while no entry is seen leaking into an internal Component's changelog, which no goal
  ranks: the session's ranking.
- Where an entry is written in this repository is
  `design@knowledge-architect@entry-owning-component`, which sends a change no consumer meets to no
  changelog; the changelog reviewer of a release, `agent@klarch-changelog-reviewer`, reports an
  entry written in an internal crate as wrong. No check does.
- Not established: how often an entry leaks into an internal crate's changelog under the rule of
  `design@knowledge-architect@entry-owning-component`; no leak is recorded yet.

### Why it matters

An entry in an internal crate's changelog tells a consumer to plan for a change it never meets, and
a release reviewer reads it as a missing or wrong entry only where the reviewer is run. The check
would make that a finding every run reports, at the cost of a checker feature every project that
declares `[changelog]` carries. It strains
`design@agent-skills@consumer-interface-recorded-in-heads`, whose ranking it would reverse.

### Trigger

The design discussion of
`issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project`, whose own work
decides what a shipped changelog procedure checks, and so whether this key and its check are part of
it.
