# Agent instructions review, 63a6d5231..f30975dda

Question given: can each reader act on what actually reaches them?
Checkout: /home/teo/dev/knowledge-architect/.git/klarch/worktrees/2 at f30975dda, not edited (only `target/` was built).
`B` is crates/knowledge/methodology/src/handbook/bundle.

## Answer

- **Main session:** yes for an ordinary review. It is left guessing about launching an investigator (3), two cases of a
  missing or outdated role (4) and a review of something uncommitted (5).
- **Reviewer or investigator:** yes. I could act on what I received. Two sentences that were sound before
  this range became weaker in the repair (1, 2).
- **Someone setting up:** yes for Claude Code. For Codex the page is honest about the sandbox but its trial starts in the failing place (6).

Nothing found makes the ordinary route fail. Findings 1 and 2 are small edits with the largest effect, since they reach every agent.

## Findings

### 1. A reviewer with a slot is no longer told to write nowhere else

Demonstrated loss in the text. That someone will act on it is a credible risk. Introduced by this range (c9b07ce4b).

- Before, agent-conditions.md: "Work in the checkout your assignment names. [...] Elsewhere, write only in your scratch directory."
  Before, review.md step 4: "Tell it to work in that checkout and nowhere else."
- Now, agent-conditions.md: "If the assignment gives you a slot of the worktree pool, you may edit and build in it to try
  something. The caller will discard those changes. Otherwise the checkout may hold someone's unfinished work. Write only in
  your scratch directory." Step 4 now says only "Say that the checkout is a pool slot."
- The last sentence cannot govern a slot holder, who has just been allowed to edit the slot. It belongs to "Otherwise".
  So a slot holder has a permission and no boundary. The caller is no longer told to supply one either.
- Case: a reviewer with a slot wants a trial in the author's feature worktree, where its shell starts, or in a directory it makes
  in the home directory. It follows "Begin every command that writes with `cd <absolute directory> || exit 1`" and
  breaks nothing it was told. The `cd` rule prevents an accident. It does not say which directories are allowed.
- Both recorded incidents (`grounding@methodology@failed-directory-changes`) involved slot holders. The plan's
  agreed text says "The reviewer works there and nowhere else", and `design@methodology@agent-definitions` says "allow edits only in a pool slot".
- Reviewer roles have a partial substitute, "establish where you can safely make changes". The investigator role has none.
- In the same list, "Its Git repository is shared with other sessions. Never push, and never change branches" is now a
  separate bullet after two bullets about slots. "Its" used to mean the assigned checkout and now reads as the slot's.
  An investigator given the author's checkout can take the ban on changing branches, stashes and configuration as not
  addressed to it. That is the reader for whom it matters most.

### 2. The instruction to fetch AGENTS.md no longer covers a cut or merely older copy

Demonstrated mismatch with the design. Consequence is a credible risk. Introduced by this range (c9b07ce4b).

- Before: "If they are missing from your context", where "they" was the project map and the lists.
- Now: "Your context can hold an older edition than your checkout. If it is missing, or if the work you examine changes that file, read AGENTS.md".
  "It" is now the file or the edition.
- **Cut copy.** Codex stops at 32 KiB, and setup.md says "The project map and the lists of methods come last". An adopting
  project with a long introduction delivers an AGENTS.md without them. The file is not missing, so a literal reader goes on
  without the map and never learns that methods exist. This repository's file is 24,618 bytes, so it would not show here.
  The design still states the old condition: "if the map or the lists are missing".
- **Older copy.** The reader is warned of it and given nothing to do unless the examined work changes the file. Case: an early
  commit of the branch adds a method and a component, the session started on main, and the review covers only later
  commits. The examined work does not change AGENTS.md. The reviewer uses the old map.
- Naming the map and the lists again, and asking for the checkout's copy whenever the session started elsewhere, would cover both.

### 3. May a session launch an investigator without asking? Two readings

Ambiguous authority. Introduced by this range (f30975dda), whose new contrast sharpens an older vagueness.

- AGENTS.md: "You may launch your harness's own agents for a mandatory review without asking. Other paid workers still need permission."
- investigate.md: "In Claude Code and Codex, launch the agent `knowledge-architect-investigator`." It says nothing about permission.
- Reader A: an investigator is a paid worker outside a mandatory review, so ask each time. `independent-scrutiny.md`
  supports this: "Any other paid worker still needs permission."
- Reader B: "other paid workers" means managed ones. The method tells me to launch, so I do.
- Case: a session in an adopting project, whose owner is away, must "investigate before judging the scope of a change". A stops or
  reads everything itself. B spends quota the owner may think reserved. This owner's personal file grants
  delegation, so the problem stays hidden here. Setup's "Launch an investigator on a small question" meets the same doubt.
- An optional extra reader, such as a second opinion on a repair, raises it too.
- Q1470 as summarised in the plan settles only the mandatory round. Whether it was meant to restrict investigators is for the owner.
  The answer is needed in investigate.md, where the launch is taught.

### 4. The table for a role that is missing or outdated omits two cases

**Claude Code left out of the selection.** Demonstrated in a trial project. Introduced by this range (new table).

- "Claude Code offers no such agent | The session started before the definitions existed, or in another directory | Ask for a
  session started in a checkout that has them."
- With `harness = ["codex"]`, `generate` retired every Claude definition and `check` passed. No checkout has them.
  A Claude Code session there asks the owner for a restart that cannot help. The Codex row names this cause for Codex only.
- The fallback survives. The .toml definition or the page in handbook/roles/ can be read, although the example path does not exist.

**Codex with an outdated role.** Credible risk, untested. The omission predates the range, which carried it into the table and the design.

- "Your branch changes the role | Claude Code uses the edition of the directory where the session started, with no warning".
  No row covers Codex, so a Codex reader concludes it is safe.
- The project's own study (docs/plans/native-delegation/material/harness-capabilities.md:33) found that a session in a linked
  worktree used that worktree's .codex/agents, and that children share the parent's directory. A session started in the
  principal checkout would then give main's role, reread at each launch, without a warning.
- Setup says that under `workspace-write` only the principal checkout let an agent write. So the place where
  a Codex reviewer can write is the place where it gets the old role. A launch from the principal checkout with a changed role would settle this.

### 5. "At the commit under review" is mandatory, yet some reviews have no commit

Two readings of an essential responsibility. Introduced by this range.

- review.md: "Give every reviewer a checkout of its own at the commit under review", under a heading only the owner can except.
- Same page: "For a live proposal, give the reader the relevant draft or sketch and the choice still open", and transcript
  review is mandatory "even if the only result is an issue or a small fix".
- Case: a session wants a design sketch challenged before writing it down. One reader puts the sketch in the assignment with a slot at
  HEAD. Another thinks it must commit first, or that the review does not count, and postpones it. That defeats "Ask while the answer can still change what follows".
- The owner required a slot for each reviewer. The unclear part is only which commit when the subject is not committed. One clause would do.

### 6. Smaller points

- **Setup's trial, for Codex.** "Try it once. Launch an investigator [...] from a feature worktree" follows the statement that a session
  started there "could write to neither directory". The reader can now interpret the failure, but the trial cannot pass before the
  project solves the sandbox. Say so, or say to do that first. The statement is from this range and the trial line is older.
- **A scratch directory that cannot be written.** The role covers "If no scratch directory was named". Under that sandbox it is
  named and refuses writes. "Try another permitted route" suggests replying in full but does not say so. A short reply with a path to nothing loses the report. Older than this range.
- **.gitignore** still describes CLAUDE.local.md as "The owner's local instructions for Claude Code, loaded at launch". Setup says
  such a file keeps Claude Code from reading AGENTS.md. Raised in the earlier report and still there. Older than this range.
- **Directories for investigators without a slot.** "Where the project keeps temporary files" leaves an adopting project with no
  convention to choose for itself. Workable. From this range.

## Observations of the earlier report

| No. | State | Basis |
| --- | --- | --- |
| 1 Investigator may edit the author's checkout | Resolved for that reader | Editing now depends on a slot. The repair caused finding 1 above. |
| 2 Missing or stale role | Mostly resolved | Actions, a fallback and "Wait with integration" are stated. See finding 4. |
| 3 Precedence too broad | Resolved | The owner's prohibitions and essential responsibilities bind, and conflicts go to the caller. |
| 4 Authority to launch | Resolved for mandatory reviews | See finding 3 for the rest. |
| 5 How parts fit together | Resolved | In the duties of review.md and contribute.md. |
| 6 Overwritten report | Resolved | New slot, new scratch directory, and the role keeps an earlier report. |
| 7 Old rule in integration.md | Resolved | The bullet now points to the duties. |
| 8 Codex switch hidden | Resolved | The setting is introduced by itself with its default. `init` without the table produced Claude definitions only. |
| 9 CLAUDE.md advice | Partly | A file above the project is covered. .gitignore is not. |
| 10 Write access | Partly | The observation is in setup and grounding. See finding 6. |
| 11 After compaction | Resolved | Note the take, agents and questions. `worktree list` showed the lease and agent name in my trial. |
| 12 Older AGENTS.md | Partly | Trigger widened to any change of the file, and narrowed otherwise. See finding 2. |
| 13 Transcript access | Mostly resolved | Step 4 asks for the exchange and range. From this agent, `journal transcript` resolved to the calling session. Claude Code only. |
| 14 Smaller points | Resolved, except naming `CARGO_TARGET_DIR` | A slot's own target/ is the same directory here, so little is lost. |

## What I received, compared with the generated file

- I was launched from the definition, by Claude Code 2.1.354. The opening, the role, the working conditions and the
  report section reached me whole, with the wording new in this range. I compared by reading, not with a program.
- The feature worktree and my slot are at the same commit, so this run cannot show which directory supplied the role.
- AGENTS.md arrived whole, with the map and lists. A diff found the feature worktree's copy and the slot's identical.
- I received the owner's personal instructions and the assignment, and no conversation. I started fresh.
- My shell started in the author's feature worktree and returned there between calls, as the text warns.
- The harness told me not to write report files. The sentence on that in the role settled it.
- The harness also delivers only what is passed to a hand-back tool and asked for the full report there. The role asks for a short summary. I followed the assignment.

## What withstood examination

- **Which questions arise.** A one-line fix, a typo, an observation issue, a closed issue and a plan each got a clear answer.
- **Exemption and mandate.** AGENTS.md and review.md agree on typos and observations. "Once is enough for each part" removes the old misreading.
- **Fallback.** A general agent reading the slot's definition gets the right edition when a branch changes a role, and the reader is told to report the weaker delivery.
- **Adoption outside Rust.** In a documentation-only project, `worktree take` first refused because target/ was not ignored. Its message gave the
  fix, and the next take printed everything step 2 promises. Release behaved as described.
- **Parity.** All 11 Codex definitions hold the same text as the Claude ones, and every link target exists from the root (anchors unchecked).

## Limits

- No agent was launched and Codex was not run. Statements on Codex rest on the project's grounding and study.
- Read in full: review.md, contribute.md, and the instructions and investigator definitions. Read in part: author.md (its
  last section was not reached), setup.md, investigate.md, plan.md, the cold and transcript roles, and the delegation plan (its later sections on reports and transcript tools were not read). Other roles only through the parity script.
- I read the earlier report after noting most of the findings above. The assignment's list of topics had already pointed at some.
- Trial projects remain in `trial/` beside this report. No process of mine is still running.
