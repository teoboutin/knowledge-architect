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
- `design-area@knowledge-architect@components` — The Components and how they depend on each other: which crates exist, what each is for, and which depends on which
- `design-area@knowledge-architect@naming-and-packaging` — Naming, facades and what a package ships: the names of the directories and the packages, the consumer interface, the facades, which public types are non-exhaustive, a finding as an enum of kinds, what `klarch` prints that is interface, and the files each published crate ships
- `design-area@knowledge-architect@versions-and-releases` — Versions and releases: the versions, the changelogs, and how a version is published
- `design-area@knowledge-architect@reaching-main` — How work reaches main: the branch, the ruleset, the merge, CI, and the Git rules that keep content and history
- `design-area@knowledge-architect@build-and-tests` — How the workspace builds and is tested: the systems, the toolchain, the lints, the line endings, and the tests' scratch directories
- `design-area@knowledge-architect@agent-configuration` — This repository's agent configuration: where the findings on the workflow that this repository's own use produces go
- `design-area@knowledge-architect@tools-and-workflow` — Shared tool and workflow decisions, including project inputs, protection of work, resource lifetimes, Git and session coordination, adoption costs and the limits of tool results
- `design-area@knowledge-architect@run-phases` — The phases of a run: how the phases of a run gate a check's report, and which commands refuse over an incomplete model
