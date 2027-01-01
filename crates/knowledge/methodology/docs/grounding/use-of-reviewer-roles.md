# How reviewers use their role

## What does a reviewer do with the parts of its role? `subject:how-reviewers-use-their-role`

On 31 December 2026 two investigators looked through the runs of four reviewer roles in this repository since 23 December. Scripts counted all 284, and the investigators read 41 closely, each against the edition
of the role that it had received. We ran three of the counts again, on report files and on the reading of Author and Implement. They agreed, give or take one run.

### General orders are dropped, short concrete ones are followed

| What the role asked | What readers did |
| --- | --- |
| "Read the methods that govern the part of the work you judge" | 6 of 81 correctness reviewers opened Implement. 30 of 47 reviewers of instructions opened Author, 13 of them because the assignment named it. |
| Read the exchange before another account of it | About 15 of the 42 transcript reviewers that a script could place. None of the four who were read closely and had not done so said that this limited their judgement. |
| Read the result before the diff, as numbered steps | 9 of 12, of which 9 had it in the assignment too. Of the two where only the role asked, neither did it fully. |
| Write `report.md`, which a rule of the harness speaks against | About 4 of 57 when only the role asked, and 124 of 124 when the assignment did, in three of the roles |
| Ask whether a reader could find the explanation | Reported in 9 of 10 runs whose assignment asked too, and in 1 of 10 others |
| Compare the fingerprint of the role | 6 of 6 |
| Say what acting on a finding would cost | 13 of 13 correctness reports whose assignment did not ask. It was 3 of 17 before the role had the passage. |
| Say what was examined and what was not | 173 of 181 |

So a sequence, or an order that another text contradicts, was mostly kept when the assignment repeated it. When a step was skipped, the report usually did not say so.

### Where the findings came from

Most answered something that the role or the assignment names, in 134 of 142 findings on the record and 58 of 64 from the other three roles. Of those 64, 55 answered the assignment, often through a case that it did not mention.

The other 14 came mostly from trying the thing for real or from searching every place of one kind. They tended to matter. One reader followed the documented steps in a trial repository, and an archived discussion vanished from the history. Another broke the creation of ids on purpose, and all 106 tests still passed.
Three of the six in the second group came from transcript reviewers, whose role never suggested a trial.

### Nobody walked through a list

None of the 41 reports goes through a table or the questions of its role row by row, and the investigators saw no finding that looked invented to fill one. The tables were offered as ideas then, and the reports owed nothing to them.

### What this leaves open `tag:applicability`

- 279 of the 284 runs were launched by one main session, with long and precise assignments. A shorter assignment could show the role doing more, or less.
- A review cannot show what it missed. Later work finds that, if anything does.
- We cannot tell whether a question in the assignment caused a finding, or whether the reader would have come to it alone.
- One person sorted the findings in each group, and "neither names it" has soft borders, since the roles hold very broad questions.
- The agents show almost no reasoning in their transcripts, so we do not know whether they found the instructions hard to combine.

## Do roles in three levels work with a short assignment? `subject:trials-of-reviewer-roles`

On 31 December 2026 six fresh agents reviewed three past commits of this repository, whose defects were known from reviews of the time. Each got a role in three levels, and an assignment that gave the revision, the purpose and what the owner had required. It asked no
question.

| Work under review | Known defect | Found |
| --- | --- | --- |
| 619cad3a3, 66 files of the record | A permission of the owner and several limits were lost | 1 of 1, as the first finding |
| Instructions for history commands, which reached main in bb569ce79 | Following them erases an archived discussion | 1 of 1, as the first finding |
| A lock for worktree commands, which reached main in 66b7f7535 | `prune` can delete the only copy of a report | 3 of 4, each time as the first finding |

The last two were reviewed as they stood before their defects were repaired. No branch holds those versions any more, so the trial cannot be repeated on them.

### The reader who missed it had asked the right question

All four readers of the lock chose by themselves to ask whether something read before a wait can mislead a command afterwards. One answered "By reading", and "I found no harm". The three others built the case and lost the report, in 13 of 48 and 43 of 80 runs, and in 20 of 20 with the worst timing that one of them found.

The roles then got the rule that "I found no harm" needs as much support as a finding. Two of the three later readers had it and one did not. All three found the defect, so nothing here shows that the rule helps.

### The form of the reports

The five reports on the record and on the lock had one short entry for each check and answered questions that the reader had chosen. None went through the ideas of the role. The reader of the record printed the commit message before the result, against its role.

### What this leaves open `tag:applicability`

- The assignments on the lock named, among the owner's requirements, that `prune` lets others in between slots. The defect lies there, so these four readers had a pointer to the place, though not to the defect.
- One to four readers for each commit give no rate. The earlier reviews of these commits, with questions of the author, had found the defects too.
- We chose the commits because their defects were known. Defects that nobody ever found are not in it.
- The agents were told to look at nothing later, and nothing prevented them. The reader of the record saw cut lines of other reviews of that commit, which did not name the defect as far as we could see. The harness had copied messages of the owner about the trials into their context, which did not name the defects.
- The texts of the roles changed a little between the trials.
