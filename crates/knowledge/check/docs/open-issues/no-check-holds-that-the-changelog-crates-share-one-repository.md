---
kind: opportunity
---
# No check holds that a project's changelog crates declare one `repository`

`klarch changelog <package>` tells a project what an upgrade asks of it. It reads every package the project depends on whose
`repository` equals the named package's, compared as text, per `design@query@changelog-selects-by-repository`. A crate whose publisher left the field out or
spelled it otherwise is never read, and the output does not say so. Its consumer misses the Migration entries. After a stricter check they meet a failure without its
repair, and after another change they meet nothing at all.

Only the publisher can see the whole set. The publisher's `check` already reads each changelog crate's `Cargo.toml`, `repository` included, and does not
compare the values. On 25 December 2026 we gave crates/mutate another `repository`, and `check` passed. No crate is missed here today, since every crate
takes the value from `path@knowledge-architect@Cargo.toml`.

The `changelog` check could report a changelog crate whose `repository` is absent or differs from the others'. Ask first
whether a project may publish its crates from several repositories on purpose.
