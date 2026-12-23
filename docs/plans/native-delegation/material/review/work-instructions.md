# Agent instructions review: native delegation, fe8491e4f..63a6d5231

Checkout: /home/teo/dev/knowledge-architect/.git/klarch/worktrees/2 at 63a6d5231. Nothing in it was edited.
Paths below start at its root. `HB` is .knowledge-architect/handbook.

## Answer

- **Reviewer from a definition:** yes, mostly. The definition stands alone, says what to ignore, where to work and
  how to report. Weak points are the precedence rule (3) and a second report overwriting the first (6).
- **Main session, ordinary case:** yes. It can find the questions, launch, collect and judge. It cannot do so when
  the definition is unavailable or stale (2), its authority to launch is unclear (4), and two
  essential points are lost or contradicted on the way to integration (5, 7).
- **Investigator without a slot:** no. Its role grants permission to edit what may be the author's live tree (1).
- **Someone setting up:** Claude Code mostly yes. A Codex-only project can follow the page and get no Codex agents (8).

All findings come from reading the text and code and from command help. None is an observed failure of a native run.

## Findings to resolve before relying on the text

### 1. An investigator without a slot is told it may edit the caller's checkout. Demonstrated conflict in the text

- HB/methods/investigate.md:539-543: name "the checkout to read". Take a slot only "when it needs a fixed revision
  or a place to build". So the ordinary investigator gets the feature worktree or the principal checkout.
- The investigator definition, "While you work" (shared fragment agent-conditions.md): "You may edit and build in
  that checkout to try something. The caller will discard those changes."
- Case: the main session has uncommitted edits and asks "who else reads column seven?" in its feature worktree. The
  investigator adds a debug print to try something and leaves it. The caller either commits it unknowingly or
  discards it together with its own work. Two parallel investigators can also disturb each other.
- The caller's page never says that the investigator may write, or that it must discard anything.
- The sentence is right for a reviewer, who always has a slot. Condition the permission on a slot
  taken for the agent, or always take one. The first keeps small searches cheap.
- Smaller gap in the same place: "Give each investigator a scratch directory of its own" does not say where
  one comes from without a slot.

### 2. No usable route when the definition is missing or stale. Demonstrated gap

HB/methods/review.md:200-207.

- "If your branch changes a role, start the session that launches it in the feature worktree." The reader is a session
  already running, normally from the principal checkout, as AGENTS.md "Before editing" directs. It cannot restart
  itself. The text does not say to ask the owner, or how to pass the work to a new session.
- Launching anyway succeeds with the old role and gives no signal. Nothing suggests checking which edition arrived.
- "Repair the cause" gives one cause, Codex trust, with no action. For Claude Code the
  likely cause is a session started before the definitions existed, or elsewhere. It is not named.
- The general agent told to read the role is discouraged. The managed route, which takes the complete role from the
  reviewed commit, is described at line 226 only as "for a worker from another harness". It is the documented
  route that would serve here, and the text steers the reader away from it.
- "If you cannot launch the role, tell the owner what remains unexamined." Two readings. (a) Telling the
  owner discharges the duty and I may merge. (b) Review is mandatory, only the owner can waive it, so I wait.
  Lines 11-12 favour (b), but this sentence reads like an exit. Say that integration waits for a review or a waiver.

This very review is such a case. I am a general agent told to read the role with the file reader, which the page
discourages without offering that precaution. The read arrived whole here (293 lines).

### 3. "If other instructions conflict with them, follow the role and the assignment" is too broad. Credible risk

Every definition, opening paragraph (agent-opening.md).

- Its purpose is to set aside main-session duties. The next sentence already does that precisely.
- As written it also ranks the caller's assignment above the owner's standing prohibitions in a personal or project
  file, and above the essential responsibilities. AGENTS.md says the opposite: "Workers raise it with the main
  session. Follow the responsibility unless the owner has deliberately decided to depart".
- Case: the owner's file forbids builds under /tmp, or paid services. An assignment asks for either. One
  reader follows the assignment, another raises the conflict. "Launch ... paid services only if the assignment asks
  for it" strengthens the first reading.
- Nearby legitimate case: harness text discouraging report files. The report section already handles it by name.
- Limiting the sentence to how the work is arranged and reported, and keeping prohibitions and conflicts for the
  caller, would keep the benefit.

### 4. May the session launch a mandatory review without asking? Ambiguous authority

- AGENTS.md "Using project tools": "Paid worker launches and irreversible actions need appropriate authority. Access to
  a tool alone grants no authority to act." HB/methods/plan.md:84-88 treats spending quota on reviewers as something to
  settle with the owner.
- review.md makes review mandatory and says "The main session launches them". It says nothing on cost or authority.
- One reader launches because review is mandatory. Another stops to ask, or reports that no authority was given.
  Harness prompts often discourage launching agents unasked, which favours the second. This owner's personal file
  grants it. An adopting project has no such file.
- The project has to decide. Does the mandatory round carry its own authority on the native route? State it in
  AGENTS.md or review.md. I found no ruling on it in the parts of the plan I read.

### 5. How the parts fit together is mandatory in AGENTS.md and missing from the methods' duties. Demonstrated omission

- AGENTS.md: someone must examine "each part of the work and how the parts fit together".
- The old review.md duty said "Include consequential interactions between changes reviewed separately". The new duty
  requires only the questions in the tables, and no row asks about interactions. Contribute's duty points to the same
  tables. What remains is a guidance question at review.md:85-87 and a row at line 404.
- Case: correctness, architecture and record specialists each answer their row. After compaction the session restores
  review.md and contribute.md, checks every row and integrates. Nobody examined the interaction, and nothing it
  reread called that a breach.
- Restore the sentence in the review duty and in the check in Contribute.

### 6. Going back to a reviewer can overwrite its first report. Demonstrated in the text, consequence conditional

- The role always writes `report.md` in the scratch directory its assignment names. review.md:364-366 tells the caller
  to continue the same agent with a new revision and checkout. It mentions neither a scratch directory nor a file name.
  A continued agent with the same scratch replaces its original findings.
- The caller is told to read the report before judging "a finding that matters", and without a plan to keep only
  "the summary". So the original may exist nowhere else.
- "A checkout at that revision" gives no action. Line 222 says to keep the slot, but a kept slot is at the old
  commit. Should the caller take a new slot or move the old one? The role forbids changing branches and does not
  mention a detached checkout.
- A new take per return would settle all of this, since each take creates a new scratch directory. Then the reason
  to "keep the slot" needs restating, for example to preserve the reviewer's experiments.

### 7. This repository's integration text still teaches the old rule. Demonstrated contradiction

HB/methods/contribute.md:67-69, from .knowledge-architect/handbook-src/integration.md:18.

- "For gaps, ask readers directly or use the managed review operation. Choose coverage according to the consequences.
  A single reader checking an issue against its source can be enough."
- The duties 45 lines above now say each question must be answered. This is the last passage read before merging. It
  presents coverage as discretion and names the managed operation as the tool. This contribution edited the same
  source file but left this bullet.
- "Once is enough" also meets HB/methods/plan.md:265-267 ("Before each integration ... make sure independent review
  covers it") and plan.md:325 ("in proportion to the consequences"). Those can be reconciled. The bullet cannot.
- The default integration fragment for other projects is fine.

### 8. Setup hides the switch for Codex agents behind managed operations. Demonstrated

HB/references/setup.md, "Make the first contribution possible".

- "For managed operations configure the installed providers in knowledge-architect.toml" introduces
  `[agents] harness`. The setting now also decides which definitions exist.
- Without the table, `Manifest::harnesses` (crates/knowledge/model/src/manifest.rs:791) returns `claude` alone.
- Case: a Codex project that will not use managed workers skips the paragraph. No Codex definition is generated. The
  launch fails with an unknown agent type, and setup and review.md both explain that error by missing trust. The
  reader investigates the wrong cause.
- Introduce the setting as the choice of harnesses, state the default and list a missing definition as a cause.

## Lesser findings

### 9. Setup's CLAUDE.md advice fails for two of the files it names. Credible risk

- "In the project or in a directory above it ... remove CLAUDE.md." A file above the project can serve other projects.
  Moving its content into this handbook and deleting it would harm them. Say what to do there, or leave it to its owner.
- A CLAUDE.md holding only `@AGENTS.md`, which the previous edition recommended, does deliver AGENTS.md. The new text
  says any existing CLAUDE.md prevents that. Harmless if the reader removes it, but the statement is false for it.
- This repository's .gitignore still invites a CLAUDE.local.md "loaded at launch". By the new text such a file would
  hide AGENTS.md. None exists in the principal checkout today. I did not test the harness behaviour.

### 10. Setup states the write requirement without a way to meet it

- "The project decides how to allow this" follows a ruling recorded in the plan (Q1463), so I do not question leaving the choice open.
- But the plan knows more. A Codex probe from a feature worktree could write to neither directory, and
  from the principal checkout it could write to both. That is only in docs/plans/native-delegation. Setup's trial
  tells the reader to launch from a feature worktree, the failing case, without saying so.
- Preserve the observation in grounding and give setup one sentence on it before the plan is retired.
- "Codex needs to trust the project" likewise gives no action.

### 11. Nothing helps a session find its running reviews after compaction

- The take id is needed to release, the agent id to continue, and the scratch path to collect. The method never says to
  note them. `cargo klarch worktree list` shows each leased slot with its take and agent name, but review.md does not
  mention it. The list prints no scratch path or harness agent id.
- One sentence under "Collect the report" would do. Suggest the plan, when there is one, as the place to note them.
- The assignment and the questions given to each reader are not kept either. Later, "was this question answered?"
  depends on the report saying which questions it received. The role does not ask the reviewer to list them.

### 12. AGENTS.md in context can be an older edition than the one under review

- The opening tells the agent to reread AGENTS.md if the map or lists are missing or the work changes "them". This contribution
  changes AGENTS.md's rules on review and leaves those lists alone, so the trigger does not fire.
- Observed here: my starting context held the principal checkout's AGENTS.md, with the old wording ("Consider independent
  review"). The reviewed edition reached me only because my harness injected it when I opened a file in the slot.
- Broaden the trigger to any change of AGENTS.md. An agent cannot tell what changed unless the assignment says so.

### 13. A transcript reviewer has no stated way to reach the transcript

- The launch steps list what to name in an assignment and omit the exchange. Its catalogue description says "Give it the transcript".
  review.md:295-303 names `journal transcript`, far from the steps. The definition names no command.
- The command's help says it defaults to "the current session family" and respects "this review's original scope", which
  is managed vocabulary. Whether a native agent resolves to the caller's session is untested. I did not try it, because
  its output would have shown me the author's conversation.

### 14. Smaller points

- **Build directory.** Step 4 says to name it. Neither review.md nor the role says to export it as `CARGO_TARGET_DIR`,
  which take's documentation expects. In this repository the slot's own `target/` is the same place, so little is lost.
  A user-level `CARGO_TARGET_DIR` would send every reviewer to one directory.
- **Cold reader.** Step 4 asks every assignment to name what to compare with. For a cold reading that points
  at the history it should avoid. The role partly protects it.
- **"Once is enough"** in AGENTS.md follows "how the parts fit together" and could be read as one review per
  branch. "Work added later raises its own questions" is only in review.md and contribute.md.
- **investigate.md:557** joins the managed-route notice to the old paragraph on one long line.

## What withstood examination

- **Recognising the questions.** I tried a one-line bug fix, a closed issue, an observation issue, a typo, a goal edit and
  a design discussion ending in no change. The tables gave a clear answer for each. Both exemptions are stated.
  "Substantial work" stays a judgement, which seems intended.
- **Mandatory or optional.** The sentence under each heading, the AGENTS.md table and the list agree. Implement and Plan have no
  essential-responsibilities section, so its absence there is correct.
- **Repairs.** review.md, Contribute, the guide and the merge comment all now leave another reading to judgement, except finding 7.
- **Fresh start.** The caller's instruction for Codex sits in the launch step, and the role repeats the test. The
  distinction from evidence and from the owner's messages worked for me. I received the owner's personal instructions
  and no conversation.
- **Main-session duties in context.** "Leave those to the caller" was enough to disregard dispatch and worktree directions.
- **Report file.** My harness told me not to write report files. The role anticipated that and resolved it.
- **Order of collection.** Reading and saving come before release. Release leaves scratch directories in place,
  per its help, so a premature release loses experiments and not the report.
- **Links.** A script found every link in the 11 Claude definitions at the checkout root. Anchors were not checked.
- **Managed route.** It remains usable and is labelled as such, apart from the narrowing in finding 2.

## Coverage and limits

- Read in full: review.md in both editions, contribute.md, author.md, prose.md, setup.md, guide.md, AGENTS.md, and the
  instructions, transcript and investigator definitions. investigate.md from line 420 to the end, and its opening.
- Read in part: the role-specific text of cold, spec-first, general and fitness. Correctness, architecture,
  foundations and project-record only through searches. A script confirmed that each Codex definition holds the same text as its Claude counterpart.
- Read after forming my view: most of the plan and the changed design passages. Not read: the plan's `material/`.
- Not run: any agent, the generator, the gates or Codex. Statements about Codex and about Claude Code's CLAUDE.md
  behaviour are the project's own and were not verified.
- The planned trial would settle 2, 12 and 13 if it includes a session started in the principal checkout,
  a changed AGENTS.md and one real transcript reading. Findings 1, 3 to 8 can be settled by editing the text.
