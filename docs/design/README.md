# Knowledge-architect design

This register covers how the repository is laid out, how its parts are
versioned and released, how changes reach main, and what the tools and
methodology need from one another. Start with `register@goal` for the
outcomes these choices serve.

Keep project-wide choices here. When a shared domain has a component
of its own, follow its map for the reasoning common to its implementations. For the checker's own behaviour see `register@check@design`.
For how gates run see `register@gates@design` and for this repository's
choice of gates see `register@xtask@design`. The rationale for our
guidance belongs in `register@methodology@design`.

## Where to start

- `register@knowledge@design` — How contributors organise, discover and use project knowledge and methodological guidance
- `design-area@knowledge-architect@components` — How the code is divided: when to make a crate, where a new tool or test goes, and what our commands have in common
- `design-area@knowledge-architect@naming-and-packaging` — What users may rely on: the promised library and output, how public types grow, what a package contains, and names
- `design-area@knowledge-architect@versions-and-releases` — Versions and releases: the versions, the changelogs, and how a version is published
- `design-area@knowledge-architect@reaching-main` — How work reaches main: the branch, the ruleset, the merge, CI, and the Git rules that keep content and history
- `design-area@knowledge-architect@build-and-tests` — How this workspace builds and tests: the systems, the toolchain, the lints, what a test may write, a hook or Git setting that reaches the tests, `target/`, and how far to optimise
- `design-area@knowledge-architect@agent-configuration` — Which harnesses we support, and what happens to a finding about our own workflow
- `design-area@knowledge-architect@tools-and-workflow` — For whom we build, what we ship and ask of a project, how our tools agree with each other, and what they may replace
