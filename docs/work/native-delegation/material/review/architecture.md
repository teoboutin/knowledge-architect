# Architecture review of docs/plans/native-delegation/README.md at d2f24a6da

Starting context: the owner's messages were copied in by the harness. No reply, reasoning or tool call of the
implementer was present. AGENTS.md came from the feature worktree, at the same commit.
[X] = run in the slot or a scratch repository. [C] = read in code or record. [I] = inferred.

## A. Defects in the plan

### A1. The proposed ownership rule contradicts a live design the plan does not mention
Plan, "Ownership": "return to that rule" (the prefix decides), citing only the v0.12.0 argument.
- [C] `design@create@setup-ownership` (crates/create/docs/design/general.md:310) opens: "A name in an old installer
  namespace is insufficient evidence of ownership. The project may have adapted an instruction or added a sibling file."
  It retains digest-verified files under state/ and leaves a changed one for the owner to decide.
- [C] Tests hold it: cli/tests/setup.rs `missing_entry_never_reactivates_installation` (check --fix keeps
  .claude/agents/knowledge-architect-mine.md), init.rs `outside_a_worktree_harness_files_are_preserved` and
  `a_component_added_either_way_passes_the_check`.
- Consequence: after the change `generate` and `check --fix` delete what `setup --migrate` refuses to touch.
- [X] The two routes also collide on names. `spec-first-reviewer` and `transcript-reviewer` are "Same name" in the plan and
  are in setup's list of legacy paths (setup/fingerprints.rs). With new text at the spec-first path:
  `setup --migrate` -> "inspect changed legacy file ... before migration", exit 2. So once definitions are generated,
  every later `setup --migrate` in that project fails.
- [C] In a first upgrade, `execute` (create/src/setup.rs) applies edits before it retires files. A new file at an occupied
  path fails in `persist_noclobber`; replacing it in place makes the later retire step report "changed during setup".
  Either way setup stops half applied. [I] for the exact failure, since the generator does not exist yet.
- For the other side: digests cover only 0.12.0 and the last development suite. Local adopters are at 0.11.0 (ventus, 17
  files) and 0.8.0 (rootpoint, 12), which setup would refuse. The prefix rule would clear those. The trade is real and
  needs a decision that names the live design.

### A2. A prefix for project roles would claim hand-written agents
[C] thaum has two agents of its own, `thaum-census-taker` and `thaum-rules-reviewer`. If `thaum-` were owned as our prefix is,
`retired` (check/src/check/handbook.rs) would list both for removal. If it is not owned, a retired project role stays forever
and remains dispatchable. The plan sees the second half only. manifest/tests.rs:306 asserts today that
`.claude/agents/thaum-rules-reviewer.md` is not ours.

Alternative for A1 and A2: own a directory, `.claude/agents/knowledge-architect/` and `.codex/agents/knowledge-architect/`.
- Same rule as the handbook directory: `starts_with` in `classify`, and `retired` then covers our roles and the project's.
- No path is shared with the old suite (old files are direct children), so setup-ownership can stand unchanged.
- Project roles can take any `name`, since the path carries ownership.
- Both harnesses find nested files and identify an agent by `name` (capability study: Claude D and P, Codex S and P). I read
  the Codex page today: it says nothing about subdirectories. Put this in the trial.
- Left to handle: an old and a new file with one `name`, until migration. Only one loads. Refuse or report it.

### A3. Slimming at step 2 breaks the fallback the plan relies on until step 6
"Keep a working route to an independent review at every step."
- [C] Managed workers cannot see AGENTS.md by design: claude/src/lib.rs sets CLAUDE_CODE_DISABLE_CLAUDE_MDS=1, codex/src/lib.rs
  passes project_doc_max_bytes=0. `committed_role` (cli operation.rs:217) sends the published role page and nothing else.
- After step 2 those workers get the role without the project context. The prompt has one conditional line, "If absent, consult
  the assigned checkout's AGENTS.md", which is the unreliable read the plan sets out to avoid.
- If the trial at step 3 fails, the plan returns to design with this degraded route as what remains.
- Renaming the pages also changes `--role` ids.
Repair: generate definitions from the role's own part and leave the published pages whole until the trial passes. Slim the pages
with the guidance at step 5, or let `committed_role` append AGENTS.md from the subject commit.

### A4. Step 1 removes the goals before the trial
"Nothing is removed before that trial succeeds" (Where we are) against "Record the principle and remove the two goals" (step 1).
[X] Removing both goals makes `check` fail with 6 findings: orchestration-ownership.md:14-15, engineering-knowledge/investigation.md:1223-1224,
and this plan at 93 and 96. So the step also has to close or rewrite the ownership issue and unlink the goals in two plans.
Move it to the removal, or say why the goals go first.

### A5. "One text for every route" cannot be byte-identical with working links
- [C] `assemble` resolves `handbook:` links per destination; `navigation` strips the handbook prefix and otherwise returns
  "invalid handbook destination", so .claude and .codex paths fail outright.
- Seven of eleven roles have at least one relative link in their own part. `../methods/x.md` is right in roles/ and wrong elsewhere,
  and an agent given text in context has no file to resolve from.
- "Resolve links from this file in the assigned checkout" sits in the shared block that slimming removes.
- findings.md:10, in ten roles, says "Use the project context and catalogues below". Nothing is below after slimming. The plan
  says slimming "leaves the guidance shared by reviewers ... alone". That sentence has to change.
Repair: one source, rendered per destination, with root-relative paths in definitions as AGENTS.md has.

### A6. Two conditions on AGENTS.md are missing, and slimming makes both load-bearing
- The plan's table says Claude children receive AGENTS.md: "Yes". The study says: only when no CLAUDE.md or CLAUDE.local.md is in the
  directory or above. thaum, ventus and rootpoint all have a CLAUDE.md. Setup rewrites only an exact old primer import; otherwise
  setup.md asks a person to add `@AGENTS.md`. No check covers it.
- Codex cuts at 32 KiB. This repository's AGENTS.md is 23,922 bytes. Nothing measures it.
- AGENTS.md comes from the directory where the Claude session started, like the definition. "Branches that change a role" is therefore too narrow:
  a branch that adds a method or a component changes the reviewer's map and catalogue. Today the role page from the subject
  commit carries both.
Repair: one sentence in each definition telling an agent without AGENTS.md, or reviewing another revision, to read it from the
assigned checkout; and a size report in `check` when Codex is enabled.

### A7. The dependency account omits records
Cargo edges in the inventory are right (checked against every manifest and by `use`). local-state has no consumer beyond
execution, orchestration, journal and cli, so it does go last. What the plan leaves out:
- [X] Removing the eight component directories and rows gives 56 findings. 43 are citations to a missing component, 29 of them outside
  docs/plans, in methodology, transcript, worktree-pool, query, cli and docs/design. The rest are mostly stale generated pages.
- The step mentions issues only. crates/harnesses/docs/grounding holds three findings about native Claude worktrees, transcripts and
  web access. transcript, worktree-pool and methodology rely on them, and they matter more after this change. Move them first,
  to methodology or transcript.
- docs/assumptions.md goes stale because a removed subject, `former design review-scope (orchestration)` ("Give reviewers the brief at the revision
  under review"), is a declared application of an operating assumption. That argument bears on "Branches that change a role". Keep it.
- By-name lists: release workflow crate list (and its copy in xtask/tests/workflows.rs), testing/tests/binary.rs:89-94 and 1109-1112,
  release.md:50, Cargo.toml, the `linked` rows in cli/src/main.rs.
- ground.rs tests partition, operation and journal with one fixture. `partition_without_workers` must be moved out first.

## B. Unsettled choices that change the design

B1. Which harnesses? `[agents] harness` defaults to Claude alone, and `serves_codex` has one caller outside the model, operation/workers.rs:23. The plan
says "Generate for Claude Code and Codex" without saying whether the table selects. If it does, ownership must not follow the selection:
a project that drops Codex would otherwise keep orphans that nothing owns. Classify both locations always; let the table choose what is wanted.

B2. Ignored directories. [X] In a fresh project with a generated directory ignored, `generate` says "already current" and `check` reports all
11 pages missing. `generated_paths` reads Git's listing. A project that ignores .claude/ or .codex/ gets this for definitions, with a repair
that changes nothing. Setup's `visible` test covers adoption only, not an existing handbook project on upgrade. Report the ignore rule.

B3. Writing. [C] `into_working_tree` creates parent directories only under the handbook, and `admitted`, `refuse_a_link` and the atomic write
each repeat the test "AGENTS.md or under OUTPUT". There are four such sites in apply.rs beside `classify`. Adding two locations
means finding all of them. Replace them with `classify` first, as a change of its own with no new behaviour.

B4. Names. `searcher` -> `investigator` and `general` -> `general-reviewer`: do ids and pages change, or only definition names? 19 bundle links,
upgrade.rs:97, `target = "roles/searcher"` in a project's additions, and `--role` depend on the ids. Renaming the ids and deriving the name by one rule
avoids a second field to keep in step. The handbook is unreleased, so this is the cheap moment.

B5. The trial must START the Claude session in the feature worktree. The study found definitions stay those of the start directory. "From a
feature worktree" can be read as moving there, and main has no definitions, so that run would find no agent type.

## C. More than the need warrants

C1. Moving transcript export. [X] `klarch transcript show SESSION --tools --from-line N --to-line N --full` already lists each tool call by line and opens
one. `--redact` and `--subagents` exist, and it works for both harnesses. So:
- `issue@cli@transcript-tool-discovery` is a defect of the journal route alone. Pointing reviewers at `transcript show` closes it.
- `journal transcript` cannot follow subagents, which the plan lists as a need.
- What `show` lacks is `--role`, which `search` has. Add it, and an export is `show --redact --role owner --role agent > file`.
- The dated directory, title and preface are a few lines the author writes with the reason for keeping it.
- Then transcript/src/live.rs (345 lines, 149 of tests), its Position and fingerprint, and `redact_excerpt` lose their last callers and can go.
  Their purpose was a frozen boundary at dispatch, which leaves with the manager. The plan says "Keep" for the whole crate.
Moving `journal export` as it stands would carry a second renderer and a second session lookup into the crate.
Not checked: whether both readers report gaps and an unfinished last line equally. Compare before removing live.rs.

C2. An empty MCP server. With no tool, about 520 lines of server and 254 of delivery.rs stay with nothing exercising them; tests/mcp.rs asserts
`journal_list`. Remove it with the journal unless the first query lands in the same change. `cli::Embedding.prefix` is public and in the
scaffold, and exists to relaunch workers; decide on it before a release makes it an interface.

## D. Order I would use

1. Settle A1, A2, B1, B4. Record the principle.
2. Preparation without new behaviour: ownership through `classify` alone in apply.rs; a pure function from role source and harness to text.
3. Generate definitions. Leave role pages whole. Trial from a session started in the worktree.
4. `transcript show --role`; close tool discovery; rewrite guidance; slim the pages.
5. Rehome grounding and surviving issues; move the partition test out of ground.rs; remove the goals.
6. Remove from the top: `operation` and its MCP tools, with orchestration, claude and codex; then execution and agents; then journal, capture.rs, MCP and
   live.rs; then local-state; then the unused worktree-pool functions (`worker_leases`, `release_take` as public API). cli calls `journal::context`
   and `native::boundary` from operation, so journal cannot go first. Each step compiles and passes on its own [I].
7. Before 6, finish or cancel operations and copy wanted reports. state/operations is 204 MB here and nothing will read it afterwards.
   A lease left by a managed worker can still be ended with `worktree release`, which needs no execution code.

## E. Withstood
- v0.12.0 rule quoted correctly, including where its argument is.
- Definitions as project files, committed and compared for drift: `compare` and `retired` serve them once `classify` knows the paths.
- History: `compare_entry` is false for old commits, so they are not judged against today's definitions.
- worktree-pool does not depend on what is removed.
- Sizes: own parts 3.2 to 12.4 KB, shared part 16.4 KB.
- crates.io placeholders exist locally for the crates to remove (~/dev/klarch-placeholders). Registry not queried.

## F. Limits
No generator was written, so A1's setup sequence and D6 are read from code. No worker or model run. The removal trial used the built checker on an edited tree and did not
compile the remaining crates. Windows not considered.

Incident: in one scratch trial `init` refused, and the following `git add -A`, `git rm` and `git add` ran inside the principal checkout's tree. I checked
at once: principal clean on main, index last written 15:42, before this review. Nothing changed. The trial was repeated in its own repository and deleted.
The slot was reset to d2f24a6da after the experiments.
