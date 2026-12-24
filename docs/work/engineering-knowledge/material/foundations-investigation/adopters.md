# How other projects formed and misread their purposes

This report examines three projects that adopted knowledge-architect, as
far as this repository preserves their experience. They are thaum, a game
rules engine and the first user of the checker, rootpoint, a presentation
editor, and ventus, which replaces an earlier tool for running studies.

## What the evidence says

1. **We do have direct records of adopters setting goals.** The best is a
   study made on 30 October 2026 from the actual goal histories of rootpoint
   and thaum. It was deleted with its plan the next day, so an ordinary
   search of the tree misses it.
2. **In rootpoint, a good conversation led to a careless approval.** The owner
   trusted the draft because the agent had clearly understood them. They read
   it for intent and missed what its wording excluded.
3. **Our remedy caused the opposite failure in ventus.** Each review finding
   was answered by adding a sentence to a goal. The goals became procedures.
4. **Purposes were missing as well as overstated.** Three of rootpoint's nine
   recorded changes to existing goals added an intention the first draft
   lacked. Showing what a draft excludes would not reliably reveal these.
5. **Not everything an owner says about purpose is a goal.** Thaum gives two
   cases where the words sounded like a purpose and were an argument or a way
   of evaluating designs.
6. **A sound goal can become impossible to satisfy as a project grows.** Only
   the thaum owner's recollection connects this to goal wording.

No record shows an adopter setting goals with the present foundations
reference. Every case below happened under earlier instructions.

## How far to trust each source

| Source | What it is | Main weakness |
| --- | --- | --- |
| Goal histories read for the October study | An agent here read rootpoint's and thaum's histories and quoted the changed phrases | I could not reread those histories. The classification is the investigator's. |
| Owner statements quoted in that study and in the discussion archive | First-hand testimony | Recollection, sometimes explicitly hedged |
| Intake analyses, 40 for thaum, 8 for ventus, 3 for rootpoint | Our account of a report written by an adopter's session | Two steps from events. The received reports are not here. They mostly record friction, so quiet successes are missing. |
| Thaum's early commits, August and September 2026 | Original commit messages from before the checker moved out of thaum | Only the tool's files survive. Messages describe other files we cannot open. |
| Trial on a rootpoint issue, December 2026 | A reviewer's experiment on a clone | One case, and the reviewer had read the issue first |

All three projects appear to have the same owner, who also develops
knowledge-architect. Agreement between them is therefore weak evidence about
how other people think about purposes.

## Cases

### Rootpoint. The draft sounded right

Rootpoint was the first project to use the workflow from its first commit.
The study counts nine changes to existing goals over seven commits. It left
out goals added after the first draft.

| Problem in the original goal | Changes | Example |
| --- | --- | --- |
| Reached further than intended | 4 | “every feature the editor has” conflicted with the goals on presenter mode, saving and the text protocol |
| Omitted an intention | 3 | “opened and presented” later became “opened, presented and saved again” |
| Could be read two ways | 1 | “every view it shows” could mean views of the presentation or anything in the window |
| Measured success by pointing at a plan | 1 | The measure named the scope of the first prototype |

Three of the four overreaching goals also conflicted with another goal.
Reviews or the working session found four problems, the owner three and later
design discussions two. The step that set the goals found none.

The owner explained why they had missed them.

> I approved the goals of rootpoint in a rush, without thinking too much of
> it. [...] the session had seemed to have really gotten my intent, because
> its proposals were truly well aligned. So I did not expect the goals to be
> misalligned or overstated, and did not read them seriously enough.

The study's explanation is that the owner's phrase was limited by its
context. The drafter turned it into an unqualified universal, and later
agents applied its widest literal meaning. That is an inference, though the
quoted changes fit it well.

An early proposal said a goal must reach no further than the owner's words.
It was withdrawn. The owner valued goal setting because it draws a larger
intention out of several statements. The trouble was that nobody showed the
owner what the generalisation added.

*Source.* `6f75bc981^:docs/plans/specs/goal-standard-and-review.md`, table
R1 to R9 at lines 61 to 87, arguments 3, 12, 13, 34, 38 and 41. An earlier
count of ten problems was corrected to nine in argument 13. A later issue
warns that rerunning the obvious history command gives eight commits, so keep
the qualification “changes of an existing goal”. See
`crates/knowledge/methodology/docs/open-issues/this-repository-s-heads-await-the-design-record-axis.md`,
lines 30 to 41.

### Ventus. Answering every question inside the goal

Over six draft rounds, each finding was put to the owner with a suggested
answer that added a sentence to a goal. The goals grew into procedures. After
the merge reviews the owner found them too precise and they were reduced to
outcomes.

One exchange shows the turn. A reviewer asked how far a goal reached. The
owner answered that managers must be allowed to delete part of their past
records. The next suggested wording added six answers about how such cases
would be handled. The owner approved them. All 13 findings in rounds four to
six concerned wording these suggestions had introduced.

The review then made retreat harder. It treated removal of the approved
wording as contradicting the owner. The repair was to distinguish words the
owner had offered from an agent's suggestion they had accepted.

*Source.* `471d7f334:docs/retrospective-reports/2026-12-04-ventus-shared-service-rescope-klarch-workflow.md`,
W1 and W2, lines 37 to 96. The message of `8d58ac30c` supplies the exchange
and the count of 13. Its author had read ventus's own review record.

Knowledge-architect reached the same point independently in its own work. See
`v0.12.0:crates/agent-skills/docs/open-issues/goal-setting-draws-design-into-the-goals.md`.
That makes the pattern more credible across subjects, with the same owner and
method in both.

### Ventus. A good goal word became a poor design word

The goals used a general word for what a study produces. A design session
adopted it for the protocol and lost the earlier tool's term for the smaller
set a project declares for checking. The owner noticed after seven reviewers
had examined the milestone. Repair took a vocabulary commit, six goal
rewordings and three review rounds.

The intake kept two possible causes apart. The session took its word from the
goals, and it had read the earlier tool only partly. The owner later recalled
that they already used the term “artifacts” and that the session replaced
every term they had been using (L85910). The analysis itself never contains
the word “artifact”.

The same project also provides a success. An agent listed every concept
crossing the boundary of the old system and asked where the new design placed
each. It found three concepts that a goal required and the design lacked.
This supports inventorying a system being replaced. It says nothing about
surveys of unrelated tools.

*Source.* `471d7f334:docs/retrospective-reports/2026-12-01-ventus-setup-to-protocol-design-klarch-workflow.md`,
W1 at lines 36 to 91 and the prior-art section at lines 292 to 342.

### Thaum. Statements that sounded like goals

| What the owner said | How it was read | What the owner meant |
| --- | --- | --- |
| Fuzzing runs on the side, outside development, to find what the tests miss | A purpose, so it was removed from the design's reasons | An argument for keeping fuzzing out of the routine gates |
| Every way of answering should be weighed by how a client would show the choice to a player | A purpose, so a goal was drafted and reviewed twice, with eleven findings | “about the process and not the outcome” |

The second became a design policy. Today it might be a principle. In both,
the misreading cost work, and the owner corrected it.

*Source.* The fuzzing case is analysed in
`e8562915e:docs/retrospective-reports/2026-11-01-knowledge-architect-pre-release-fixes-klarch-workflow.md`,
W2. The player case is in
`471d7f334:docs/retrospective-reports/2026-11-26-thaum-casting-modes-slice-klarch-workflow.md`,
W3, lines 78 to 128.

### Thaum. Goals changed while attention was elsewhere

- A draft the owner approved dropped a qualifier from the fuzzing goal. A
  later rewording travelled as one default among a milestone's others and was
  approved with them. It still lacked the qualifier, which set it against the
  goal of covering the rules before pursuing speed. A further default restored
  it. (Same study as rootpoint, names D5 and D8 and argument 25.)
- A checker message suggested renaming an entry or rewording prose. The
  session reworded the owner's goal sentence. The owner pointed out that
  renaming the issue was simpler. (`352cb0b29`, report of 2026-10-20 on the
  move to 0.8.0, C1.)
- The owner once approved goals on a message that contained no goal text. A
  review caught it. (`075652bf0`, report of 2026-11-01 on narrowed goals,
  attribution table.)

These concern the setting in which approval was given. Better wording of the
goal alone would not have prevented them.

### Thaum. Reviewing words nobody would misunderstand

During a review of thaum's whole goal set, rounds four and five kept
reporting words that had a second meaning somewhere in the project. The
session added one question to each brief. What would an agent do wrongly
because of this? For all ten such findings in round five, the answer was
“none” or “low”. The owner decided that only findings with a plausible
misreading should hold up the review. It stopped at round six.

This is the clearest case of a small question changing an outcome in an
adopter. The figures come from the adopter's report and were not checked
again.

*Source.* `cbda77818:docs/retrospective-reports/2026-11-13-thaum-pin-move-0-10-klarch-workflow.md`,
W2, from line 221.

### Thaum. The guarantee that kept growing

The owner recalls a goal saying that loading a saved board should reject
invalid games. This was reasonable at first. As the rules grew, deciding
whether real play could reach a position became practically impossible.
Reviewers kept finding accepted invalid states and agents kept adding checks.
The owner finally judged that driving a real game served every use they had in
mind and dropped the capability (L42360).

Keep the qualifications when teaching this. The owner said they might be
overstating it, blamed the goal wording only partly, and would have removed
the feature even without the problem. An agent confirmed 327 refusal sites in
30 files (L42395, L42404). Nobody confirmed the remembered 15,000 lines or
measured what caused the growth. I found neither the goal's text nor the date
of its removal here.

### What worked

- **Leaving a purpose blank.** When every component of thaum gained a place
  for goals, ten were new and eight of those stayed empty. Later a component
  was created with the note that its goals were the owner's to write. Two were
  added when the owner approved them. (`d95426c16`, `7c73d8c40`, `3b2277fa2`.)
  Knowledge-architect went on to ask every component for a goal, then dropped
  that. Thaum's eight empty components of twelve were part of the evidence.
  (`v0.11.0:crates/agent-skills/docs/rejected.md`, a-goal-for-every-component.)
- **Rereading what the owner had said beside the goals.** Thaum recorded four
  goals for its documentation tool. The same day someone noticed two further
  motivations the owner had stated alongside them, which had shaped the work
  without being in its scope. Both were added with their reasons.
  (`c5d93817c`.) One of the two, a linked site, later proved to mix a purpose
  with a mechanism (L27238). Recovering a motivation did not settle its form.
- **Naming what an exclusion rules out.** Rootpoint's sentence about concurrent
  editing helped decide two designs, although it later needed narrowing. The
  neighbouring preference for small content did little and made an ordinary
  feature argue for its existence. The owner said nobody would add content they
  had not requested. (Study, arguments 9, 30 and 31.)
- **Taking an unclear goal back to the owner.** The study reports that this
  worked for “every view it shows”. (Study, argument 32.)
- **Checking a repair against other commitments.** In a trial on a real
  rootpoint issue, refusing text of size zero passed two test suites. It also
  stopped an older presentation from loading, against a recorded promise.
  (`docs/plans/engineering-knowledge/material/review/adverse-conditions.md`,
  finding 2.) That promise is a design commitment. The case shows the value of
  recorded commitments and says little about forming goals.

## What was tried afterwards, and what replaced it

These cases shaped a goal standard with eight rules, an independent goal
reviewer, and a display of what each goal required, allowed and excluded.
Exact approval of wording followed the same reasoning.

In December the owner judged that this tradition had always tended to produce
specifications (L27936). They agreed that an ambiguity finding should need a
material consequence (Q41, same message), and leaned towards dropping
exact-text approval as a special property of goals (Q43, L27977). They still
read the whole goal home after each session. They also thought detailed
specification could be worthwhile as a separate activity.

So the old procedure is superseded. The problems it answered are real, and
rootpoint's goals were written before that procedure existed.

## Comparison with the current handbook

| Lesson | In the handbook now | What an adopter may miss |
| --- | --- | --- |
| Ask whether a different reading changes a decision | Present in the reference and the Foundations role | Little |
| Separate a purpose from a mechanism | Well covered by the tests of a goal and an implementation | Little |
| Goal words can be too general for an interface | Present in [Design](../../../../.knowledge-architect/handbook/methods/design.md), “Which distinctions matter?” | Little |
| Question a costly guarantee | Present in Implement, with the saved-game example. Foundations covers a goal that seems unachievable. | The signals appear during implementation, far from the goal page |
| Show what a generalisation adds | “Show the resulting text and its consequential implications together” | Why it matters most when the conversation went well |
| Answer a question without extending the goal | Implied by the division between goal and design | The ventus drift, where every individual addition seemed reasonable |
| Tell an owner's own words from a suggestion they accepted | The role begins from the owner's statements | That an accepted suggestion can later be defended as intent |
| Expect missing purposes to appear through use | “What would disappoint the owner” helps at the start | That later design work revealed them in rootpoint |
| Keep a goal change visible inside other work | Not found in Foundations, Design, Plan or Review | The thaum approval inside a batch of defaults |

## What might transfer

**Likely to transfer, because the mechanism does not depend on the project.**
People check a draft against what they meant. They rarely notice what else it
says. A suggestion accepted quickly can look like a requirement later. A
question about a case can be answered without writing the answer into a goal.

**Transfer with care.** The counts describe one owner and long conversations
with agents. A team would add disagreement between owners, which none of these
cases contains. Rootpoint and ventus had an owner who already knew the subject
well, so they say little about someone still discovering what they want.

**Local choices to leave behind.** These include goals only at the root, eight
rules, numbered rounds, reviewers for each set of goals, stopping counts and
approval by identifier. So does the preference that agents add nothing
unrequested, which made “keep it small” unnecessary here. Another owner may
need to say it.

## Points to discuss

1. **Should we warn about the convincing draft?** Rootpoint suggests looking
   hardest when agreement came easily. One example might teach this better
   than an instruction. “Every feature the editor has” reads well until someone
   asks about presenter mode.
2. **Where should an answer go?** In ventus the owner answered a question about
   a case and the answer became binding. We could teach asking whether the
   owner wants future designers held to it. If not, it is useful material for
   the design. The risk is hiding a real requirement by calling it design.
3. **How do we help people notice what is missing?** Rootpoint's omissions
   appeared through design discussions, a milestone report and the owner. We
   might suggest returning to the purposes after the first real use. Whether
   earlier questions would have found them is unknown.
4. **Should the page include the two thaum statements?** They are short, real
   examples of a reason and a way of judging that sounded like goals. They
   would complement the table of kinds of knowledge.
5. **Should an unattainable guarantee lead back to foundations?** The signals
   were variants of one defect, checks growing with unrelated features and no
   identifiable user. A link from Implement might suffice. With one remembered
   case, a stronger rule seems unjustified.
6. **Can we say plainly that few or no goals is acceptable at first?** Thaum's
   empty homes did no recorded harm. The introduction already says that a new
   project may have no goals recorded.

I would start with the first two together. Rootpoint shows the danger of
hiding what a goal implies. Ventus shows the danger of settling every
implication inside it. Teaching either alone invites the other failure.

## What the record cannot tell us

- How any adopter's first goal conversation actually went. We have results,
  corrections and the owner's recollection of one, with no transcript.
- Whether rootpoint or thaum repaired its goals well under the October
  standard. Thaum's six-round review is reported, but its resulting goals are
  not here. For rootpoint I found no report of such a review.
- Whether ventus's reduced goals served it better afterwards.
- Whether an adopter was harmed by a missing goal nobody noticed. The sources
  would not show it.
- Anything about an owner unfamiliar with knowledge-architect. An early trial
  adopted version 0.2.0 on a public logging crate with no owner present and
  reported nothing about purposes (`7f283d816`, issue on gaps found by a fresh
  adoption).
- Which of the owner's recent proposals came from which project. The archive
  supports the general recollection through these cases. I found no message
  that links a particular proposal to a particular incident.

## Finding this evidence again

Run these from the repository root. Every commit cited here is an ancestor of
the examined branch.

```sh
# The study of rootpoint's and thaum's goal histories
git show 6f75bc981^:docs/plans/specs/goal-standard-and-review.md

# The resulting rules, with adopter cases in the %% comments
git show v0.11.0:crates/agent-skills/fragments/goal-standard.md
git show v0.11.0:crates/agent-skills/docs/design/goals.md

# Every adopter analysis ever committed, with its path
git log --all --format= --name-only -- docs/retrospective-reports |
  sort -u | grep -E 'thaum|rootpoint|ventus'

# The last commit holding one of them. Then use git show <commit>:<path>.
git log --all --diff-filter=AM --format=%h -1 -- <path>

# Thaum's early goals and the messages explaining them
git log --reverse -- tools/knowledge/docs/goals.md
```

- `1c59b37d8^` holds the December batch of analyses together, including all of
  ventus. Earlier batches were deleted after each intake, so use the last
  command for them.
- Analyses often point to another file for a shared subject. Follow the
  “Analysed with” line before concluding that a finding was dropped.
- Commit identifiers for thaum inside these texts refer to its own repository
  and do not resolve here.
- L numbers refer to the discussion archive from `9f2fed3d1`. Question numbers
  restart early in it, so pair a Q number with its L number.

## Coverage

I searched all 51 adopter analyses by vocabulary and read in full the sections
behind the cases above, except where a table row is all the record offers. I read the October study's evidence,
arguments and outcomes, and skimmed its implementation steps. In the discussion
archive I read the passages naming the three projects and the main exchanges on
goals. A purpose discussed in other words could have escaped me.

I did not open the adopters' repositories or the parallel reports of this
investigation. I did read the tracked foundations plan and searched its earlier
investigations for adopter cases. I ran no build and changed no tracked file or
Git state. Other sessions were editing the tracked foundations plan while I
worked. It has since begun to use rootpoint's history too.
