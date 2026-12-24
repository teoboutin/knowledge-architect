# Independent review of the planning proposal

Subject: `docs/plans/engineering-knowledge/planning.md`, uncommitted, as
read on 21 December 2026 with HEAD at `2b648f591`. Line numbers for
"proposal" refer to that file. The published method is
`.knowledge-architect/handbook/methods/plan.md`.

## Assessment

The direction is sound. The handoff passage in section 4 is a real
advance, and it helped when I tried it on the history commands plan.
The proposal is not ready for the owner to discuss as it stands, for
four reasons.

1. It reverses the direction of one owner answer (Q346) without saying so.
2. The handoff passage never sends its reader to the project record. The
   commit cited in its support found its first two gaps there.
3. The unattended example omits what to do when a decision is needed and
   nobody is there. The iterative example omits the review and recording
   the owner asked for.
4. It drops the question of how far a working document can be trusted.
   That question is already an open lead in recording.md and was the
   historical investigation's second discussion question.

Concerns 1 to 5 deserve repair before discussion. The rest would make
the discussion easier or the later method better.

## Material concerns

### 1. The change of position on Q346 is not disclosed

**Where.** Proposal 197–201 and 184–193.

**What the exchange says.** At Q346 the assistant proposed folding plan
execution into implementation and had reservations about large refactors.
The owner answered in a different direction. Working out how a plan
should be carried out belongs mostly to writing the plan. The former
execution skill was largely a way to enforce rigidity.

**What the proposal says.** "The historical investigation changed my
recommendation", followed by a passage in implementation. It never says
what the earlier recommendation was or that the owner had leaned the
other way. Q345–346 appears only in a list of anchors.

**Why it matters.** The owner could approve P2 without noticing that it
qualifies their own answer. The two positions are compatible. The author
decides how to proceed, and the implementer checks whether the premises
still hold. The owner said at Q29 that planning cannot anticipate
everything implementation will reveal, which supports the second half.

**Repair.** State the earlier answer, the narrower addition and why it
is no return of the execution skill. Mention the alternative in
`plan-history.md` section 6: widen the catalogue line for plan.md to
cover continuing a plan. The proposal chose differently and does not
present that rival.

### 2. The handoff passage checks code and forgets the record

**Where.** Proposal 220–232, and the table at 203–209.

**Evidence.** The proposal cites `7c1002ab0` for Git revision handling
and blob paths. Those are gaps 3 and 5. Gap 1 found that a planned public
function was a design the project had already rejected. Gap 2 found that
the plan contradicted a standing design on `GIT_INDEX_FILE`. Neither is
visible by tracing "actual interfaces".

The table presents three kinds of reading. The old planning skill had
four (`v0.12.0:crates/agent-skills/content/skills/planning/SKILL.md`
523–540). The missing one compared the plan with goals, designs and
rejected alternatives. Its omission is not mentioned.
`former issue a-record-search-misses-what-is-added-after-it (orchestration)`
credits that reader with several late discoveries.

**Repair.** No separate reader or search is needed. Add a question to
the passage: *Which goals or designs does this step rely on or
contradict, and have they changed?* Suggest `cargo klarch show` on the
touched component and its enclosing component. Either add the fourth
question to the table or explain why ordinary investigation covers it.

### 3. The passage alone would miss what still binds in its own trial

**Where.** Proposal 220–243.

I followed the passage on `docs/plans/history-commands`.

| Direction in the passage | What happened |
| --- | --- |
| Start with the commitments in the current plan | The active README never mentions a fixed reference revision or owner-approved rules. They appear only in `material/previous/README.md`. |
| Look for work already done | It helped. The preserved chapter leaves open which design a commit emptied by the rewrite belongs to. `design@history@a-rewrite-refuses-a-commit-it-empties` now exists. |
| Trace a step through the actual interfaces | It helped. The README points to `replay.rs`. Its `Rewrite` value holds an order and folds. I saw no way there to turn one commit into several, which `split-by-path` needs. The old chapter specifies a different replay that keeps trees unchanged. |
| Check changes since the relevant investigation | The plan does not say when anyone last checked it. The README's only commit is `a93779630`, a migration that moved the old plan intact. Its date says nothing about whether the content was re-examined. |

A second problem concerns authority. Rule 6 of the old plan is argued
from `goal@serves-one-kind-of-project`, which no longer exists in
docs/goals.md. The same document attributes the rules to the owner. The
proposal says to "check each against the present project". It does not
say who can retire an owner's rule whose reason has gone. A contributor
could reasonably drop it or obey it.

**Repair.**

- Add: *Follow the plan's links for constraints that still apply. Bring
  them into the active explanation.*
- Add: *If the reason for an owner's constraint has disappeared, keep the
  constraint and ask.*
- Give the author's half in planning. Before a handoff, state what was
  last checked and against which revision.
- Link the trial to `docs/roadmap.md` 18–20. The owner already suggested
  implementing this remaining work as a trial of the methods. P2 presents
  it as a new idea and misses a ready opportunity.

### 4. Unattended work has no answer for the unexpected decision

**Where.** Proposal 60–92, Example B.

**Boundary case.** Overnight, 40 of 900 records contain links whose
target is ambiguous in a way the examined sample did not show. The plan
says to diagnose ambiguity. It does not say whether a partly migrated
tree is acceptable. The proposal offers three directions: return to the
owner, keep unaffected work moving and recognise the limits of your
discretion. The owner is away, and nearly everything depends on the
migration. The implementer must invent the rest.

**What earlier guidance offered.** At `0f0fe26db`, execution.txt allowed
work to continue on an explicit default awaiting the owner. That work
could not merge until the owner ruled. The labels and thread procedure
can go. The useful distinction is between building provisionally and
committing the project.

**Repair.** Before the owner leaves, ask them and record the answers.

- Which kinds of surprise may be settled provisionally?
- What state must the tree be left in if work stops?
- What may be integrated or published during the absence?
- Where will the open question be waiting, with the evidence and the
  consequences of each answer?

Then show the 40 records handled under those answers. The table at 76–81
could make room. It describes a staged migration and says little about
absence.

### 5. The iterative example omits the owner's safeguards

**Where.** Proposal 30–58, Example A.

At Q860 the owner favoured iteration together with occasional transcript
reviews against the plan and the work in progress, frequent review of
the work and the record, and durable recording along the way. Example A
mentions "the opportunity for scrutiny" once. Discussion checks appear
only under large refactors at 136–139. Someone following Example A could
play, adjust and keep a mechanic without any of the three.

It also leaves the trial's code unexplained. When the owner says "keep
it", does the experiment become the product? What verification and
review does it now need? If the owner rejects it, what is removed?

**Repair.** Continue the example by one step. The owner keeps the braking
change. The contributor checks the replay invariant properly, explains
the feel being protected where a later editor will look, removes the
comparison switch and asks someone to review the result. An occasional
transcript reader checks that "weight on landing" was not lost.

**A missing criterion.** At Q650 the owner explained why iteration suited
methodology. Prose can be revised during the discussion, while writing
the code then is often impractical. Q860 extended iteration to code
where seeing the behaviour matters. Together these suggest a question
the proposal never states: *how cheaply can we try the real thing, and
could seeing it change what we want?* This would help a reader more than
the two examples presented as ends of a range.

### 6. How far to trust the document has disappeared

**Where.** Proposal section 2, 105–124.

- `recording.md` 1497–1499 leaves a direct request for this work:
  distinguish how work proceeds from what a reader can trust in the
  document at a given time.
- `plan-history.md` section 3.3 and its Q2 recover an unruled proposal
  from the earlier discussion. A working document should say through
  which point it was last reconciled. The source is
  `3cf8078f3^:docs/plans/project-foundations/material/transcripts/1.txt`,
  in the reply headed "Maintaining an evolving design document".
- At Q285 the owner still wanted some help with structure because a long
  discussion can leave a messy document. Q417 repeats that some structure
  is useful.

The proposal says to keep the entry page short and to update parts that
would mislead. It mentions neither the reconciliation idea nor the
owner's concern. `recording.md` is now 1,895 lines, so this is a present
difficulty.

**Repair.** Bring the question back as a discussion item with real
alternatives: rely on Git dates, consolidate at natural pauses, or
consolidate and leave a sentence saying what was reread and against what.
I would favour the last at handoffs only. The history plan shows why a
Git date can mislead. The counterargument is that a stale statement
misleads too. Try it on `recording.md` first.

### 7. Two owner statements are narrowed or extended silently

| Subject | The owner at Q860 | The proposal | What to say |
| --- | --- | --- | --- |
| Before retirement | Correct the plan at least to what was settled by the end, not necessarily to what was implemented. | 157–161 also asks the author to identify which later decision superseded the agreement, or leave the discrepancy visible. | This is an addition. Explain its value or move the comparison to the maintained record, as `recording.md` 1503–1509 does. |
| Transcripts | Favoured keeping them as supplementary material. Tool calls can be omitted because the purpose is to archive the discussion. | 119–122 calls this "a selection option". 180–182 warns against carrying one on every branch. | The caution about evidence is right. Say that the proposal is narrower than the owner's preference, and ask. |

Retirement P3 asks what a plan nobody implements must settle. The owner
largely answered that. The open question is whether to ask for more.

### 8. The owner cannot see what is new

**Where.** Proposal 3–7 and throughout sections 1 to 3.

The opening admits that much is already possible. It does not say which
parts. I compared them.

| Already in plan.md | Proposal location |
| --- | --- |
| The four purposes, 3–7 | 9–21 |
| Readers before writers, 42 | 76–81 |
| Separate reasons for boundaries, 49–53 | 126–134 |
| Long branch and explained inconsistencies, 55–59 | 136–149 |
| A plan may merge alone or evolve, 74–75 | 148–149 |
| Raw material kept with the plan, 25–28 | 115–117 |
| Issue, plan and roadmap, 84–94 | 164–173 |
| Questions before retirement, 96–103 | 177–182 |

New contributions, as I read them:

- changing the standard of completeness with the use of the document;
- the two worked situations;
- checking whether a faithful and actionable plan is false;
- rechecking premises on resumption;
- asking what a dependent plan assumed about a retired one;
- giving temporary discrepancies an end.

`recording.md` 1479–1492 also already holds a comparison of the two ways
of working, including when to review each. The proposal neither cites nor
builds on it, and in places it is less complete (concern 5).

**Repair.** Open with the six additions and one line on what each would
change. Cite the earlier table. Mark repeated material as context or cut
it. P1 could then ask about the choice still open. The owner already
said both ways should remain available.

## Smaller concerns

- **The passage has no cheap exit.** Someone resuming an hour-old plan
  after a trivial commit receives the same questions as someone resuming
  after months. The old audit became expensive in this way. One used 44
  search agents where about 15 would have served
  (`workflow-experience.md`, Reading load). Borrow the sentence from the
  historical draft saying that an unrelated commit may need only a glance.
- **Placement misses resumed design.** Implementation reaches someone
  about to build. Work on foundations, audits or this very branch resumes
  in design. Leave a short cue in planning's section on maintaining
  direction, or widen its catalogue line.
- **Overlap with implement.md 11–15.** That passage reacts after a premise
  fails. The new one looks beforehand. Say so, and join them when
  drafting, or an editor may later merge away the difference.
- **Reviewers will not know which standard applies.** Lines 102–103
  distinguish a cold review of a trial from one of a handoff. The cold
  role asks every reader to start the work and establish success. A cold
  reader of a trial plan could report every deliberate gap. The
  assignment must state the intended use. Checking claims about existing
  code also has to be in the assignment, since `roles/cold.md` does not
  mention it.
- **P1 to P3 offer little text to try.** Only the handoff has a draft.
  P2 and P3 each combine two questions. The expiry of discrepancies is
  the best grounded addition and has no worked example. A short one: *the
  reader accepts both forms, the writer still emits the old one, this
  ends when the writer switches, and a new record in the old form after
  that is a defect.* Consider making it a separate question.
- **A useful diagnostic was left out.** The old skill asked that a step be
  able to fail without another new mechanism confusing the diagnosis
  (planning/SKILL.md 403). As a question, *what else could be to blame if
  this fails?*, it would sharpen the table at 126–134.
- **The open question on shared branches.** If the owner accepts this
  part, say what remains open in
  `issue@knowledge-architect@when-should-a-refactor-share-one-branch`.

## What already holds

- **Citations.** I checked those in section 4 against their sources. The
  audit rule at `0f0fe26db`, the line-ending difference in `dc08f98f9`,
  the incomplete table in `13bbd7041`, the transcript repairs in
  `db9c150ae` and `c72d42961`, and the old text on dependent plans at
  lines 326–338 all say what the proposal reports.
- **The central distinction.** A plan can be actionable, faithful and
  wrong. Separating errors present at writing from those that arise later
  is well supported and useful.
- **Restraint.** It restores no audit, frozen slice, thread or mandatory
  outline. It rejects both elapsed time and commit counts as triggers.
- **The dependent plan.** Asking what a consumer assumed, before
  repairing its link, recovers a real need in a small place.
- **Example B's cold trial.** Giving someone an actual old record is a
  concrete technique. It separates a broken sample routine from a missing
  decision well.
- **Q649–652.** The owner did choose iteration on one branch here. The
  single branch was the owner's correction to a proposal for separate
  merges, which the proposal could mention.
- **Q414–431.** The purposes, flexible shapes, optional strategies, early
  uncertainty and checkpoint meaning agree with both speakers' turns.
  Most owner replies there are brief assent to assistant wording. They
  support the direction and say little about particular phrasing.
- **Evidence limits.** The proposal correctly says that the branch trials
  measured no comparative saving.

## Suggested order for discussion

1. Try the revised handoff passage on the history commands, with its
   relation to Q346 stated first.
2. Take the overnight case. What must be settled before the owner leaves?
3. Decide what a long working document should say about its reliability,
   using `recording.md`.
4. Leave the end of temporary discrepancies and retirement for a later
   group.

## Coverage and limits

- Read in full: the proposal, plan README, author, review, plan,
  implement and contribute methods, cold and transcript roles, the
  historical investigation, the retired planning chapter at `3cf8078f3^`
  and the issue on shared branches. The old skills, the audits, design.md
  and recording.md were read in the relevant parts.
- Discussion: both turns for Q281–285, Q345–346, Q414–431, Q649–652 and
  Q859–863, plus the owner's replies at Q29–34 and the final assignment.
  The extraction omits progress commentary and tool events. It may
  therefore lack qualifications the owner saw during the work.
- I read the historical investigation before finishing my own checks, so
  agreement with it is not fully independent. I verified the claims I
  rely on. I did not check its audit counts or the local retrospectives.
- The history commands trial was a desk reading by someone who had
  already seen the proposal. It is no substitute for a fresh cold reader.
  I did not read the external reference code or run the commands.
- I ran no gates and made no other edits.
