# How methods were composed, delivered and maintained: what the history shows

Independent historical review for branch `engineering-knowledge`, tip 9e8384120.
Scope is the question of how several pieces of methodology reach one reader
and stay consistent. It covers combining methods, chaining them, sharing
exact wording, placement, roles, project extensions and maintenance comments.
The review covers v0.12.0 and 0f0fe26db (executable guidance with Work),
the retreat from Work, and the handbook up to 9e8384120.

## How to read this report

Each claim carries one of these labels.

| Label | Meaning |
| --- | --- |
| **count** | A figure taken from files, history or tool output, mine or recorded |
| **judged** | A reading by an agent or session recorded at the time |
| **owner** | The owner's account, in a transcript, plan or report |
| **text** | What a delivered text said, read by me at that revision |
| **mine** | My own interpretation or inference. Treat it as conjecture until checked. |

Main sources. The extracted trees, which I used only for reading, are under
`/home/teo/.cache/claude-tmp/compose-review/`.

- v0.12.0: `crates/agent-skills/` content, fragments, design, rejected, open issues and `src/lib.rs`.
- 0f0fe26db: `crates/methodology/src/guidance/*.txt`, `docs/design.md`, open issues, and the
  project-foundations plans and transcript.
- 4e35caffa: executable-methodology deliberation and transcripts (owner lines L92–L160).
- 16e6b79a6: tripwire-standard spec. ad641a4be: agent-text-admission spec.
- The retreat commits 05d4d8ffb, 5f883f650, 25ec38900, b6ce331ed, 1c50685b4 and e4fadd213.
- Current: `AGENTS.md`, the handbook sources under `crates/methodology/src/handbook/bundle/`,
  `crates/methodology/docs/design/`, `crates/knowledge/docs/design/methodological-knowledge.md`,
  `crates/methodology/docs/grounding/workflow-experience.md`, the three engineering-knowledge plans.
- Received retrospectives in `~/Documents/retrospectives/archives/`. I searched them for
  "fragment" and read the relevant findings.

## Summary of conclusions

1. **Most failures of "combine" were activation failures inside another task.**
   The records hold six Rust edits made without the development skills and three
   design-home writes made without the recording skill. Two cloud sessions read
   grep-found sections instead of loading a skill. Each delivery the old design
   tried still lapsed at least once in real use: a start-of-session list, MUST
   descriptions, restatement at the act and fragments.
   The 1c50685b4 migration deleted these observations without a maintained
   home. The current Rust addition reuses the delivery shape that failed. It
   sits at the end of the implement method and says "even inside another task".
2. **"Chain" in practice always had back-edges.** Architecture reopened behaviour
   (owner). A gap found after a design audit had two routes. Implementers forced
   untested plan snippets into code. A classification at the head of the chain was
   wrong in two of three counted bounded uses. A fixed phase order hid duties
   that returned after review. The owner described skill-era chaining as
   unworkable: it needed "if this happens go to that instruction" text
   everywhere (L152 of 4e35caffa).
3. **The combine/chain split misses four relations that produced real incidents.**
   They are handoff to another reader, a project overlay, ambient duties and one
   criterion shared by producer and judge. A pair such as design and recording
   is both combined and chained depending on the moment.
4. **Exact shared wording solved one measured problem.** Partial hand copies
   drifted: about ten texts held nine inconsistencies at eee5176f. It did not solve
   paraphrase drift, which was the main cause of stale duplicates. It cost roughly
   42% of shipped words at v0.12.0 (count, mine). It also caused its own incidents:
   host-aware wording, missed non-host readers, host-list questions to the owner
   and fragments drifting from their design heads.
5. **The main argument for fragments over pointers rests on less evidence than
   its head states.** The often-cited 35 tripwires broke a rule that a partial
   restatement never pointed to. Nobody followed a pointer and then skipped it.
   That pointers get skipped as "already in memory" is the owner's expectation
   (arg-26 of the tripwire spec). It is plausible but not observed.
6. **Exact sharing still earns its cost in a narrow case.** Readers who never load
   each other's text must apply the same criteria to the same object, and the
   passage must read correctly in every host. Reviewer roles sharing a findings
   standard fit this case. Elsewhere, separate teaching or a reference serves
   better, combined with a maintenance route from each teaching to its governing
   design.

## 1. The mechanisms, in order

| Era | How a reader got several methods at once | How a reader got the next method | How shared text stayed consistent |
| --- | --- | --- | --- |
| v0.12.0 skills | The primer's list of moments, MUST skill descriptions, named prerequisite skills, and the bounded-work task list loading "each group's skill when the group starts" | Explicit handoffs: design → planning → plan-execution, or design → bounded-work. Prerequisite pointers. | 40 fragments copied by the build (`FRAGMENT_HOSTS`, tests). The restatement rules. `%%` comments citing design heads. |
| 0f0fe26db executable | `guidance --activity X` selected by activity, role and `when` conditions. Session text: "Use guidance at the activity it governs, again when returning after a change" (text). | Work obligations ("derive open matters across operations"). The design said "a fixed sequence of activity phases would hide a duty that returns after review" (text). | Compressed per-activity texts with no shipped fragments. Project additions could use `[fragments]`. |
| Handbook (now) | AGENTS.md: "Read the investigation, design and recording methods ... before any change" (e4fadd213). Methods link to each other. | The reader selects (`design@methodology@guidance-selection`). Methods name the return route, such as implement → design. | Three shipped fragments (`findings` in 8 roles, `presentation` and `condition` in author and prose). `%%` pointer comments (`design@methodology@instruction-rationale`). |

The fragment count grew from 2 (71f26fd5d, 24 Oct) to 40 at v0.12.0. Only one
fragment was removed before the port, `context-cost.md` at 1d7c25ca9. The port
25ec38900 deleted the rest (count, `git log --diff-filter=AD`).

## 2. Combine: several methods apply in one task

### 2.1 Incidents

- **Rust edits made inside another task** (count, judged). Six edits were made without
  the development skills. Four were made by a session, two by dispatched agents, two
  were one-line edits inside text work. They occurred in review repairs, an intake
  outcome, a `FRAGMENT_HOSTS` row added while editing shipped text, and a doc comment
  edited beside text work. Source: `.claude/open-issues/a-rust-edit-inside-another-task-is-made-without-the-development-skills.md`
  at v0.12.0. The suspected mechanism was recorded as such: "an instruction read at
  the session's start is not recalled at an edit of Rust made inside a task that
  looks like text work."
- **Design-home writes made inside another task** (count). Three sessions in two projects
  wrote heads without the recording skill. Two of those heads reached main without
  any review flagging them. The occasions were the end of a discussion, a repair and a
  ruling. Source: `a-write-into-a-design-home-is-made-without-the-decision-recording-skill.md`
  at v0.12.0. The same entry adds that the primer hosted the head rules during all
  three instances, "so a copy of those rules in the primer does not prevent the miss."
- **Grep instead of loading** (judged). A `%%` comment of the v0.12.0 primer's
  installed-skills section reports two cloud sessions with no user-level instructions.
  One read sections of skills "found by `grep` in place of loading them" and wrote
  into a design home. The other loaded the recording skill only after the decision. "A
  plain directive to read the matching skill was present in both and did not suffice."
- **Restatement at the act did not stop lapses** (count, judged). The claim check
  of commit messages was restated in the development skill's commit step. Afterwards
  nine of ten of this repository's workflow files still reported the lapse. The
  current `design@methodology@instruction-admission` cites this correctly and states
  its limits.
- **Handbook era** (text). e4fadd213 widened the entry trigger to name investigation,
  design and recording "before any change, including documentation edits and repairs
  during review". A cold reading had found a missed occasion: a costly discovery in an
  investigation that only asked for an explanation. The README's lapse with the
  managed-investigation helper is a later combine miss. A capability that would have
  fitted was not recognised during a history investigation.

### 2.2 What the old mechanisms solved and caused

- *Bounded-work task list* (text, owner). Its rationale: "a text loaded at the
  session's start is applied at its end from memory ... a list the session wrote is
  read again, not recalled." It placed the recording group first and loaded each skill
  when its group started. It solved forgotten end-of-work acts, as a design argument.
  I found no count of its effect. It caused a separate path whose entry classification
  was wrong in two of three counted uses, caught only at merge review (count,
  workflow-experience). It also left a split issue triggered by bounded work weighed by
  nothing, three times (count, `a-split-issue-met-by-bounded-work-is-weighed-by-no-work`).
  The retirement in 0f0fe26db's guidance-delivery plan gives the reason: "Its entry
  conditions sometimes misjudged what a change needed."
- *Work obligations* (owner). These were meant to replace the "if this happens go to
  that instruction" chaining with a mechanical representation (L152). Work was
  retired as too procedural. The smoke test "seems to be struggling with the review
  process ... too procedural" (L27091), and 5f883f650 says "A membership check of a
  worksheet says nothing about the soundness of the answer." Q342 in the
  guidance-delivery plan concluded: "Avoid timers, consultation receipts and a
  mechanical record of the agent's current activity."
- *Activity and role selection with conditions* (text). It solved role-specific
  delivery and targeted project additions. The current design rejects it: a selecting
  tool "would need the agent to keep describing the situation in a second
  representation" (`design@methodology@guidance-selection`). I found no incident in
  which selection itself delivered the wrong text. The retreat rests on cost,
  rigidity and the harness rationale, not on a measured selection failure (mine).

### 2.3 What the current record keeps and loses

- It keeps the distinction between activation and the other gaps
  (`design@methodology@instruction-admission`, five gaps). It also keeps the
  argument that a trigger cannot require knowledge taught inside the method
  (`design@methodology@recognise-design-work`). The second is the argument of the
  former rejection `trigger-judges-settled-design`, recovered without citation.
- **It loses the nested-activity observations.** 1c50685b4 deleted the Rust-edit issue,
  the design-home-write issue and the reversal-repair issue. Its message says it keeps
  "the observations behind older procedures". None of these counts appears in
  `workflow-experience.md` or any current design subject. A grep for "another task" and
  similar phrases finds only the Rust addition. The deleted Rust-edit issue's last
  version asked to "Test whether development guidance ... reach[es] small Rust edits
  inside other tasks". I found no record of that test.
- **The Rust addition reproduces the old delivery shape** (mine, from text).
  "Read .knowledge-architect/development.md before editing Rust, even inside another task"
  appears only at the end of `methods/implement`. A session doing a review repair or a
  documentation task reaches it only if it recognises the edit as implementation and
  opens that method. This is the occasion the six instances missed. The implement
  description "Use when making ... changes to code or documentation" may be enough
  now. That depends on behaviour, which is unobserved.
- **An old rejection has been reversed without a record of why** (mine). "Before any
  change" brings back the former `design-load-unconditioned` for design. That rejection
  rested on paying a second mandatory record search, measured at about 10 agents and
  1.07M subagent tokens. That cost basis has gone, so the reversal is defensible.
  `recognise-design-work` acknowledges a residual cost ("Reading the methods costs time
  even for small work"). It does not mention the earlier rejection or the change of
  premise. A future editor who finds the old rejection in history would see an
  unexplained contradiction.

## 3. Chain: the next activity depends on an earlier result

### 3.1 Incidents and owner accounts

- **Behaviour versus architecture** (owner, L27780 of the project-foundations
  transcript). Designing behaviour first and implementation architecture second
  "might not be as good as it looks in practice, as an architectural constraint can
  reopen the surface design, and ... the code design is also likely to spark ideas
  for other surface design". The ruling was: "Design behaviour and construction together
  or alternate."
- **Plan to implementation** (owner). "Implementers forced untested plan snippets into
  code" (`rejected` spec-plus-detailed-plan, via workflow-experience). In the same
  account: "agent following them blindly might end up reversing something else to fit by
  force a wrong snippet." Q854 records the counterweight. The old workflow kept
  implementation aligned with design, but those agents were "less able to adapt to
  unexpected results such as bugs uncovered by review."
- **A gap after the sorting step** (judged; thaum, W3 of 2026-11-27-thaum-cost-parts).
  Plan-execution sorted gaps only at the design audit. A later gap that defeated an
  approved premise had two routes: stop for a full design session, or apply the source
  under the primer. The session took the second route and the file calls it defensible
  (`a-gap-met-after-a-slice-s-design-audit-has-two-routes`).
- **A skipped audit in the chain** (count). A spec worked without its audit "as the rule
  allows" missed a critical gap. The merge review found it, and the tripwire fired.
- **A term defined upstream and used downstream** (text, 0f0fe26db). Design guidance
  described the premortem without naming it. Planning, recording, bounded and execution
  guidance used the name. "A session that reads the activities in order meets a term
  with no definition" (`the-design-guidance-does-not-name-the-premortem-others-rely-on`).
- **Event triggers that chained unrelated work** (owner). Deferred issues "often bring
  unrelated work into scope at bad moments". In the instance, a changelog design was
  pulled into a milestone's first slice by a trigger that passed its test by the
  wording.
- **Review → repair → re-review** (count). One branch had five re-review rounds. Each
  found a rule kind that no check asked about
  (`a-review-repair-writes-heads-unchecked-and-its-re-reviews-chain`).
- **The owner on skill-era chaining** (L152): "Every thing that we might want to happen in
  the order of activities needs to be carried by instructions that say 'if this happens
  go to that instruction' and it is not really viable to add this many instructions
  without losing on self consistency ... and without flooding agent context about
  specific cases."

### 3.2 What remains

The current methods treat chains as default routes with explicit returns. Implement
says "If a premise fails ... return to design for the affected choice. Keep independent
work moving". Investigate passes "unresolved choices" to design. Plan starts "during
design". `plan-lifetime` warns against requiring each stage of a coupled refactor to
stand alone. This matches the evidence. The surviving insight from 0f0fe26db,
"a fixed sequence of activity phases would hide a duty that returns after review", is
no longer stated anywhere I could find (mine; searched the current design areas). Its
substance appears in practice through the return routes.

## 4. Testing the owner's combine/chain distinction on real cases

**Where it works** (mine). "Combine" names the activation problem in §2: the reader
must recognise a second method's occasion inside the current task. "Chain" names the
dependency problem in §3: a later method needs an earlier result, a term or a decision.
As two questions an author asks about a passage, both are useful. What else applies at
this moment? What does this result feed, and what can send it back?

**Where it breaks.**

1. **The same pair is both, depending on the moment.** Recording is combined with design
   during the discussion, where it notices valuable knowledge. It is chained after
   convergence when heads are written; the bounded task list put that group first. It is
   combined again inside repairs and harvests, which is where the three missed writes
   happened. The agreed direction folds recording into design and investigation
   (recording.md, "Who recognises knowledge"). That is a third answer: merge the methods
   when they almost always co-occur. Investigation and design form a loop, not an
   order. `record-searched-before-the-work` became "Revisit the question as the work
   changes". The owner questioned the cost of repeated searches (arg-30).
2. **Chains carry back-edges that matter more than the forward edge.** Every chain
   incident in §3.1 is a back-edge or a skipped node. A model that treats chains as
   ordering invites the sequencing the evidence argues against (mine).
3. **Handoff is not a relation within one reader.** A dispatcher's method never reaches
   the worker. Evidence:
   - `one-generic-auditor-agent` was rejected because "drafts came out uneven where the
     brief was the only standard" (judged).
   - Hand-written review briefs repeatedly broke the brief invariants. In one case a brief
     allowed a code-shape reviewer to run `cargo x mutate`; "the agent followed its
     definition". The standing role won over the brief (judged,
     `review-briefs-recur-against-the-review-invariants`).
   - The current Stage II analysis notes that "asking the dispatcher to remember to forward
     them on every assignment makes their availability depend on that handoff".

   The history supports that analysis. Neither "combine" nor "chain" describes it.
4. **An overlay changes a method from outside.**
   - thaum on 0.6.0 wrote an addition to the primer. "Two of its reviewers showed the
     addition still contradicted the primer", and the owner then ruled the installed text
     wrong for the project (`patching-an-installed-skill`).
   - The current design records that an appended addition "can still reverse what a
     reader does" (`configured-workflow`).
   - The authoring plan notes that additions appear at the end even when they change an
     earlier choice.

   This is a relation of a different kind, between one method and a project's
   modification of it.
5. **Ambient duties belong to every activity.** The claim check, verify-before-relying
   and the Decided section all fall here. v0.12.0's dispatching rule classed a property
   that must hold everywhere as "baseline". These lapses persisted through every delivery
   tried. They are neither combined nor chained. They compete for attention with
   whatever activity is current (the conformance gap).
6. **The same criterion is applied by different actors.** The agent-text-admission spec
   (ad641a4be, a2) found by reading text that an addition's verdict "depends on which
   actor met it first": the authoring skill would admit it, the audit would open an
   issue. This was a textual divergence, not an observed outcome. The surviving design
   (`authoring-occasion`) keeps one standard for author, reviewer, audit and intake. This
   is about agreement between parties, not order or co-occurrence.

**A suggestion, without new procedure** (mine). Keep combine and chain as two of
several questions in the authoring method, and add the ones the incidents showed:

- Who else must receive this, without ever loading the text it lives in? (handoff)
- Which local text could change it? (overlay)
- Does it hold in every activity? (ambient)
- Must two parties judge by the same words? (shared criterion)

Diagnose a failure with the existing five gaps before choosing a delivery. Most
"combine" failures above were activation gaps. Restating the instruction did not fix
the one measured case.

## 5. Exact shared wording, separate teaching, or a reference

### 5.1 What the evidence for fragments establishes

| Claim in the v0.12.0 design | What the source shows | Label |
| --- | --- | --- |
| Hand copies drift (`directive-hand-copied-wherever-delivered`) | About ten texts restated parts of the recording skill with nine inconsistencies at eee5176f. This was a one-off inventory with a repeatable command. | count, judged |
| A pointer fails: "about 35 tripwires ... broke the standard's rule ... which the pointer's text never sent them to read" (`shared-text-fragment`) | Tripwire-spec arg-7: step 7 "restates only the falsifiability bar" and "never sends the writer to read" the rule. A partial restatement looked complete. No pointer was followed and then skipped. | judged (subagent readings) |
| Sessions skip pointers "on the ground that they read the target earlier" | The owner's expectation, round 2 of the tripwire spec: "I believe it has high chances of causing agents to ignore it". It was not measured. | owner |
| Primer rules dilute over a long session | The claim-check lapses. Lapses continued after restatement at the act, so the evidence does not isolate dilution as the cause. | count, judged |
| A copy built by the build cannot contradict another copy | True by construction for copies of the same fragment (mine). | — |

After fragments were introduced, I found no observation that lapses fell, whether
for tripwire writing or for head rules. The owner's report that "tripwires are now
rarely written, since the tripwire standard was defined" fits a stricter admission
test just as well (mine).

### 5.2 What fragments cost and caused

- **Size** (count, mine). At v0.12.0 the 40 fragments held 19,246 words, excluding
  `%%` lines. With one copy per host they expanded to 65,313 words, against 88,764 words
  of other source. Fragments made about 42% of shipped words, and repeated copies about
  30%. Method: `grep -rl "{{fragment:<file>}}" content | wc -l` times
  `grep -v '^%%' <fragment> | wc -w`.
- **Granularity set by the delivery mechanism** (text). "A host applies the whole
  fragment" cut the head rules into seven fragments. It forced an exception that let
  planning and bounded work host only the first of two tripwire fragments. The reason
  was hosting mechanics, not reader understanding (mine).
- **Wording that must ignore the host** (judged, 2026-10-31 intake-authority W3). The
  need-test fragment routed outcomes differently by host. The owner raised it, and
  routing moved to each host. The v0.12.0 reviews design concedes that a fragment's
  sentence "can be true in one host's context and false in another's".
- **Reach limited to hosts** (judged, 2026-10-31 intake-seventeen W4). A rule added to
  the tripwire fragment missed the standing-state reviewer, which acts on the rule but
  hosts no fragment holding it. `show` listed the fragment file, and the agents were
  "one step further".
- **The rule governing composition was itself hard to find** (judged, 2026-11-14
  component-arguments W4). A new rule on heads was delivered by pointer, against the head
  requiring fragments. The searcher read "Every other text points to the rules" the
  other way.
- **Host lists became a decision process** (judged, 2026-11-14 planned-splits W5 and
  P3). A question put a new agent as host of two fragments, and the owner agreed. The
  audit then found it applied neither whole. Three questions to the owner followed, and
  a head was written so the session decides host lists and reports them under "Decided".
  The `FRAGMENT_HOSTS` row was also forgotten once (2026-10-31 intake-seventeen, P-file),
  and a sweep issue for unconverted pointers opened
  (`a-pointer-that-applies-a-whole-standard-...-was-not-searched`).
- **Fragments drifted from their governing design** (judged). The module-split
  fragment's size sentence contradicted the head it served (2026-11-16 doc-gate W4).
  "a fragment widened a head's moments with no record" (2026-12-05 component-cut-grounds).
  Exact sharing removes drift between hosts. It does not remove drift between the
  instruction and its reasons.
- **Duplicates loaded together**. Bounded work loads the recording and development
  skills, and both host fragments. The design accepted duplicated instructions and
  forbade duplicated information. `installed-text-restates-statements-...` listed five
  kinds still open at v0.12.0. It closed at 1c50685b4 with the mechanism.

### 5.3 What exact sharing never addressed: paraphrase

The reversal-repair issue held ten instances, including "two restatements of the audit
trigger were left without the exception" and "two sentences restating the reversed head
were missed". "Most instances are restatements in other words that the grep missed" (judged).

The design skill's trigger exceptions were stated three times by hand: the description,
the primer list and the skill (`the-primer-holds-text-whose-act-is-another-activity-s`).
A description cannot host a fragment.

After the port, 0f0fe26db stated the tripwire admission test three times in different
words: `bounded.txt`, `issues.txt` "Admit a tripwire" and `recording.txt` (text, mine).
Only `issues.txt` keeps "A lapse caught on its own work never fires an
instruction-following watch" and the evidence locations. `recording.txt` says "Prefer
an effective check", `bounded.txt` "Automate computable checks". The partial-copy
pattern came back within days of the port. The handbook now teaches warnings once, in
`methods/record` ("Keep the reasoning with the choice"), with a complementary prompt in
design.

### 5.4 When each option earns its cost

These are judgements from the cases above (mine).

| Situation | Better choice | Grounds |
| --- | --- | --- |
| Readers who never load each other's text must judge the same object by the same criteria, and the passage needs no knowledge of its host | Exact shared text | The `findings` standard in the 8 roles. `shallow-history` in two agents at v0.12.0. One-generic-auditor drafts were uneven when the brief held the only standard. Stage II's handoff problem. |
| The passage would need different examples, routing or emphasis per reader | Teach it separately in each place, and point each copy to the governing design | Routing failed in a fragment (W3). The plan's "Which reader needs the example?" showed the three-questions example served authors and implementers differently. "Sharing the distinction ... does not by itself justify sharing the whole passage" (`teaching-a-method`). |
| Depth only some readers need, or a whole method read anyway | Reference | The pointer evidence is weak in both directions. A reference to a whole, named method that the entry already lists does not leave a fragment of the content looking complete, which the 35-tripwire case did (mine). |
| A partial restatement that looks complete | Avoid it, whichever mechanism you choose | The 35-tripwire case and the ten drifting texts were both partial copies. |
| The same responsibility binds several readers | State it once where it binds, and test its route to each reader | The first authoring review weakened the review requirement by moving it into an example (authoring.md). |

Under v0.12.0's authority model every word was a binding instruction and any second
reading was a defect (`no-two-installed-instructions-contradict`). Under that model,
exact copies had more value. The current model separates responsibilities from
techniques and lets readers choose means (`precision-and-discretion`,
`independent-judgement`). That narrows where exactness matters to responsibilities and
shared criteria, which is where the cases above locate it (mine).

**The present fragments against this test** (mine).

- `findings` fits the first row.
- `presentation` and `condition` are shared by author and prose. `methods/author` ends by
  pointing the author to the prose reference, so an author who follows it reads both
  copies. v0.12.0 would have called this a duplicate loaded in one piece of work. The
  current reason in `teaching-a-method` names different readers (a report drafter, a
  method writer). The cost is small. The design subject could mention the double read
  so the choice is visibly deliberate.
- The owner's idea of a principle used as a fragment (`issue@knowledge@handbook-principle-fragments`)
  already names the key risk: "losing a qualification that exists only in the enclosing
  subject". W3 and the doc-gate drift support that concern.

A side observation (text). Your global `~/.claude/CLAUDE.md` "Using subagents" section
copies, nearly word for word, the v0.12.0 primer's `dispatching-work` paragraphs: "A
session carries its own work ... A brief gives the task and names the skills that govern
it". The copy has outlived its source by several days. It is harmless here, but it is a
live instance of shared wording surviving outside any mechanism that could update it.

## 6. Placement and scope

- **Primer limit and rule-home-at-its-act** (text, v0.12.0). The primer cost every
  session, so rules for one activity moved to that activity's skill. A rule applied
  everywhere stayed in the primer. The rejected options record the trade-offs:
  `head-rules-whole-in-primer` (dilution), `head-rules-one-fragment` (primer size) and
  `admission-standard-in-primer`. The last stayed open because "a session that edits
  agent-facing text inside another task may not load the skill whole", the combine
  problem again.
- **Splitting by act scattered activities** (text). The tripwire text was spread over
  the recording and issue-tracking skills, and the admission test was copied into five
  skills and two agents. "The owner reported that tripwires are now rarely written ...
  so most sessions that load those two skills never apply the tripwire text they carry"
  (owner, via `tripwires-are-an-activity-spread-over-the-skills-of-two-others`).
  Placing each text by the act that applied it put each piece in "the skill whose act
  first met it".
- **One skill per activity** (text). "A description naming several unrelated scopes is
  matched by no task." The design `one-skill-per-activity` warned that putting the
  Component procedure into design would load it into every design discussion. The
  handbook now has seven methods, each a broad purpose. The recording merge folds a
  frequent co-occurrence into its partners. That is a scoping choice the old design
  would have rejected on cost, and it fits the evidence on nested misses (mine).
- **A group split apart, or a group in the wrong order** (text). Examples are the record
  search placed inside the grounding step, and planning's missing reference to the audit
  that closes a move. Both were predicted or textual, not observed failures. The current
  authoring method keeps the converse lesson with a real example: "save a worker's output
  before releasing its checkout".

## 7. Roles

This section only adds to Stage II in the README.

- At v0.12.0 an installed agent never loaded the skill that dispatched it, so the design
  counted it as a separate activity for sharing (`shared-text-fragment`). The current
  plan's division is consistent with this: the dispatcher prepares, the role holds
  techniques and the assignment supplies particulars.
- The old "brief names the skills that govern it; it decides no shape those skills
  govern" rule came from a brief dictating an outcome's shape: PR 114 put two decisions
  into one head (text, primer `%%`). This is evidence for keeping techniques in the role
  rather than in the dispatcher's brief.
- `startup-instructions-by-role` is still open. Subagents may reload project
  instructions. The reverse risk is a worker that never receives a responsibility. The
  current `learning-from-our-own-use` table ("a reviewer may read a role brief without
  ever consulting the method that dispatched them") already holds the principle.
  Evidence of the risk occurring: the one-generic-auditor drafts and the brief invariants
  above.

## 8. Project extensions

- v0.12.0 used additive project skills with no routing table. `root-routing-table` was
  rejected: "four findings that turned only on whether a row was owed" (count). Real
  overrides existed in this repository (two) and in thaum (two), and thaum's additive
  attempt contradicted the primer (text, `patching-an-installed-skill`).
- 0f0fe26db targeted additions by activity, role and `when`. The current handbook targets
  only a method, reference or role, appended at the end. The old design's warning that an
  addition "could silently remove a duty" was lost at 1c50685b4 and restored in the first
  authoring increment (authoring.md). That is a verified case of a lost warning, already
  repaired.
- Open (mine): an addition that changes an earlier choice in the method, such as a
  verification requirement that changes how much design is needed. The reader meets it
  at the end. The plan names this. I found no real-use incident since the handbook.

## 9. Maintenance comments

- Solved (text): the reason sits beside the instruction, with checked citations
  (`shipped-text-line-comments`). This let a decision about one instruction avoid a
  design head. The comments carried evidence such as the cloud-session observation in
  the primer.
- Caused (judged):
  - Two verdicts on whether a comment of several sentences was allowed
    (`a-maintainer-only-comment-of-the-source-gets-two-verdicts`).
  - `//` comments in saved workflows shipped to every project
    (`a-saved-workflow-s-comments-ship-to-every-project`).
  - Comments that copied a head's argument and could drift from it
    (`a-comment-line-may-copy-the-argument-of-the-head-it-cites`). A routing reviewer cut
    five of them to pointers.
  - About 10,500 words of `%%` across content and fragments at v0.12.0 (count, mine).
- Current position (`instruction-rationale`): comments point and the design argues. This
  matches the third finding. It also gives the one route that catches paraphrases:
  someone changing a design follows incoming citations to every passage that teaches it,
  in any wording. That works only if each separate teaching carries such a pointer, so
  it is the natural complement to "teach separately" in §5.4 (mine).

## 10. Insights that survive the change of authority and agency

These still hold under the current model (mine, grounded above):

- A reader must recognise the occasion before the method that teaches it. Triggers
  should use circumstances the reader can see. This is already recovered in
  `recognise-design-work`.
- Nested activities fail at activation. A reminder delivered at the act does not fix
  this by itself (claim-check counts).
- Partial copies that look complete mislead more than pointers or separate full
  teachings do.
- A worker receives only its own text, and the dispatcher's method never reaches it.
- Chains need explicit return routes more than they need ordering.
- A rule written for one interaction creates new interactions: "34 edits produced 10
  interaction defects" (designing-together). This is already in
  `instruction-admission`.

These were tied to the old authority model and no longer apply:

- Every second reading is a defect.
- Every instruction must be exact so that judges agree. This now applies only to
  responsibilities and shared criteria.
- Host lists and need tests sentence by sentence.
- The self-sufficient-skill test as a rule for every pointer.

## 11. Findings ranked by consequence

1. **The nested-activity evidence has no maintained home, and the issue was closed without
   its test** (§2.3). This affects any decision about combining methods, the Rust
   addition and the recording merge. Without the counts, a future editor will see "even
   inside another task" as redundant.
2. **The record gives the fragment-over-pointer argument more weight than its evidence
   supports** (§5.1). The design subject that someday decides whether to reintroduce
   exact sharing would rely on that argument. Keep the 35-tripwire case recorded as
   evidence about partial restatement.
3. **Combine/chain as a classification would hide handoff, overlay, ambient duties and
   shared criteria** (§4). All four produced incidents.
4. **"Before any change" reverses an old rejection without explanation** (§2.3). This is
   low risk, because the cost premise has changed, but it is easy to note in
   `recognise-design-work`.
5. **Exact sharing needs a stated boundary** (§5.4). The `presentation` and `condition`
   double read is deliberate but not visibly so.
6. **The lesson that fixed phase order hides returning duties is no longer stated** (§3.2).
   The return routes in the methods carry it in practice.

## Coverage and uncertainties

- I read in full: the v0.12.0 agent-configuration skill, the relevant design files
  (shipped-set, project-configuration slices, how-installed-text-changes slices,
  reviews slices), the rejected entries cited above, ten v0.12.0 open issues, the
  0f0fe26db guidance texts and design sections on delivery and guidance, the
  lighter-methods and guidance-delivery plans, and the current plans, design areas on
  delivery and knowledge, and handbook methods (investigate, design, start of record,
  plan, implement, author's closing sections).
- I read the owner turns of 4e35caffa transcript 2 and of the project-foundations
  transcript selectively, by keyword, not end to end.
- I did not read the v0.12.0 design, planning, plan-execution, review and
  decision-recording skills in full. I relied on their sections and pointers.
- I searched retrospectives in `~/Documents/retrospectives/archives` for "fragment"
  only. Combine and chain incidents described in other words may exist there.
- I could not read the ventus slice 4 project file (P1) the authoring plan cites, which
  is not in the archive. Its prerequisite-scope case is untested here.
- My word counts use `wc -w` on Markdown, excluding `%%` lines. They count hosts in
  `content/` only and ignore frontmatter differences. The 42% and 30% figures are
  approximate.
- I found no observation from the handbook era of a nested activity going right or
  wrong. Every behavioural statement about the current delivery is a prediction.
- Several key counts are judged readings: the ~35 tripwires, the nine inconsistencies,
  the reversal-repair instances and the classification errors. They establish that
  problems occurred, not how often.
- The scratch extracts and transcripts I read are in
  `/home/teo/.cache/claude-tmp/compose-review/`.
