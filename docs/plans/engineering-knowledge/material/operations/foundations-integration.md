# Joint integration review of foundations and agent operations

Operation `6382ef6747be9ca4f272e87e6b6306cb`, 2026-12-19. The reports as the worker manager kept them, saved before its removal.

## Reader 1

Claude at 597f795ad, compared with 0f0fe26db.

I found no demonstrated defect in the failure, cancellation and isolation guarantees I traced. I found one liveness risk in the coordinator and three lesser points. Nothing here blocks retiring the plans, but finding 1 is worth recording first.

**1. Coordinator can quit too early and strand workers (risk)**
- **Where:** `crates/orchestration/src/investigations/drive.rs`, the `coordinate` loop.
- **What happens:** If a claimed attempt fails to reconcile, it is marked blocked but not counted as active. Unclaimed members only count as active while nothing is blocked (`else if blocked.is_empty() { active = true }`).
- **Trigger:**
  - A worker times out and its scope takes more than about 1s to stop (`wait_idle` polls 10 × 100 ms in `supervision.rs`).
  - Or a child process like Cargo outlives the worker until `RuntimeMaxSec`.
- **Effect:** The runner exits with "still active". Reconciliation then fails with "worker scope still active", and that attempt keeps occupying capacity (`stopped IS NULL`). With a per-operation limit or the shared capacity full, the coordinator exits with "inspect interrupted workers". It leaves queued members unstarted and the stuck attempt unreconciled until someone runs `recover`, even though a retry seconds later would succeed.
- **Tests:** The execution tests check the "still active" error itself (`tests/linux.rs:126,261`). I saw nothing checking that the coordinator keeps going afterwards.

**2. Fixed 900s budget shared with serialized builds (risk)**
- **Where:** `processes.rs:97` passes `Duration::from_secs(900)`. The scope's fallback limit is that plus 5s (`scope.rs`).
- **Effect:** Builds are serialized per operation under `flock`, so in a large batch with a build step, later workers can use up their whole budget waiting for the lock. They end "timed out" before the provider is ever called. No money is lost, but each one needs a manual follow-up or replacement because nothing retries automatically. The design doc does state the shared budget.

**3. Retry path assumes the wrong conversation state (latent)**
- **Where:** `drive.rs` `prepare` only starts a fresh conversation when position == 1 and number == 1.
- **Effect:** An `Action::Retry` of a first exchange would become a continuation, which is refused when Codex never confirmed a session (`exchange.rs` `handle`). Nothing in orchestration issues `Action::Retry` today, so this cannot happen yet.

**4. Cancelled members can't be completed or rerun (open question)**
- Unclaimed members of a cancelled operation never receive a receipt, so they never get an outcome. `follow_up` and `replace` require an outcome, so the operation can't be reported in full or rerun from those members. This may be intended.

**What held up:**
- Claim and capacity are taken in one immediate transaction (`capacity.rs`).
- A single-use permit stops a delayed helper from launching after recovery has checked.
- Runner identity is checked by boot, PID and start time.
- Leases are named after the committed scope and are released only after termination is established and only for the matching take.
- Captured output is drained and sealed before the result is incorporated.
- The adapters reject a native session that doesn't match the one expected, and reconciliation replays captures with the right expected session (`processes.rs` `decoder`).

**What I covered:** I read the source of the execution crate (supervision, scope, capture, checkout, attempts, capacity, checkpoints), the orchestration investigations and driver, the CLI process handling, and the session handling in the Claude and Codex adapters. I didn't read the worktree-pool internals or the MCP surface beyond these call sites, and I ran no tests or live processes, as the assignment required.

I couldn't read the journal. Neither the installed `klarch` nor `target/debug/klarch` has the `journal` subcommand, so the debug build predates this branch. As a result I didn't check earlier worker reports or the conversation, and parts of this review may repeat known items.

Nothing I started is still running.

## Reader 2

Claude at 597f795ad, compared with 0f0fe26db.

I found no demonstrated data-loss or retry defect in the journal path. The problems are in what a reviewer is told and what actually reaches them. I read code at 597f795 and used the existing `foundations-and-operations` binary, which is at the same HEAD, for read-only journal queries.

**1. The brief's journal instruction returns nothing in a fresh review.** `operation.rs:456-464` sets `journal_through` from `position()` before `Batch::start` writes this operation's own assignments. `drive.rs:50` still tells the worker to "Use journal list --kind worker for assignments, reports, gaps and exit observations". Here that command printed "No matching observations": entries 3–11 are all after the cutoff of 1. Hiding sibling reviewers is intended. But the wording suggests evidence exists, and the reviewer can't see its own assignment record either. The reply to the dispatch (entry 2) also falls outside the cutoff.

**2. The cutoff doesn't collect earlier reports first (a risk, not observed here).** Journal entries are added by `publish::offer`, which only runs when a runner ends or someone calls `operation show`/`wait`. If an earlier report was saved to execution but never offered, it lands after a later dispatch's cutoff. That review would then miss it by default, even though it existed beforehand. Nothing in the code collects pending offers before taking the position.

**3. The recommended transcript command produces 2.6 MB.** `journal transcript --conversation` with no range printed 2,594,763 bytes (1,239 messages). The CLI has no paging (`native.rs`); only MCP pages it. A Bash-based worker following the brief will see only a truncated start or end unless it thinks to use `tail` or `--from`.

**4. List summaries are cut without saying so.** `journal.rs` `summary` keeps 144 characters with no ellipsis. Entry 1 ends at `--base 0f0fe26db8ac0`, a cut-off hash that reads as complete. Times are shown as raw Unix seconds.

**What looks sound:**
- Offers use fixed, per-observation keys (`worker/{scope}/…`).
- `append` returns the same entry when the identical observation is offered again and rejects conflicting ones.
- Journal failures are ignored without changing exit status or causing a relaunch (`publish.rs`, `capture.rs`).
- CLI and MCP go through the same `JournalCommand::execute`.
- An unavailable journal gives an explicit cutoff of 0, with a note telling the reviewer to use `--latest`.

**Coverage and limits:**
- No builds or tests were run.
- I didn't examine the transcript crate's readers, export/redaction, or the plan claims' tests.
- The journal and execution databases were created at this dispatch (00:04). So none of the session's earlier worker reports were available to cross-check, and I can't tell why the earlier state is missing.
- For the project-foundations plan, I only checked how its journal and transcript guidance connects with agent-operations; I didn't review its contents.

## Reader 3

Claude at 597f795ad, compared with 0f0fe26db.

I found one material gap and no demonstrated data loss. Nothing was built or run, and the journal wasn't consulted: there is no `journal` on PATH and neither the stale `target` `klarch` binary nor `~/.cargo/bin/klarch` has the subcommand.

**Finding: the checker doesn't recognise the retired plans layout, so it can pass or point the wrong way (risk, inferred from source and tests).**
- **What the changelog requires:** `CHANGELOG.md` makes plan migration mandatory in the first upgrade commit, "even with `legacy-records = true`".
- **What the code knows:** nothing in `crates/model`, `crates/check` or `crates/create` refers to `specs` or `milestones`. The new plan register treats any directory under `docs/plans/` that has a titled README as a plan. That plan may hold markdown nested at any depth (`plans_tests.rs:368`).
- **Consequence:** an old `docs/plans/specs/` or `docs/plans/milestones/` tree is read as a plan named `specs` or `milestones`.
  - If it is markdown-only and nothing cites it with `spec@`/`milestone@` (`entity.rs:1033` flags those citations correctly), `check` can pass after `klarch index`. The migration was never done and nothing says so.
  - The old layout stored `search/*.txt` and `transcripts/*.txt` (this repo had 8 such files at `0f0fe26`). Each one gets `StrayInPlan` (`tree/finding.rs:393`), whose repair says to move it into `docs/plans/milestones/material/`. That locks in the old layout instead of migrating it.
- **Migration report doesn't cover plans:** `klarch migration` (`commands/migration.rs`) has no plans category.
- **Who is affected:** existing and historical consumers with old plans.
- **Possible fix:** a tree finding for `docs/plans/{specs,milestones}` that names the retired layout.

**Checked and holding:**
- **Leftover `docs/rejected.md` / `docs/tripwires.md` once the flag is off:** these produce no tree finding (`registers/tests/homes.rs:60`). But their slugged headings fail as `MisplacedSlug::NoHome` (`entity.rs:1330ff`), so entries can't drop out silently. Only an emptied home lingers, which is harmless.
- **Citations of a retired register:** reported as malformed, with a repair (`entity.rs:1044`).
- **Legacy issue formats:** only accepted under the flag. The old kinds apply only to Summary-layout issues (`check/registers.rs:521`), so a converted `todo` entry is forced to be reconsidered.
- **Goals left at level two:** caught by the level misplacement finding.
- **`commits` across the upgrade:** reads the pre-upgrade parent with the legacy registers on (`history.rs:423`). This branch's flag history (added in `369e976`, removed in `597f795`) fits that.
- **Handbook adoption** (`handbook/upgrade.rs`): refuses ambiguous input and maps every old addition to a target in the bundle.
- **This repo's own content:** I sampled 6 of the 251 rejected/tripwire IDs at `0f0fe26`. In the 3 I checked closely the reasoning was folded into design or open issues (e.g. `docs/design/versions-and-releases.md:274`, `docs/design/tools-and-workflow.md:59`, `crates/mutate/docs/design.md:17`). The other 3 (`cargo-mutants-instrument`, `changelog-read-by-every-check`, `design-skill-for-weaker-models`) weren't traced. This was not a full inventory.

**Not examined:**
- Embedding and extension API changes (`cli::Embedding`, `ShowArgs`, MCP) for extended consumers.
- Handling of `search-whole-for` beyond noting that `deny_unknown_fields` makes it a hard parse error, as the changelog documents.
- The agent-operations code itself.

Nothing I started is still running, and no files were changed.

## Reader 4

Claude at 597f795ad, compared with 0f0fe26db.

I found one problem to fix before retiring the plans: three published library crates have breaking API changes that their own changelogs don't record. Packaging, publish order, platform gating and CI look consistent. I couldn't build or test anything, and I couldn't read the journal, so this rests on reading git and the source.

**Defect: changelogs for published crates miss breaking changes.** The `## Next release` sections in `crates/model/CHANGELOG.md` and `crates/query/CHANGELOG.md` are empty. `crates/methodology/CHANGELOG.md` has only Workflow entries. Yet the diff from 0f0fe26 removes public items that were in v0.12.0:
- **model:** `PlanKind` and its re-export through `registers`, `NumberedDir`, `NameClash` and `is_milestone` (`crates/model/src/lib.rs:103` now exports only `TreeFinding, WalkList`).
- **query:** public fields of the worklist types (`kind`, `role`, `applicability`, `groups`, …).
- **methodology:** `Activity`, `Role`, `GuidanceRequest`, `Guidance`, `Selection`.

These crates were in v0.12.0, and model's 0.11.0 section shows that removals like these normally get "Migration, major" entries. Anyone building on these libraries gets no notice. I didn't confirm from the v0.12.0 tag that the query and methodology items existed there, because shell access was cut off before that check.

**Lower-confidence wording issue:** the new migration line "Use the old binary for old Work data" (in `CHANGELOG.md` and `crates/cli/CHANGELOG.md`) may confuse readers. Work arrived at 626018f9b (17 Dec), after v0.12.0 (14 Dec), and `agents` and `orchestration` aren't in v0.12.0 either. So no released user can have Work data, and the line only makes sense to people on this branch.

**Checked and consistent:**
- **Publish order** (`.github/workflows/release.yml`) puts each crate after the ones it depends on, `mutate` before `cli` included. The tag check lists the same crates.
- **`knowledge-architect-work`** was never released, so dropping it needs no yank.
- **New crates** `local-state`, `journal` and `execution` include every file their `include` lists need.
- **`testing`** adds its new dev-dependencies by path only, so publishing still drops them.
- **Linux-only supervision** is gated with `#[cfg(target_os = "linux")]` (`execution/src/lib.rs:12`, `cli/src/cli/workflow/server.rs:100-138`). The READMEs and changelog say "on Linux", and `platforms.yml` builds on Windows and macOS.

**Coverage limits:**
- I couldn't consult the journal: neither the `klarch` on PATH nor `target/debug/klarch` has a `journal` subcommand. I didn't read the owner's messages or earlier worker reports.
- Shell access was then denied, so the rest came from file searches and reads. I didn't check public API changes in `git`, `transcript` or `mutate`; they appear to be additions only.
- I didn't verify that the code compiles on Windows or macOS. Nothing I started is still running.

## Reader 5

Claude at 597f795ad, compared with 0f0fe26db.

I found two material problems and one open question; nothing else in scope needs changing. I didn't build or edit anything, and nothing I started is still running.

**Defect: the journal pointer workers receive has no command prefix.** The text added to each worker's scope at `crates/orchestration/src/investigations/drive.rs:50-56` tells workers to run `journal list`, `journal show` and `journal transcript`. None of these works as written. The bundled review method gets it right with `{{command}} journal …` (`bundle/review.md:75-76`), but this text is built in orchestration, which never receives the command prefix. In this review the bare `journal` was not found. The `klarch` on PATH and the release and debug binaries under the target directories are older and have no `journal` subcommand. The only working route is `cargo klarch journal`, which compiles the tool, and this assignment forbids builds. So I had no journal or transcript evidence. Every reviewer or investigator told to use the journal is affected. The fix is to pass the configured command into the brief, or to state the build cost there.

**Risk: machine notes can't be found from feature or worker checkouts.** The generated AGENTS.md says "Check `.knowledge-architect/local.md` … if present" (`crates/methodology/src/handbook.rs:213`). That file is git-ignored and lives only in the principal checkout; `.gitignore` itself says "read explicitly from the principal checkout". No code reads it from there. The repository guide sends sessions to feature checkouts, and this one (`worktrees/3`) has no `local.md`, so the reader sees nothing and moves on. The owner's notes exist to correct harness claims, for example that `gh` is unavailable. The guidance-delivery slice requires notes to stay discoverable "even when an agent incorrectly believes it knows the environment". A session that starts in the principal checkout may read the notes before switching worktrees; I couldn't check whether that happens.

**Open question: does Claude Code load AGENTS.md here?** The repository has no CLAUDE.md, and `.claude/settings.json` holds only an environment variable. `klarch init` creates no `@AGENTS.md` import; setup only rewrites an existing primer import (`crates/create/src/setup.rs:219-238`). The setup reference tells adopters to confirm their harness loads AGENTS.md, and the plan lists this as an audit subject. I found no recorded check for Claude Code 2.1.347 in the plans or the docs I searched.

**Confirmed as intended:**
- The brief I received matches the committed `roles/general.md` exactly. It is taken from the reviewed commit, with an error and an explicit-instructions alternative when the role is missing (`crates/cli/src/cli/operation.rs:189-223`).
- Project roles and additions are namespaced, and the authoring reference documents them.
- `{{command}}` is substituted in the bundled methods.
- AGENTS.md has the four planned parts.
- `seed-reviewer` is now an optional role, not the retired seeded policy.

**Minor:** the assembler stops at the first problem instead of listing every located one, as handbook-generation step 1 planned. The "Local tools" paragraph is prose kept in Rust rather than in the Markdown sources.

**Not covered:** I ran no tests or acceptance checks, didn't confirm the committed handbook matches a fresh generation, and didn't review the phase 7 record changes or Codex delivery.
