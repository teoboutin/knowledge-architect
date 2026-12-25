---
kind: opportunity
---
# Whether a manifest key declaring a Component internal, with a check refusing a changelog entry in it, is built for every project

Some crates are published only because another needs them, and no user ever names them. An entry in the changelog of such a crate tells
its reader to plan for a change they will never meet. A project can say in its design which crates are internal, and no check reads that.

A manifest key such as `consumer-interface = false` on a component could say it. The `changelog` check would then report an entry
under `Next release` in the changelog of that component. Every project that declares `[changelog]` would carry the key and the check.

We have not needed it here. `design@knowledge-architect@changelog-entries` sends such a change to no changelog, and readers look for one before each
release. No internal crate of ours has an entry in 0.12.0, in 0.13.0 or in what followed until 25 December 2026. We do not know about other projects.

Come back to this when designing what `issue@knowledge-architect@no-release-procedure-is-shipped-to-a-consuming-project` would ship, or
when an entry leaks.
