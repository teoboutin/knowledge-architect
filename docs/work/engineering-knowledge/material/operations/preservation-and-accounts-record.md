# Intermediate review of preservation, foundations and kinds of account

Operation `11827c8d74bdb99640b6f954c23b95cc`, 2026-12-21. The reports as the worker manager kept them, saved before its removal.

Claude at 6acc25bba, compared with 2c19d2c31.

# Knowledge review: Foundations through Kinds of account

The reorganisation is mostly sound, but I found two defects worth fixing before moving on:
- The restored worktree evidence leaves out the reason sessions enter a worktree with `cd`.
- `preserving-understanding` attributes the pruning results to an admission test that did not exist yet.

`cargo klarch check` passes with no findings, so it catches none of what follows. "KoA" is `kinds-of-account.md`.

## Findings

### 1. The worktree restoration omits the evidence against `EnterWorktree` (demonstrated loss)

**Where:** `crates/harnesses/docs/grounding/claude-worktrees.md`, `feature-worktrees.md:5-20` in worktree-pool, and KoA's "The surviving findings now have a home".

**What was known.** At v0.12.0, `session-moves-in-by-cd` in `where-a-session-works.md` rejected Claude's native `EnterWorktree`. The old grounding file held the evidence, from Claude Code 2.1.337:
- The tool isolates the session and its subagents to the worktree.
- Four reviewers were refused entry to their slots, commands naming a slot, or writes of their reports outside the worktree.
- According to the documentation, entering a path outside `.claude/worktrees/` prompts the owner every time.

**What remains.** The design says a session enters "by changing to the directory", with no reason against the native tool. Outside plan material, `EnterWorktree` appears only in the notes about `gitBranch`. The Q1306 proposal the owner approved did not mention this omission.

**Consequence.** Someone modernising the entry step could adopt the native tool and block access to slots or scratch, which lie outside the feature worktree.

**The same gap reaches the handbook.**
- The restored finding says a call sent in the same message as `cd` ran in the original checkout, in three runs of three.
- The v0.12.0 primer turned that into a rule: send nothing else with the `cd`.
- `concurrent-work.md` now says only "Work in the directory printed on the first line."
- A session that sends `cd` and a commit together could therefore commit from the main checkout.

**Uncertainty:** nobody has retested current Claude versions, or workers launched as separate processes. A trial of both would settle whether the constraint still applies. The historical reason is worth recording either way.

### 2. The pruning experience is attached to the wrong test (demonstrated inaccuracy)

**Where:** `preserving-understanding.md`, "Why recoverability makes a poor test". It says "We tried admitting only knowledge a developer needed and could not cheaply derive. In our pruning passes readers interpreted the tests differently."

**What the commits show:**

| When | Commit | Event |
| --- | --- | --- |
| 12 Dec, 20:16 | 418abc00c | First pruning pass |
| 13 Dec, 00:17 | 642afe21c | Second pass, with repaired tests |
| 13 Dec, 10:51 | 3d1080101 | The "needed and not derivable" goal is adopted |
| 13 Dec, 12:43 | 1d7c25ca9 | The record gate is created |

- Both passes used the older entry tests, which asked about contracts, number of sites, external behaviour and costly evidence.
- 3d0f60f4d says those tests "decided placement, not need". The gate was proposed partly in response.
- It also says the disagreements were defects in the tests, repaired before the second pass.

**Consequence.** A reader concludes that the recoverability gate was tried by pruning and failed. Someone who learns the real order could dismiss the whole warning and rebuild the gate.

**The relevant argument is missing.** In 4eb69e1f1 the owner ruled the cost comparison ill formed. Reading a record is always cheaper than deriving it again, and the owner thought no session could estimate how often it would be read unnecessarily. I found that only in a saved plan report.

The passage also cites no source, so a reader cannot discover the error from the text.

### 3. The transcript finding hides which version it covers (demonstrated, smaller)

**Where:** `grounding@harnesses@claude-worktree-transcript`.

- Its applicability heading is "Historical transcripts after entering a linked worktree". The body gives no version or date.
- Opening `design@transcript@branch-sessions-by-git-branch-or-worktree` delivers only that heading, so the new reliance declaration does not reveal the condition.
- KoA itself says to keep versions and dates beside the evidence.
- The old file was written on 6–7 December. It ties the session that landed feature worktrees to 2.1.337, but gives no version for the later `cd` session. State what is known and mark the rest unknown.

**Related gap in `feature-worktrees.md`.** Avoiding permission prompts is its reason for accepting the Cargo configuration cost. The finding it relies on says nothing about prompts. The v0.12.0 design said only that the harness "may" raise them.

### 4. An owner observation is stronger than its source (attribution risk)

**Where:** `foundations.md:11`, "The owner has seen agents work around a troublesome requirement without ever asking whether the project still needs it."

- The closest source I found is transcript L27239. There the owner says that "under our current instructions, a session will never try to argue against a goal, it is not what we ask of it".
- That describes a consequence of the old instructions. It does not report agents working around goals.
- At L27251 the owner says agents do ask when his own request conflicts with a goal.

**Consequence.** A reader may treat this as observed agent behaviour and miss that the instructions caused it.

**Uncertainty:** I searched by keyword, so another statement may exist. Citing it would resolve this. Otherwise, restore the condition.

### 5. The recording method does not lead back to the new comparison (minor opportunity)

`design@knowledge@kinds-of-account` says writers can use the same questions to choose a home. Its only handbook reference is in `investigate.md`. The matching table in `record.md` ("Purpose / Where to put it") has no source comment. Someone revising the comparison would not find that use by reverse lookup.

## Knowledge at risk when the plan retires

- **Pruning results.** The counts, the repaired tests and the owner's cost argument have no maintained grounding. `workflow-probes` keeps only the earlier trial on 178 decisions.
- **Path quick-fix census.** The "two meanings" lesson is now in `preserving-understanding`. The figures and their correction are not, and `recording.md` leaves that open for the Check migration. `design@check@id-lints-write-no-fix` still does not give the lesson as a reason.
- **Source of the Thaum example.** KoA gives no commit. It is b9f9d8e46, named only in the plan.

## What held up

- **Plan layout.** Closing the "three units" issue is justified. The layout check and the plan anchors share one discovery function, and the title check follows those anchors.
- **Relative links in plans.** The rewritten account matches the navigation rule in the resolver.
- **Case K16.** The thirteen explanations in three components are supported at 6c4ac13c5.
- **Splitting evidence.** The seven disputes and the file-walk split match their sources. Both current walk subjects still work separately.
- **Reliance declarations.** The Codex declaration delivers its installation limit. Leaving `grounding-subjects` undeclared is right, since the finding is only an example there.
- **Moved subjects.** The `preserving-understanding` citations I followed still reach relevant text, and the investigation link was correctly redirected.
- **Reviewer brief.** The new structure section asks for consequences and avoids demanding use of every feature.

## Coverage and limits

- I read the three new areas, `connections.md`, the non-plan changes and the four newest recovery reports. I read `recording.md` only in part.
- I sampled the conversation by keyword and read the Q1296–1309 exchanges closely.
- I did not reproduce the plan-link issue, run the test suite, retest Claude Code or try a custom register.
- I made no project edits, and nothing is still running.
