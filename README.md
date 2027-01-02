# knowledge-architect

Knowledge-architect helps a small team or a solo developer maintain a
substantial software project with AI agents. We focus on Rust projects,
including those that use other languages alongside Rust. You are free to use
it elsewhere. Outside a Rust project with a linear Git history, we do not
guarantee that the checker or the workflow functions properly.

A change can pass every local test and still break a promise another
component relies on. The agent making the change may never have seen the
discussion that established that promise. Even the owner may have
forgotten why it mattered.

We combine a **handbook for doing the work** with **a record of what
this project has learned**. The handbook helps contributors investigate
before acting, design with owners, verify changes and seek independent
review. The record gives the next contributor better grounds for deciding
what to keep, what to change and when to question an earlier decision.

| | Methodological knowledge | Project knowledge |
| --- | --- | --- |
| Question | How can we carry out this activity well? | What matters here and how do we know? |
| Source | Reusable experience across projects | This project's owners, investigations, design and experience |
| What we provide | Methods, engineering guidance and tools | A way to record, check, maintain and explore what the project learns |
| Select by | Activity and role | Subject and dependencies |
| Watch for | Mechanical procedure displacing judgement | Unsupported claims accumulating across contributions |
| Maintained by | Method authors learning from use | Contributors to the adopting project |
| What improves it | Examine real applications and revise the method | Revisit facts, reasoning and uncertainty as the project changes |

```mermaid
flowchart TD
  M[Shared methods] --> W[Work on a project]
  K[Project knowledge] -->|Relevant context| W
  W -->|Produce and revise| K
  W -->|Implement and verify| S[Software]
  S -->|Observations| K
  W -->|Voluntary transfer of experience| M
```

The [knowledge architecture](crates/knowledge/README.md) explains how
contributors can find a reason behind a choice and how a project can
turn its experience into guidance.

## Try it in this repository

Start with the [handbook](.knowledge-architect/handbook/README.md).
You can read it here without installing anything. For example, compare
[how to make a design choice](.knowledge-architect/handbook/methods/design.md)
with [why we involve owners in design](docs/goals.md).

To see how a particular choice fits the project, try these commands from
the checkout with Rust, Cargo and Git 2.43 or newer.

1. `cargo klarch show` with `design@methodology@root-introduction`
2. `cargo klarch show` with `design@methodology@readers-choose-the-method-not-a-tool`
3. `cargo klarch list issue --in methodology`
4. `cargo klarch check`

The first two show how someone arriving without prior context finds
relevant instructions, together with references to those decisions.
The checker can detect broken references, missing structure and stale
generated files. It cannot decide whether a reason still holds or
whether a change respects it.

## Adopt the workflow

This checkout describes the **next release**. The project is experimental.
Breaking changes are common during 0.x. Read the
[changelog](CHANGELOG.md) for the version you use.

- **New project.** With a matching klarch binary, try
  `klarch init example` outside an existing workspace. Inspect the
  generated project introduction, handbook, register homes and maintenance
  crate. Commit the workspace lockfile alongside the project.
- **Existing project.** Follow the [setup guide](.knowledge-architect/handbook/methods/setup.md).
  Start with what you know today. Record gaps as you find them. Adopting
  the tools cannot reconstruct decisions nobody recorded.
- **Upgrading.** The [CLI migration notes](crates/cli/CHANGELOG.md) give the
  steps in order. Read them before changing the pin, since some come
  first. The [setup method](.knowledge-architect/handbook/methods/setup.md) says how to go about it, and how to compare your
  own instructions with ours. From 0.12, plan time to read your record again. Our earlier
  instructions could lead agents to write reasons nobody had. Keep editable sources separate from generated
  files as described in [handbook maintenance](.knowledge-architect/handbook/references/handbook.md).

Use Claude Code, Codex or both. Verify that the client reads the project's
AGENTS.md. The [command line](crates/cli/README.md) provides record lookup,
checks and access to the transcripts of past sessions. Setup publishes the
reviewers and the investigator as agents your harness launches itself. They
can run commands and change files in disposable checkouts. Arrange
isolation on the host. Launching them can spend provider quota.

## Tools you can use independently

| Tool | What it helps you do |
| --- | --- |
| [Gates](crates/gates/README.md) | Give contributors one way to run the project's checks and locate failures. |
| [Targeted mutation testing](crates/mutate/README.md) | Use `klarch mutate run` to introduce a chosen fault, run a test and restore the file. |
| [Git history](crates/version-control/history/README.md) | Inspect and reorganize changes for review, even in a repository without a klarch manifest. |

## Explore the project

- [Goals](docs/goals.md), [operating assumptions](docs/assumptions.md)
  and [principles](docs/principles.md) explain the intended uses,
  conditions and tradeoffs.
- The [design record](docs/design/README.md) explains shared choices.
  Each [component](AGENTS.md#project-map) keeps its own design and
  issues. See [the checker](crates/knowledge/check/README.md) for the document model.
- [Open issues](docs/open-issues/), [work in progress](docs/work/)
  and the [roadmap](docs/roadmap.md) describe prospective work.
  Interactive exploration and publication of user documentation are
  ambitions. Today you can read the Markdown and query it with klarch.
- To contribute, read [the project introduction](AGENTS.md). Run
  `cargo --locked x gates` for the workspace checks.

## License

Licensed under either the [MIT license](LICENSE-MIT) or the
[Apache License 2.0](LICENSE-APACHE), at your option.
