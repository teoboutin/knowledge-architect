# Critique of the implementation proposal

Subject: `docs/plans/engineering-knowledge/implementation.md`, uncommitted, on
branch engineering-knowledge at `2b648f591`. "Proposal:36" means line 36 of that
file. "Discussion:36" means line 36 of `target/method-recovery/discussion`.

## Judgement

Worth discussing after revision. Section 1 identifies a real gap, but its passage
misses one of the three historical incidents and relies on a chapter its reader
may not have been told to open. Section 2 has the best new teaching, mixed with
one self-contradictory example and an exercise that points at the wrong cause.
Much of section 3 restates today's handbook and softens two things the owner
settled.

Concerns 1 to 4 would change what the owner is asked to decide. Concerns 5 to 9
are repairs to grounds, fidelity or examples.

## Two cases I tried

**Ordinary.** A reviewer says a command prints the wrong path. I followed the
passage at Proposal:36-42. It has me recover intent, look for guidance, check
what passes through the changed path and report to the reviewer what their
reading no longer covers. The table at Proposal:60 rightly says to correct the
message and check it. The passage has no such exit. If only the passage ships,
the small repair carries the whole sequence.

**Boundary.** Final review is finished. The owner asks for a hot path to be made
faster before merging. There is no finding, so "A finding tells you where to
look" never applies. The reviewer may be gone, so "tell the reviewer" has no
recipient. This happened: see concern 1.

## Material concerns

### 1. The occasion is narrower than the evidence (Proposal:9, 36, 44)

The proposal cites the v0.12.0 issue on unreviewed code repairs. That issue has
three incidents. The proposal uses the changelog-checks one and omits these two.

- **Changelog command.** The owner directed that repairs be reviewed again. The
  first repair commit held five new failures from accepted inputs and eight
  surviving mutations, including a regression the repair introduced. This is
  stronger evidence than the cited case, where the second reader looked at
  "repaired or moved code" and ran only because the first reviewer was lost.
- **The other project.** Five commits changed a hot path at the owner's ruling,
  after the last review, and no reviewer read them. No defect is known. They
  answered a ruling, not a finding.

Source: the issue file at v0.12.0, "The instances", and
`1c59b37d8^:docs/retrospective-reports/2026-11-27-knowledge-architect-changelog-checks-slice.md`,
lines 27-41. The file of the same name ending in `-klarch-workflow` holds only a
pointer, so name the exact file.

**Repair.** Make the occasion "the work changes after someone has examined it".
Give a finding, an owner request, a failed check and a rebase conflict as
examples. Use the changelog-command incident as the main ground.

### 2. The route to the lesson is unresolved (Proposal:44-47)

The proposal puts the teaching in implementation and a reminder at the end of
the review chapter. Two facts weaken that.

- The project introduction says to read "the investigation, design and recording
  methods" before any change, "including documentation edits and repairs during
  review". It names repairs and omits implementation. The shared source has the
  same text (`crates/knowledge/methodology/src/handbook/bundle/introduction.md:84`),
  so adopters receive it too. The person repairing prose who drifts into the
  generator can comply and never open the chapter that holds the lesson.
- A chapter end is read when the chapter is read, possibly hours before the
  report arrives. That is the difficulty authoring.md describes under *Does a
  lead at startup reach a repair hours later?*, which the proposal itself cites.

**Repair.** Put the route to the owner as a choice with consequences:

| Option | Gain | Cost or limit |
| --- | --- | --- |
| Add implementation to the introduction's list when a change touches code or tests | Reaches the reader before editing | One more chapter at entry for code work |
| Put the full cue in the review chapter beside "Verify straightforward repairs directly" | The person handling findings is already there | Misses changes that did not come from a finding |
| Show a cue where a managed report is displayed | Arrives at the right moment | Direct reviews never see it. Needs a tool change |

I would take the first two, and raise the third as a lead.

### 3. The passage leaves the obligation unclear (Proposal:40-42)

"Tell the reviewer what their earlier reading could no longer have covered" is
hard to parse and does not say whether reassessment is owed. The shared
Contribute method already settles this as an essential responsibility: if a
repair affects an earlier conclusion, repeat the checks and seek reassessment.
The new text could read as a weaker substitute.

The proposal also omits why re-review was once limited. The recorded decision
(`v0.12.0:crates/agent-skills/docs/design/reviews.md:187-208`) rejected a judged
trigger, and rejected sending every axis again, because of the cost of repeated
rounds. Its successor, *Reassess the repair* in
`crates/knowledge/methodology/docs/design/investigation-and-review.md`, keeps
only an incident about record defects. The owner needs both sides to judge I1.

**Replacement to try:**

> Changing work after someone has examined it can introduce behaviour nobody
> has read. Recover what was intended and reproduce the problem before adopting
> a suggested fix. Then ask what else your change can affect. If it only
> corrects a name or a message, check the result and carry on. If it adds a
> path, a refusal or a rewrite, treat it as new code: use the methods for that
> kind of work and get the changed part read again, as Contribute requires.

### 4. The repair example omits the option the owner cared most about (Proposal:58-63)

Every row fixes something, returns to design or defers. None asks whether the
part under attack is needed. The owner's account at Q436 (Discussion:37016 onward)
is about exactly this. Repeated review findings kept growing a boundary until
they removed it. They then agreed at Q440 to teach implementers *and reviewers*
to treat accumulating defences as a reason to question the design or goal.

The proposal puts that story in section 2 under "Sometimes the property is
wrong", away from the moment when it bites. Today's handbook already has the
core of it: "When fixes accumulate at a boundary" in implementation, and legal
play in the oracle reference. So that subsection adds little where it stands.

**Repair.** Move the lesson into section 1 with two rows.

| What we learn | What follows |
| --- | --- |
| The finding attacks something we added for convenience. | Consider withdrawing it. That can be the best repair. |
| This is another variation of a problem already repaired here. | Stop patching. Ask whether the promise is needed and achievable. Bring a doubtful goal to the owner. |

Recover the discussion's other signals too: validation that grows with each
unrelated feature, and defences harder to test than what they protect.

### 5. The deferral advice loses an owner decision (Proposal:189-190)

"If deferred, preserve the reason and the occasion that would change the
balance" merges two outcomes separated before Q459. A split that *might become*
worthwhile keeps its conditions. A split already *judged* worthwhile becomes work
to schedule, without reopening the judgement. The owner agreed to the second,
having explained at Q453 that when people are only asked to consider splitting,
"no one ever does the split". The proposed wording invites that result. The
archived chapter at `3cf8078f3^` kept the distinction.

**Repair.** "If you have established that it is worthwhile, schedule it. Later
work decides when, and reopens whether only if the reasons change."

Similarly, Proposal:224 says "Prefer working intermediate commits where
feasible". Q463 settled a *strong* preference, distinguishing a building project
from a passing suite. Today's chapter says both. Keep today's wording.

### 6. One example contradicts its own table (Proposal:97-104)

Row 4 warns against inferring good integration from green assembly tests. The
next paragraph says a local integration replacement "must leave concurrent work
intact" and that this "is worth testing across future edits". The test in
question, `only_explicit_procedures_cross_fragment_scopes`, checks that one text
replaces another, that shared text is absent and that invalid replacements are
refused. It cannot show that concurrent work survives. That needs a reader, or a
trial with two sessions.

Row 3 also covers *addition*. An added passage and the shared passage are both
present by design, so checking inclusion and absence cannot expose a conflict
between them.

**Repair.** Say the test protects selection. Assign conflicts in meaning to
someone reading the assembled chapter. For adopters, who have no fragment
assembler, use the importer from the current chapter as the shipped example.

### 7. The Cargo exercise demonstrates a different fault (Proposal:106-124)

I reproduced the observation using test binaries already built in `target`. The
short name with `--exact` ran 0 tests, the full name ran 1, and both exited 0. The
short name *without* `--exact` ran 1 test. So "unqualified" alone does not cause
the empty run. `--exact` with a short name does, as does a misspelling. The
handbook's own example, `cargo test loses_visibility`, has no `--exact` and
would fail only through the misspelling.

Two omissions affect the recommendation.

- The mutation issue records two sessions that had read the warning and still
  got the false result. It says the instruction gave no check, which supports
  showing one. It also says the zero count was printed in at least one case, so
  visibility was not enough.
- "Read the full name and count" works for `-p ... --lib`. A workspace run
  prints a count for each test binary, most of them possibly zero.

**Repair.** Correct the cause. Tell the reader to narrow to the target that owns
the test, then look for the test's name with `ok` beside it. Offer the owner the
tool choices already set out in the issue: refuse an empty baseline, or print the
command's last lines beside the verdict. I favour the tool change, since warnings
have failed. The proposal is right that a general command may expose no count.

### 8. The best mutation lesson lacks its case and its reader (Proposal:126-148)

The hidden-guard paragraph is abstract, though history has an exact case. A value
check moved into the command parser, so no binary test reached the inner check.
Deleting the inner check survived the whole suite. The author's mutations missed
it and two reviewers found it
(`a973e5cb5^:docs/retrospective-reports/2026-11-12-knowledge-architect-value-checks-while-parsing.md:67`).
It shows both the hidden guard and why an author's own mutations miss things.

The proposal then teaches only the author. No role in
`.knowledge-architect/handbook/roles/` mentions mutation, whereas the v0.12.0
adversarial reviewer was told to choose its own and to run the wider suite before
reporting a survivor. A worker receiving only a role would not learn that the
technique exists.

`7ec5d40b9` supports less than "often" suggests. It reports two units of work in
another project.

**Repair.** Use the parser case. State the sample. Offer the technique to the
correctness reader, paired with "who would meet this in real use?", since the
owner linked adversarial review to excessive hardening.

The unreachable-state table (Proposal:136-141) needs the same limit. "Trace all
creation boundaries" and "look for another route" never ask first whether the
boundary should accept the state. Without that question the table can restart the
growth described in concern 4.

### 9. Accounts of the owner's views are firmer than the exchanges

| Proposal | What the exchange supports | Repair |
| --- | --- | --- |
| :78-83, accounting "encouraged manufacturing a claim", and Q436-446 "describes" how friction weakened | The owner wrote "I believe" and "I think initially". The archived chapter calls it "a proposed explanation". | Attribute it as the owner's explanation, supported by examples. |
| :152, "In the owner's game-state example", three kinds of guarantee | The owner told the story. The assistant supplied the classification in reply. | Credit the case to the owner and present the distinction as analysis. |
| :201, "The project's current 0.x tradeoffs do not define every adopter's policy" | On 20 December (Discussion:47326-47350) the owner's main reasons were bloated, slower, less robust code and false confidence in lossy conversion. 0.x was an additional reason. They also said agents focus excessively on compatibility. | Give those reasons. The first two transfer to adopters. |
| :194-202, compare `4bdc45021` with Q466-470 | That commit *prohibited* internal shims. Q469 *replaced* the prohibition: coordinated change when practical, a temporary adapter when it materially simplifies migration. | State the reversal. Add the case where an adapter helps a large internal migration. |

## Where it advances today's handbook

| Part | Compared with today |
| --- | --- |
| Change after review | Real advance. Shared text requires reassessment but gives an implementer no way to notice the moment. |
| Matching evidence to the question | Useful extension of the catalogue-row example. |
| Confirming the test ran | Useful once corrected. The current text asks for it without showing how. |
| Unreachable states | Recovers reasoning now mostly absent. Better than the old "test it" rule because it asks for the contract first. |
| Reconsidering the property | Mostly present already. Its value is in moving it to repairs. |
| Structural preparation | Mostly present in design and implementation. |
| Interface distinctions | Already a table in the architecture reference, with a worked example. |
| Using a function from its description | Real advance. Today's table says where caller documentation goes, not what it must let a caller predict. |
| A temporary refusal that looks permanent | Worth offering. The v0.12.0 text argues for it without citing an incident, so label it as reasoning. |

For section 3, show only the additions. As written the owner cannot tell which
ideas are new.

## Other omissions

- **Test boundary.** `recording.md:468` assigns the choice of test interface to
  implementation before `principle@test-observable-behaviour` can retire.
  Proposal:146-148 has the idea inside a mutation discussion. Give it its own
  place and mention that dependency.
- **Performance.** Proposal:166-170 overlaps
  `issue@methodology@improving-performance-has-no-activity`. Cite it, so the
  short advice is not mistaken for closing it.
- **Lint claim.** Proposal:214-220 is right that setup makes no such request. The
  same document also says setup requires the `unsafe_code` lint of every crate
  (`docs/design/build-and-tests.md:132`). The setup reference does not mention it,
  and the scaffold sets it only for the maintenance crate
  (`crates/create/src/scaffold/xtask-cargo.toml:14`). Reconcile both. "The study
  revision" should be a commit.

## What already holds

- The central incident is real, and the proposal states that selected cases give
  no defect rate.
- The sequence from `b6ce331ed^` to `5f883f650^` is accurate: a fresh pass after
  every repair, then an independent reader for substantial ones.
- The line-ending precedent in `dc08f98f9` is accurate.
- It rejects a compulsory claim inventory, mutation quotas, splitting by size and
  a list of critical paths. This matches Q433, Q444, Q453 and Q460.
- It adapts the old unreachable-state rule without restoring it.
- It leaves folding and history to Contribute, as the current assignment asks.
- It marks its examples as illustrative and separates the one new observation.

## Suggested discussion groups

1. **Change after review.** Try the wrong-path message, the repeated-defence case
   and the late speed request. Decide the occasion, the route and when a second
   reading is owed. Concerns 1 to 4.
2. **Evidence.** Try the parser case and the corrected Cargo exercise. Decide what
   belongs in the chapter, the oracle reference, the reviewer role and the tool.
   Concerns 6 to 8.
3. **Before coding.** Confirm scheduling of established refactors and the internal
   adapter case. Most of the rest needs no decision. Concerns 5 and 9.

I3 currently asks about a change "used by another crate but never released". The
architecture reference already warns that people can rely on unpublished builds.
Ask instead who relies on it and whether they can change together.

## Coverage and limits

I read the proposal, its README, the author, review, implementation and
contribute methods, both references and the correctness role in full. For design I
read selected passages. In the discussion I read both sides of Q26-28, Q432-470,
Q775-777 with the messages that follow, and Q857-863. For Q29-32 I read Q29-30 and
only the listing of Q31-32. I quoted short fragments of the owner's words and no
tool events.

I formed the main concerns from the sources, then read the existing
`implement-history.md`. It led me to the parser case, the missing mutation
guidance in roles and the introduction's omission. I checked each at its source.

I ran existing test binaries only. I built nothing, applied no mutation and ran no
gates. I did not test the replacement wording on a fresh reader, and I have no
evidence that any proposed wording improves real work. The other project's
incidents are known here only through this repository's reports.
