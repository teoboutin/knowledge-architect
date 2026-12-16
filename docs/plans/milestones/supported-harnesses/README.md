# One project can use Claude Code, Codex or both

## Status and audience

This milestone guides the sessions that implement and review the work. Start with the
[deliberation](deliberation.md) and the [discussion](transcripts/1.txt). The single session opens
with “hey, this is a project I develop to provide methodologies and documentation framework for
developing Rust projects with heavy agentic assistance.” L numbers identify messages in that
extract. The owner accepted this transcript format in L58.

A design home prevails unless the relevant “What is already decided” section names its reversal
or rewrite. Names used below are defined here or exist in the project. Follow
`skill@knowledge-architect-plan-execution@working-a-slice` where the owner's word is pending.
The milestone leaves under `skill@knowledge-architect-plan-execution@plan-document-leaves`.

The commit “[plans, check, worktree-pool] One project can use Claude Code, Codex or both”
closes the issues on configuring several providers, housing developer contracts, creating
projects in scratch and worktrees under protected Git metadata. Its parent holds the
original observations.

## How the work is done

Read `skill@knowledge-architect-plan-execution@working-a-slice` whole before each slice.
Merge each slice on its own branch before starting the next. Keep every intermediate release
usable under Claude. Hold back the declaration of Codex support until the complete workflow
passes the final slice. Where the tip checker would invalidate an earlier tree of the branch,
join the new requirement and all the repairs in the first commit that the branch retains,
per `primer@branch-commits`. Keep preparatory moves on earlier branches where necessary.

Use mock projects for installer and checker behaviour, existing session evidence for transcript
readers and direct probes for harness mechanics. Keep private sessions out of fixtures.
`design@agent-skills@synthetic-evidence-not-built` governs every slice.

## Names

- A harness is the program running a session. The manifest key is `[agents] harness`.
- Source is what an author edits. An assembled definition has the project's additions and the
  shared text it uses. A rendering is one representation installed for a harness.
- A snapshot is one working tree, staged tree or commit's own paths and bytes.
- The principal checkout is the main worktree of a clone. Its linked worktrees share the pool.
- A backend reads one harness's history. An event records an occurrence and its provenance.
- The bundle is the versioned content that `agent-skills` embeds for the binary.

## What the work is

A project should be able to start a design discussion in one harness, implement it in another
and review the whole branch without losing the owner's words. It maintains one set of instructions.
The first supported harnesses are Claude Code and Codex. The owner initiates additions. Each
addition preserves every existing combination. Only completed support enters the list in the
root design home. Subsequent additions change that list.

Today `resolve_agents` in `path@model@src/manifest.rs` admits Claude alone or no harness.
`install_into` in `path@check@src/agents.rs` works with a bundle of installed paths. The project
extends it with separate skills. `read_project` in `path@transcript@src/command.rs` consumes
Claude history. The slices below separate what a project writes from how a harness receives it,
then demonstrate support across installation, execution and evidence.

Separate work retains the public bundler use case in
`issue@knowledge-architect@the-skill-bundling-passes-are-tied-to-this-project-s-skills`.
`issue@agent-skills@recovering-context-after-compaction` owns recovery. Broad condensation
and the redesign of subagent startup context remain outside this milestone. Changing or
removing a shipped instruction stays with `issue@agent-skills@patching-an-installed-skill`.

## What is already decided

`goal@supported-agent-harnesses`, `goal@serves-one-kind-of-project` and `goal@the-owner-decides`
settle scope. `goal@agents-get-a-complete-workflow` supplies the activities.
`design@agent-skills@main-session-model` and `design@agent-skills@routine-tool-permissions`
state the working assumptions. Keep `design@agent-skills@at-least-one-independent-verification`.
The [record search](search/discussion-1.txt) covers the whole discussion. Slice specs assign
the affected decisions and their citing texts to the change that replaces each assumption.

## Criteria

### The same obligations hold in every supported combination `##same-obligations`

Binding under `goal@supported-agent-harnesses`. Met by the end-to-end checks of the last slice,
including the path without saved workflows. The duration of two methods may differ.

### A project can find and repair the source of a finding `##repair-at-source`

Binding under `goal@adoption-is-easy`. Assembly preserves source locations through inclusion
and extension. One defective fragment leads back to one edit even if many files include it.

### A tool preserves authored content `##preserve-authorship`

Binding under `principle@a-tool-s-writes-lose-nothing-the-project-wrote`. Initial adoption
preserves existing files. Subsequent writes have explicit ownership and a complete preflight.

### Historical evidence survives a change of harness `##evidence-survives`

Binding under `goal@the-owner-decides` and `design@model@installed-entities-from-the-tree`.
Resolve a citation in its own tree. Identify who supplied a statement and show gaps in the
record before a reviewer draws a conclusion.

## New names, in one place

```text
crates/agent-skills-model/Cargo.toml  knowledge-architect-agent-skills-model (internal library)
knowledge-architect.toml              codex in [agents] harness
.knowledge-architect/                 authoring tree, installed PRIMER.md, ignored local.md
.knowledge-architect/worktrees/       ignored features/, slots/ and scratch/
.agents/skills/ and .agents/agents/   generated Markdown definitions
.codex/agents/                        generated project agent TOML
AGENTS.md                             generated root instructions
```

## Decided design

### Support is measured by what agents can do

The baseline is discovery of project instructions, skill activation, independent subagents,
file and shell operations, delivery of results and enough history to review the work. A main
session can arrange the dispatches itself. Require equivalent checks and evidence. Requiring
identical orchestration would discard the advantage of Claude workflows. A harness may
supply native optimisations. No guarantee depends on nested dispatch, a named agent type,
a particular tool allowlist, native worktrees, Markdown imports or selectable model tiers.

### One authoritative source serves each use

The project edits sources and commits their generated outputs. Installation and currency
use the pinned bundle. Historical checks consume installed snapshots. Transcript readers
preserve the distinction between an owner's words, an agent's claims and injected context.
The slices state which mechanisms uphold each part of that contract.

### D1 — Remove the dependency on scoped instruction files

The initial common filename proposal covered every Component. The owner questioned the
need for scoped files in L61 and pointed to grounding and record search in L62. That search
precedes selection of the bounded path. A second index of the same rules would drift.
Apply this revision across slices 2, 3, 7 and 8. Slice 7 gives the migration by kind of text.
The search record predates this proposal. Its scoped-file verdict is reconsidered there.

## Mapping tables

| Thread | Shape | Where to carry it |
| --- | --- | --- |
| `thread@supported-harnesses@supported-harnesses` | Keep membership in design | the milestone |
| `thread@supported-harnesses@common-instructions` | Use AGENTS.md at the root | slice 7 |
| `thread@supported-harnesses@shared-skills` | Install a single Markdown skill tree | slice 8 |
| `thread@supported-harnesses@shared-agents` | Render one agent definition in each native form | slice 7 |
| `thread@supported-harnesses@harness-workflows` | Keep shared procedures available without native workflows | slice 7 |
| `thread@supported-harnesses@primer-loading` | Use an explicit primer read | slice 7 |
| `thread@supported-harnesses@generated-instructions` | Generate the root file from project sources | slice 2 |
| `thread@supported-harnesses@skill-composition` | Extend the trigger and body together | slice 2 |
| `thread@supported-harnesses@subagent-instructions` | Revisit startup text for specialised agents | Later consequences |
| `thread@supported-harnesses@instruction-economy` | Leave broad condensation for its own pass | Later consequences |
| `thread@supported-harnesses@machine-local-instructions` | Read local facts from the principal checkout | slice 7 |
| `thread@supported-harnesses@transcript-access` | Compare official history interfaces against real evidence | slice 6 |
| `thread@supported-harnesses@transcript-model` | Put harness readers behind common queries | slice 5 |
| `thread@supported-harnesses@transcript-completeness` | Expose gaps and distinguish requests from outcomes | slice 6 |
| `thread@supported-harnesses@compaction-recovery` | Keep live recovery separate | Later consequences |
| `thread@supported-harnesses@main-session-model` | Assume a frontier-tier main session | the milestone |
| `thread@supported-harnesses@routine-tool-permissions` | Allow routine tools to work autonomously | slice 4 |
| `thread@supported-harnesses@delegated-verification` | Keep independent verification | the milestone |
| `thread@supported-harnesses@worktree-location` | Use one ignored pool in the principal checkout | slice 4 |
| `thread@supported-harnesses@methodological-equivalence` | Measure support by methodology | the milestone |
| `thread@supported-harnesses@baseline-capabilities` | Require the operations that carry the workflow | the milestone |
| `thread@supported-harnesses@nested-dispatch` | Permit single-level orchestration | slice 7 |
| `thread@supported-harnesses@tool-restrictions` | Specify scope independently of permission flags | slice 7 |
| `thread@supported-harnesses@independent-context` | Reviewers start without the parent discussion | slice 7 |
| `thread@supported-harnesses@primer-location` | Install the primer in the neutral project directory | slice 7 |
| `thread@supported-harnesses@symlink-management` | Installer creates links and checker verifies them | slice 8 |
| `thread@supported-harnesses@agent-skills-model` | Introduce one reusable internal crate | slice 1 |
| `thread@supported-harnesses@source-and-installation` | Distinguish source, assembled and installed forms | slice 3 |
| `thread@supported-harnesses@public-bundling-library` | Defer a supported Rust API | Later consequences |
| `thread@supported-harnesses@project-owned-skills` | Require assembly for local skills | slice 2 |
| `thread@supported-harnesses@agent-composition` | Allow additive reviewer briefs | slice 2 |
| `thread@supported-harnesses@source-provenance` | Preserve source locations through assembly | slice 2 |
| `thread@supported-harnesses@generated-ownership` | Define every managed destination | slice 8 |
| `thread@supported-harnesses@bundler-boundary` | Keep bundling and the model together | slice 1 |
| `thread@supported-harnesses@authoring-interface` | Cover the authoring format in the consumer interface | slice 8 |
| `thread@supported-harnesses@historical-agent-configuration` | Read each tree's own installed definitions | slice 3 |


| Manifest | Shared installation | Claude integration | Codex integration |
| --- | --- | --- | --- |
| Table absent | Yes | Yes | No |
| Table present without harness | Invalid, even with a link option | No writes | No writes |
| Empty list | No | No | No |
| Claude alone | Yes | Yes | No |
| Codex alone | Yes | No | Yes |
| Both, in either order | Once | Yes | Yes |

Unknown values are findings. A project declaring no harness keeps checker-only use.
Transcript discovery remains independent of this table.

## Losing alternatives

A new goal per harness would make the project change its scope whenever it accepts another
implementation. An exclusive selector would exclude mixed projects. The choice of public
library API was superseded by the distinction between a project that invokes the binary and
one that distributes its own bundle. See the [arguments](deliberation.md) for the other rivals.

## Readings

Record harness mechanics and the versions probed in the implementing Component's grounding
home. Verify the readings again at the corresponding slice. AGENTS.md describes project
instructions. Agent Skills describes skill directories and SKILL.md. Neither supplies a
portable subagent definition. The source and delivery slices give the readings that depend on this.

## Premortem

| Failure after adoption | Thread | Disposition |
| --- | --- | --- |
| A source edit vanishes when a destination is refreshed | #generated-ownership | The installer slice tests collision refusal and clean reruns |
| A second rendering defines an entity twice | #historical-agent-configuration | The snapshot slice tests one definition per logical entity |
| A trigger introduced locally disappears during composition | #skill-composition | The source slice checks the composed description |
| A session cannot search the record without a Claude script | #harness-workflows | The delivery slice must provide the brief without that script |
| A reviewer treats incomplete evidence as a clean review | #transcript-completeness | The reader and adoption slices require visible gaps |
| A feature lease points at another pool | #worktree-location | The pool slice tests calls from both roots |
| A unique trap disappears with a scoped file | #common-instructions | Slice 7 accounts for each paragraph before slice 8 removes a file |

## Acceptance criteria

The failures above distinguish unfinished implementation by tests in the named slices.
No result of those tests alone would invalidate the owner's decision to support both harnesses.

## Implementation sequence

1. [Extract the shared configuration model](configuration-model/README.md). Isolate byte changes in the bundle.
2. [Assemble project sources](project-sources/README.md). Isolate composition and provenance errors.
3. [Read installed snapshots](installed-snapshots/README.md). Isolate errors of identity and historical resolution.
4. [Relocate working files](shared-pool/README.md). Isolate lease and path errors.
5. [Unify transcript evidence](transcript-evidence/README.md). Isolate changes to Claude output.
6. [Read Codex history](codex-history/README.md). Isolate discovery and provenance errors.
7. [Deliver the workflow on both harnesses](workflow-delivery/README.md). Isolate rendering and orchestration errors.
8. [Adopt and verify the complete installation](project-adoption/README.md). Isolate ownership and migration failures.

## Order rationale

Prove the old bundle first so the next slice can attribute changes to composition.
Composition gives the snapshot reader its inputs. Establish snapshot identity before relocating
the trees that supply them. The pool gives history discovery both locations to match. Stabilise
Claude output before adding Codex. The review instructions need the evidence contract before
they can describe what a reviewer can establish. Render every destination before enabling the
installer that owns it.

## Defaults awaiting the owner

None. The owner approved D1 through D4 and the plan in transcript 1, L64.

## Harvest

The last slice records the supported list and capability floor in the root design home,
and the integration matrix in the checker design. Each slice records its own decisions and
their rivals at its harvest. Preserve the existing goal wording. The [deliberation](deliberation.md)
maps the discussion threads to the relevant slices.

## Later consequences

`issue@agent-skills@recovering-context-after-compaction` carries live recovery.
Before reducing startup text, establish which rules each role relies on.

A future harness must demonstrate every activity on its own and in combination with each
supported subset. Reopen public library commitments when an external bundler needs them.
`issue@agent-skills@instruction-economy-across-the-installed-suite` carries wording,
duplication and inlining. `issue@agent-skills@startup-instructions-by-role` carries the
separate question of when each role needs the instructions.
