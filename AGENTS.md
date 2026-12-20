# Working in this project

A new contributor can read the code and still miss a promise made to a
user or the reason an attractive alternative failed. Even the owner may
forget these details between visits. Use the project record to recover
that knowledge and preserve what future contributors will need.

Read the investigation, design and recording methods below before any
change, including documentation edits and repairs during review. Use
them also when asked whether an existing design fits its purpose, even
without a request to change it.

Investigate before judging the scope. Decide what needs discussion
with the owner while they can still shape and understand the result.
Sometimes nothing needs discussion.

Read each applicable method when its occasion arises. Reuse guidance
still in context across activities. Return to it when circumstances
change or after an interruption leaves it unclear.

| What the handbook gives you | How to use it |
| --- | --- |
| Essential responsibility | Fulfil it whenever its conditions apply. Look for an essential responsibilities section and explicit requirements in the instructions you receive. |
| Guidance | Choose techniques that suit the work. A reviewer might try to reproduce a suspected defect. |
| Capability | Choose a tool when it helps. If you use it, follow its operating conditions. |

## Essential responsibilities across activities

- Obtain independent review of every contribution before integration.
- Report consequential choices, limitations and unresolved concerns
  to the owner.

Essential responsibilities take precedence over guidance and local
principles. Personal instructions and outside skills can fill gaps.
If a standing instruction or request conflicts with a responsibility,
surface the conflict and explain what would be lost. Workers raise
it with the main session. Follow the responsibility unless the owner
has deliberately decided to depart from it in this case. Make that
departure explicit. Resolve any uncertainty about the owner's intent
with them before acting on the disputed point.

## Using project tools

Use `cargo klarch` for project tools. Check the setup reference if the
build is unavailable.

Paid worker launches and irreversible actions need appropriate authority.
Permission to run tools alone grants no authority over project direction.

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

- [author](.knowledge-architect/handbook/methods/author.md) — Use when proposing, writing or reviewing agent instructions, including additions, worker briefs and changes arising from audits or retrospectives.
- [design](.knowledge-architect/handbook/methods/design.md) — Use before any change, when questioning an existing design or when new evidence challenges a choice.
- [implement](.knowledge-architect/handbook/methods/implement.md) — Use when making and verifying changes to code or documentation.
- [investigate](.knowledge-architect/handbook/methods/investigate.md) — Use when explaining behaviour, diagnosing a problem or exploring dependencies, and before any change.
- [plan](.knowledge-architect/handbook/methods/plan.md) — Use when work needs a lasting explanation of how to proceed, coordination or checkpoints.
- [record](.knowledge-architect/handbook/methods/record.md) — Use before any change, alongside design and when an investigation uncovers a surprise, discrepancy or costly finding.
- [review](.knowledge-architect/handbook/methods/review.md) — Use when arranging or carrying out an independent review, writing a review report or resolving findings.

## References

- [architecture](.knowledge-architect/handbook/references/architecture.md) — Design representations, pure operations, effects and consumer interfaces
- [audit](.knowledge-architect/handbook/references/audit.md) — Examine existing knowledge and recurring problems across changes
- [foundations](.knowledge-architect/handbook/references/foundations.md) — Establish or reconsider goals, principles and operating assumptions
- [handbook](.knowledge-architect/handbook/references/handbook.md) — Use when editing handbook sources, configuring additions or publishing an edition.
- [oracles](.knowledge-architect/handbook/references/oracles.md) — Choose comparisons, test the checks and investigate surviving mutations
- [prose](.knowledge-architect/handbook/references/prose.md) — Use when structuring technical explanations, comparing alternatives or communicating evidence and uncertainty.
- [retrospective](.knowledge-architect/handbook/references/retrospective.md) — Learn from real work and assess earlier reports
- [setup](.knowledge-architect/handbook/references/setup.md) — Adopt or upgrade, recover a broken build and configure workers

## Local tools

Read the [handbook index](.knowledge-architect/handbook/README.md) for worker roles. Run `cargo klarch --help` for operations. Check `.knowledge-architect/local.md` in the principal checkout for machine-specific instructions if present. In a linked worktree, find the principal checkout in the first entry of `git worktree list`.
