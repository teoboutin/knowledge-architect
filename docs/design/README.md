# knowledge-architect: design

Recorded intent for the project as a whole: how the repository is laid out, how its parts are
versioned and released, how work reaches main, how the workspace builds and is tested, and what the
tools and the workflow hold to together. Present tense, each decision carrying a slug,
cited as `design@knowledge-architect@<slug>`. The designs the project did not keep are
`register@knowledge-architect@rejected`, each cited by the heads whose argument covers it. The goals
these decisions serve are `register@goal`.

**What belongs here:** a decision that survives deleting any one component. How the checker works is
`register@check@design`; how the gates run is `register@gates@design`, and this repository's own
gates `register@xtask@design`; how the agent skills are shaped is `register@agent-skills@design`.

The heads are grouped by subject, one subdocument per subject, listed below. A subject heading
carries no decision; each decision is one level-three head below it.

- [The Components and how they depend on each other](components.md): which crates exist, what each is for, and which depends on which
- [Naming, facades and what a package ships](naming-and-packaging.md): the names of the directories and the packages, the consumer interface, the facades, which public types are non-exhaustive, a finding as an enum of kinds, what `klarch` prints that is interface, and the files each published crate ships
- [Versions and releases](versions-and-releases.md): the versions, the changelogs, and how a version is published
- [How work reaches main](reaching-main.md): the branch, the ruleset, the merge, CI, and the Git rules that keep content and history
- [How the workspace builds and is tested](build-and-tests.md): the systems, the toolchain, the lints, the line endings, and the tests' scratch directories
- [This repository's agent configuration](agent-configuration.md): where the findings on the workflow that this repository's own use produces go
- [What the tools and the workflow hold to together](tools-and-workflow.md): where a printed path is spelled, and when an ask the checker does not check is read
- [The phases of a run](run-phases.md): how the phases of a run gate a check's report, and which commands refuse over an incomplete model
