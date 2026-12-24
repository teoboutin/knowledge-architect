# Review the delivered knowledge brief and recording guidance

Operation `e05ccf7e4ec8c186ff60689cfc3150f8`, 2026-12-21. The reports as the worker manager kept them, saved before its removal.

Claude at 6acc25bba, compared with 89d6ac4d4.

The instruction changes hold up, and I found nothing that should block them. They arrive intact, agree with each other, and keep the reviewer's authority unchanged. Applying the new role to this commit turned up one evidence gap in the record. I also found three smaller risks in the wording.

## Findings

### 1. A new reliance declaration leads to evidence that lacks its main premise (demonstrated)
**Location:** `crates/worktree-pool/docs/design/general/feature-worktrees.md:12-20`, and `grounding@harnesses@claude-worktree-entry`.

- **What the design argues:** it rejects directories outside the checkout partly because they risk "repeated permission prompts". It accepts inheriting Cargo configuration "to avoid those prompts".
- **What the evidence covers:** branch naming and whether a `cd` persists. It says nothing about prompts or approval.
- **What was left out:** the archived report at v0.12.0 has a related reading. Entering a path outside the harness's own directory with `EnterWorktree` asks for approval every time. It also records that `EnterWorktree` isolated the session and blocked subagents from their slots. Outside plans and changelogs, I found no current file that states either result.

**Consequence:** someone reconsidering the Cargo tradeoff follows the declared premise and cannot check the reason for it. `check` passes, so nothing flags this.

**Uncertainty:**
- The archived reading may not support the prompt claim as written. It concerns `EnterWorktree`, and by its terms it would also cover the location the project chose. The current design enters by `cd`.
- The prompt claim was already there before this commit. What is new is the declared grounding for it.

**What would settle it:** find the source of the prompt claim, or mark it as unverified. Copying the archived sentence across without that distinction would overstate the support.

### 2. The new role section never asks about placement (credible risk)
**Location:** `.knowledge-architect/handbook/roles/knowledge.md:32-51`.

The opening sentence covers the whole model. The three bullets cover only principles, direct reliance, and splits or titles. They are not introduced as examples. Not covered:
- the kind of account
- the owning component
- an operating assumption buried in prose
- a collection that needs its own register

The rationale in `independent-scrutiny.md` says the earlier reviewer "explicitly examined placement and splits". Only splits came through as an explicit prompt.

**Case from this commit:** findings specific to Claude Code went into `harnesses`, although a `harnesses/claude` component exists. Their users are Transcript and Worktree-pool. The placement is defensible, but a reviewer working from the bullets would not ask about it.

One reader could treat the bullets as the full scope, while another follows the opening sentence into Record. I have not seen a reviewer miss this. One placement question, or a phrase marking the bullets as examples, would be enough.

### 3. The numerical-methods row no longer says where users should be told (credible risk)
**Location:** `.knowledge-architect/handbook/methods/record.md:135`.

"Tell users where a release departs from the ideal method" names no home, while the next two sentences name design and grounding. It could mean the shared collection or separate user documentation.

The design account in `kinds-of-account.md` does choose: one reference for both audiences, because two descriptions can drift. A handbook reader does not receive that reason. The advice at lines 138-143 about one shared explanation reduces the risk but does not address release departures.

The new row is still better than the old one, which could hide the departure from scientists.

### 4. Record does not say that the applicability title must carry the condition (improvement)
**Location:** `.knowledge-architect/handbook/methods/record.md:496-501`.

The paragraph correctly says that `show` delivers titles. It does not say that a vague title therefore delivers little. This commit has both kinds:

| Title delivered by `show` | What the reader learns |
| --- | --- |
| "One installation with Codex CLI 0.177.4" | The limit itself |
| "Historical transcripts after entering a linked worktree" | The topic, but not that no version-independent rule was established |

The harm here is small, because the Transcript design states that limit in its own text. The grounding reference shows a good title but does not explain why it works.

## What held up
- **Delivery:** a preview of a knowledge review, not launched, contained the full new section. Regeneration changed no files. A recorded earlier brief lacks the section, as expected.
- **Reliance advice:** I opened all three arguments with new grounding declarations. Each showed the finding and its applicability title. The Codex example works as the rationale describes, and the base edition had no such declaration.
- **Omission versus overstatement:** Record keeps declarations optional. The role asks for a consequence and says an unused feature is no defect. I found no new obligation to declare reliance everywhere.
- **Authority:** the role gives no new permission to edit or decide, and removes none.
- **Cited evidence:** the seven disputes over single-decision entries are in the cited grounding.

## Minor observations
- "Documentation model" appears in the role without a definition. Elsewhere it is mainly a term from the goals. The examples make it understandable.
- Record grew from 30,877 to 31,363 bytes. It was already past the 30 KB prompt to consider a split. A direct file read returned all of it. `cat` cut off the slightly larger `author.md`.

## Coverage limits
- **Owner discussion:** I read only the first 100 transcript lines. A wider read was refused by the permission mode and I did not retry it. My view of what was authorised rests on the committed plan, `docs/plans/engineering-knowledge/recording.md`. It proposes teaching the delivery consequence where authors decide to mark reliance. I did not find an owner ruling for the new role section, and I cannot say that none exists.
- **Reviewer behaviour:** no run of the new role was available, so its effect on reviewers is untested.
- **Leftover file:** `/tmp/klarch-b1221-conv.txt` holds the conversation excerpt I read. My cleanup command was refused, so please delete it. I left no commands running.
