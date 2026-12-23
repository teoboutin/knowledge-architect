# Fitness review of docs/plans/native-delegation/README.md at d2f24a6da

Line numbers without a file are the plan's. D = demonstrated here or in a cited project source,
R = risk, C = a choice I would make differently.

## Starting point
Native Claude Code 2.1.354 subagent. I received the owner's messages (Q1448-Q1458), their global CLAUDE.md
and the principal checkout's AGENTS.md. None of the main session's replies, reasoning or tool calls. The
owner's messages reveal the preferred answer, so agreement with the direction is weak evidence. I listed what
the removed parts protect in before-plan.md before opening the plan, though the task and those messages had
already told me what it removes.

## Verdict
The direction survives. The incidents that justified supervision happened with native agents, the manager is
unreleased and Linux only, and definitions do solve role delivery. The plan is not ready to carry out. On Codex
its replacement route cannot write where the plan tells reviewers to write, and it moves reviewer context to a
source that no longer follows the reviewed commit. It also leaves evidence, continuation and slot release
without answers.

## Defects

### 1. D. On Codex, a reviewer launched from a feature worktree can use neither its slot nor its scratch
Plan: reviewers use "a pool slot" (57) and write report.md in scratch (327). AGENTS.md "Before editing" sends
the main session to a feature worktree and says to dispatch workers there. The trial also starts there (219).
Probe, free: `codex sandbox` 0.179.0, sandbox_mode workspace-write, empty CODEX_HOME, a throwaway repository
with the pool layout (probe/ here).

| Started in | scratch | slot | .git |
| --- | --- | --- | --- |
| principal checkout | write ok | write ok | refused |
| feature worktree | refused | refused | refused |

The manager passed `--add-dir` for slot and target and started in scratch (crates/harnesses/codex/src/lib.rs:59).
A definition cannot: harness-capabilities.md section 1 says sandbox settings do not override the parent.
Legacy slots, such as mine under .git/klarch/worktrees/, sit under .git. The probe found .git itself refused
even from the principal checkout; I did not probe a slot there. `worktree take` writes .git, so it needs an
escalation too.
The owner's own config is workspace-write with on-request approval and auto_review, so escalation may rescue it
there at the cost of a prompt or review for each write. A non-interactive run has nobody to ask.
"Set no permission limits" (184) does not grant any. Unanswered: which configuration an adopter must supply.
`assumption@routine-agent-access` and `design@knowledge-architect@ask-by-reliance` require stating it.
Not probed: a live Codex child with approvals.

### 2. D. Slimming the role gives up the reviewed commit's edition of more than the role
Plan 207-211 sees the edition problem for the role text only. Lines 182 and 236 move the project introduction,
map, method and reference catalogues out of the role into AGENTS.md. harness-capabilities.md section 3: instruction
files come from the main conversation. Confirmed on me: assigned to a slot at d2f24a6da, with a feature worktree
as working directory, I received ~/dev/knowledge-architect/AGENTS.md, the principal checkout's.
The two are identical today, so nothing went wrong this time.
Case: a branch adds a component or a project method. The reviewer's map lacks it, and nothing says so.
Breaks `former design review-scope (orchestration)` ("the role its author intended at the selected commit. The invoking
checkout can be dirty and the main branch can predate the change") and removes the ground of the declared
application in `assumption@cooperative-participants` ("We can give reviewers the instructions from the revision
under review"). The plan's table (57) claims only the checkout is preserved. Affects every branch here, since
sessions start from the principal checkout.
Direct answer: every review brief tells the reader to read the slot's AGENTS.md and role first, and to follow them
on a difference. v0.12.0's review skill said exactly this about disk copies. That is a read again, so state it as
the accepted limit of the "complete role" principle.

### 3. D. It reverses, without naming it, the decision to keep main-session duties away from workers
`design@methodology@root-introduction`, "Which parts should reach an assigned reader?": "Directing every worker
to the whole root page and copying that page into every role both expose them to the same problem."
Delivering AGENTS.md is directing every worker to the whole root page. inventory.md section 4 notes that this
subject assumes a worker without project introduction. The plan does not carry it over.
Native reviewers now also receive personal instructions. Mine contain "a standing, blanket authorization to
dispatch subagents", which contradicts the working condition against launching agents. The manager stripped these
(`former design independent-print (claude)`). The role needs a precedence statement: you are a worker, these duties of
AGENTS.md belong to the caller, dispatch nobody.
Related, R: Codex cuts AGENTS.md at 32 KiB. Ours is 23,922 bytes and its map, methods and references start
at byte 16,257, at the end. An adopter with a longer introduction or map loses exactly the catalogue that
slimming removed from the role, silently.

### 4. D. Someone looking for an old review's evidence can find nothing
Three separate gaps.
a. Claude Code deletes transcripts after 30 days by default (crates/cli/README.md:733, harness-capabilities.md
   section 5). The plan makes them the main evidence (344) and never mentions it. Only scratch loss is named (339).
b. Reports are saved "beside the working document" (319). A branch without a plan has no material/. The manager
   kept such reports automatically: 388 journal entries came from workers (79). Say where these reports go.
   .knowledge-architect/history/, which `journal export` writes, is a candidate, but the plan does not say so.
c. Existing evidence. The principal checkout holds 305 MB in .knowledge-architect/state, with reports stored under
   content hashes and located through SQLite. Committed material cites operations by id
   (docs/plans/engineering-knowledge/material/investigation/worker-delivery.md:53, 83). Step 6 deletes the only
   reader. Export what matters before that, or name the last revision able to read it.

### 5. D. Continuing with a reviewer after a repair has no answer
The table at 52-59 presents itself as what "need an answer". 61 lists what leaves unreplaced. Continuation is in
neither. It is a named part of `former goal independent-agent-delegation` ("continue an exchange without needlessly
repeating the investigation"), of `former design review-scope (orchestration)` (new subject, changed role text) and of
review.md:291. Six of 76 exchanges used it. Both harnesses can message a finished child, but it holds an old slot
path at an old commit, and that slot may have been released and reset for someone else.
Line 97 says what mattered in the goal "becomes the principle below". The principle covers independence. The
goal covers concurrency, availability to the owner and continuation. Removal is the owner's ruling and stands.
The sentence would tell a later reader that nothing else was given up.

### 6. D. The slot pool becomes the native agents' route without the safeguard, and no step supplies one
61-65 hands this to "whoever releases a checkout". But the pool is our tool, and `principle@managed-resource-lifetime`
applies to it: "establish that the managed work has stopped". The incidents in
`design@methodology@worker-lifetime-delivery` (running auditors' worktrees removed, 2.1 million tokens spent twice)
are native agents with checkouts, which is the configuration the plan makes standard. No step in 379-394 writes
the guidance. v0.12.0 said to release once every finding has its outcome and never to enter a slot. At minimum:
what to check before release, and to look for the first attempt before dispatching a second.
Codex detail: `codex exec` ends while a child still runs (harness-capabilities.md section 4).

### 7. D. The proposed prefix ownership contradicts a later decision the plan does not cite
198-203 returns to v0.12.0's rule and points only to its argument. `design@create@setup-ownership` replaced it:
"A name in an old installer namespace is insufficient evidence of ownership. The project may have adapted an
instruction or added a sibling file." Setup matches fingerprints, moves files to a recovery directory and leaves
the rest; "Only the owner can decide to discard unique work" (`principle@protect-project-work`).
Case: a v0.12.0 adopter who added or adapted a file under our prefix. Current setup keeps it, the plan deletes it.
`transcript-reviewer` and `spec-first-reviewer` reuse old file names, so an adapted copy is overwritten.
Often recoverable from Git, and v0.12.0 reported adapted files as findings, so probably rare. The rule can still be right
for files after adoption. Keep setup's route for the first upgrade.

### 8. D. The harness instructs agents against the report contract
327 is to be put in every role. My system prompt on 2.1.354 says: "Do NOT Write report/summary/findings/analysis
.md files. Return findings directly as your final assistant message — the parent agent reads your text output, not
files you create." 2.1.347 fixed the refused write, not this instruction. I wrote this file because the assignment
requires it and the owner's messages ask for it. Another agent may reasonably obey the harness.
Have the text acknowledge the conflict. Trial item 4 should repeat over several runs, since one success shows little.

## Omissions with smaller or conditional consequences
- **D. `[agents] harness` is not mentioned.** Which definitions does a project get? `design@check@agents-table`: a
  missing table means Claude, an empty list enables none, and instructions are required under every selection.
  A Codex project without the table would get Claude files; an empty list has no stated meaning for definitions.
- **D. Two Codex conditions in the capability study are missing from 171-177.** Project agents need a trusted
  project; otherwise the child is not created ("unknown agent_type"). Default is three children at once, while 311
  expects three or four reviews owed. Setup guidance needs both. The refusal is at least visible.
- **R. The interim route weakens at step 2.** 381 promises a working route at every step. The manager reads the
  committed role and disables AGENTS.md (`project_doc_max_bytes=0`; Claude memory off). After slimming, its workers
  lack project context until step 6 except for a line telling them to consult AGENTS.md, the unguaranteed read the
  plan objects to at 147. Slim last, or generate slim definitions while the published roles stay whole.
- **D. "Nothing is removed before that trial succeeds" (16) conflicts with step 1**, which removes both goals before
  the trial at step 3. If the trial fails, the record has already dropped them. Remove them with the crates.
  issue@orchestration@orchestration-ownership cites both, so `check` needs that repaired in the same commit.
- **The trial is too narrow to authorise the removal.** One role, one launch, this repository, the owner's
  permissions. Add: writing to slot and scratch on Codex under default settings, parallel reviewers, a
  reassessment after a repair, and a generated adopter project.
- **Q1459 against `design@methodology@review-axes`.** The plan sees the owner's Q532 and Q1104. It does not see that
  this subject, which it tells readers to consult (233), rejects letting a table fix the number of readers: "Our
  earlier list of review axes grew by one after each failure". "Owed when the condition holds" with "one agent takes
  one role" does that again. Owing the question and choosing the number of readers can be separated. That needs the owner.
- `assumption@main-session-coordination` and `design@knowledge-architect@work-coordination` rest on the journal for
  finding a session and its workers. Reviewers also lose the evidence cutoff of `former design review-scope (journal)`, so a
  late reader can meet another reviewer's findings in the parent transcript. Revise both subjects. The inventory
  lists work-coordination; the plan does not.

## Who is disappointed

| Use | Outcome |
| --- | --- |
| Main session on Claude Code | Mostly served, and better than today: native messages, no polling. Hits 2, 3, 6, 8. |
| Same on Codex | Not served from a feature worktree under workspace-write (1). Also trust, `fork_turns`, three children, encrypted briefs (plan names the second and fourth). |
| Upgrade from v0.12.0 | Loses nothing from the crates, absent there. Regains agents, on more platforms. At risk: adapted files (7), choice of harness, own skills naming retired agents. The names table (249) belongs in the migration notes. |
| Old evidence, months later | Often disappointed (4). |
| Unusual harness | Gets no guarantee of a complete role. The principle limits itself to supported harnesses, which is honest. Loses the one route that worked from any shell on Linux. `claude -p --agent <name>` gives a replacement for Claude reviewers; Codex has no such option. Line 59 says "a direct command" and names none. Write it down. |

## Challenges the plan withstood
- Role delivery by definition: a 380 KB body arrived whole on Claude (capability study), and no Codex limit was found.
- `fork_turns`: the 0.179.0 binary's tool text confirms omitted means full history, and accepts AGENTS.md as a
  reason to set overrides, which favours trial item 2.
- local-state: consumers are execution, journal, orchestration and cli only. Removable as the plan expects.
- 16 KB of duplication: the shared part of fitness.md is 16,096 bytes and, links aside, every line is in AGENTS.md.
- The six crates are absent from v0.12.0 (inventory; I did not query crates.io).
- Loss of the clone-wide limit and crash recovery: acceptable. They guarded processes we launched ourselves.

## Not examined
No paid run, no live Codex child, no Windows or macOS. I did not open the two engineering-knowledge reports, nor
recheck the capability study's probes beyond the points above. `cargo klarch check` passes in the slot.
