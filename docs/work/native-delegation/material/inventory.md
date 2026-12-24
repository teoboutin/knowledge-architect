# Inventory of the project's own worker orchestration

Revision: main at 5e0b63a21, 2026-12-22. Labels: **[O]** observed in code/tests/record text, **[R]** reported by
the record, **[I]** inferred. No worker was launched and no test was run. No recommendation is made.

## 0. Status facts that frame the discussion

- [O] The subsystem is **unreleased**. `crates/` at v0.12.0 (14 Dec 2026) has no agents/execution/orchestration/
  harnesses/journal/local-state. First commit is dab37728f (17 Dec 2026). The managed worker entries sit under
  "Next release" (CHANGELOG.md:151-155). `worktree-pool` and `transcript` were already in v0.12.0.
- [O] v0.12.0 shipped 18 native Claude agent definitions (frontmatter `name`, `description`, `tools`) and 4 saved
  workflows; crates/create/src/setup/fingerprints.rs:12-134 still recognises them for migration.
- [O] The question is already open: `former issue orchestration-ownership (orchestration)`. "The owner deferred the question
  while we worked on knowledge. No goal has been withdrawn."
- [O] None of the 19 `tag:implementation-gap` headings (`klarch show 'register@*@design' --tag implementation-gap`)
  lies in these components. Their limits are stated in prose or issues, so a tag search understates them. The
  relevant ones elsewhere: partitions (query) and MCP bounded answers (methodology).

## 1. Responsibility map

### Counting method
`count.py` in this directory: physical lines (blank and comment included) of tracked `.rs`. "Unit" = files named
tests.rs / *_tests.rs / under a src tests/ dir / test_support.rs, plus items under an inline `#[cfg(test)]`.
"Integration" = a crate's top-level tests/. worktree-pool's src/pool/placement.rs (403) is a cfg(test) module the
script misses; corrected by hand below. The one `#[test]` in execution scope.rs (~18 lines) is counted as production.

| Part | Operations | Prod | Unit | Integration |
| --- | --- | ---: | ---: | ---: |
| execution | SQLite checkpoints, attempts, claims, capacity, cancel; Linux runner, systemd scope, capture, lease binding, reconcile | 2076 | 1166 | see ground.rs |
| agents | Worker request/prompt, reply contract, events, output files, supplements, process supervisor, sign-in probe | 984 | 557 | |
| harnesses/claude | `claude -p` command, stream decoder | 259 | 657 | |
| harnesses/codex | `codex exec` command, stream decoder | 234 | 347 | |
| orchestration | Batch driver, collect, follow-up, replace, worksheet, coordinator, journal helper; legacy reader (186 of it) | 1112 | 790 | |
| cli operation.rs + operation/ | start show inspect wait list continue recover cancel capacity; role lookup; internal runner; journal offer | 1193 | 0 | ground.rs:118-672, ~555 |
| **Subtotal: exists only to run managed workers** | | **5858** | **3517** | **~555** |
| journal | Append/select/search observations | 598 | 213 | ground.rs:673-1051, ~380 |
| cli journal.rs + journal/ | list search show note transcript export | 596 | 0 | |
| cli capture.rs | Records request/response of lookups and launches | 124 | 0 | |
| local-state | Clone-shared location, content-addressed artifacts | 364 | 359 | |
| cli workflow* + stdio | MCP server, schema, pages | 521 | 111 | mcp.rs 78 + support 99 |
| methodology delivery.rs | Pages/cursors, used by MCP only | 254 | 163 | |
| transcript live.rs | Native source position, prefix, tail | 345 | 149 | |
| query partition.rs | Register partitions | 315 | 357 | ground.rs:90-115 |
| worktree-pool (whole) | take release list prune feature | 2657 | 2484 | 144 + testing/worktree.rs 318 |
| - of which feature.rs | feature worktrees | 323 | 304 | |

Records: 1606 lines of Markdown under docs/ of execution, agents, harnesses, orchestration, journal, local-state.
ground.rs lines 1-89 are fixtures shared by all three groups.

### Cargo edges (workspace only)

| Crate | Depends on | Depended on by |
| --- | --- | --- |
| execution | agents, local-state, worktree-pool | orchestration, cli |
| agents | none | execution, orchestration, claude, codex, cli |
| claude / codex | agents | cli |
| orchestration | agents, execution, local-state, git, worktree-pool | cli |
| journal | local-state | cli; testing (dev) |
| local-state | git | execution, orchestration, journal, cli |
| worktree-pool | git | execution, orchestration, cli |
| transcript | git | cli; testing (dev); xtask includes its files by `#[path]` |
| cli | all of the above and more | testing (dev), xtask, every adopter's maintenance crate |

External weight: bundled SQLite (`rusqlite`) is used by execution, orchestration (legacy.rs only) **and journal**.
Dropping managed workers alone therefore leaves the bundled SQLite build in every adopter's binary; dropping the
journal as well removes it.

### What would lose its last consumer if workers ran only as native subagents

- **No remaining consumer:** execution, agents, claude, codex, orchestration, cli operation*, the `operation_*` MCP
  tools, hidden `internal-worker`/`internal-check`; worktree-pool's typed `lease`, `release_take`, `worker_leases`
  (execution/src/supervision/checkout.rs:6) and `active_leases` (orchestration/legacy.rs); the KLARCH_* boundary
  variables; journal `WorkerEvent`; the live-worker half of `[agents] harness`.
- **Other consumers remain:**
  - journal: main-session notes, `journal transcript`, `journal export`, and automatic capture of every
    show/id/issues/tripwires/anchors/partition call (cli/mod.rs:546-616). It is not hook-driven: `.claude/settings.json`
    holds only `env.SHELLOPTS`.
  - local-state: through journal alone.
  - transcript live.rs: `journal transcript/export` (cli/journal/native.rs) as well as `operation inspect`.
  - MCP server, stdio, delivery.rs: the six `journal_*` tools remain (schema.rs); on non-Linux they are already the
    only ones.
  - worktree-pool: `worktree feature` (AGENTS.md "Before editing") and manual `worktree take/release` (guide.md:241-246,
    CLI README:81). feature.rs uses Pool, unrecorded, target_rule and output, not take. A native subagent needing an
    isolated revision could use `take` by hand; it then loses the automatic release.
  - query partition: `klarch partition` stands alone and starts no worker.
  - methodology roles: needed under either route.
- `[agents] harness`: today its live effects are the enabled-worker check (operation/workers.rs:23) and the retired
  installed-suite reading (model/manifest.rs `installed_suite`). It could select install targets [I].

## 2. Capability table

| Capability | Where | Subject | Status and known limits |
| --- | --- | --- | --- |
| Start | cli/operation.rs, orchestration `Batch::start`, operation/processes.rs | `former design operation-host (cli)`, `former design independent-investigations (orchestration)` | Real. Linux only. Purposes are search and review only: no implementer purpose, and no path from a worker's checkout to a branch. |
| Role + assignment assembly | operation.rs `committed_role`; agents/lib.rs `prompt` | `former design review-scope (orchestration)`, `former design worker-conditions (agents)` | Real. Role is read from the *subject commit*, not the working tree. Dispatcher may not know what was added (`visibility-of-investigator-context`). |
| Preview / fingerprint | operation.rs, `--expect` | `former design operation-host (cli)` | Real. SHA-256 over purpose, limit, journal choice, jobs, input digests. Journal cutoff excluded by design. Size of the diff a reviewer must read is not estimated (`review-input-can-exceed-a-workers-context`). |
| Leased checkout | execution/supervision/checkout.rs, worktree-pool | `former design attempt-lease (execution)`, `design@worktree-pool@slot-lease` | Real, exact commit, warm target. Uncommitted work is invisible to the worker. Interrupted allocation needs a person to check Git before release. |
| Concurrency cap | execution/capacity.rs | `former design worker-capacity (execution)` | Real, atomic across the clone, default 20 ("an owner preference"). Counts managed workers only. |
| Continuation | orchestration `follow_up`/`replace`; adapters `--resume`, `exec resume` | `former design conversation-order (execution)` | Real. New checkout and scratch, optional new revision, selected files carried. Harness and model cannot change; preparation is not repeated. |
| Recovery | `coordinate`, `supervision::reconcile` | `former design coordinator-recovery (orchestration)`, `former design conditional-launch (execution)` | Real, tested with killed coordinators and runners. User-manager replacement within a boot is manual. |
| Cancellation | capacity.rs `cancel`, scope `stop` | `former design worker-capacity (execution)` | Real, whole operation only: no per-worker cancel. |
| Report delivery | supervision/capture.rs, `operation show/wait` | `former design worker-response (agents)`, `former design collection-boundary (execution)` | Real, but **pull only**: the main session polls or runs a wait in the background; MCP wait is capped at 10 s. No native completion notification (`lost-launch-responses`). 16 MiB per stream. |
| Deadline | processes.rs:97, `Duration::from_secs(900)` | none found | **Hard-coded 15 minutes**, including queueing for and running preparation. No option. Three of six Claude searches timed out in one managed run [R] (`worker-activity-beside-reports`). |
| Journal / evidence | operation/publish.rs, journal | `former design passive-observations (journal)`, `former design review-scope (journal)` | Real, best effort. Frozen cutoff at dispatch for workers. `transcript-tool-discovery` defect blocked two transcript reviewers. No retention policy. |
| Inspection | operation/show.rs `inspect`, transcript live | `former design operation-host (cli)` | Real for confirmed sessions. No turns, elapsed time, model or tool counts (`worker-activity-beside-reports`). |
| Register partitions | query/partition.rs | `design@query@register-partitions` | Real, with a tagged gap: "A partition can silently omit work". Worksheet check proves headings filled, not that text was read. |
| Cross-harness | operation/workers.rs, adapters | `former design worker-selection (harnesses)`, `design@knowledge-architect@supported-clients` | Real in both directions: nothing depends on the caller's harness. No silent substitution. Live tests are `#[ignore]`d (quota), so ordinary runs exercise fakes. |
| Permissions / sandbox | claude/lib.rs, codex/lib.rs | `former design independent-print (claude)`, `former design independent-exec (codex)`, `design@methodology@routine-tool-permissions` | Asymmetric. Claude: `dontAsk` with an unconfined shell. Codex: `workspace-write`, no shell network, `.git` read-only. Host isolation left to the operator. |

Independence is a further capability that is easy to miss. The Claude adapter disables memory files, settings,
MCP, slash commands and skills; Codex ignores user config and project docs. The worker gets the assignment and
nothing of the parent. By contrast [R] native Claude subagents received "the owner's earlier messages as background,
together with the standing instructions" (independent-scrutiny.md:250-268). [O] The same is true of this very
session, a native Claude subagent: it received the owner's request, the personal CLAUDE.md and the full AGENTS.md,
and `CLAUDE_CODE_SESSION_ID` carries the same value as the session id in the caller's scratch path. A native
subagent's `klarch journal` calls would therefore default to the parent's family with no cutoff [I].

### What it protects, and what it costs

Protects: no second paid launch after a lost answer; a checkout is not reused while a descendant lives; reports
survive scratch, session and coordinator; a known clean starting point; the brief belongs to the reviewed commit;
one provider can examine another's work. The record gives concrete losses behind these: running auditors whose
worktrees were removed, and a duplicate classification costing about 2.1 million tokens
(working-with-owners-and-agents.md:100-153). Those incidents occurred with *native* agents.

Costs: ~5.9k production and ~3.5k unit-test lines; adapters bound to CLI flags and stream formats of two fast-moving
products (versions 2.1.347-353 and 0.177-0.179 cited in the designs); systemd, Bash, flock, cgroup v2 and /proc
dependencies; Linux only; a polling experience; a second vocabulary (operation, conversation, position, attempt,
take, slot); a prompt whose content the dispatcher does not write or fully see; permissions weaker than, or
different from, the harness's own.

## 3. Dependence of shipped guidance and setup

Bundle sources are crates/knowledge/methodology/src/handbook/bundle/; published pages are under
.knowledge-architect/handbook/.

Hard dependence on `operation` (would be wrong if removed):
- investigate.md:454 and 537-566 (bundle 469, 555-): "Which resources should a managed search receive?"
- review.md:152-176 (bundle 156-): "Dispatching managed workers"; review.md:291 `operation continue`
- references/handbook.md:179 (bundle authoring.md:181): example `operation start`
- references/setup.md:142 and 167-180 (bundle setup.md:143-): managed workers, `[agents]`, systemd
- author.md:339 (bundle 347): capability example
- .knowledge-architect/handbook-src/integration.md:18, published contribute.md:62: "use the managed review operation"
- README.md:82-87; crates/cli/README.md:40-44, 508-553, 555-590; crates/cli/CRATES-IO.md:12
- methodology/src/introduction.txt:14 and five testing fixtures: legacy managed-block text for older layouts

Dependence on `journal`: investigate.md:122-126; record.md:68-72, 673; review.md:227-228; plan.md:344.

Generic uses of "worker" that survive a change of route: AGENTS.md:123, 144, 175, 248; design.md:397-426;
architecture.md:11-140; prose.md:27-68; design-examples.md:10-28; author.md elsewhere.

Slots by hand: guide.md:162, 241-246. release.md:50 greps crates/orchestration/src and crates/agents/src for shipped text.

MCP: schema.rs registers six `journal_*` tools always and ten `operation_*` on Linux when embedded. No hook is shipped;
`design@check@shared-entry` explicitly declines hook delivery. `init`'s maintenance crate reaches everything through
`cli::Embedding::dispatch`, so no scaffold text names workers.

## 4. Goals and subjects to revisit

`former goal independent-agent-delegation`: "Let a main agent undertake substantial work with independent agents while
remaining available to the owner and free to pursue other work. Aim for operational quality comparable to delegation
within the supported harnesses. This includes the ability to investigate independently, work concurrently and
continue an exchange without needlessly repeating the investigation."
 → Takes native delegation as the yardstick. Its title is "Preserve the practical benefits of native agent delegation".

`former goal compose-agent-and-mechanical-operations`: "Enable our developers to combine agent judgement, project knowledge
and mechanical operations programmatically in the same activity. [...] Developers should be able to reuse these
capabilities across methods and supported harnesses."
 → The goal most directly at stake: code cannot call a harness's in-session subagent tool from a Rust program [I].
   Its own example (collect findings, resolve references, return questions) is **not built**: [O] the only driver is
   `investigations`, and the mechanical steps it performs are partitioning, worksheet heading checks and combining.

Neither goal is cited by any design subject; only orchestration-ownership.md:14-15 cites them. Others touched:
`goal@supported-agent-harnesses` ("on its own or several in combination [...] while allowing each harness to use its
particular strengths") and `goal@lifetime-economy`.

Subjects with decisive sentences:
- `design@knowledge-architect@supported-clients` (docs/design/agent-configuration.md:24): "Independently installed
  native skills, nested agent dispatch, remote control and host-specific orchestration are unnecessary." and "A
  supported main session can use another backend for independent workers." **Installed native definitions reverse
  the first in part.**
- `design@check@agents-table`: "names the providers it enables"; meaning changes.
- `principle@managed-resource-lifetime` (subject resource-handoff): "Follow each resource from acquisition to release."
  Still applies to manual takes; loses its enforcement for workers.
- `design@methodology@worker-lifetime-delivery`: "an agent started through the harness itself can escape that inspection."
- `design@methodology@independent-judgement`: starting point of native subagents, above.
- `design@methodology@root-introduction`: "Which parts should reach an assigned reader?" assumes the worker has no
  project introduction.
- `former design review-scope (orchestration)`: role from the reviewed commit. A definition installed in the harness is that of
  the launching checkout instead [I].
- `former design independent-investigations (orchestration)`: "Making the main session relay each lookup spends its attention".
- `former design launching-routes-say-so (cli)`, `operation-host`, `workflow-interface`, `server-binding`, `grounding-pages`.
- Component subjects in docs/design/components.md:254-360, 401; naming-and-packaging.md:54, 139.
- `former design review-scope (journal)`, `design@knowledge-architect@work-coordination` (journal reach).
- All of execution, agents, harnesses, claude, codex, orchestration registers (retired rather than revised).

## 5. Open issues

orchestration
- orchestration-ownership (question): which parts to maintain; deferred by the owner.
- a-searcher-takes-a-truncated-shell-read... (defect): 2 of 25 searchers saw a third of their list; check still passed. Old installation.
- a-dispatched-agent-can-hand-back-while-its-own-agents-run (observation): **native** hand-back problem; cites anthropics/claude-code#108513, #103605.
- a-failed-worker-s-error-names-neither... (observation): caller reconstructs recovery steps.
- visibility-of-investigator-context (question): owner recalls that briefing a harness subagent directly gave the session a better grasp of its starting point.
- worker-activity-beside-reports (opportunity): no activity measures; 3 of 6 timed out at 900 s.
- review-input-can-exceed-a-workers-context (question): 7.5 MB diff, no size preview.
- review-briefs-recur... (question): which brief defects survive generated assignments.
- dispatched-agents-write-their-report-as-they-work (opportunity).
- additional-investigation-questions (question).
- a-record-search-misses-what-is-added-after-it (question).
execution: lost-launch-responses (question): request ids, notifications, cache economy.
agents: a-subagent-hung-on-a-command-reading-stdin (observation): 53 minutes, native subagent.
claude: a-refused-stream-loses-the-session-and-reply (observation): Codex decoder keeps what Claude's drops.
local-state: disappearing-sqlite-journal (observation): spurious hard-link refusal in concurrent startup, seen in CI of PR 176.
journal: retaining-local-evidence (question): no retention policy.
worktree-pool: two-branch-names-share-one-feature-worktree-directory (defect); the-job-count-divides... (question);
 a-session-whose-agents-work-in-slots-lists-every-skill-again (observation; **relevant to installed definitions**, since each slot carries a copy).
cli: transcript-tool-discovery (defect); the-workflow-commands-cost-more-typing (question).
Adjacent: `issue@methodology@how-parallel-work-is-partitioned-among-agents`, `issue@create@a-component-in-a-harness-directory-is-accepted`,
 `issue@knowledge@validate-record-for-exploration`.
harnesses, codex: none.

Several "worker" issues describe native subagents or the v0.12.0 suite, so they count against the native route as much as ours.

Platform: `operation` and execution::supervision are `cfg(target_os = "linux")` and need a systemd user manager,
systemd-run, /bin/bash, flock, cgroup v2, /proc. Process tests skip themselves with a message when no manager is
present (ground.rs:120-128), so a green run does not show they ran. Journal, partitions and worktrees are not
Linux-gated.

## 6. Roles and what an installed definition needs

Build [O]: `assemble` in methodology/src/handbook.rs. Catalogue entries `[[role]]` hold **id, description, source only**
(`deny_unknown_fields`). Project roles come from handbook-src/methodology.toml as `roles/project/<id>`; additions can
target a role. For each role: own body + `{{fragment:findings}}` (all but searcher) + "Using the project context below"
+ worker_context (project.md introduction, shared guide, project map, method and reference catalogues).
`{{command}}`/`{{base}}` are filled and `handbook:` links rewritten relative to roles/.

Sizes: 19.5-28.8 KB; 262 KB for 11. About **16.4 KB of each is the same shared context**, nearly all of it also in
AGENTS.md. Own parts run 3.2 KB (searcher) to 12.4 KB (instructions). findings.md is 5.1 KB of that.

How bodies refer to shared guidance: by relative link (`../methods/investigate.md`) plus the sentence "Resolve links
from this file in the assigned checkout `.knowledge-architect/handbook/roles/<id>.md`". Searcher also spells its
method's full path. So a copy moved elsewhere still says where its links start, but readers must follow that sentence.

A generated harness definition would need:
1. Metadata the catalogue lacks: a flat, prefixed name (`cold`, `general`, `project/expert` are unsafe as native names
   [I]), and any tools/model choice. `description` exists but tells a human what the role judges; v0.12.0 descriptions
   told the harness when to dispatch.
2. A rendering per harness: Markdown with YAML frontmatter under .claude/agents/; the old plan expected
   `.codex/agents/` "generated project agent TOML" (origin/plan-supported-harnesses, supported-harnesses/README.md:104).
   Current Codex format was not checked here.
3. A choice between embedding the full role and a thin pointer to roles/<id>.md. Where the harness already delivers
   AGENTS.md, embedding repeats ~16 KB.
4. The working conditions and report contract now living in Rust, not in any role: agents/lib.rs `prompt` (scratch vs
   checkout, disposable edits, no shared Git changes or pushes, no nested paid agents, finish commands before replying,
   `[klarch:question]`) and operation.rs `report_and_resources`. A native definition loses them unless they move into
   the handbook.
5. Ownership plumbing: `classify` (model/src/edition.rs:24) owns only AGENTS.md and .knowledge-architect/handbook/;
   link rewriting assumes those destinations; stale-page removal, `check`, `commits` replay and setup follow. Definitions
   under .claude/agents would otherwise be walked as project documents [I].
6. Care with migration: names prefixed `knowledge-architect-` under .claude/agents are what setup treats as old installs.

## 7. Not examined
Actual usage frequency, reliability and cost of managed runs (separate assignment); current native subagent features of
either harness; whether tests pass; the plan documents; Windows/macOS behaviour; the ~250-line record-search issue beyond its end.
