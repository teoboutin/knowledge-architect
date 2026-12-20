# knowledge-architect: design

Recorded intent for the project as a whole: how the repository is laid out, how its parts are
versioned and released, how work reaches main, how the workspace builds and is tested, and what the
tools and the workflow hold to together. Present tense, each decision carrying a slug,
cited as `design@knowledge-architect@<slug>`. Look beside each choice for the alternatives that help explain it. The goals
theseThe goals
these decisions serve are `register@goal`.

**What belongs here:** a decision that survives deleting any one component. How the checker works is
`register@check@design`; how the gates run is `register@gates@design`, and this repository's own
gates `register@xtask@design`; how guidance is selected is `register@methodology@design`.

The heads are grouped by subject, one subdocument per subject, listed below. A subject heading
carries no decision; each decision is one level-three head below it.

- `design-area@knowledge-architect@components` — The Components and how they depend on each other: which crates exist, what each is for, and which depends on which
- `design-area@knowledge-architect@naming-and-packaging` — Naming, facades and what a package ships: the names of the directories and the packages, the consumer interface, the facades, which public types are non-exhaustive, a finding as an enum of kinds, what `klarch` prints that is interface, and the files each published crate ships
- `design-area@knowledge-architect@versions-and-releases` — Versions and releases: the versions, the changelogs, and how a version is published
- `design-area@knowledge-architect@reaching-main` — How work reaches main: the branch, the ruleset, the merge, CI, and the Git rules that keep content and history
- `design-area@knowledge-architect@build-and-tests` — How the workspace builds and is tested: the systems, the toolchain, the lints, the line endings, and the tests' scratch directories
- `design-area@knowledge-architect@agent-configuration` — This repository's agent configuration: where the findings on the workflow that this repository's own use produces go
- `design-area@knowledge-architect@tools-and-workflow` — What the tools and the workflow hold to together: where a printed path is spelled, and when an ask the checker does not check is read
- `design-area@knowledge-architect@run-phases` — The phases of a run: how the phases of a run gate a check's report, and which commands refuse over an incomplete model
