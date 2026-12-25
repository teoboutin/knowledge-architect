---
kind: question
---
# A changelog crate whose changelog no citation-free glob matches may hold a reference, and the assembled changelog copies it

A changelog holds no citation, since nobody who reads it on crates.io can follow one. That is
`design@knowledge-architect@changelog-section-fixed-at-release`, and a glob of the level `all` in `[walk.citation-free]` enforces it.
The changelog checks read the changelog of every changelog crate, and nothing ties that set to the glob. In a crate
that the glob misses, a citation resolves, `check` reports nothing, and the assembled CHANGELOG.md at the root copies it.

Every project that declares `[changelog]` depends on having written a matching glob. Ours covers crates/. The only component outside is
xtask, which `design@knowledge-architect@one-program-for-the-tools` keeps unpublished, so nothing is wrong here today.

## Reproduce it here

1. Remove the line `publish = false` from tools/xtask/Cargo.toml.
2. Write tools/xtask/CHANGELOG.md with the preamble of crates/mutate/CHANGELOG.md, the package name replaced by `xtask`. Add `## Next release`
   and an entry such as `- New features, minor: see` followed by a backticked citation of an existing design subject.
3. Run `cargo klarch generate`, then `cargo klarch check`.

On 25 December 2026 `check` passed, and the root CHANGELOG.md had a section `#### xtask` with the citation.

## What to decide

- Read every changelog crate's changelog at the level `all`, whatever `[walk.citation-free]` says.
- Report a changelog crate whose changelog no glob of that level matches.
- Leave the glob to the project.

The first two make the checker stricter for projects that pass today.
