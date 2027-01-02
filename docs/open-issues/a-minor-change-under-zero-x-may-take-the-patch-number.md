---
kind: question
---
# Under 0.x, may a minor change take the third number?

We go from 0.12.3 to 0.13.0 for a minor change. The Cargo book also allows 0.12.4. Below 1.0.0 it lets a project
"treat changes in "y" as a major release, and "z" as a minor release", as `grounding@check@which-releases-cargo-considers-compatible` quotes.

The owner chose our numbering in the belief that it was the usual one. When they learned otherwise in November 2026 they kept it for the time being and asked for
a discussion. It has not taken place.

## Who meets it

- This project, under `design@knowledge-architect@versioning-policy`.
- Any project that turns on the changelog, since `design@check@changelog-bump-check` applies the same reading. A project that numbers
  the other way gets a finding at each minor release. We know of none.

## The choices so far

1. Keep the second number, here and in the check.
2. Take the third number in both.
3. Let the check accept both, and keep our own policy.
4. Let a project name its reading in `[changelog]`.

Our numbering keeps minor changes away from users who asked for any 0.12 version. The other reaches them without a change to their
pin.
