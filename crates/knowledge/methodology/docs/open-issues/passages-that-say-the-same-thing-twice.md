---
kind: question
---
# What in the methods is said twice, or could move to a reference?

Settle this apart from any rewrite that gathers a method by subject, per `design@methodology@methods-gathered-by-subject`. How to judge a passage or an example is in `design@methodology@what-a-method-keeps`.

## What an earlier reader found

A reader of the whole handbook on 24 December 2026 estimated 1,900 repeated words in the methods. We removed
the true repetitions in Review, Plan, Investigate, Design and Record, about 400 words. Most of the rest
serves different readers or moments. Author and the prose reference share a table and an example on purpose, as
`design@methodology@teaching-a-method` explains.

The reader's report lists each passage, with a destination for those to move, under "What I would cut, merge
or move". It left the tree with the plan it belonged to. Its line numbers are those of commit fd6543d22.

    git show 99dd06096:docs/work/record-migration/material/review/assessment-first-read.md

The same reader proposed to move about 3,100 words out of the three methods read before every change. All eight parts are settled, some by keeping them, per `design@methodology@what-a-method-keeps`.

## What Record does not say

A reviewer who tried the page on cases from our history found this in both editions on 27 December 2026.

- Someone who is to retire a component does not learn how to list every citation into it.
- Someone who closes an issue is told to explain what resolved it, and not where.
- The form of a citation for an area of a register that the project declared itself is shown nowhere.

## What Design does not say

A reviewer who tried the page on cases found these in both editions on 27 December 2026.

- The last responsibility names the case where a choice was settled with the owner. Review also asks for that reader after substantial work without them.
- Earlier answers of the owner are looked up only before asking them something. Someone who does not think of asking does not look.

## What Investigate does not say

A reviewer who tried the page on cases found this in both editions on 27 December 2026.

- “Try reading the record as if the change had shipped” stands under the occasion of a new choice. It would help on the first reading too, per
  `issue@methodology@a-searcher-misjudges-an-entry-the-work-contradicts`.

## What Implement does not say

A reviewer who tried the page on cases found this in both editions on 27 December 2026. “Can you go back after a trial?” does not say what to do when one file holds both your own edits and the trial.
Its table says to commit your own work first, and that commit would take the trial along.

## What could leave Plan, Implement, Author and Assessment

An investigator who surveyed the other methods proposed these on 27 December 2026. Nobody has judged them.

| Passage | Why it might go | What it does for its reader |
| --- | --- | --- |
| In Implement, under “Choose verification for a purpose”, how to mutate what builds or configures the tests | The reference on oracles explains mutation, and Implement says to read it before the first one. | Someone who does not open it gets a misleading verdict and may not notice. A sentence would have to stay. |
| In Plan, how to organise the contributions, and who will rely on an intermediate state | They serve plans that land in several parts. The investigator would keep them. | A mismatched reader and writer is noticed only when users are stranded. |
| In Author, the syntax of `%%` comments | The handbook reference gives it too. | The advice to leave a comment has to stay, because whoever needs it notices nothing. |
| In Author, what a new reviewer could establish | The handbook reference says how to declare a role, and neither passage names the other. | It asks whether the project needs the reviewer at all. |
| In Assessment, under “What keeps producing the problem?”, the advice on assessing the record | It speaks to the reader of the reference on assessing knowledge, which does not repeat it. | It asks what depends on a passage, and about gaps that are out of date. |
