---
kind: question
---
# What in the methods is said twice, or could move to a reference?

Settle this apart from any rewrite that gathers a method by subject, per `design@methodology@root-introduction`.

## What an earlier reader found

A reader of the whole handbook on 24 December 2026 estimated 1,900 repeated words in the methods. We removed
the true repetitions in Review, Plan, Investigate, Design and Record, about 400 words. Most of the rest
serves different readers or moments. Author and the prose reference share a table and an example on purpose, as
`design@methodology@teaching-a-method` explains.

The reader's report lists each passage, with a destination for those to move, under "What I would cut, merge
or move". It left the tree with the plan it belonged to. Its line numbers are those of commit fd6543d22.

    git show 99dd06096:docs/work/record-migration/material/review/assessment-first-read.md

## Other suggestions of the same reader

They proposed to move about 3,100 words out of the three methods read before every change, into references. Six of the eight parts are settled, per `design@methodology@root-introduction`. Saving a discussion,
collections of a project's own, the premortem and sources outside the project moved. The advice on separating responsibilities stays in Design, and how to delegate stays in Investigate. These two are open.

- From Record, how to organise subjects, except the table of heading levels, to the reference on organisation. About 650 words.
- From Record, how to write a finding, to the reference on grounding. About 270 words.

## What stays unclear in Review

A reviewer found this in both editions on 26 December 2026. A reviewer can examine a draft that is not committed, and nothing says how it receives the draft.

## What could leave Review

Seen while Review was gathered by subject in December 2026, and left in place. Nobody has judged these yet.

| Passage | Why it might go | What it does for its reader |
| --- | --- | --- |
| “When would independent derivation help?” | The specification-first role teaches the technique to the reader who uses it most. | It tells the caller to leave the answer out of the assignment. The role reaches the reader too late for that. |
| In “Repair what you accept”, the part on a new choice | Implement has a longer section, “What else could a repair change?” | It reaches someone who answers a finding and does not think of the work as implementing. |
| The table under “What would resolve the remaining uncertainty?” | Several rows give advice that would hold for any question, such as to measure performance. | It says when another reader is not what the question needs. |
| In “Collect the report before releasing the checkout”, the part on programs that outlive an agent | The release names most of them itself. | It says what the warning misses and what to do with a program that is not yours. |
| In “Launch a reviewer”, the advice to build in the slots first | It concerns heavy projects only. | Many first builds at once can exhaust the memory. |
| In “Who should answer them?”, the advice on several readers of the record | It is rare, and the way to divide the reading is untried. | A wide change gets more than one reader, and is not divided by file. |
| In “Launch a reviewer”, “Launch readers together unless one needs another's report” | “Who should answer them?” says to launch them together. | It reaches a reader who follows the steps alone. |

## What Record does not say

A reviewer who tried the page on cases from our history found this in both editions on 27 December 2026.

- Someone who is to retire a component does not learn how to list every citation into it.
- Someone who closes an issue is told to explain what resolved it, and not where.
- The form of a citation for an area of a register that the project declared itself is shown nowhere.

## What could leave Record

Seen while Record was gathered by subject in December 2026, and left in place. Nobody has judged these either.

| Passage | Why it might go | What it does for its reader |
| --- | --- | --- |
| In “Organise subjects for readers”, how to open a design README and how to turn an area file into a directory | It is needed only when a register starts or an area grows. The references on grounding and on organisation could hold it. | `check` refuses a malformed map, and this says what a good one looks like. |
| “An opportunity to do something new”, a worked example of about 40 lines | The reference with worked designs could hold it. | It is the only complete example of a design subject in the method, with its heading and identifier. |
| The table under “What would disappear with this citation?” | The two examples below it already show why a citation helps. | It lists reasons that a writer might not think of. |
| In “What should survive a replacement?”, the example of a search report with a blank field | It is hard to follow without knowing the report. | It shows a lesson that outlives the form that taught it. |
| In “Where should one subject end?”, the paragraphs on trying a sentence and on correcting a premise | The reference on organisation makes both trials with examples. | They reach everyone who writes an entry. The reference reaches only those who follow the link. `design@methodology@partition-by-argument` says that the method asks for both. |
| In “What did the owner contribute to this choice?”, the first two paragraphs | The table below them shows most of it. | They ask for the hedges and conditions of the owner, which the table does not. |

## What Design does not say

A reviewer who tried the page on cases found these in both editions on 27 December 2026.

- The last responsibility names the case where a choice was settled with the owner. Review also asks for that reader after substantial work without them.
- Earlier answers of the owner are looked up only before asking them something. Someone who does not think of asking does not look.

## What could leave Design

Seen while Design was gathered by subject in December 2026, and left in place. Nobody has judged these either. Its advice on architecture is not among them, per `design@methodology@root-introduction`.

| Passage | Why it might go | What it does for its reader |
| --- | --- | --- |
| “Which methods belong alongside design?” | The introduction already asks to read Investigate and Record with it. | It says when Plan and Author join. |
| The table of contributions under “What should another contributor inherit?” | Record asks what a reader could miss, and the two overlap. | It is meant for the discussion itself, while the people who know the reasons are there. |
| One of the two dialogues, on rounding an export and on skipping malformed rows | Both show an exchange that brings out what the owner knows. | The first shows how the problem changes. The second shows how to present a proposal with its costs. Later advice on criteria uses the first, and `design@methodology@structure-the-flow` refers to it. |
| The first paragraph of “What did the owner understand?” | It speaks to the reviewer of the exchange. | It tells the designer why that reader is worth having. |
| The table under “What would help the owner judge the design?” | It lists what most design discussions cover anyway. | It reminds of verification and limits, which are easy to leave out. |

## What Investigate does not say

A reviewer who tried the page on cases found this in both editions on 27 December 2026.

- “Try reading the record as if the change had shipped” stands under the occasion of a new choice. It would help on the first reading too, per
  `issue@methodology@a-searcher-misjudges-an-entry-the-work-contradicts`.

## What could leave Investigate

Seen while Investigate was gathered by subject in December 2026, and left in place. Nobody has judged these either.

| Passage | Why it might go | What it does for its reader |
| --- | --- | --- |
| The part on listing implementation gaps, with its table | It serves someone who plans, assesses or prepares a release. | It shows a command that nobody would guess. |
| How to read the goals, principles and assumptions in full | The introduction names the files and commands. | It says why a title is not enough and how to avoid a shortened result. |
| The commands that search transcripts | The reference on recovering knowledge explains the same commands. | Someone who asks where else to look finds them without another page. |
| The table of purposes under “What are you trying to establish?” | It names kinds of questions that an investigator knows. | It reminds that the evidence can change the question. |
| In “Find the knowledge behind the answer”, the paragraph on a measurement that appears in three places, and the one on conventions shared across a collection | They did nothing for a reader who tried the page on fifteen cases. | The first shows how the three kinds of account differ. The second warns that an area without subjects can still hold an introduction. |
| Some rows of the table of occasions under “Notice discoveries while the question is open” | Ten rows are many, and some are close to each other. | Each has an example of a moment that is easy to miss. |

## What Implement does not say

A reviewer who tried the page on cases found this in both editions on 27 December 2026. “Can you go back after a trial?” does not say what to do when one file holds both your own edits and the trial.
Its table says to commit your own work first, and that commit would take the trial along.

## What could leave Plan, Implement, Author and Assessment

An investigator who surveyed the other methods proposed these on 27 December 2026. Nobody has judged them.

| Passage | Why it might go | What it does for its reader |
| --- | --- | --- |
| In Implement, under “Choose verification for a purpose”, how to mutate what builds or configures the tests | The reference on oracles explains mutation, and whoever mutates opens it for the command. | Someone who does not open it gets a misleading verdict and may not notice. A sentence would have to stay. |
| In Plan, how to organise the contributions, and who will rely on an intermediate state | They serve plans that land in several parts. The investigator would keep them. | A mismatched reader and writer is noticed only when users are stranded. |
| In Author, the syntax of `%%` comments | The handbook reference gives it too. | The advice to leave a comment has to stay, because whoever needs it notices nothing. |
| In Author, what a new reviewer could establish | The handbook reference says how to declare a role, and neither passage names the other. | It asks whether the project needs the reviewer at all. |
| In Assessment, under “What keeps producing the problem?”, the advice on assessing the record | It speaks to the reader of the reference on assessing knowledge, which does not repeat it. | It asks what depends on a passage, and about gaps that are out of date. |
