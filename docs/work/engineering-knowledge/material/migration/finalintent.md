# Closing transcript review of the migration examination

The work follows the decisions the owner made at Q1375–1394. I found no
reversed decision, no undisclosed change of behaviour and no new duty.
Four passages deserve correction before integration. The first could
lead someone to lose the second archive. The second brings back an
overstatement of the owner's words that an earlier review had corrected.

## What I compared

The range is c20336a48..97ed55565. I read the whole examination archive
at fc41c0702 and the end of the main archive at 1e8fa0de5, including the
owner's final integration request. I then read the changed records, the
plan entry page, the migration report and the relevant part of
`recording.md`. I looked up Q1366–1369 and the owner's account of
compulsory mutation at Q437 in the main archive, because the third
examination relies on them.

In this report “examination archive” means
`.knowledge-architect/history/migration-examination/README.md` at
fc41c0702. “Main archive” means
`.knowledge-architect/history/engineering-knowledge/README.md` at
1e8fa0de5. All other locations are at 97ed55565.

## Findings to correct

### 1. The integration instruction protects only the first archive

**Demonstrated stale instruction. The loss itself is a risk.**
`docs/plans/engineering-knowledge/README.md:47-50` tells the integrator to
“Preserve the two subsequent archive commits”. That was accurate when
1e8fa0de5 added the main archive and 081ae0a4f removed it. The
examination archive has since been added by fc41c0702 and removed by
97ed55565. There are now two such pairs, separated by five record commits.

Someone regrouping the branch could follow this sentence, keep the first
pair and combine the last two commits. The examination would then vanish
from history. The final tree would look the same and the retrieval
command further down the same page would find nothing or fail. Contribute
warns about exactly this loss at
`.knowledge-architect/handbook/methods/contribute.md:36-42`.

Lines 66-87 do say that each selection is absent from the next tree, so a
careful reader could work it out. Naming both pairs would remove the doubt.

### 2. The split broadens what the owner said about the experiments

**Demonstrated regression of an earlier repair.** The new subject says
“The owner saw value in the experiments”
(`crates/knowledge/methodology/docs/design/planning-and-implementation/verification-and-builds.md:287`).

The source is Q1366 (main archive, lines 75592 and 75604). The
agent asked whether the volume of mutation testing was appropriate “in
this particular case”. The owner answered “I lean yes”.

An earlier reader had already reported this overstatement
(`docs/plans/engineering-knowledge/material/migration/auditmethods.md:222-227`).
At c20336a48 the design accordingly said that the owner “leaned towards
finding this amount of experimentation worthwhile”. The split removed both
the hesitation and the reference to amount. “The experiments” also has
no clear antecedent now, because the subject opens with one fixture and
then discusses recipes across the test suite. A reader can take it as
general endorsement.

This matters more after the final integration request, where the owner
asked that such evidence should not become “a justification to perform
excessive busywork checking every claim” (main archive, line 76054). The
paragraph does reject a separate experiment for every claim, which limits
the damage. The preference against detailed recipes is faithful to Q1367.

The same overstatement remains in
`docs/plans/engineering-knowledge/smoke-test.md:171`, “The owner found the
experiments valuable”. It predates this range, but that document is the
basis for the next discussion.

### 3. The plan leaves out that the owner considers comment cleanup important

**Demonstrated omission from an explicit request.** The owner wrote that
“The plan should also keep noted that sanitising code comments is
important” and separately that the value of verification evidence beside
code “has to be discussed” (main archive, line 76054).

The plan preserves the second statement and turns the first into part of
the open question. `README.md:88-93` proposes a discussion.
`implementation.md:537-560` says that the owner “has asked to discuss the
scope of cleanup”. `migration-report.md:39-41` records that no wholesale
rewrite was agreed. None says that the owner considers the cleanup
important. I searched the plan's authored documents and the roadmap for
it as well.

A successor could reasonably conclude that doing nothing is as well
supported as any other outcome. The accurate account is that the owner
gave cleanup importance and left its extent, its timing and the value of
retained evidence open. Q1394 confirms that extent and timing are open.
It does not withdraw the importance.

### 4. The report gives the trials credit for keeping citations between plans

**Demonstrated overstatement in a summary.**
`docs/plans/engineering-knowledge/migration-report.md:6-8` says that the
draft trials “support keeping outlines free and checked item citations
available for now”. The trials support the first half. For the second,
the owner was told that the historical example shows the usefulness of
expressing dependencies “more convincingly than it demonstrates the
usefulness of mechanically checking them” (examination archive, line 333).
Retention was a provisional choice at Q1386, to be reconsidered with
planning.

The linked account at `recording.md:691-699` gets this right. A reader
who stops at the report would think that evidence had settled a question
the owner doubts. The owner's words were “I am increasingly doubtful
citation across plans is of much use” (examination archive, Q1381 reply).

## Reasoning at risk of being lost

These are smaller. They could be repaired in a sentence or left as
accepted limits.

- **Why there is no form for a future subject.** The discussion compared
  exempting plans, keeping them valid and adding explicit forward
  references (examination archive, lines 246-250). The exemption is
  answered in the record. The third option and its costs, namely more
  syntax, resolution rules and upkeep, appear in no maintained document
  or plan page I searched. It is an attractive idea because planned file
  paths already work this way. Someone may well propose it again.
- **The owner's fallback if plans prove too rigid.** At Q1381 the owner
  said that plan structure might be relaxed even further if needed. The
  plan records the result of the trials but not this condition for
  reopening the choice.
- **A consequence of including paths.** Q1377 told the owner that the
  rules deciding whether a path exists and belongs to the project become
  prerequisites for exploration. The principle says to check paths
  according to what their form asserts. Neither it nor the issue passes
  on this consequence to the implementer.

## Where a reader could get a narrower answer than the agreement

The principle now includes every recognised checked citation and path,
`id`, `anchors` and generated interpretations. Two nearby passages were
not widened with it.

- The gap declared inside the principle lists lookups, partitions and tag
  selections, with an unreadable source or a missing reliance target
  (`crates/knowledge/docs/design/project-knowledge/reading-explanations.md:104-112`,
  repeated in `docs/principles.md`). It omits `id`, `anchors`, generation
  and broken ordinary citations. Someone who opens the principle alone
  receives this list. The other gaps are marked where the operations are
  described and in `issue@knowledge@validate-record-for-exploration`, so
  the work itself is not lost.
- The table row for relational validity still asks whether “declared
  relations” resolve (line 157). The discussion used that term in
  contrast with ordinary citations before deciding to include both.

The migration report also still calls the verdict “proposed” at lines
255 and 331, although its opening says that it is agreed.

## A question the discussion did not settle

Do ordinary Markdown links to documents count as checked path references
for the verdict? The trials found that a relative link to a missing
document is refused by the checker, while a link to a missing fragment in
the same file is accepted (`recording.md:675-687`). The owner agreed to
“checked path references” without this case being raised. The issue says
“checked paths”. I would treat this as a question for the implementation
branch and avoid reading an answer into the approval.

## What withstood the comparison

- **Validity, Q1375–1378.** The four kinds of validity, the single verdict
  over the whole record and its independence from current commands are all
  recorded. The remark that a changelog category stays outside the
  verdict, with the condition for reconsidering it, survives in
  `crates/knowledge/model/docs/design/changelogs.md:158-162`.
- **Plans and exploration, Q1379–1382.** The record explains why
  exploration helps most before editing and why files and scripts remain
  normal tools.
- **Exploration, diagnosis and repair, Q1383–1385.** The three gaps are
  marked. Source inspection agrees with the reported behaviour. `id`
  stops at the first three phases and `anchors` builds a model without
  calling them (`crates/knowledge/query/src/id.rs`,
  `crates/knowledge/query/src/anchors.rs`). I did not rerun the trials.
- **Transcript review, Q1387–1390.** The claim that only a conversation
  can reveal a forgotten discovery is gone. The owner's understanding
  still comes first and lost knowledge second. The duty is unchanged and
  the question about short exchanges remains open.
- **Testing, Q1391–1394.** The history of compulsory mutation retains its
  attribution to the owner's recollection and says that frequency was not
  measured. The general lesson about automation is presented as an
  explanation suggested by experience. The rename example is labelled as
  a risk. Citations to the old combined subject now lead to the
  appropriate part wherever I followed them.
- **No behaviour change.** Within the crates the range edits records and
  two maintainer comments in the Implementation source. Those comments
  are removed from the delivered page.
- **Figures.** I counted 318 subjects before and 287 now, distributed as
  the report says. I also confirmed 19 unchanged subjects in Knowledge,
  18 in Methodology and 46 retired identities.
- **Retrieval.** Both commands in the plan select the intended commit and
  print the intended archive. The second archive begins with the first
  message after the owner's integration request and ends with the approval
  of Q1391–1394.

## Limits

I could compare the committed text of the exchange. I did not compare it
with the native session, so I cannot vouch that nothing was left out
between messages. The text also cannot show what the owner actually read.
I ran no builds, gates or checker trials. The gate and commit results in
the plan concern the revision it names, before the examination. The plan
already asks for the resulting range to be verified, and I found no
claim that this has happened. The earlier migration was outside this
review except where its evidence bears on the findings above.
