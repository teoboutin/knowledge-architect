# Historical review: the need test, admission and authority of agent-facing text

Independent historical reviewer, one subject. Read-only; nothing in the project was changed.
Every quotation below was taken with `git show <rev>:<path>` or `git show <commit>` against the
named revision, not from the working tree.

## 0. Scope, sources and coverage

**Question.** What original problems led to the need test, the admission standard and the rules
on how authoritative agent-facing text is, and how authors and reviewers decided whether to
intervene? What still needs addressing in a redesign that teaches extension authors and applies
the same method here? What can be left behind, and for what reasons? Where could authority be lost?

**Revisions read.**

| Rev | What it is | Read |
| --- | --- | --- |
| `v0.12.0` (496e6a506, 2026-12-14) | last installed-skill suite | rendered `.claude/skills/knowledge-architect-agent-configuration/SKILL.md` whole (441 lines); `.claude/agents/knowledge-architect-agent-text-reviewer.md` whole; `crates/agent-skills/docs/design/how-installed-text-changes.md` whole; `project-configuration.md` lines 711–870; `audit-workflow-axis.md` lines 224–425; `docs/goals/workflow.md` 20–63; `rejected.md` 380–470; primer `installed-skills` section; greps of the retrospective, intake, review and audit skills |
| `ad641a4be` / `ca41ed0b2` (2026-10-13) | the spec and harvest that created the single standard | spec threads, arguments a1–a24 and the owner's messages O1–O6; the harvest's tripwires T1–T3 |
| `4cd9c7295` (2026-10-24) | tripwire audit pass 1 | the outcomes for T1–T3 |
| `4e35caffa`, `caf69475b`, `5f883f650`, `34f0dd3dc`, `b9f8c5bff`, `1c50685b4` | the move to executable guidance, then to the handbook | commit messages and the diff hunks named below |
| `0f0fe26db` (2026-12-19) | executable guidance | `crates/methodology/src/guidance/configuration.txt` whole; `review.txt` (head); `guidance.rs` enums; `review.rs` axis texts |
| `662d12c0b` (2026-12-20, HEAD of branch) | current handbook | `AGENTS.md`; the bundle `introduction.md`, `authoring.md`, `methodology.toml`; the published `methods/review.md`, `references/{handbook,audit,retrospective}.md`, `roles/{knowledge,fitness,general}.md`; `crates/methodology/docs/design/instruction-delivery.md` whole; `crates/knowledge/docs/design/methodological-knowledge.md` whole; `docs/principles.md` 377–530 and 585–635; `docs/plans/engineering-knowledge/recording.md` 400–540; open issues `help-projects-design-their-own-methods`, `instruction-economy-across-the-installed-suite`, and greps across the handbook |

**Not covered.** I did not read the source transcripts of the October discussion (only the spec
that assembled them), thaum's repository (cited only through this repository's record), the
retrospective reports in `docs/retrospective-reports`, or the commits between v0.12.0 and
`caf69475b` beyond the ones named. I did not audit agent configuration broadly: where-text-goes,
skill shaping, the machine-local file, install mechanics and term definitions came up only where
they bear on admission or authority. Counts quoted come from the record, and I did not recount them.

## 1. Timeline, briefly

1. **Before 2026-10-13.** Admission was spread out. The agent-configuration skill's
   `content-and-style` section had four bullets ("Current reality only", "No cautionary
   narratives", …), the audit had its own `repair-standard`, and `crates/agent-skills/CLAUDE.md`
   had "four tests" that applied only to edits of installed text here (spec `ad641a4be`, "What
   exists today").
2. **2026-10-13, `ca41ed0b2`.** One standard, `admission-standard`, went into the
   agent-configuration skill. It added the need test, extended the real-use rule to a project's own
   text, created an agent-text review axis with its installed agent and added audit lens L9. Three
   tripwires were set.
3. **Through 2026-12-14 (v0.12.0).** The standard grew to four fragments: need test + outcomes,
   evidence and kind (with expectation sets), shape of a change, and record check. Each actor that
   judges text hosts the fragments, so the standard appears in each of those texts.
4. **2026-12-17, `caf69475b`.** The executable methodology rewrote the standard into roughly six
   compressed paragraphs of `configuration.txt` plus the review axis text. Design heads
   `instruction-admission` and `evidence-scope` replaced the real-use rule.
5. **2026-12-19, `34f0dd3dc` / `b9f8c5bff` / `5f883f650`.** The handbook was written. Its
   authoring reference covers mechanics only, and the `guidance/*.txt` files were deleted.
6. **2026-12-20, `1c50685b4`.** The design reorganisation dropped the "conflict rule" sentence from
   `instruction-admission`.
7. **2026-12-20, `662d12c0b`.** The plan reopens authoring ("Authoring methods is itself an activity
   we support") and names the authority question.

## 2. The original problems (what the rules were for)

Each problem carries its evidence as the record states it. "Observed" means the record reports a
real event. "Argued" means it rests on reasoning in a discussion.

**P1. Text no reader acts on gets in and stays.** *Observed.* A session wrote a statement into a
root `CLAUDE.md` about another project's issue ("This issue was reported upstream"). The owner
called it "useless information that won't affect how an agent work and what it needs to do. It will
also become stale even if no work is done in the project" (spec `ad641a4be`, a1; thaum commits
7b3de8ab/8f7667fd per a10). Two facts make this more than one slip:
- That session *had loaded* the agent-configuration skill (a10). The failure was that no test
  existed, not that delivery failed.
- Five review axes passed over the line. Only the transcript reviewer caught it, and only on
  fidelity (a16). "An unneeded statement is followable, so it is never reported, and it never
  leaves" (a15).

**P2. The verdict depended on which actor met the gap first.** *Argued from an inventory of 59
statements* (a2): "A predicted rule added to a root `CLAUDE.md` passes the agent-configuration
skill, while the audit, meeting the same gap first, makes it an issue." The owner's binding
criterion in O1 was "so that the workflow audit, all the reviewer subagents, the retrospective
intake and the installed skills cannot lead to additions that would be refused or reshaped by one
of the others", and in O2 "All work that judges or edits agent text must follow the same standard.
This is critical."

**P3. Rules added one interaction at a time interact.** *Observed twice.*
- In designing-together, 34 edits produced 10 interaction defects, "nearly all between rules that
  scripted one exchange" (v0.12.0 `capabilities-not-structure`).
- In the first agentic-workflow audit, passes 1–2 repaired findings where each was found. At pass 3
  the auditors' returns placed about 25 findings in interactions among those repairs, and at pass 5,
  16 of 38 findings sat on repair text (`root-cause-repair`, `repair-proposals-audited`; also
  `crates/methodology/docs/grounding/workflow-experience.md` at 662d12c0b, "First agentic-workflow
  audit").

This is the origin of the "kind of a gap" weighting (capability > conformance > structure), repair
by cause, and net-growth reporting.

**P4. Predicted behaviour is unreliable evidence for a behavioural instruction.** *Observed and
ruled.* The owner ruled out replay testing of a search agent "from experience that such testing
methods are not very reliable, and drive the workflow toward wrong directions more often than
toward good ones" (v0.12.0 `synthetic-evidence-not-built`). This is the origin of "an instruction
about how an agent behaves is added only on evidence from real use", and of "a gap that only
predicts … is an issue entry".

**P5. Scoping the owner's own behaviour out of the defect class.** *Observed.* In
designing-together, "a rule for an abandoned discussion was argued, approved, written and reverted
in one session, and four further review findings about the user's behaviour were queued behind it
on the same reasoning" (v0.12.0 `expectation-set-bounds-scope`). This is the origin of expectation
sets: findings about situations the workflow does not expect are not defects of the text.

**P6. A lapse is not a gap.** *Argued, with recurrences observed.* "An instruction that exists, is
clear, and was not followed stays as it is". Only a recurrence at one point of delivery moves the
delivery (v0.12.0 standard, "Evidence and kind"). This rule is the stated ground of at least five
open issues still present at 662d12c0b (section 5, L4).

**P7. Changes judged at the diff decay the surrounding text.** *Owner's report of real use.* There
were statements kept only for others, instructions away from their moment, and groups split apart.
"Sessions carrying such changes never weigh, unless the owner raises it, whether instructions are
ordered and grouped as they are applied." A duplicate merged past a diff review and left only when a
change read the whole section (v0.12.0 `change-shaped-at-the-scale-of-its-texts`).

**P8. Hand copies of a standard drift.** *Observed.* "At eee5176f about ten texts restated parts of
the decision-recording skill with nine inconsistencies" (workflow-experience.md at 662d12c0b). The
same is restated in 662d12c0b `instruction-admission`: "Restating part of a standard across several
methods made them diverge."

**P9. One session's cost removes what other sessions need.** *Argued.* "A finding drawn from one
session … shows the cost at one task and one moment, while the instruction may serve other tasks"
(v0.12.0 `one-session-cost-weighed-before-removal`). This is the mirror risk to P1: over-pruning.

**P10. Authority between layers.** Three distinct problems were recorded:
- (a) *Installed vs project text.* The install overwrites installed files, so "A change the project
  needs is a project skill or agent of its own … It never contradicts it. Where it would have to
  contradict it, the installed text is wrong for this project: say so to the owner" (v0.12.0 skill,
  `installed-files-never-edited`). A project had no means to change one instruction
  (`issue@agent-skills@patching-an-installed-skill`).
- (b) *Outside skills vs the workflow.* *Observed.* Two sessions were listed a plugin's
  design-discussion skill beside the installed design skill. The primer then said: "A skill from
  outside the installed set and the project … never takes their place" (v0.12.0 primer
  `installed-skills`; `installed-skill-takes-precedence`, explicitly grounded on a goal "where
  that evidence of real use falls short").
- (c) *Who may decide an outcome.* An instruction whose act no agent performs is "a decision, since
  deleting it changes what agents are told". Net growth goes to the owner. An edit that changes
  what agents are told is a decision read against the record (record check). The standard "states
  what each outcome is, and leaves who decides it to the text of each activity"
  (`admission-standard-routes-no-outcome`).

**P11. The standard is read only if its home loads.** This is the risk named by T1: "a session
edits a `CLAUDE.md` inside another task without loading the agent-configuration skill". It was
kept as a doubt in `rejected@agent-skills@admission-standard-in-primer`. The record holds an
analogous observed instance for the development skills: six Rust edits inside other tasks, none
loading the skill (`.knowledge-architect/open-issues/a-rust-edit-inside-another-task-...` at
0f0fe26db). No instance of an unneeded addition was reported from it.

**P12. Volume.** This problem emerged under the standard. The owner later reported "repetition,
unnecessary detail and verbose wording across the installed suite" (`4e35caffa`, the
instruction-economy issue). The standard itself was hosted whole in four or more texts (skill,
agent-text reviewer, intake, retrospective, workflow auditor). Statement-level admission did not
stop the suite growing. This matters for judging what to restore.

## 3. How authors and reviewers decided whether to intervene (v0.12.0)

I separate what the v0.12.0 text *bound* from what it offered as technique, because the redesign
asks for that distinction. My classification is an interpretation of the old text, and the old
text itself did not make this distinction.

| Element | Kind in v0.12.0 | Problem it answered | My read for the redesign |
| --- | --- | --- | --- |
| Name the act that would differ without the statement, sentence by sentence | Binding on every writer and judge; unit = sentence or clause | P1, P2 | The **question** (what would a reader do differently?) is the durable part. The **clause-by-clause compulsory unit** is procedure: it produced the census apparatus, hard cases and T2. 662d12c0b plan explicitly says not to reinstate it. Agree. |
| Reason passes only if it names a mechanism/failure; narration fails | Binding | P1 | Partly superseded: 662d12c0b `instruction-rationale` now argues *for* keeping reasons whose effect is hard to see, and for `%%` pointers to design. The goal change `cdd738b28` removed "a reason for each instruction". Keep "narration of origin is not a reason". Leave behind the strictness on second reasons. |
| Duplicate inside texts loaded together fails, and the finding names the survivor | Binding | P8, P12 | Still needed: P12 shows duplication cost was real. The "name the survivor" detail prevents two passes from deleting both copies (a21). That detail is a **technique for reviewers**, not a responsibility. |
| Outcome table (delete in branch / `%%` / decision to owner) | Binding, shared by review and audit | P2, P10c | The **authority row** must survive: removing an instruction whose act no one performs is a decision, because the record may not hold the writer's intent. The rest is procedure. |
| Behavioural addition only on real-use evidence; prediction → issue | Binding, installed and project text | P4 | **Deliberately reversed** at `caf69475b` (`evidence-scope`): "Reasoned arguments, primary external sources and direct observations can support a change without a prior incident." Do not restore. Keep the *quality* restriction ("Judge work quality from real use") and the probe/observation limits. |
| Defects provable by reading need no further evidence | Binding | P3, P4 | Survives as "Distinguish demonstrated contradictions or missing inputs from a case left to judgement" (0f0fe26db). Durable. |
| Lapse is not repaired by adding text, and recurrence moves delivery | Binding | P6 | Durable as a **judgement** about intervention. It survived at 0f0fe26db ("A missed clear instruction alone earns no duplicate reminder"). **Absent at 662d12c0b** (see L4). |
| Kind of a gap: capability > conformance > structure; remove structure rather than add rules | Binding weighting | P3 | It survives in substance as `principle@responsibilities-and-techniques` (requirement / method / capability / reference; "Demand stronger reasons as recurring cost or restrictions on judgement increase"). This is the best current carrier. |
| Dispatch fixed only on a step property independent of task size | Binding | P3 | Survived at 0f0fe26db ("Fix dispatch only where the step needs it across task sizes"). At 662d12c0b it appears as an example in `configured-workflow` ("A one-issue branch can receive meaningful independent scrutiny directly"). |
| Expectation sets bound scope | Binding on judges of installed text | P5 | Generalised into `principle@judge-failures-in-context` and operating assumptions. Leave the per-skill lists behind. Keep "a finding about a condition the design does not rely on is not a defect of the text". |
| Shape of a change: read the whole section, seven kinds of cause, repair at cause | Binding on every change | P3, P7 | The *kinds* are a useful **technique catalogue** for authors and reviewers. Their compulsory application to every change is procedure. The 0f0fe26db line "Repair causes by consolidating homes, moving guidance to its act, joining related requirements or removing unnecessary constraints" is a fair compression. |
| Count instructions added/removed; tell owner the net growth | Binding report | P3, P10c | Survived at 0f0fe26db ("Report positive net growth to the owner and record it. An audit needs agreement before applying that growth."). **Absent at 662d12c0b.** The audit hold rested on one observed audit (P3). The general report had no incident of its own: it rests on "no goal ranks growth". |
| Name nearest rival and deciding fact | Binding | P10c (`goal@the-owner-decides`) | Survived at 0f0fe26db ("nearest rival, and deciding evidence"). It is generic to design at 662d12c0b, but not stated for instruction changes. |
| Record check: an edit changing what agents are told is a decision, read against goals, principles, heads, rejected | Binding | P10c, plus rejected designs coming back (`repairs-read-against-the-record`) | Durable **responsibility**: it is the bridge between authoring and design. 662d12c0b covers it through the introduction ("Read the investigation, design and recording methods below before any change, including documentation edits"). An extension author editing `handbook-src` gets it only if they read the introduction as applying to handbook sources. |
| Installed text never edited; project text adds and never contradicts; contradiction → owner | Binding | P10a | See section 4. |
| Outside skill never takes the place of the installed/project skill | Binding, grounded on a goal | P10b | See section 4. |
| Agent-text review axis with a fixed reviewer | Fixed dispatch | P1 (a16: five axes missed it), P2 | Became the `agent-text` axis at 0f0fe26db. **No equivalent role at 662d12c0b.** The knowledge role examines records, not delivered instructions. |

## 4. Authority: where it was held, and where it is now

### 4.1 Installed/shared text versus local additions

- **v0.12.0.** A local text adds and "never contradicts". A contradiction is reported to the owner
  as a defect of the installed text. There is no replacement mechanism.
- **0f0fe26db** (`configuration.txt` §"Author an addition"): "Never replace bundled text. Raise
  incompatible needs with the owner." §"Choose where guidance belongs": "Apply the pinned workflow
  together with project additions. Outside instructions can fill gaps. Raise actual conflicts with
  binding constraints. Do not silently override requirements."
- **caf69475b** design head `instruction-admission` recorded the open need explicitly: "Common
  guidance and additive project instructions need a clear conflict rule so that a local addition
  cannot silently remove a duty."
- **b9f8c5bff (2026-12-19)** introduced in the handbook authoring reference: "An addition follows
  the existing text. It cannot remove a shared passage. When local practice differs, identify the
  advice it replaces and explain when to follow the local approach." The commit message's purpose
  was to "identify which local additions can change the advice readers follow."
- **1c50685b4 (2026-12-20)** removed the conflict-rule sentence from `instruction-admission`. I
  found no replacement for it in that commit's added lines (grep for duty/waive/conflict rule/local
  addition in the `+` lines: only "A shorter instruction can also add a duty").
- **662d12c0b** reference `handbook.md` lines 32–35 still read as above. The plan (`recording.md`
  ~line 528) names the gap: "The handbook reference currently allows projects to replace advice.
  Clarify what happens when a local addition appears to waive a responsibility, and how to surface a
  conflict with an owner commitment."

**Finding A1 (confirmed by text).** Since b9f8c5bff, authority has moved from "never replace, raise
with owner" to "may replace *advice*, explain when". There is no statement of what may *not* be
replaced. The handbook gives an author no test that separates advice from an essential
responsibility. The distinction exists in design (`configured-workflow` table: "Shared instructions
| Investigate before action, involve owners in consequential choices, preserve useful knowledge,
verify results and obtain independent scrutiny. Choose techniques according to risk.") and in the
bundle introduction's sentences. But the reference that extension authors read does not point to
it, and no reviewer brief checks for it. The plan already names this. My addition is that the
record held the requirement (caf69475b) and lost it in a reorganisation (1c50685b4). That is the
kind of loss `principle@recover-the-problem` warns against. The replacement should cite this
history rather than rediscover it.

**Uncertainty.** Because "It cannot remove a shared passage" is mechanically true (additions are
appended), a waiver can only happen by *wording*: a local addition that tells readers to skip a
shared step. Whether readers would treat such text as overriding the introduction has not been
observed. The 0f0fe26db `review.rs` agent-text axis explicitly checked "local overrides", which
suggests the authors judged it plausible.

### 4.2 Outside instructions (user/plugin skills, personal configuration)

- **v0.12.0** primer: an outside skill "never takes their place". The 662d12c0b design head
  `configured-workflow` keeps the substance with a second observed case: "A user-level worktree
  preference once conflicted with the project's pool rules. The owner gave project rules precedence
  where they spoke."
- **662d12c0b handbook.** I found no handbook text, in `AGENTS.md`, the bundle introduction or any
  method or reference, that delivers this precedence (grep for
  outside/personal/user-level/precedence/displace returned only unrelated `foundations.md` lines).
  0f0fe26db delivered it in `configuration.txt`.

**Finding A2.** The precedence of project requirements over outside instructions is recorded in
design and undelivered in the handbook. This is relevant in practice. This very session runs under
user-level instructions that name an outside design-discussion skill to prefer. Whether that
conflicts depends on the project's methods, and is exactly the case the head addresses. Severity
depends on whether harnesses list outside skills beside the handbook's methods. The handbook is no
longer a set of skills, so the old plugin-vs-skill collision may be less likely. The user-level
instruction case remains. This is a candidate for the introduction, not for the authoring reference.

### 4.3 Who decides a removal or a growth

At v0.12.0 and 0f0fe26db, deleting an instruction whose act no one performs, and positive net
growth, were *owner-visible decisions*. At 662d12c0b the generic introduction covers this ("Report
consequential choices … to the owner"), plus `principle@scope-of-a-decision`. **Finding A3:** there
is no longer a statement that pruning an instruction is a decision when the record cannot show its
intent. The engineering-knowledge plan itself depends on this distinction: "Keep the existing
instruction until its replacement reaches the intended reader with the intended authority"
(`README.md`, 662d12c0b). `methodological-knowledge.md` says "If the responsibility itself
deserves reconsideration, decide that explicitly and explain why. Moving the words alone should not
settle the question." That is the same principle applied to *moves*. The redesign can generalise
it to removals. This is the P9 risk, and it is the live risk of the current relocation work.

## 5. What 662d12c0b delivers to an author or reviewer of guidance

The admission substance exists at 662d12c0b only in **design**
(`design@methodology@instruction-admission`, `evidence-scope`, `instruction-rationale`,
`configured-workflow`) and **local principles** (`responsibilities-and-techniques`,
`actionable-guidance`, `lifetime-cost-of-work`, `economy-of-delivery`, `evidence-for-methods`). A
grep of the published handbook and bundle for `instruction-admission|lost without|act or
essential|name the act|net growth|nearest rival` returns nothing. The only delivered remnant is the
Rust addition's "Check changes to CI or delivered guidance directly as well" and review's "Compare
editions when guidance itself changes."

**L1. An extension author gets mechanics only.** `references/handbook.md` says how to declare,
generate and append, and nothing on whether to write. The plan and
`issue@methodology@help-projects-design-their-own-methods` agree. This repeats the pre-October
situation (P2) in a new form. Here, our sessions get the questions from local principles. An
adopter's sessions get nothing. `principle:additional-local-choice` names exactly this masking.

**L2. No reviewer brief checks delivered guidance.** At 0f0fe26db the `agent-text` axis read
"the complete delivered text and the source of each addition or move. Check triggers, recipient,
local overrides, terms, conflicts and whether the recipient can act. Test need against the nearest
simpler alternative, harm from following it, recurring cost and possible automation." At 662d12c0b
the review table has five responsibilities. None of them names instructions, and `roles/knowledge.md`
asks about records ("Try to make a future decision from the record"). P1's evidence (a16) is
specific: ordinary axes walked past an unneeded line. If the redesign keeps no dedicated brief, it
should at least give one existing role the question. "Review an instruction once its delivery
works" (0f0fe26db review.txt) is also absent.

**L3. Timing.** P11 still applies. An author touching `handbook-src` inside another task will meet
whatever the redesign writes only if the introduction's "before any change, including
documentation edits" route leads there. The authoring reference is reached by its description
"Change local instructions and publish a new edition". That description is mechanics-shaped, and an
author deciding *whether* to teach something may not recognise it as their occasion. This is the
Discovery/Timing dimensions of `learning-from-our-own-use`.

**L4. Stale grounds in open issues.** At least five open issues at 662d12c0b ground their reasoning
on "the lapse rule of skill “knowledge-architect-agent-configuration / admission-standard”":
- `crates/methodology/docs/open-issues/where-knowledge-goes-slips-recur-in-commit-messages-and-heads.md:111`
- `the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit.md:82`
- `verify-before-relying-lapses-recur-beyond-the-claim-check.md:68`
- `a-command-chained-after-a-failing-check-recurs.md:130`
- `crates/orchestration/docs/open-issues/review-briefs-recur-against-the-review-invariants.md:50`
- plus `crates/agents/.../a-subagent-hung-...md:34`. The orchestration issue on the audit's
  repair agents reading the standard by a pointer existed at 0f0fe26db and is gone at 662d12c0b.

The rule they cite no longer exists anywhere current. The redesign must either keep the lapse
judgement ("a missed clear instruction earns no duplicate reminder; a recurrence at one point of
delivery moves delivery") or re-ground these issues. Otherwise each issue's stated resolution
stands on nothing.

## 6. What still needs addressing

Each item is ranked by how much loss would follow from leaving it out.

1. **Distinguish an essential responsibility from advice where an extension author acts, and say
   what happens on an apparent waiver** (A1). This is the binding part: a local addition may refine
   how, never whether, an applicable responsibility is met. An actual need to waive goes to the
   owner as a conflict, not into the addition. Cite caf69475b's lost sentence as the recorded need.
   A technique for authors: name the responsibility the local practice serves, then the shared
   technique it replaces.
2. **Teach authors the intervention question, not the clause test.** The durable questions, from
   P1/P3/P4/P6/P9:
   - What would a reader do differently, and on which occasion?
   - Is this a capability, a constraint, a recommended technique or a requirement
     (`responsibilities-and-techniques`)?
   - Is it a lapse of an existing clear instruction (move delivery, do not add a reminder)?
   - What does it cost each time it is delivered, and what does it cost the other occasions it
     reaches?
   - What is the nearest simpler alternative: judgement, rewording, automation?

   These are optional techniques except where they protect a responsibility.
3. **Make removal and move of guidance an explicit decision when the record cannot show intent**
   (A3, P9). This is binding, given the current relocation work.
4. **Give some reviewer the delivered-guidance question** (L2), including "local overrides". This
   can be a technique inside an existing role rather than a fixed axis. Rationale: P1's five-axis
   miss.
5. **Re-ground or retire the lapse-rule issues** (L4).
6. **Deliver outside-instruction precedence** (A2) where every session reads it.
7. **Keep the evidence split of `evidence-scope`** (mechanism probes / single observations /
   quality from real use / argued changes allowed) as the author's guide to what a claim about a
   method can rest on. It already answers P4 without the old prohibition.

## 7. What can be left behind, with reasons

- **Compulsory sentence-by-sentence need test with outcome table, census, hard-case reporting.**
  Reasons:
  - P12 shows it did not prevent volume.
  - The census argument (a24) shows its readings needed heavy calibration.
  - It required hosting the whole standard in four or more texts, which is itself a P8/P12 cost.
  - The owner's direction at 662d12c0b excludes it ("without reinstating a compulsory test of each
    clause").

  Keep the question (item 2 above).
- **Real-use-only admission for behavioural instructions.** Deliberately reversed by
  `evidence-scope` (caf69475b), with reasons. The quality-from-real-use limit stays.
- **Per-skill expectation sets.** Subsumed by operating assumptions and
  `judge-failures-in-context`. The skills they bounded no longer exist.
- **Fixed counts and owner hold on net growth for every change.** The audit hold rests on one
  observed audit (P3). Ordinary changes are bounded by their scope (v0.12.0's own
  `audit-net-growth` refused the hold in every activity). "Report growth" could survive as a
  consequential-choice report rather than a counted rule. *Uncertain*: no record shows the count
  ever changed an owner decision outside the audit.
- **The seven named kinds of cause as a checklist.** Keep them as a technique catalogue for repairs.
  Drop them as a required pass.
- **Install mechanics (never edit installed files, MUST descriptions, prefixes).** These are made
  obsolete by the generator owning the handbook directory and by catalogue namespaces
  (`project-additions` head).
- **"Name the surviving copy" of a duplicate.** This is a reviewer technique. It is needed only
  where automated or parallel pruning runs.

## 8. Beyond the framing

- **The masking problem cuts both ways for this subject.** This repository judged instructions with
  a heavy standard for two months. Its sessions will bring that judgement to the redesign
  unprompted. A handbook that "works here" can therefore still fail adopters (L1). Test the
  authoring guidance on an adopter's addition with the local principles set aside, as
  `additional-local-choice` asks.
- **The October standard was defended mainly against *inconsistency between actors* (P2)**, not
  against bad individual text. The current single handbook partly solves P2 structurally: one
  edition, generated, with additions visible (`project-additions`: "Keep the shared passage visible
  so a local departure can explain when and why it applies"). A redesign should not reintroduce
  separate per-actor copies of the authoring criteria. If review and authoring both need them,
  share one source (P8). The handbook's fragment mechanism allows this.
- **Authority by label vs authority by consequence.** The plan keeps "how prominently to label a
  passage" separate from force. The history supports that. v0.12.0 used MUST and bold everywhere,
  and the owner still saw lapses (P6) and volume (P12). Force was carried by the *consequence
  routing*: contradiction → owner, removal → decision. That routing, rather than typography, is
  what was lost in A1/A3.

## 9. Uncertainty summary

- The classification in section 3 into binding/technique is mine. The old text bound everything
  uniformly.
- I relied on the spec's summaries of the October transcripts and did not read them.
- I did not verify every intermediate commit between 0f0fe26db and 662d12c0b (114 commits). A
  sentence restoring the conflict rule could exist outside the paths I grepped
  (`.knowledge-architect/handbook`, `crates/methodology/src/handbook`,
  `crates/methodology/docs/design`, `docs/principles.md`, `AGENTS.md`).
- Whether outside skills still compete with handbook methods depends on harness listing behaviour.
  That is a mechanism to probe, not to assume.
