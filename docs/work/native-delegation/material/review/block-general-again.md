# Repairs of the block review: a8c4a2d6f to 5c54555d8

Scope: only the repairs of my earlier findings. I am the same reader, not a fresh one.

## Answers

**The two reproduced cases, on the project from the real 0.12.0: both right.**
- `migration` before adoption lists both pointers, the one still installed and the unknown one.
  `check` and `check --staged` report one thing, the missing handbook.
- With CLAUDE.md alone, or everything old, removed first: `check` names `setup --handbook`, `generate` runs,
  setup applies, `check` passes.

**`commits` across the adoption: nothing broken.**
- Strict project, four commits: conversion, one whose message cites `instructions@our-rules`, adoption that
  deletes CLAUDE.md and cites the same section in its message, one later. All pass, as with the build of 3d59e32f6.
- With `legacy-records`: the commit before adoption citing an unknown skill now passes. The earlier builds
  failed it. This agrees with the changelog, which says the flag accepts these pointers.
- A strict commit that deletes the root CLAUDE.md while a document still cites one of its sections still
  fails, on the citation. So dropping the required document hides no broken citation there.
- An unconverted 0.12.0 commit still stops on its design layout, as before.
- Lost on purpose, and recorded in model's anchors.md: an old commit lacking CLAUDE.md is no longer reported.
- Side effect: `path@*@CLAUDE.md` now needs some component to carry the file. Read in
  `required_kind`, not run.

**Converted tests: none found that lost its subject.**
- 1827 workspace tests pass, `klarch check` passes.
- Undoing the first rule fails exactly the new migration test. Requiring CLAUDE.md again is caught.
- The Claude fixture lost its tripwire and old-shape issue. No test that uses the fixture names the tripwire.
- `an_installation_is_read_only_under_the_claude_harness` replaces a test whose subject is gone.

**Unit tests without a handbook.** I repeated the measurement. 221 still parse such a manifest, 10 of which I had
counted as current layout in 3d59e32f6 (247 names). So "those sites already used the explicit legacy parser" is not
quite exact:
- 2 in manifest::tests call `with_agents`, which did use the legacy parser. An artefact of my count.
- 4 in commands::history::tree read a commit or the index of a fixture with `harness = []`.
- 3 in query's audit/tests.rs use `Manifest::parse`, with `legacy-records = true`, so citations are read as before.
- 1 in check/generated.rs line 324, `register_indexes_are_no_longer_generated`, uses `Manifest::parse`.
The last four are worth a `handbook` line. None changes a verdict. The issue already covers them ("Some unit tests").

**Changelog.** Leaving it alone is acceptable. Both orders work, with one exception in the entry on
removing the old installation. Step 3 says to move the content of CLAUDE.md to .knowledge-architect/handbook-src/. Done
before adoption, that makes setup refuse: "inspect .knowledge-architect/handbook-src and move existing
material aside before adoption" (exit 2, reproduced). Nothing is lost and the message is clear, and the entry
before it puts setup first. "After adoption" in step 3 would close it. Optional.

**Records.** The new table in `design@model@harness-kinds` matches what I ran. The questions added to
`issue@model@retiring-legacy-records` are accurate: `migration` refuses when the flag is off. Its title still
says "after the release of 0.13" while the text says removal before it is being considered.

## Not checked

Windows, clippy, full gates, Thaum, `history move-commits` over an adoption.
