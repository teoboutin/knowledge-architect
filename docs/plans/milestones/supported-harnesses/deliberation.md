# Supported harnesses

L numbers refer to transcript 1. L63 gives the checkpoint. In L64 the owner approved the plan and all four defaults.
The message following a proposal below identifies the response bearing on it.

## Threads

### Keep membership in design `##supported-harnesses`

**D4** approved in L64. On `thread@supported-harnesses@supported-harnesses`, keep Claude as the implicit selection, accept explicit subsets and retain the
  empty list. This preserves current declarations. Search history independently of selection
  so switching harnesses preserves earlier evidence.

Owner proposal in L1. Owner response in L10. State — approved.
Q1 in L6 requires every subset and continuing support. G1 approved the three goals in L10. Adding another harness changes membership without reopening project scope.

See `argument@supported-harnesses@arg-1`, `argument@supported-harnesses@arg-5`, `argument@supported-harnesses@arg-8`.
Shape in What the work is and Mapping tables in the milestone.

### Use AGENTS.md at the root `##common-instructions`

**D1** approved in L64. On `thread@supported-harnesses@common-instructions`, generate only the root.
  Remove required scoped files and their scaffolding. Preserve unique content at its
  natural home without mandating another Component document.

Owner proposal in L1. Owner response in L41. State — approved at the L64 checkpoint.
D1 revises the original all-scopes proposal after L61–L62. The shared filename reaches both tools. Claude local files and Codex startup scope prevent relying on filename discovery alone. The extra read must remain explicit.

See `argument@supported-harnesses@arg-1`, `argument@supported-harnesses@arg-28`, `argument@supported-harnesses@arg-2`, `argument@supported-harnesses@arg-20`.
Shape in Decided design of slice 7.

### Install a single Markdown skill tree `##shared-skills`

Owner proposal in L1. Owner response in L44. State — approved at the L64 checkpoint.
The owner proposed relative links for Claude. Codex reads the shared path. Generating the whole tree makes local and bundled skills obey one ownership rule.

See `argument@supported-harnesses@arg-1`, `argument@supported-harnesses@arg-3`, `argument@supported-harnesses@arg-21`, `argument@supported-harnesses@arg-22`.
Shape in Decided design of slice 8.

### Render one agent definition in each native form `##shared-agents`

Owner proposal in L1. Owner response in L41. State — approved at the L64 checkpoint.
L5 found a directory link cannot turn Claude Markdown into Codex TOML. Both forms must receive the same assembled brief.

See `argument@supported-harnesses@arg-1`, `argument@supported-harnesses@arg-3`, `argument@supported-harnesses@arg-18`, `argument@supported-harnesses@arg-19`, `argument@supported-harnesses@arg-20`.
Shape in Builds step 2 of slice 7.

### Keep shared procedures available without native workflows `##harness-workflows`

Owner proposal in L1. Owner response in L35. State — approved at the L64 checkpoint.
The current fallback reads JavaScript to build prompts. A Codex-only checkout would lose the fallback along with the script. Q3 permits native acceleration.

See `argument@supported-harnesses@arg-1`, `argument@supported-harnesses@arg-16`.
Shape in Decided design of slice 7.

### Use an explicit primer read `##primer-loading`

Owner proposal in L1. Owner response in L10. State — approved.
L5 measured a literal import in Codex. L6 suggests inlining, which exceeds the measured instruction budget. One read preserves the whole text.

See `argument@supported-harnesses@arg-1`, `argument@supported-harnesses@arg-2`, `argument@supported-harnesses@arg-4`, `argument@supported-harnesses@arg-6`, `argument@supported-harnesses@arg-8`.
Shape in Decided design of slice 7.

### Generate the root file from project sources `##generated-instructions`

D1 narrows the proposed generation to the root. See `argument@supported-harnesses@arg-28`.

Owner proposal in L6. Owner response in L44. State — approved at the L64 checkpoint.
L6 proposes concatenation. L38 extends authoring facilities to instructions. Generate a short bootstrap and project text while keeping the full primer separate.

See `argument@supported-harnesses@arg-4`, `argument@supported-harnesses@arg-6`, `argument@supported-harnesses@arg-7`, `argument@supported-harnesses@arg-18`, `argument@supported-harnesses@arg-20`, `argument@supported-harnesses@arg-22`.
Shape in Decided design of slice 2.

### Extend the trigger and body together `##skill-composition`

**D3** approved in L64. On `thread@supported-harnesses@skill-composition`, adopt the source paths and YAML `additional-triggers` of slice 2. A filename
  identifies the extension target, leaving no second declaration to keep aligned.

Owner proposal in L6. Owner response in L41. State — approved at the L64 checkpoint.
One activation saves a description and a read. L9 identifies a retrospective intake case with a wider trigger. L10 adds trigger metadata to avoid dropping it.

See `argument@supported-harnesses@arg-6`, `argument@supported-harnesses@arg-7`, `argument@supported-harnesses@arg-8`, `argument@supported-harnesses@arg-18`, `argument@supported-harnesses@arg-20`.
Shape in Decided design of slice 2.

### Revisit startup text for specialised agents `##subagent-instructions`

Owner proposal in L6. State — parked.
L9 offered Claude’s omitClaudeMd setting as a candidate. It can remove user, project
and local instructions together. Establish each role’s dependencies before trying it.
Reviewers seldom change files. Reopen during the instruction economy pass with evidence that a specific startup rule is unnecessary for that role.

See `argument@supported-harnesses@arg-6`.
Shape in Later consequences.

### Leave broad condensation for its own pass `##instruction-economy`

Owner proposal in L6. State — parked.
Reopen on the dedicated pass over repeated instructions. Preserve independent review when evaluating whether freshness wording repeats.

See `argument@supported-harnesses@arg-6`, `argument@supported-harnesses@arg-8`.
Shape in Later consequences.

### Read local facts from the principal checkout `##machine-local-instructions`

Owner proposal in L15. Owner response in L41. State — approved at the L64 checkpoint.
An ignored file can be missing in linked worktrees and CLAUDE.local.md can suppress shared discovery. A neutral path resolves both concerns without committing machine facts.

See `argument@supported-harnesses@arg-2`, `argument@supported-harnesses@arg-9`, `argument@supported-harnesses@arg-10`, `argument@supported-harnesses@arg-20`.
Shape in Decided design of slice 7.

### Compare official history interfaces against real evidence `##transcript-access`

Session proposal in L17. Owner response in L22. State — approved.
The owner reports frequent schema changes in L15. The app-server and SDK are candidates.
L21 argues for retaining the existing Claude reader during evaluation because it encodes
prior findings and an SDK would add a runtime requirement to a Rust tool. Neither has yet demonstrated the complete evidence required.

See `argument@supported-harnesses@arg-9`, `argument@supported-harnesses@arg-11`, `argument@supported-harnesses@arg-12`, `argument@supported-harnesses@arg-13`.
Shape in Decided design of slice 6.

### Put harness readers behind common queries `##transcript-model`

Session proposal in L17. Owner response in L22. State — approved.
L18 endorses backend separation. Different storage and parentage conventions must feed the same evidence checks. Keep the existing Claude reader as a control.
The conformance review distinguished four deliberate behaviour changes from the initial
extraction. Slice 5 gives the reasons for separating known prompts from unknown events,
linking divergent continuations and limiting cut warnings to verified, selected evidence.

See `argument@supported-harnesses@arg-11`, `argument@supported-harnesses@arg-12`, `argument@supported-harnesses@arg-13`.
Shape in Decided design of slice 5.

### Expose gaps and distinguish requests from outcomes `##transcript-completeness`

Session proposal in L21. Owner response in L22. State — approved.
L18 values recovery of forgotten work, accurate attribution and visibility into actions. L25 observes the existing reviewer omits tool calls. Keep an incomplete record visible.

See `argument@supported-harnesses@arg-11`, `argument@supported-harnesses@arg-12`, `argument@supported-harnesses@arg-13`.
Shape in Decided design of slice 6.

### Keep live recovery separate `##compaction-recovery`

Owner proposal in L18. State — parked.
L22 parks this. The owner's inference about retained messages has no direct measurement. The recovery issue names lost context or a resumption design as the next occasion.

See `argument@supported-harnesses@arg-11`, `argument@supported-harnesses@arg-13`.
Shape in Later consequences.

### Assume a frontier-tier main session `##main-session-model`

Owner proposal in L29. Owner response in L33. State — approved.
Rare lapses on simple instructions are an expectation without a measured rate. Keep a single explicit read unless use defeats it.

See `argument@supported-harnesses@arg-14`, `argument@supported-harnesses@arg-15`.
Shape in What is already decided in the milestone.

### Allow routine tools to work autonomously `##routine-tool-permissions`

Owner proposal in L29. Owner response in L33. State — approved.
Per-edit intervention consumes the owner's attention. The assumption leaves permission policy and irreversible decisions with the owner.

See `argument@supported-harnesses@arg-14`, `argument@supported-harnesses@arg-15`.
Shape in What is already decided in the milestone and Placement and coexistence in slice 4.

### Keep independent verification `##delegated-verification`

Session proposal in L32. Owner response in L33. State — approved.
Q2 confirms the main session may rely on a separate verifier. Personal re-verification of every result is not required.

See `argument@supported-harnesses@arg-14`, `argument@supported-harnesses@arg-15`.
Shape in What is already decided in the milestone.

### Use one ignored pool in the principal checkout `##worktree-location`

Owner proposal in L29. Owner response in L33. State — approved.
The common directory saved an ignore rule but protected every edit under Codex. An ignored directory retains one pool with a cost the owner accepts.

See `argument@supported-harnesses@arg-14`, `argument@supported-harnesses@arg-15`.
Shape in Decided design of slice 4.

### Measure support by methodology `##methodological-equivalence`

Session proposal in L34. Owner response in L35. State — approved.
Q3 rejects equal runtime as a criterion because it would sacrifice the advantage of native workflows. Maintain the same checks and outcomes.

See `argument@supported-harnesses@arg-16`.
Shape in Decided design of the milestone.

### Require the operations that carry the workflow `##baseline-capabilities`

Owner proposal in L35. Owner response in L38. State — approved at the L64 checkpoint.
Skill activation and independent dispatch join basic tools. L37 adds history so the baseline covers the transcript review as well.

See `argument@supported-harnesses@arg-16`, `argument@supported-harnesses@arg-17`.
Shape in Decided design of the milestone.

### Permit single-level orchestration `##nested-dispatch`

Session proposal in L34. Owner response in L38. State — approved at the L64 checkpoint.
The search fallback can dispatch inside an agent. The main coordinator can perform those same dispatches when workers cannot.

See `argument@supported-harnesses@arg-16`, `argument@supported-harnesses@arg-17`.
Shape in Decided design of slice 7.

### Specify scope independently of permission flags `##tool-restrictions`

Owner proposal in L35. Owner response in L38. State — approved at the L64 checkpoint.
The owner accepts role instructions. L37 observes that shell access can already write files. Retain the scratch boundary and verification.

See `argument@supported-harnesses@arg-16`, `argument@supported-harnesses@arg-17`.
Shape in Decided design of slice 7.

### Reviewers start without the parent discussion `##independent-context`

Session proposal in L37. Owner response in L38. State — approved at the L64 checkpoint.
A fork can inherit the author's argument. A later re-check must avoid inheriting its earlier verdict too. Preserve this distinction when shortening text.

See `argument@supported-harnesses@arg-16`, `argument@supported-harnesses@arg-17`.
Shape in Decided design of slice 7.

### Install the primer in the neutral project directory `##primer-location`

Session proposal in L37. Owner response in L38. State — approved.
The primer is particular to this workflow. The shared discovery path is for skills and agents.

See `argument@supported-harnesses@arg-17`, `argument@supported-harnesses@arg-18`.
Shape in the ownership table in slice 8.

### Installer creates links and checker verifies them `##symlink-management`

**D2** approved in L64. On `thread@supported-harnesses@symlink-management`, default to relative Claude directory links. Allow `claude-links = false` in
  `[agents]` to select tracked copies for the whole project. This costs a second rendering
  but prevents platform-dependent churn. Test both modes and their transition in slice 8.

Session proposal in L37. Owner response in L44. State — approved at the L64 checkpoint.
L38 raises no objection. L44 accepts ownership. A foreign target or unavailable directory-link mechanism still needs a safe outcome.

See `argument@supported-harnesses@arg-17`, `argument@supported-harnesses@arg-21`, `argument@supported-harnesses@arg-22`.
Shape in Decided design of slice 8.

### Introduce one reusable internal crate `##agent-skills-model`

Owner proposal in L38. Owner response in L46. State — approved at the L64 checkpoint.
The build and model need the same grammar but neither needs the other's dependencies. L44 and L46 clarify what consumers actually invoke.

See `argument@supported-harnesses@arg-18`, `argument@supported-harnesses@arg-19`, `argument@supported-harnesses@arg-22`, `argument@supported-harnesses@arg-23`, `argument@supported-harnesses@arg-24`, `argument@supported-harnesses@arg-25`.
Shape in Decided design of slice 1.

### Distinguish source, assembled and installed forms `##source-and-installation`

Session proposal in L40. Owner response in L41. State — approved at the L64 checkpoint.
Scanning cannot recover discarded comments. Keep source for edits and installed bytes for historical identities.

See `argument@supported-harnesses@arg-18`, `argument@supported-harnesses@arg-19`, `argument@supported-harnesses@arg-20`.
Shape in Decided design of slice 3.

### Defer a supported Rust API `##public-bundling-library`

Session proposal in L40. State — parked.
Q4 in L41 favours reusable design. L44 corrects the inference of immediate public use. L46 confirms internal status. Reopen when a project needs its own distribution binary.

See `argument@supported-harnesses@arg-19`, `argument@supported-harnesses@arg-20`, `argument@supported-harnesses@arg-22`, `argument@supported-harnesses@arg-23`, `argument@supported-harnesses@arg-24`, `argument@supported-harnesses@arg-25`.
Shape in Later consequences.

### Require assembly for local skills `##project-owned-skills`

Session proposal in L40. Owner response in L44. State — approved at the L64 checkpoint.
Q5 in L41 favours one authoring home. A plain source costs no extra syntax and a later comment requires no move. L44 accepts generated ownership.

See `argument@supported-harnesses@arg-19`, `argument@supported-harnesses@arg-20`, `argument@supported-harnesses@arg-21`, `argument@supported-harnesses@arg-22`.
Shape in Decided design of slice 2.

### Allow additive reviewer briefs `##agent-composition`

Owner proposal in L38. Owner response in L41. State — approved at the L64 checkpoint.
A project can add a check to a reviewer that already has the evidence. A separate reviewer repeats context and misses the benefit of upstream revisions.

See `argument@supported-harnesses@arg-18`, `argument@supported-harnesses@arg-19`, `argument@supported-harnesses@arg-20`.
Shape in Decided design of slice 2.

### Preserve source locations through assembly `##source-provenance`

Session proposal in L40. Owner response in L41. State — approved at the L64 checkpoint.
One fragment can reach several files. Repeated diagnostics on generated copies obscure the single repair.

See `argument@supported-harnesses@arg-19`, `argument@supported-harnesses@arg-20`.
Shape in Builds step 2 of slice 2.

### Define every managed destination `##generated-ownership`

Session proposal in L43. Owner response in L44. State — approved at the L64 checkpoint.
A removed local source leaves a stale output outside the old prefix. Whole generated directories permit pruning after adoption. An initial collision still belongs to the project.

See `argument@supported-harnesses@arg-21`, `argument@supported-harnesses@arg-22`.
Shape in Decided design of slice 8.

### Keep bundling and the model together `##bundler-boundary`

Session proposal in L43. Owner response in L44. State — approved at the L64 checkpoint.
The earlier two-crate lead separates consumers of the same syntax. In L44 the owner accepts one internal crate and the ownership policy.
Keeping installation policy in the checker was the session’s proposal in L40. L43 left
filesystem placement open. L64 approves the resulting plan.

See `argument@supported-harnesses@arg-21`, `argument@supported-harnesses@arg-22`, `argument@supported-harnesses@arg-23`.
Shape in Decided design of slice 1.

### Cover the authoring format in the consumer interface `##authoring-interface`

Session proposal in L45. Owner response in L46. State — approved at the L64 checkpoint.
The adopter invokes klarch and depends on syntax and effects. The owner's clarification changes no implementation requirement.

See `argument@supported-harnesses@arg-22`, `argument@supported-harnesses@arg-23`, `argument@supported-harnesses@arg-24`, `argument@supported-harnesses@arg-25`.
Shape in Harvest of slice 8 and What is already decided in slice 2.

### Read each tree's own installed definitions `##historical-agent-configuration`

Session proposal in L49. Owner response in L50. State — approved at the L64 checkpoint.
A tip bundle could invalidate a correct older citation. L52 identifies the existing rename regression. Separate currency checking from reference resolution.

See `argument@supported-harnesses@arg-26`, `argument@supported-harnesses@arg-27`.
Shape in Decided design of slice 3.

## Arguments

### One project serves several harnesses `##arg-1`

Transcript 1, L1. The owner proposes shared filenames and directory links, selecting native workflows by manifest.

`thread@supported-harnesses@supported-harnesses`, `thread@supported-harnesses@common-instructions`, `thread@supported-harnesses@shared-skills`, `thread@supported-harnesses@shared-agents`, `thread@supported-harnesses@harness-workflows`, `thread@supported-harnesses@primer-loading`.

### Discovery depends on scope and other files `##arg-2`

Transcript 1, L5. The session wrote “the presence of a `CLAUDE.md`, .claude/CLAUDE.md **or `CLAUDE.local.md`**”

`thread@supported-harnesses@common-instructions`, `thread@supported-harnesses@primer-loading`, `thread@supported-harnesses@machine-local-instructions`.

### Agent definitions differ `##arg-3`

Transcript 1, L5. The session wrote “TOML files, whereas Claude agents are Markdown files with YAML front matter.”

`thread@supported-harnesses@shared-skills`, `thread@supported-harnesses@shared-agents`.

### Inlining exceeds the measured allowance `##arg-4`

Transcript 1, L5. The session wrote “The primer exceeds it independently.”

`thread@supported-harnesses@primer-loading`, `thread@supported-harnesses@generated-instructions`.

### Scope must survive changes of membership `##arg-5`

Transcript 1, L6. The owner wants each combination maintained and a new harness admitted only when the owner starts a session asking to add it, per `goal@the-owner-decides`.

`thread@supported-harnesses@supported-harnesses`.

### An additional read has a cost `##arg-6`

Transcript 1, L6. The owner suggests concatenation to reduce reads and trigger overhead. Reviewers seldom need the whole change procedure.

`thread@supported-harnesses@primer-loading`, `thread@supported-harnesses@generated-instructions`, `thread@supported-harnesses@skill-composition`, `thread@supported-harnesses@subagent-instructions`, `thread@supported-harnesses@instruction-economy`.

### Composition moves work to install time `##arg-7`

Transcript 1, L9. The session wrote “assembling documents from both shipped and project-owned sources”

`thread@supported-harnesses@generated-instructions`, `thread@supported-harnesses@skill-composition`.

### Extensions can supply trigger metadata `##arg-8`

Transcript 1, L10. The owner accepts the goals and interim read and proposes extending descriptions.

`thread@supported-harnesses@supported-harnesses`, `thread@supported-harnesses@primer-loading`, `thread@supported-harnesses@skill-composition`, `thread@supported-harnesses@instruction-economy`.

### Machine facts need a durable home `##arg-9`

Transcript 1, L15. The owner wants a neutral path outside Cargo cleanup and notes frequent changes to transcript metadata.

`thread@supported-harnesses@machine-local-instructions`, `thread@supported-harnesses@transcript-access`.

### A linked worktree lacks local facts `##arg-10`

Transcript 1, L17. The session wrote “An explicit read needs to resolve the main worktree's root, irrespective of where the session starts.”

`thread@supported-harnesses@machine-local-instructions`.

### Three failures motivate evidence review `##arg-11`

Transcript 1, L18. The owner wants to catch forgotten obligations, inaccurate attribution or invention, and actions that should have been disclosed.

`thread@supported-harnesses@transcript-access`, `thread@supported-harnesses@transcript-model`, `thread@supported-harnesses@transcript-completeness`, `thread@supported-harnesses@compaction-recovery`.

### A reviewer must see unresolved work in order `##arg-12`

Transcript 1, L21. The session wrote “Findings, unresolved questions, decisions, reports and their chronology”

`thread@supported-harnesses@transcript-access`, `thread@supported-harnesses@transcript-model`, `thread@supported-harnesses@transcript-completeness`.

### Recovery needs its own investigation `##arg-13`

Transcript 1, L22. The owner endorses the evidence requirements and parks recovery. Observations about compaction are indirect.

`thread@supported-harnesses@transcript-access`, `thread@supported-harnesses@transcript-model`, `thread@supported-harnesses@transcript-completeness`, `thread@supported-harnesses@compaction-recovery`.

### Ordinary actions need autonomy `##arg-14`

Transcript 1, L29. The owner assumes a capable main session and little intervention. A shared ignored location could still serve linked worktrees.

`thread@supported-harnesses@main-session-model`, `thread@supported-harnesses@routine-tool-permissions`, `thread@supported-harnesses@delegated-verification`, `thread@supported-harnesses@worktree-location`.

### The pool can afford another ignore rule `##arg-15`

Transcript 1, L33. The owner accepts relocation and clarifies that the existing verification rules stand.

`thread@supported-harnesses@main-session-model`, `thread@supported-harnesses@routine-tool-permissions`, `thread@supported-harnesses@delegated-verification`, `thread@supported-harnesses@worktree-location`.

### The floor is methodological `##arg-16`

Transcript 1, L35. The owner would preserve native speedups, require skills and independent dispatch, and rely on role instructions.

`thread@supported-harnesses@harness-workflows`, `thread@supported-harnesses@methodological-equivalence`, `thread@supported-harnesses@baseline-capabilities`, `thread@supported-harnesses@nested-dispatch`, `thread@supported-harnesses@tool-restrictions`, `thread@supported-harnesses@independent-context`.

### Nested dispatch can be avoided `##arg-17`

Transcript 1, L37. The session wrote “The workflow accommodates it, but I haven't found an activity that fundamentally requires it.”

`thread@supported-harnesses@baseline-capabilities`, `thread@supported-harnesses@nested-dispatch`, `thread@supported-harnesses@tool-restrictions`, `thread@supported-harnesses@independent-context`, `thread@supported-harnesses@primer-location`, `thread@supported-harnesses@symlink-management`.

### A shared representation opens authoring to projects `##arg-18`

Transcript 1, L38. The owner accepts the primer location and proposes a model, comment and fragment support, and extensions to reviewer briefs.

`thread@supported-harnesses@shared-agents`, `thread@supported-harnesses@generated-instructions`, `thread@supported-harnesses@skill-composition`, `thread@supported-harnesses@primer-location`, `thread@supported-harnesses@agent-skills-model`, `thread@supported-harnesses@source-and-installation`, `thread@supported-harnesses@agent-composition`.

### A renderer can serve several consumers `##arg-19`

Transcript 1, L40. The session wrote “Representation, parsing, composition, assembly and rendering of agent configuration”

`thread@supported-harnesses@shared-agents`, `thread@supported-harnesses@agent-skills-model`, `thread@supported-harnesses@source-and-installation`, `thread@supported-harnesses@public-bundling-library`, `thread@supported-harnesses@project-owned-skills`, `thread@supported-harnesses@agent-composition`, `thread@supported-harnesses@source-provenance`.

### One authoring tree avoids later moves `##arg-20`

Transcript 1, L41. The owner favours assembly even without comments, accepts the checker direction and wants reuse kept possible.
At the time the owner reported being the only consumer and having no projects using
.agents. That lowered the initial cost of mandatory assembly. It gives no installer
permission to replace an occupied destination.

`thread@supported-harnesses@common-instructions`, `thread@supported-harnesses@shared-agents`, `thread@supported-harnesses@generated-instructions`, `thread@supported-harnesses@skill-composition`, `thread@supported-harnesses@machine-local-instructions`, `thread@supported-harnesses@source-and-installation`, `thread@supported-harnesses@public-bundling-library`, `thread@supported-harnesses@project-owned-skills`, `thread@supported-harnesses@agent-composition`, `thread@supported-harnesses@source-provenance`.

### One ownership rule simplifies initial and later installs `##arg-21`

Transcript 1, L43. The session wrote “requiring assembly is stronger than my initial argument for supporting both forms”

`thread@supported-harnesses@shared-skills`, `thread@supported-harnesses@symlink-management`, `thread@supported-harnesses@project-owned-skills`, `thread@supported-harnesses@generated-ownership`, `thread@supported-harnesses@bundler-boundary`.

### The adopter runs the binary `##arg-22`

Transcript 1, L44. The owner agrees on ownership and one crate. The adopter needs no Rust build script.

`thread@supported-harnesses@shared-skills`, `thread@supported-harnesses@generated-instructions`, `thread@supported-harnesses@symlink-management`, `thread@supported-harnesses@agent-skills-model`, `thread@supported-harnesses@public-bundling-library`, `thread@supported-harnesses@project-owned-skills`, `thread@supported-harnesses@generated-ownership`, `thread@supported-harnesses@bundler-boundary`, `thread@supported-harnesses@authoring-interface`.

### Local authorship and distribution are distinct `##arg-23`

Transcript 1, L45. The session wrote “Only the first is required for our current work.”

`thread@supported-harnesses@agent-skills-model`, `thread@supported-harnesses@public-bundling-library`, `thread@supported-harnesses@bundler-boundary`, `thread@supported-harnesses@authoring-interface`.

### The distinction governs compatibility `##arg-24`

Transcript 1, L46. The owner confirms the revised public boundary without changing the implementation.

`thread@supported-harnesses@agent-skills-model`, `thread@supported-harnesses@public-bundling-library`, `thread@supported-harnesses@authoring-interface`.

### Reuse does not require public stability `##arg-25`

Transcript 1, L49. The session wrote “Only the commitment to maintain a public Rust API is deferred.”

`thread@supported-harnesses@agent-skills-model`, `thread@supported-harnesses@public-bundling-library`, `thread@supported-harnesses@authoring-interface`.

### Historical checks deserve separate attention `##arg-26`

Transcript 1, L50. The owner agrees with preserving historical agent configuration and flags difficulty.

`thread@supported-harnesses@historical-agent-configuration`.

### A snapshot already supplies its installed files `##arg-27`

Transcript 1, L52. The session wrote “The new architecture should preserve this separation”

`thread@supported-harnesses@historical-agent-configuration`.

### Grounding already searches for applicable decisions `##arg-28`

Transcript 1, L61–L62. The owner questions whether comments can carry local traps and
points out that design heads are already searched before bounded work. The session proposes
D1 for `thread@supported-harnesses@common-instructions` and
`thread@supported-harnesses@generated-instructions`. The owner accepted D1 in L64.
