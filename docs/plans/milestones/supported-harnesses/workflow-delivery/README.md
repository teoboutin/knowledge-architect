# Slice 7 — Deliver the same workflow through both harnesses

Read `milestone@plans@supported-harnesses` first. Follow its “How the work is done”.

## Builds

1. Produce a comparison of rendered and authored instructions for the Claude fixture.
   Account for every tool name, project path, workflow invocation, model selector and
   dispatch requirement in the primer, skills, agents and project additions. Keep the
   builder's Claude defaults live while the other rendering is exercised in fixtures.
2. Render both agent formats from the same assembled definitions. Preserve the role, brief,
   description and project additions. Validate metadata and serialisation against actual
   harness discovery. Test a multiline brief containing quotes, links and code fences.
3. Extract each saved workflow's briefs and required operations into shared source. Render
   them into the Claude scripts and into a shared procedure for sessions without that tool.
   Keep the coherent unit of a pass, its deterministic counts and its report verification.
4. Update primer delivery, local reads and removal of scoped requirements, development grounding, project setup,
   review, retrospective intake and the agentic-workflow audit. Add tool evidence to the
   transcript review procedure while keeping it out of committed plan extracts.
   Verify the rendered text against the source before the final activation.

## Claims

- Load one fixture through each harness's discovery mechanism. Inspect the model-visible
  instructions and selected agent definition without asking a model to perform the workflow.
  Removing the primer read, dropping the local path or escaping a multiline string wrongly
  must fail the corresponding comparison.
- Render a record search and each audit axis with native execution off. Check the names,
  input and output contracts, worktree allocation, calibration, retries, verification and
  brief contents against the native path. Remove the Claude directory in the Codex fixture.
  A procedure that still opens a saved script by that path must fail.
- Put a successful unreported tool call, a failed call and an unverified claim in separate
  reader fixtures. Verify the review extraction distinguishes them. Omit tool results in
  the negative control. A reviewer's clean conclusion cannot be tested by scripting a model.
- Expand all instructions with a project extension. Compare every extra instruction against
  the shipped body. Mutate the renderer to duplicate one extension and require a failure.

## Fixtures

Use a mixed project with one named reviewer, one review axis with no custom definition,
a separately launched re-check, the four saved scripts in the bundle and a Component
below a nested directory. Probe the actual Claude and Codex mechanics on disposable text.
A branch with a changed reviewer must use that branch's assembled definition.

## Audit subjects

Read the shipped text through the source viewer and the installed copies. Check
https://agents.md/, https://code.claude.com/docs/en/memory,
https://code.claude.com/docs/en/sub-agents, https://code.claude.com/docs/en/workflows,
https://learn.chatgpt.com/docs/agent-configuration/agents-md,
https://learn.chatgpt.com/docs/build-skills and https://learn.chatgpt.com/docs/agent-configuration/subagents.
Record each version and direct probe in the grounding home. Probe instruction discovery
both at the root and within a Component and check the effect of a local Claude file.

## Fails alone on

A discovered reviewer sees the wrong brief, or a required procedure needs a Claude script
when running from the Codex-only fixture.

## Premises that expire

An explicit primer read remains necessary while imports and instruction budgets differ.
Reconsider startup delivery only with evidence from every supported harness. Keep independent
reviewer context when consolidating repeated wording.

## What is already decided

Rewrite `design@agent-skills@primer-limit` for explicit delivery and
`design@agent-skills@local-file-machine-facts` and `design@agent-skills@local-file-one-per-main-checkout`
for the neutral path. Keep the eligibility test for machine facts. Revisit
`design@agent-skills@knowledge-table-home` and `design@agent-skills@project-text-restates-no-installed-instruction`
in the configuration skill, development instructions, primer and project files.

Rewrite `design@agent-skills@fallback-dispatch-line` and
`design@agent-skills@audit-axis-runs-a-workflow` so each mechanism receives the same
procedure. Adjust `design@agent-skills@workflow-axis-corpus`,
`design@agent-skills@reviewer-judges-the-installed-copy`, `design@agent-skills@development-skill`
and `design@agent-skills@intake-skill-home` for source attribution and composed bodies.
Keep the scratch-only role rule of `design@agent-skills@agents-write-in-scratch` across
different grant formats. Review `design@agent-skills@no-question-watches-the-primer-delivery`
against the new read. A new standing question needs evidence of a recurring lapse.

### Revisit the old portability arguments

Separate the audit of instruction delivery from workspace setup and development so each
reviewer can read the subject. Recheck the five cases against actual delivery. Shared
fragments can serve several renderers. The workflow audit covers the text a session receives.
Manual dispatch must work with no saved script installed. A hook alone cannot supply
instructions across the supported set. Keep `instructions` as the role of the root text.
At re-entry before writing, point to the existing knowledge placement rule. Repeated slips
justify checking that read before proposing another gate. Keep one-time setup in setup
instructions and give creation and ignore checks one list of required paths.

### Decisions to check at harvest

Revisit each premise below. Retain the rule wherever the reason still holds. Numbers name
current citing files to check alongside the decision. A dash means no other literal citation
in the scanned Markdown outside issue records and indexes. Repeat the lookup at execution.

| Record | Change to assess | Sites |
| --- | --- | --- |
| `design@agent-skills@agents-write-in-scratch` | Codex without a tool list cannot promise named Write, Edit and Bash grants to every agent. Preserve the body restrictions and mutation exception. | 16 |
| `design@agent-skills@reviewer-judges-the-installed-copy` | The head names CLAUDE.md and cargo x skill for review and repair. Project sources and Codex renderings need access to their own reasons and source locations while judging each delivered host. | 2, 4, 18, 19 |
| `design@agent-skills@fallback-dispatch-line` | The Claude-only fallback expects an agent to dispatch searchers itself. A harness lacking nested dispatch needs the main session to carry the search and use the same prompt source. | 16, 22 |
| `design@agent-skills@development-skill` | Adding project text inside the rendered development skill widens the separate-skill mechanism. Preserve the complete shipped procedure and additive rule. | 6 |
| `design@agent-skills@no-question-watches-the-primer-delivery` | Explicit reads replace the import premise. Reassess the ground for omitting a standing question under the new delivery. | — |
| `design@agent-skills@intake-skill-home` | Additive extensions to intake widen its separate-skill-only route. Keep intake a distinct activity. | 7, 8, 17 |
| `design@agent-skills@workflow-axis-corpus` | Audit the generated root, explicitly loaded primer, all delivered agent instructions and main checkout local.md on either harness. Replace the Claude import assumption and measurement and distinguish scoped instructions from root section identities. | 10, 21 |
| `design@agent-skills@knowledge-table-home` | Project rows now need a project source rendered into AGENTS.md instead of a project-owned CLAUDE.md. | 1, 9, 14, 17 |
| `design@agent-skills@local-file-machine-facts` | Explicit ignored local.md replaces the automatically loaded Claude file while keeping the machine fact admission test. | 3, 5, 10, 15, 18, 23 |
| `design@agent-skills@local-file-one-per-main-checkout` | The single main file survives but explicit resolution replaces ancestor loading and the pool leaves .git. | 5, 10, 18 |
| `design@agent-skills@primer-limit` | Explicit reading replaces the required import and must reach every subagent even without inherited context. | 2, 3, 11, 12, 13, 15, 16, 19, 20, 21, 24 |
| `design@agent-skills@project-text-restates-no-installed-instruction` | Project instructions now have installed renderings and project fragments so revisit the assumption that all project copies are manual. | 3, 5, 15 |

1. CLAUDE.md
2. `path@agent-skills@CLAUDE.md`
3. `path@agent-skills@content/PRIMER.md`
4. `path@agent-skills@content/agents/agent-text-reviewer.md`
5. `path@agent-skills@content/skills/agent-configuration/SKILL.md`
6. `path@agent-skills@content/skills/development/SKILL.md`
7. `path@agent-skills@content/skills/retrospective-intake/SKILL.md`
8. `path@agent-skills@content/skills/retrospective/SKILL.md`
9. `path@agent-skills@docs/design/audit-method.md`
10. `path@agent-skills@docs/design/audit-workflow-axis.md`
11. `path@agent-skills@docs/design/components.md`
12. `path@agent-skills@docs/design/design-skill-and-heads.md`
13. `path@agent-skills@docs/design/dispatching.md`
14. `path@agent-skills@docs/design/plan-documents.md`
15. `path@agent-skills@docs/design/project-configuration.md`
16. `path@agent-skills@docs/design/record-search.md`
17. `path@agent-skills@docs/design/retrospective.md`
18. `path@agent-skills@docs/design/reviews.md`
19. `path@agent-skills@docs/design/what-earns-a-record.md`
20. `path@agent-skills@docs/design/where-a-session-works.md`
21. `register@agent-skills@rejected`
22. `path@agent-skills@fragments/record-search-steps.md`
23. `path@check@docs/design/agent-configuration.md`
24. `path@knowledge-architect@docs/principles/the-checker.md`

## Decided design

### Load the right files before acting

Begin the generated root with a short explicit instruction to read the installed primer
before acting. The primer points to the optional local file in the principal checkout and
leaves Component decisions to grounding and the record search. Keep the bootstrap within the
measured default discovery budget and check for truncation with the full project body.
Do not place critical reads at the end of a long generated file.

### D1 — Account for the scoped files before retiring them

Inventory this repository with Git. The starting set has 15 Component files under crates
and tools. For each paragraph record its destination or the existing text that subsumes it
in the migration review. Check callers and citations in code as well as documentation.

| Content | Disposition | Example |
| --- | --- | --- |
| Navigation already supplied by the Component list | Drop | The git crate’s README and design links |
| Pointer to an applicable decision | Verify the record search reaches the head, then drop | The transcript classification rule |
| Local invariant or failure mode | Keep beside the implementation or test | A restore that preserves modification time can run a stale mutant |
| Cross-file design constraint | Complete the owning head if needed and check discovery on new files | A test invoking real gates runs itself |
| Instructions for an activity | Keep only missing procedure in its skill or project extension | Editing shipped skills and reviewing every fragment host |
| Fixture usage | Keep in the fixture or helper documentation | When Sandbox must stage a changed fixture |

For the gates example, `design@gates@test-gate-runs-every-binary` explains which tests
run. The module comment in `path@xtask@tests/gates_bin.rs` already explains the recursion
and points back to the scoped file. Remove that dependency. Verify a search for a new
gate test finds the constraint before assuming a comment alone covers new files.
Repeat for full and bounded work using the same pre-selection search. Use actual records
and worklist output, never a synthetic session to test obedience.

Revise `design@agent-skills@scoped-claude-restates-no-information` and the knowledge
table, development grounding, agent configuration, review and audit corpus. Preserve
`rejected@check@claude-md-in-every-component`. No blanket README section or duplicate list in a skill is needed.
Keep the current required files until activation in slice 8.

Qualify `design@agent-skills@search-runs-a-saved-workflow` and
`design@agent-skills@search-workflow-ships-installed`. Install the script for Claude and
use it when available and authorised. The shared manual route keeps the session’s worklist
commands, seed review, identical briefs, report checks and retries without the script.

### One audit protocol with two ways to run it

Revisit the respect verdicts for `design@agent-skills@one-run-pass`,
`design@agent-skills@run-counts-computed-by-the-workflow` and
`design@agent-skills@application-judge-in-workflow` alongside the general audit rule.
The script used to be the one home of the steps. Reading it by hand cannot serve a
project that never installs it. Give the ordered steps and brief templates one shared
source. Generate the manual instructions and the Claude workflow from it. Compare each
stage's inputs, delivered brief and required result on the same recorded pass.

Keep one preflight, one coordinated pass and one report. On the manual route the
coordinator handles intermediate returns without substituting its own judgement for a
verifier's. Run the application judgement separately with the same independent judge,
diff and evidence. Keep application with the session. Compute counts from structured
returns mechanically on both paths. Give the manual path a shared counting command
and compare it with the script's totals, including an empty category and a retry.
An agent counting by reading has previously returned wrong subtotals.

### Dispatch and verification

| Operation | Shared obligation | Optional implementation |
| --- | --- | --- |
| Activate a skill | Read the entire assembled skill for the activity | Harness skill command |
| Start a reviewer | New conversation without inherited deliberation, supplied brief and evidence | Named agent |
| Search records | One independent searcher per assigned directory and checked reports | Claude saved search |
| Audit a pass | Preserve the axis procedure, evidence, calibration and re-checks | Claude saved audit |
| Return work | Separate scratch space and a verifiable result | Structured return |

A main session can run the dispatches in batches when concurrency is limited. It collects
all independent results required by a pass before deciding the next step. A dispatched
worker that cannot dispatch returns the need to its coordinator. Keep at least one reviewer
blind to the conclusions of others. A re-check gets a new reviewer. Trust in routine
operations changes neither scope nor the obligation to verify a result independently.

### Evidence for review

Have the reviewer read owner exchanges and agent replies and retrieve actions with
`transcript show` using `--tools --full` in private scratch. Compare result evidence with
what the owner was due to hear. Distinguish an unsupported claim, an overstatement and a
missing outcome. Quote the source of a finding. When delivery or success cannot be established,
report the limit. A log alone cannot prove a message was displayed. Retain the planning
extract's separate redaction and privacy rules.

## Harvest

Put the operation-based instructions in the bundle and the reasons in the agent-skills
design. Record the capability matrix, source of briefs, explicit reads, scoped contract
home and review evidence. Map `thread@supported-harnesses@harness-workflows`,
`thread@supported-harnesses@independent-context` and `thread@supported-harnesses@primer-loading`
to their corresponding sections here. Switch live paths with the adoption slice.
