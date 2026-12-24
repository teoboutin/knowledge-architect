# Transcript review of docs/plans/native-delegation at d2f24a6da

Locators: `Lnnn` = line of session c751a0e2; `arch:nnn` = line of
`git show 9f2fed3d1:.knowledge-architect/history/engineering-knowledge/README.md`;
`plan:nnn` = docs/plans/native-delegation/README.md; `EK` = docs/plans/engineering-knowledge/.

Starting context: general-purpose agent, not a fork. The harness copied in the owner's own
messages from this session. I saw none of the main session's replies before reading the transcript.
The role was read in full, through the `setup` entry.

## Defects

### 1. Q1104 is quoted without the reason that bears most on Q1459
Owner, arch:68020 (L85298): enforcing review at specific times "basically introduced the notion that
review was needed only before a merge, **and** in order to favor reviewing more often, split the work
into independently mergeable parts".
plan:295-296 keeps only the splitting. The owner's first complaint is absent. The proposal four lines
later is "that perspective is owed **before integration**" (plan:302), the same moment.
L492 put Q1459 to the owner with "you called enforcing review at fixed times a bad idea (Q1104)" and
no reason.
Nor does either text say that the proposed rule is nearly v0.12.0's own. That skill said "A review
owes every axis of this table whose condition holds" and "An axis that applies and was not run is
said, with the reason" (v0.12.0:crates/agent-skills/content/skills/review/SKILL.md:55-64). The main
session had read it (L439).
Consequence: the owner is asked to approve a rule without hearing that it restores the arrangement
they criticised. It may still be right (they do now find the requirements too light, L400), but the
question is open and can be put properly. The proposal does leave timing to the session, which
answers part of the concern.

### 2. The slim published role reverses an earlier owner choice, and nobody said so
arch:47907 (20 Dec, L62489). Question: "What should a reader see when opening a reviewer role in the
handbook? I'd make it the complete standing brief, assembled from shared text, project context and
role guidance." Reply: "Complete standing brief in each role". Just before (arch:47894): project
introduction and pointers to standards by default. EK/review.md records it: "The owner chose complete
published roles before Q623. A pointer alone saves space but depends on a dispatcher remembering it".
design@methodology@independent-scrutiny also argues that a contributor can inspect a complete role.
plan:189-191 has the handbook carry only the slim role, which a reader on another harness "combines
with AGENTS.md". The main session proposed this at Q1455 without mentioning the earlier choice
(L396). The owner agreed (L400, and L335 "the roles can shrink since they would get AGENTS.md").
The new agreement stands and has a new premise (native agents receive AGENTS.md). For the fallback
route that premise is only an instruction to combine two files, the very weakness Q1451 is about.
The plan should name the superseded choice, why it changed and what the fallback reader loses, list
the design subject for revision, and tell the owner.
Minor: the owner's reply was "split as you proposed" to a question titled "One role text or two?"
whose proposal was one text. The plan's reading is the natural one, but the word is ambiguous.

### 3. The owner was told five roles had no saved trial. The project's own data shows two were used
L396, Q1458: "I found no saved trial of five of them: Fitness, Architecture, Correctness,
Specification and Foundations." The usage report delivered earlier that day and committed as
material/usage.md lists "correctness 5 ... foundations 1". I recounted `--launch --role` requests in
journal.sqlite: correctness 5, foundations 1, fitness/architecture/specification 0. The source of the
claim, plan part A, called it "a weak negative, because I checked file names and role links". That
caveat was dropped.
The owner answered "They have not been used because..." (L400), so their explanation rests on it.
plan:241 silently softens it to "Few reviews have used the specialists so far". No correction reached
the owner. "Saved trial" and "use" differ, so the sentence may be literally defensible. The
understanding it produced is not. Six real uses are also evidence the plan could draw on for its
conditions. I could not break down the 278 direct `claude -p` runs by role.

### 4. "What mattered in it becomes the principle" misdescribes the removed goal
plan:96-98 on `former goal independent-agent-delegation`. The goal (docs/goals.md:198) promises a main agent
that stays available to the owner, concurrent work, independent investigation, and continuing "an
exchange without needlessly repeating the investigation". It says nothing about reviewers starting
without the conversation or with a complete role. Q1452 (L334) described it to the owner only as
"delegation as good as the harnesses' own". The owner said to remove it and keep the principle
"standing on its own" (L335). They did not say the principle carries what mattered in the goal.
What gets lost: continuation. At Q552 (arch:44435) the owner valued the original reviewer reassessing
a repair, marked as "mostly an opinion". The harness study found that both harnesses can continue a
finished child (`SendMessage`, `followup_task`), but the plan never mentions continuation, neither in
the "what replaces it" table nor in the trial.

### 5. "goal@supported-agent-harnesses stays" was never put to the owner, and its text conflicts
plan:100 sits in a section marked "Agreed". Neither L269 nor L334 nor L396 mentions this goal. The
goal reads "use any supported harness on its own **or several in combination**". The plan drops
managed cross-harness workers and leaves "External tools or a direct command". The owner's "barely"
(L270) supports that outcome. Whether the "in combination" wording survives is theirs to decide.
The attributed reason is also reshaped. The owner said external tools serve better "provided we do
not try to provide our methodology in a way that tries to match with all harnesses, and stay agnostic
like we are right now". That is a condition on leaving orchestration to others. plan:100 turns it
into a reason for keeping a goal and drops the condition.

### 6. Q551 is cited for its anecdote, not for its answer
Q551 asked: "would you default to the reviewed revision?" for project reviewer guidance. The owner
said "yes", then described reviews that used main's reviewer as "a recurring issue"
(arch:44428-44440). plan:207-211 cites Q551 only for what v0.12 dispatchers did and presents the
matter as undecided ("Decide whether to keep that or start the session in the worktree"). A reader
would not learn that the owner already favours the reviewed revision's role. The main session told
the owner that stale roles "matter less than I suggested" (L334) without recalling this.

## Smaller points

- **Agreement by silence shown as decided.** The owner wrote "I would just keep the transcript
  extractors" (L270). Keeping worktree-pool was the session's proposal (L334) and got no reply. The
  table is "Agreed, except where a row says otherwise", and that row says nothing. Same for
  local-state, though it follows from Q1454.
- **Worklist.** The owner said the "worklist feature" is arguable "though it can still have other
  uses" (L270). plan:77 applies this to `klarch partition` and drops the second half. No worklist
  command exists any more, so the identification is the session's inference. It is reasonable, but
  should be marked.
- **Owner's messages as context.** "Not that bad tbh" (L322) became "acceptable context" in bold
  (plan:122). The caveat that follows is the session's own. The owner believed "all claude subagents"
  get them (L321). The session measured 62 of 157 in auto mode (L331), recorded "not for every agent"
  in the plan and never told the owner.
- **Conditions for proposing a merge** (plan:238-240: evidence from real reviews, what each found) are
  the session's. The section reads as the owner's rule. The owner said only that there "might be a
  need for merging" and not to act "on a whim". They were told about the evidence condition at L492.
- **Prefix ownership** was reported to the owner as settled ("The prefix also settles file ownership",
  L492). The plan correctly says "Proposed".
- **EK/README.md, "no issue of their own"** names three items. Material part A lists more without an
  issue: release.md step 9, removal of Git precautions, the unpublished-integration gap, the missing
  responsibilities headings, the role trials. Someone retiring the plan from the entry page would
  miss them. The page does link the reports.

## Discoveries that did not reach the plan body

In material/ unless stated.
- **Codex trust.** Project agents load only in a trusted project. Otherwise the spawn fails with
  "unknown agent_type" and `codex exec` needs `--trust` (harness-capabilities.md:32, 96). It affects
  adopters and CI and belongs in the harness table and the trial. Owner not told.
- **Continuing a finished reviewer** works on both harnesses (see 4).
- **Codex runs three children at once by default.** This session dispatched five reviewers together.
- **Failure on a bad definition differs.** Claude ignores unknown keys silently, Codex skips the file
  with a warning, and a symlinked definition is listed by Codex but fails to spawn.
- **Stale definitions happened.** Four goal reviewers ran on 0.9.0 text after an upgrade to 0.10.0
  (history.md section 4). The plan states the mechanism, not the incident.
- **Why v0.12 returned reports whole.** Its review skill wanted the text in the conversation so the
  transcript reviewer could read the findings (SKILL.md:122-126, read at L439). Short replies remove
  that, so saving reports becomes a condition for transcript review, not only "useful" material. The
  owner's request stands; the consequence is not noted. The same skill ran the transcript review of a
  plan first and alone, so that its repairs reached the other reviewers.
- **OpenAI's Codex plugin for Claude Code** was named to the owner (L334) but the plan only says
  "external tools".
- **Told to the owner at L269 and then dropped:** use history-commands as the first real trial of
  native delegation, two items needing no discussion (path lookup fix, release.md step 9), and the
  validity check that is agreed but not built. None is in the EK sequence.
- **For the transcript tools.** `transcript show` omits progress text stored in `thinking` blocks,
  even with `--tools --full`. Five such blocks here address the owner or explain the work (L79, L329,
  L363, L450, L472). See next section.

## Statements to the owner that I checked

- "The findings stay independent": plan:409-411 says the main session told the owner this. It appears
  only in the `thinking` block at L79 ("The orchestration briefs omit your preference so the findings
  stay independent"), found in the raw JSONL. I cannot tell whether the interface displayed it. It
  was false, and corrected plainly at L334 and in the plan. Handled well.
- Held up: 46 operations, 43 on Claude, 122 direct against 67 managed, journal 4,240 + 388 and no
  notes, 122 GB, 33 cuts near 40 KB under 0.179.0 (60 sessions sampled), 673 against 422 lines.
- "Smaller ones came from 0.177.4, where some calls had set small limits": supported for some calls.
  plan:158 marks the generalisation as inference.

## Recorded faithfully

Removal of both goals and the listed crates; journal removal with export kept; every review fresh,
investigations less so; guarantee of the brief as the main reason for definitions; no permission
limits; agents reporting missing access; Claude and Codex only; stop when the conversation is
visible; all roles kept; short reply and full report, explicit in briefs; MCP queries as favoured, not
decided; independent review before implementation; Q532. Names and conditions are marked proposed.

## Coverage and limits

Read in full: every owner and agent message, the six investigators' replies and the documentation
agent's, the plan and the EK diff, the archived exchanges at Q529-533, Q549-553, Q1100-1104, Q1361
and around arch:47870-47920. Read in part: tool outputs, material/, EK/review.md, the archive
elsewhere (term search over owner messages, so a relevant remark in other words may be missed).
Not examined: subagents' own transcripts, the direct `claude -p` runs, live harness behaviour.
No commands left running. Nothing edited outside this directory.
