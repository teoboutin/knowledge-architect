# Working in this project

Each session starts with little knowledge of the project. Preserve the
understanding people need to keep developing it across many changes.

- Investigate relevant knowledge before acting. Discuss consequential
  design choices while the owner can still shape and understand them.
- Plan the work to suit its risks. Implement and verify the result.
  Preserve important discoveries and reasons as they emerge.
- Obtain independent scrutiny and report consequential choices,
  limitations and unresolved concerns to the owner.

Read the relevant method when starting a substantive activity. Choose
techniques according to the work. Use guidance already in context while
activities overlap. Revisit it when circumstances change or after an
interruption leaves the guidance unclear.

Use `cargo klarch` for project tools. Check the setup reference if the
build is unavailable. Paid worker launches and irreversible actions need
appropriate authority. Permission to run tools alone grants no authority
over project direction.

## Knowledge-architect

We develop methods and Rust tools for maintaining substantial software
projects with agents. We use them here too. Treat defects in the checker,
handbook or workflow as project findings.

Read [the repository guide](.knowledge-architect/guide.md) for Git,
verification and where project knowledge lives. Use `cargo klarch` from
the active feature checkout. For Rust changes also read
[development](.knowledge-architect/development.md).

Before working on a release, a new published crate or a placeholder
removal, read [release instructions](.knowledge-architect/release.md).
Publication requires separate authorization from the owner.

## Methods

- [design](.knowledge-architect/handbook/methods/design.md) — Explore alternatives with the owner and design the implementation
- [implement](.knowledge-architect/handbook/methods/implement.md) — Change code, verify behaviour and present the changes
- [investigate](.knowledge-architect/handbook/methods/investigate.md) — Explain behaviour, diagnose a problem or find what a decision depends on
- [plan](.knowledge-architect/handbook/methods/plan.md) — Organize work, preserve the discussion and choose checkpoints
- [record](.knowledge-architect/handbook/methods/record.md) — Decide which knowledge to keep and maintain decisions and issues
- [review](.knowledge-architect/handbook/methods/review.md) — Arrange independent scrutiny, check the owner account and judge findings

## References

- [architecture](.knowledge-architect/handbook/references/architecture.md) — Design representations, pure operations, effects and consumer interfaces
- [audit](.knowledge-architect/handbook/references/audit.md) — Examine existing knowledge and recurring problems across changes
- [foundations](.knowledge-architect/handbook/references/foundations.md) — Establish or reconsider goals, principles and operating assumptions
- [handbook](.knowledge-architect/handbook/references/handbook.md) — Change local instructions and publish a new edition
- [oracles](.knowledge-architect/handbook/references/oracles.md) — Choose comparisons, test the checks and investigate surviving mutations
- [retrospective](.knowledge-architect/handbook/references/retrospective.md) — Learn from real work and assess earlier reports
- [setup](.knowledge-architect/handbook/references/setup.md) — Adopt or upgrade, recover a broken build and configure workers

## Local tools

Read the [handbook index](.knowledge-architect/handbook/README.md) for worker roles. Run `cargo klarch --help` for operations. Check `.knowledge-architect/local.md` in the principal checkout for machine-specific instructions if present. In a linked worktree, find the principal checkout in the first entry of `git worktree list`.
