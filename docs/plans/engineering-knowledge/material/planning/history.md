# Planning and execution: what the old methods solved and what survives

Historical investigation for the owner, against engineering-knowledge at
`01f78b862`. The branch moved to `2b648f591` while I worked. That commit
only adds the current assignment to the plan README. Unless a revision
is given, a path means `01f78b862`.

Short names used below:

| Name | Where |
| --- | --- |
| plan.md, implement.md, … | `.knowledge-architect/handbook/methods/` |
| OLD-P | `v0.12.0:crates/agent-skills/content/skills/planning/SKILL.md` |
| OLD-X | `v0.12.0:crates/agent-skills/content/skills/plan-execution/SKILL.md` |
| OLD-B | `v0.12.0:crates/agent-skills/content/skills/bounded-work/SKILL.md` |
| OLD-D | `v0.12.0:crates/agent-skills/docs/design/plan-documents.md` |
| OLD-R | `v0.12.0:crates/agent-skills/docs/rejected.md` |
| EXEC | `b6ce331ed^:crates/methodology/src/guidance/execution.txt` |
| FT1 | `3cf8078f3^:docs/plans/project-foundations/material/transcripts/1.txt` |
| ET2 | `b6ce331ed^:docs/plans/milestones/executable-methodology/transcripts/2.txt` |
| WE | `crates/knowledge/methodology/docs/grounding/workflow-experience.md` |

## 1. Conclusions first

Today's plan.md is right about most of what it dropped. Fixed sections,
threads and arguments as registers, the spec and milestone distinction,
harvest tables, frozen slices and the bounded path mostly served the
procedure itself. I would restore none of them.

The method teaches **writing** a plan much better than **carrying one
out**. The old suite had a whole skill for the second activity. Four
things that dealt with real, repeatedly observed problems are now weak
or missing:

1. **Nobody is asked whether a plan still fits when they pick it up.**
   The old design audit was expensive and badly triggered, but it kept
   finding shapes that could not work. Section 3.1.
2. **Nobody is asked to check what a plan says about existing code.**
   Today's two plan readers test whether a plan is actionable and whether
   it is faithful. A plan can be both and still be false. Section 3.2.
3. **A working document gives no sign of how current it is.** The owner
   reversed the old ban on such documents for good reasons. One safeguard
   proposed in that same exchange never reached the method. Section 3.3.
4. **Long refactors need inconsistencies that expire.** Two of our own
   retrospectives reached that conclusion. The method keeps the
   permission for a long branch and has lost most of the lesson.
   Section 3.4.

A fifth finding concerns the record. We kept the *costs* of design
audits in the maintained evidence and dropped their *yield*. Someone
reading only today's record would conclude that audits were waste.
Section 3.1.

## 2. How we got here

| When | What happened | Anchor |
| --- | --- | --- |
| 26 Sep | thaum writes `planning-a-slice`. Its audience is a cold session implementing one step at a time. | thaum `b7132c73`, full text at thaum `c69b01d0^:.claude/skills/planning-a-slice/SKILL.md` |
| 27 Sep | One day later its trigger is narrowed. A 477-line plan had been committed and deleted the same day for work done in a single session. | thaum `48bcd2cc` |
| 1 Oct | Forked into this project. Review finds the fork had dropped two sections, the new names and the mapping tables. | `c557d35fa`, `529c1b386` |
| Oct–Dec | Plans become structures the checker reads. Search, scout, auditor, transcript and conformance duties accumulate around them. | `19312941d`, `272e5330c`, `102090929`, `38a24ea44` |
| 7 Dec | Execution becomes its own skill, apart from writing. | `6897712fd` |
| 17 Dec | Compressed to about 1,100 and 900 words of executable guidance, nearly duty for duty. | `25ec38900`, EXEC |
| 17–19 Dec | Owner and agent rethink working documents, harvest, plan structure. | FT1 L27806, L28908, L28917 |
| 19 Dec | plan.md written in one commit. | `34f0dd3dc` |
| 20 Dec | Old planning issues and rationale closed in bulk. | `1c50685b4` |

**plan.md has had no iteration of its own.** Comparing its source at
`34f0dd3dc` with the pin shows two changes, the listing command and two
lines on keeping a plan for its reviewers. Investigation, design,
recording and authoring have all been revised from use since. So a gap
here may simply be something nobody has tried yet.

## 3. Problems that still exist

### 3.1 The plan was right when written

**Then.** Before working a slice, the session read its entry and every
shape it depended on "against the code as it stands and against the
design homes" (OLD-X, lines 60–166). It sorted each gap by who could
answer it. A spec skipped this only when worked in the converging
session on an unmoved main (OLD-X 226–229). EXEC lines 4–11 kept it.

**What it found.** I counted roughly 40 audit commits by subject line
and read sixteen in whole or large part, two of them in thaum. The
best of them were far from paperwork.

- `7c1002ab0`, first slice of the history commands. Nineteen numbered
  answers. By my own classification eleven correct a technical shape or
  interface. Examples: a planned revision lookup misread `:/text`
  revisions, a graft could hide a merge from the planned refusal, and
  `rev-list --objects` would have reported a moved blob under one path
  only. Several were established by running Git 2.53.0.
- thaum `500bcb3a`. The plan replaced an ordered list with a set. The
  code read its last element to decide who receives priority next, so
  the change would have altered the game. Another planned type relied on
  a visibility rule Rust does not have.
- `13bbd7041`. A table meant to be total no longer was, because a commit
  on main had added two functions since the plan was written.
- `c8051ad7f`, item 6. The claim that a test suite would pass unchanged
  could not hold. Two assertions named the list being changed.

**What it cost.** `7c1002ab0` used 25 searchers over 456 entries. One
audit used 44 agents where about 15 would do (WE 140–142). Much of the
output concerned touched heads, citations and copies of fit lines.

**The trigger was wrong in both directions.**

- Too eager. A trivial commit elsewhere on main demanded a full audit.
  The owner waived it. (structured-findings workflow retrospective, W1,
  local archive, 7 December 2026)
- Too narrow. Work began on an unmoved main, so no audit. Midway it was
  rebased onto ten commits, one of which had recorded the very defect
  the plan asked to record. The branch opened a duplicate and its commit
  message claimed no issue existed. True before the rebase, false after.
  (operating-conditions workflow retrospective, W1, 12 December 2026)
- One skipped audit was followed by a critical gap. The old issue says
  plainly that nobody established whether an audit would have caught it.
  (`v0.12.0:crates/agent-skills/docs/open-issues/a-spec-worked-without-its-design-audit-missed-a-critical-gap.md`)

**The better generalisation is already in our record.**
`crates/orchestration/docs/open-issues/a-record-search-misses-what-is-added-after-it.md`
lists more than twenty cases where a conclusion was sound and then the
*work* changed: a thread moved, a repair added a step, the owner picked
the other option. Main moving is one way a plan expires. The plan's own
growth is another, and seems the more frequent in that list.

**Now.**

- plan.md says to verify a *working example* before relying on it
  (60–61). Nothing asks about the rest of the plan on return.
- implement.md 11–15 reacts once a premise has visibly failed.
- investigate.md's row on working documents asks the reader to check for
  corrections and to separate proposals from results. It omits changes
  in the project since.
- contribute.md 11–13 covers a moved base, at the end of the work. That
  does cover part of the operating-conditions case.
- The catalogue offers plan.md "when work needs a lasting explanation of
  how to proceed" (`handbook/bundle/methodology.toml`). Someone told to
  continue an existing plan has no reason to think it means them.

**The need reappears by hand.** `docs/plans/history-commands/README.md`
line 20 tells its reader to "check the earlier assumptions against the
current commands and methodology". Its author knew. The method did not
prompt it.

**The evidence is lopsided.** WE records audit cost at lines 73, 125 and
141 and nothing on what audits found. The issue on the skipped audit was
closed with the "retired obligations" in `1c50685b4`. The obligation
retired. The observation did not have to.

**Judgement.** Recover the question, let go of the operation. Ask it on
three occasions a reader can recognise: starting or resuming from a
plan, taking in other people's changes, and widening the work. Scale it
by what changed and what depends on it. A diff restricted to the files
and subjects the next step relies on may settle it in a minute.

**Counterargument.** A capable agent reads the code before editing, so
it will meet the contradiction anyway. True for many of the examples.
The priority-order case is where it fails: the code compiles, the plan
says to do it, and only the unasked question "who reads this?" reveals
the loss. I also cannot say how many audit gaps ordinary work would have
caught. Nobody measured that.

### 3.2 Actionable, faithful and false

**Then.** Four readers: cold implementer, code claims, design
conformance and transcript (OLD-P 521–543). The code-claims reader took
every statement about existing code as a claim to check. Only the
unbuilt half of a plan was a bet (OLD-P 239–242).

**What it found.** `dc08f98f9` names the reader behind most of its 37
gaps. Counting items by the reader named, with overlap, gives 20 for the
cold reader, 14 for code claims and 3 for the transcript reader. Code
claims alone found that a command was nested differently from the
account, and that the check normalises line endings while the installer
does not, which changed when the planned fix could safely run. That
audit consisted of the plan's own reviews and the owner's rulings, so it
is evidence for reading plans rather than for a separate audit.

**Now.** plan.md 65–71 keeps cold and transcript readers. The cold role
does not mention statements about the code. The old cold brief sent them
explicitly to the other axis, so the split was deliberate and one side
of it disappeared. `principle@verify-claims-before-reliance` states the
general concern without reaching this reader at this moment.

**Judgement.** Adapt. One more row in the table is enough, and one
person can cover two rows:

> Someone checking the plan against the project. Which statements about
> existing behaviour, callers or tools does the next step rely on, and
> are they true?

Limiting it to what the next step relies on avoids the old inventory of
every sentence.

**Counterargument.** This overlaps 3.1. It does when a plan is executed
at once. For a plan merged early, to be built by others, the check at
writing time protects the owner's decision and the one at resumption
protects the implementer. If only one survives, keep 3.1.

### 3.3 How current is this document?

**Then.** Keeping a ledger during discussion was rejected. An agent
forgets to update it, and "a stale ledger stated with confidence is
worse than none" (OLD-R, `ledger-written-during-discussion`). Plans were
instead assembled from the transcript at the end.

**The reversal is the owner's and has reasons.** At FT1 L27806 the owner
no longer thought the old decision held. It was partly argued against a
mechanically structured document, and it reflected the models of the
time. The agent's reply at L27852 (FT1 4845–4880) conceded that some
risks remain. It noted what had changed, that original exchanges can now
be recovered, and proposed a safeguard:

> We should allow a document to be known to be incomplete. It should
> identify the point in the discussion through which it was last
> reconciled, rather than implicitly claiming to represent the latest
> state of everything.

The owner's next message (L27861) answers other questions. I found no
ruling on this sentence. Treat it as an unrejected proposal.

**Now.** plan.md 79–80 asks for a current progress summary. I found no
equivalent of the safeguard in any method.

**Two observations from our own plans.**

- *The old concern recurs mildly.* At the pin the active README lists
  shared branch work and integration as something to design later
  (`docs/plans/engineering-knowledge/README.md` 26–28). By then
  `d339882c3` and `01f78b862` had already changed the shipped guidance on
  both. The current thinking was in `first-contact.md`. The README had
  gone six commits without an update. The current assignment added in
  `2b648f591` helps, and shows the need.
- *Working documents grow until someone deliberately consolidates.*
  `docs/working-design.md` went from 2,802 to 39,283 words over 98
  commits with no reduction along the way. One commit, `f33f51f7f`,
  carried it into plans and cut it to 15,279. `recording.md` has gone from
  935 to 16,060 words and dropped by one word once. Corrections do
  happen, with 304 lines deleted against 2,199 added.

The second pattern may be healthy. It resembles taking notes and then
writing the plan. The method describes only the continuous half, with
"group related subjects" as if it happened along the way.

**Why size matters here.** Documents of this size have failed readers
before, under heavier use. In ventus a milestone of about 3,000 lines
was given to seven searchers and three said they had read only part
(retrospective of 1 December 2026, W2, `1c59b37d8^:docs/retrospective-reports/2026-12-01-ventus-protocol-slice-1-klarch-workflow.md`).
Seven of 27 reports said the same of another (WE 140–142). Its README
measures 2,606 lines at `d687aa43^`. `recording.md` has 1,895. The
README points into it several times without saying which section.

**Judgement.** Recover the safeguard as advice for long discussions.
Teach consolidation as a recognisable moment: before a pause, a handover
or a change of stage, reread the whole, rewrite what is settled by
subject and say what it reflects. Let go of threads, states and message
citations per argument.

**Counterargument.** "Last reconciled at" is one more thing to forget,
and a stale stamp misleads too. Git already dates the file. What Git
cannot say is whether the *whole* was reread or one paragraph edited. A
sentence at each consolidation is less exposed than a field to maintain.
I would try it on this plan before teaching it.

### 3.4 Inconsistencies that expire

**Then.** One branch and merge per slice (OLD-P 416). The owner argued
against that for the executable redesign, since keeping intermediate
states coherent enough to merge would be hard (ET2 L135, line 4200).
This was the right call and plan.md 55–61 now teaches it in general.

**What the first trial required.** For every deliberate inconsistency,
name "the two sides, the risk, the next check and the slice responsible
for reconciling them", carried in Git rather than local state
(`b6ce331ed^:docs/plans/milestones/executable-methodology/README.md` 33–36).

**What the trials taught.** From
`docs/open-issues/when-should-a-refactor-share-one-branch.md`, 46–91:

- An earlier consumer exercise would have exposed two late defects. Next
  time, exercise a consumer at each new boundary.
- Keep a recoverable list of inconsistencies with expiry points.
- Plan how to divide final coverage *before* the range becomes too large
  to review. The integration diff exceeded 7.5 million bytes.
- Test a combination early when one new capability depends on another.
  Several reviewers in the second trial could not reach journal evidence
  using the instructions they were given.

A third case agrees on review cost. In rootpoint six slices shared a
branch, and each review reread everything before it
(`467438cee^:docs/retrospective-reports/2026-10-23-rootpoint-editor-conveniences-milestone-klarch-workflow.md`, W5).

**Now.** plan.md 58–59 asks to "explain intermediate inconsistencies,
what each checkpoint establishes and what remains to check together".
Expiry, the consumer exercise and the division of final review are
absent. The issue is open as a question while the method already answers
its first half.

**Judgement.** Recover. This is the best-grounded addition available. It
comes from our own use and costs one short worked example. Keep the
record's limit, that neither trial measured a saving.

### 3.5 Plans that depend on each other

**Then.** When a plan left, every other plan citing it got a question:
does it still hold now that the other is built, "accounting for
deviations"? (OLD-X 326–338, OLD-D `retiring-plan-opens-issue`)

**Now.** plan.md 99–100 says to "repair incoming references". The reason
survives where a planner will not look.
`crates/knowledge/model/docs/design/plan-documents.md` 37–39 reports the
owner's experience that plans "tend to break each other when one is
designed before the other is implemented".

The history plan shows it. Its design was reviewed under goals and
principles that a later undertaking replaced.

**Judgement.** Recover the question in one sentence, let go of the
mandatory issue. A repaired link can hide a broken premise.

## 4. Retained, sometimes improved

| Concern | Then | Today | Assessment |
| --- | --- | --- | --- |
| Stop only the dependent work | Audit sorts, with two conflicting routes after the audit | implement.md 13–15, plan.md 41, design.md 231–232 | Better. One idea at any moment. |
| Snippets are not authority | OLD-P 232–238 | plan.md 60, implement.md 11–13 | Retained. The owner now finds the original harm overstated for current models and duplication a sufficient reason (FT1 L27806). The record could say so. |
| Cold reader | Mandatory, five questions | plan.md 70, in proportion | Retained. The owner insists on it even when the same session executes (`3cf8078f3^:…/material/transcripts/2.txt`, L29806). |
| Transcript reader | Twice, first and last | plan.md 71 | Purpose retained. `db9c150ae` and `c72d42961` show real losses recovered this way, including an owner qualification reversed from "a drawback" to "acceptable". |
| Order of work | Fails alone, empty mechanism first | plan.md 35–53 | Better. Dependencies explain more than a fixed recipe. See 5.2. |
| Plan kept for its review | Separate deleting commit | plan.md 97–98 | Retained with its reason. |
| Early or late plan merge | Always alone, first | plan.md 74–75 | Better. The old single rule existed largely because sessions read a choice three ways. |
| Roadmap | Order only, owner's word | plan.md 88–92 | Better. Reasons now accompany order, as thaum's always did. |
| Record at completion | Harvest table | record.md 510, plan.md 96–102 | Better in principle. Owner agreed at L28917 (Q82) to reconcile rather than transfer. See 5.3. |
| Defect stays open while planned | Plan closed the issue | plan.md 93–94 | Better. |

## 5. Cases worth examining more closely

### 5.1 The history commands plan today

This is the one plan waiting to be resumed, so it tests the method.

*Mechanical drift is small.* Of 109 references in its preserved design
and remaining slice that I could check, 100 still name something present.
Nine do not. Three are goals and two are principles. This used a text
search for the identifier or path, not the resolver, and says nothing
about meaning.

*The instructions are the problem.*

- `material/previous/README.md` line 33 tells the reader to run a
  guidance command that no longer exists before each slice.
- The remaining claims, C1 to C6, and seven rules the owner bound to this
  work live only under `material/`. plan.md 28 says to keep active
  instructions in the checked documents.
- The short README does not mention that the port has a fixed reference
  revision, or that owner-approved rules apply. A reader who follows only
  its "remaining work and checks" link meets "rule 3", "rule 5" and
  "rule 6" without their definitions.

The migration advice was sensible: preserve the old plan intact and
write a short current README (`72883f82b`). What it lacked was a prompt to
lift out *what still binds*. The later slices of a plan need this more
than its history does.

Suggested trial: give a cold reader the README and ask them to state the
constraints on `split-by-path`.

### 5.2 Fails alone, and the empty mechanism

"Each step must be able to fail without another step's new machinery
entangled in the failure" (OLD-P 403) is a good diagnostic idea. plan.md
49–53 says to choose steps that "concentrate attention". A planner could
satisfy that with two untested mechanisms in one step.

The slogan can return as a question: *if this step fails, what else could
be to blame?* The recipe, landing a mechanism empty and measuring it,
should stay an example. I found it stated from thaum onward but no
incident behind it, so its general value is an inference.

### 5.3 Harvest written in advance

A ventus slice inherited a harvest row written with the milestone. It
named rules for behaviour no slice had built. The harvest wrote them as
settled design and three repair rounds followed (ventus retrospective
above, W4). This supports today's direction: a plan should name
*consequential recording work*, not the entries it will produce.

One question is already open in our notes. Work without a plan has no
natural moment for comparing proposal and result (`recording.md`
1512–1515 and 1541). The old bounded skill had a useful habit there:
before review, check obligations against the tree and commits, "not
against the list" (OLD-B 77–89). It answered an owner report that
sessions lost duties at the end of small work (OLD-D,
`bounded-work-carried-from-a-skill-of-its-own`). contribute.md reaches
every reader at that moment and is a plausible home.

### 5.4 Acceptance criteria

A census judged about 49 of 61 criteria to be completeness checks and
three to measure the result in use (WE 204–207). That supports dropping
the category. Two later cases refine the lesson.

- `#reorder-passes-commits` did fire (`cf1143cf6`, `4d0eb1c11`). It
  exposed a real defect. The decision it guarded stood, because the cause
  lay elsewhere. A surprising observation starts a diagnosis. It does not
  name the culprit.
- `#reference-loss` did not fire for the executable redesign
  (`b6ce331ed`), and its plan had named the risk that "a new workflow
  silently loses a duty". Yet knowledge was lost, as the current README
  opens by explaining. The criterion watched one kind of dependence and
  the inventory watched identifiers.

design.md 221–224 already asks for an observation that would justify
reconsideration. I would add nothing to plan.md except perhaps the second
case as an example: *what loss would this check fail to notice?*

### 5.5 Why classification failed

Bounded work was first defined by three conditions, then by timing, then
by scope (OLD-R `bounded-by-three-conditions`,
`in-change-path-by-timing`; OLD-D
`bounded-path-records-in-the-commit-message`). The first two were
misapplied in use. Two of three branches counted under the first rested
on a false condition found only at the final review. I found no usage
evidence for the third.

The temporary-directory work shows what the class was standing in for.
The owner thought a reviewed plan would have caught most of its problems
(`27afc4a68^:docs/retrospective-reports/2026-11-25-knowledge-architect-tmp-cleanup-klarch-workflow.md`, W1).
The useful question was never which class the work belonged to. It was
*which mistakes would be costly to discover after building?* plan.md 3–7
asks about communication and continuity. This question is only implied at
46–47. It deserves to be one of the reasons to plan.

## 6. What to recover, adapt and let go

| Old element | Problem | Disposition |
| --- | --- | --- |
| Design audit | Real | Recover the question on three occasions. Drop the searches, scout, sorts, fit lines and dedicated commit. |
| Code-claims reading of plans | Real | Adapt to one row, limited to what the next step relies on. |
| Assembly from transcript | Real, later weakened by better access to exchanges | Replaced by working notes. Add the safeguard and a consolidation moment. |
| Execution as its own activity | Real | Widen plan.md's description to continuing a plan. No separate method. |
| Ledger of inconsistencies | Real on long branches | Recover as an example with expiry points. |
| Question to citing plans | Real | One sentence at retirement. |
| Fails alone on | Useful | Return as a question. |
| End-of-work check against the tree | Real, reported by the owner | Adapt in contribute.md for all work. |
| Premises that expire | Real | Fold into the first row. |
| Mapping tables | Occasional | Example only. Good for total functions, empty elsewhere. |
| Names section | Partly induced by dense shorthand | Let go. Define terms where used. |
| Eighteen sections | Induced | Let go. Presence never showed quality. |
| Threads, arguments, `arg-N` | Mostly induced | Let go. Optional named headings suffice. |
| Spec or milestone, bounded or full | Induced | Let go. |
| Frozen slices, generated indexes | Induced by the checker walk | Let go. |
| Harvest table with slugs | Induced, sometimes harmful | Let go. |
| Defaults list | Partly real | Let go of labels. contribute.md 34–36 waits for open questions. |
| Verbatim transcript for every design | Mixed | Leave to choice, with redaction and a whole reading. |

## 7. A first small batch for discussion

Three questions, in the order I would take them.

**Q1. Should returning to a plan be an occasion in its own right?**
A draft to argue with, about 90 words:

> ### Pick up a plan again
>
> A plan describes the project its author saw. Before relying on it
> after an interruption, after bringing in other people's changes or
> when the work grows, ask what the next step takes for granted. Look at
> what changed in those places since. For example, a plan replaces a
> list of players with a set. Has anyone started to rely on its order? A
> commit elsewhere may need no more than a glance. A new caller of the
> same representation can reopen the design. Correct the plan where the
> next reader will look.

Try it on the history commands. Compare with a reader given the present
text. Watch for the opposite failure too: rereading everything because
an unrelated commit landed.

The catalogue line needs to change with it, for instance "Use when work
needs a lasting explanation of how to proceed, and when continuing from
one".

**Q2. What should a long working document say about itself?**
Options are nothing beyond Git, a sentence at each consolidation, or the
consolidation habit alone. I favour the sentence and the habit together,
tried on `recording.md` first, which is due one.

**Q3. Which lessons from the shared branch are ready to teach?**
I would teach expiry points, an early consumer exercise and planning the
final review's division, as one example in plan.md. I would leave open
when to choose a shared branch.

## 8. Surprises

- **We measured costs better than benefits.** Searches print counts, so
  costs reached the evidence. Yields sat in commit messages. The same
  bias may affect other retired practices. Worth checking for review and
  mutation testing before their methods are revised.
- **Losing content in a port is an old problem of ours.** It happened at
  `529c1b386`, at `db9c150ae`, in the workflow port, where "a passing
  inventory alone would have missed both behavioural losses"
  (`b6ce331ed^:…/workflow-port/README.md`, Independent checkpoint), and
  again with the primer. Each time a comparison of *use* found it and an
  inventory did not.
- **Overplanning came first.** The first correction to thaum's skill, one
  day in, was that it fired too often. The pressure to classify work
  comes from there.
- **The owner's own diagnosis points upstream.** Asked about lost
  decisions, they put the root cause in discussions that stop short of
  implementation details, and contrasted this project with thaum (FT1
  L27754). A richer fit check could mask that. Many audit gaps would
  have been found by reading the callers during design.
- **Good records can still miss their reader.** The remark that plans
  break each other sits in the model's design, where someone changing
  directory layout will find it.

## 9. Limits

- Read in full: the three old skills and their planning fragments, OLD-D,
  the executable planning, execution, bounded, session and design texts,
  the retired planning slice and both plan READMEs, except that I
  skimmed parts of the foundations mapping tables. Current plan, design,
  implement, review and contribute in full. Record and investigate in
  part.
- Transcripts were searched and read around hits. FT1 alone holds 95,000
  words. Something relevant and differently worded could be missing.
- The design discussion behind plan.md itself, Q281–285 and Q414–431, is
  known only through its written summary at
  `3cf8078f3^:docs/plans/project-foundations/planning-execution/README.md`.
  I found no committed transcript of it.
- Sixteen audits read is not a random sample. I favoured informative ones
  and long messages reached me truncated.
  The count of about 40 comes from a subject-line search.
- Classifications of gaps as technical or procedural are mine.
- No comparison of outcomes with and without a practice exists. Models
  changed over the same period.
- thaum's history has been rewritten. The revision the fork cites,
  `e98e296`, no longer resolves there. Pending retrospectives exist only
  in the owner's local archive, `~/Documents/retrospectives/`.
- `planning.md` and `design.md` appeared uncommitted in the active plan
  while I worked. I left them unread so this stays an independent account.
- I ran no builds and used no `klarch` commands, which could have written
  to the local journal. No other agents were used. Reviewer briefs and
  dispatch are left to the parallel investigations.

**How I searched.** Old text to its rationale, rationale to its cited
incident, incident to the commit. Then the reverse: commits titled
"design audit", deleted plans, closed issues and retrospective headings,
looking for problems no method mentions. The most productive move was
reading what a retired step *produced* rather than why it was retired.

## 10. Leads

1. Take five audits, and check for each gap whether the implementation
   commits or their review would have caught it. This would replace the
   weakest inference here, the value of checking early.
2. Read ventus slices 2 to 5 and thaum's milestones as resumption cases
   across several sessions. Most evidence here comes from this project,
   whose subject is its own method.
3. Look at whether plans written since the handbook state more false
   things about the code. The active plan offers a first sample.
4. `issue@methodology@recovering-context-after-compaction` stayed open
   through both redesigns and bears directly on Q2.
5. The deferred roadmap method (retired planning slice, line 168) has no
   maintained home. It may not need one, though nobody decided so.
6. Preserve audit yields beside their costs in WE. A few lines with
   commit anchors would correct the imbalance even if nothing else here
   is adopted.

Scratch copies and the drift check are in
`target/method-recovery/plan-scratch/`. `plan-drift.sh` reruns the
reference count.
