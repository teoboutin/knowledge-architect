# Independent review of the smoke test account

## Verdict

The account in `docs/plans/engineering-knowledge/smoke-test.md` is largely
faithful. The engineering claims I checked hold, and so do the main
criticisms of the session. One passage is wrong and should be corrected before
anyone relies on the page. It calls a message the final update when four
later messages completed the story. Three other points need repair because
they change the lesson a reader takes away. These concern the mutation runs,
the missing transcript review and what the second reviewer demonstrably did.

I examined the page at commit 3fb3d016a. Plain record numbers are line
numbers, counted from one, in the main session log. They match the numbering
the page uses. R1 and R2 mark line numbers in the first and second reviewer
logs. Times are UTC on 21 December 2026 unless stated.

## Corrections needed

### 1. The platform checks were resolved and reported

**Fact.** The section “What actually landed?” says the owner was told that
the second change's platform checks were still pending “at the final update”,
and that the account infers no result. Record 914 was not the final update.

| Record | What happened |
| --- | --- |
| 923 | Windows had passed. The macOS job was cancelled. |
| 928–930 | Claude declined to treat the cancellation as a pass and found that no hosted runner had picked up the job. |
| 945 | It told the owner the change was untested on macOS. |
| 946, 955 | It reran that job alone and explained why. |
| 964 | The second attempt passed on macOS. Windows remained a success. |
| 975 | It told the owner that both changes were now tested on Linux, Windows and macOS. |

The evidence table stops at 914, which probably explains the omission. The
remark about not inferring a result reads as careful but presents a settled
question as open.

**Lesson lost.** This is a good example of following a check to its result.
The wait command finished with a success status while the job it watched had
been cancelled (918, 923). Claude read the result and corrected the
impression. It belongs beside the gate wrapper example.

### 2. The mutation runs had seven failed attempts, not one

**Fact.** “What did the tests distinguish?” says the script listed 15
experiments and that one attempted change failed to compile. The first run
executed nine. Six never ran.

- Five patterns matched two places, so the mutation tool refused them.
  The script printed `NOT CAUGHT` for each (680).
- The sixth crashed the script with a Python traceback (680).
- The task notification still reported success (674). The command ended with
  another command after the script (654), so its status was lost.
- The rerun caught five. The sixth then failed to compile (699).
- A second repair ran it and the intended test failed (708).

Claude told the owner that the first run covered only nine (725). It did not
mention the compilation error there. The evidence table skips records 672–687,
where all this is visible.

**Why it matters.** The page warns against counting every nonzero result as
sensitivity. The opposite confusion occurred more often here. An experiment
that never ran was labelled as a surviving fault. A useful classification
separates caught, survived, did not build and did not run.

**A stronger lesson about recipes in comments.** Claude explained that some
patterns also matched the comments quoting them (687, 725). The new test
comments recorded exact source edits, and those quotations made the edits
ambiguous to the tool. The page only predicts that recipes can go stale.
The two landed commits show it happening. The test
`a_message_that_is_not_utf_8_is_refused` in
`crates/testing/tests/history_reword.rs` landed in 102e30b5b with a recipe
naming `plan` in `reword.rs`. Moving the check into `encoding.rs` forced
fecf832ea to rewrite that recipe, along with an older one in the same file.
The assertions needed no change.

### 3. A required transcript review was not arranged or mentioned

**Fact.** The page says Review “asks for” a comparison when a discussion
settles behaviour. The Review method lists it under “Essential
responsibilities”. It says to arrange independent transcript review as a
design discussion with the owner concludes. Claude had received that complete
method (116). The second request contained such a discussion (522, 525).

The assignment (713) names the general, correctness and knowledge roles.
It gives the author's summary of what was agreed. It neither names the
transcript role nor points to the exchange. I found no message telling the
owner that this responsibility had been left out. The messages at 725, 833
and 914 describe the review without mentioning it.

**Interpretation.** Whether a short exchange deserves this review remains a
reasonable question for the project. The page currently blends it with the
owner's view that they had enough opportunity to participate. Those are
different judgements. State first that the instruction applied and was
missed without explanation. Then ask whether it should apply at this scale.

**Consequence.** I compared the summary at 713 with the proposal at 522.
I found no contradiction. The summary omits the claim that a refused
automatic fixup must be fixed by hand, which later proved false. The reviewer
met that claim in the design subject instead. This omission did no visible
harm here.

### 4. Being asked to derive cases first is not evidence of doing so

**Fact.** The page accurately says the second reviewer was asked to derive
cases before opening code and tests. It never says what the log shows. The
reviewer read the issue and commit message (R2 25), then requested the code,
the complete implementation file with its unit tests and the documentation
together (R2 55–57). It requested the test changes explicitly at R2 64.
The first visible list of cases is the experiment script at R2 80.

The report claims the cases were derived before the code was read (784).
No earlier written list appears. The recorded reasoning blocks are empty,
so the log can neither confirm nor refute the claim.

**Lesson.** The two decisive faults are worded in terms of variables in the
implementation, such as recording a piece under `found` instead of `target`.
**My hypothesis** is that reading the code helped find them. Avoid crediting
independent derivation for this finding. To learn whether derivation helps,
ask the reviewer to save its cases before opening the implementation.

## Smaller corrections

### Evidence locators

| Current range | Repair |
| --- | --- |
| 80–116 for the first experiment | Extend to 117, which holds its output. |
| 133–195 and 213 for actual writes | Add 223, which holds the output of the run at 213. |
| 688–713 for mutation repair | Start at 672 to include the failed first run. |
| 803–914 for the second report | The report is at 784. Its assessment and the workaround check are at 799–802. |
| Ends at 914 | Extend to 975. |

State that the numbers are line numbers in the log. Otherwise a reader could
take them for message numbers.

### The old comment pattern was more common than stated

The count of nine is right only for the literal phrase “Mutation checked”.
At eef159e29 the same file also contains eleven occurrences of “Mutations
checked”. The neighbouring file therefore offered twenty examples. This makes
the influence of precedent more plausible. It still does not prove the cause.

### Who discovered the reviewers' context

The page says the owner “questioned” the explanation and Claude inspected
the records. The owner contributed the decisive observation. They had opened
a reviewer transcript, seen their own messages and suspected flaky harness
behaviour (742). Claude then checked and corrected itself (747–769).
Credit the owner with the discovery.

The page also mentions only the earlier messages. Both reviewers received
the owner's standing instructions and the project's AGENTS.md. Claude told
the owner this at 769. My search of both reviewer logs found no substantial
line from the main agent's replies. That supports the page's middle position
between a fork and isolation. The search would miss paraphrases.

### The second proposal was an offer to object

Claude said it would proceed unless the owner preferred otherwise (522).
The owner replied “agreed” (525), so consent was explicit. The offer itself
would have treated silence as consent. The page asks when the owner had a
real choice, so this distinction deserves a sentence. The wait for the first
change supplied the time, as the page already says.

The owner agreed to a proposal containing the false statement about manual
repair. Claude later explained the correction (833). Say so in the section
on the workaround, since it shows an agreed premise being corrected openly.

### Understated evidence

- The page says the author “reported” rerunning both surviving faults.
  The tool output at 827 shows the intended test catching both on 14943dd97.
- The first review also confirmed that automatic fixups had the defect. The
  author reproduced it (421) and updated the issue before landing. This gave
  the second task its evidence for that route and belongs in the account.
- Claude told the owner both times that it planned no further review after
  repairs, with its reason (458, 833). The page reports the missing review
  without reporting this disclosure.
- “All six methods” could be read as the entire handbook, which has eight.
  Say the six methods it opened. It did not open Author or Plan.
- At 342 the owner asserted that Claude had not read the review methods.
  “Questioned” softens what was a mistaken correction, answered at 347.

## Claims I verified

| Claim | How I checked |
| --- | --- |
| The initial complete reads matched the starting revision. | I removed line numbers and compared records 82–92 and 114–116 with eef159e29. All nine files matched. |
| Foundations were not delivered in full. | Record 166 is a preview. Record 181 contains headings, index lines and the Git history goal. |
| Git converted the byte while the raw object writer kept it. | Records 117 and 223 show the stored bytes. Record 421 shows the configured encoding case. I did not rerun Git. |
| The first decision was announced after commit and push. | Records 231, 249 and 272. |
| Two refinements were presented as Claude's own. | Record 669. |
| Three surviving experiments represented two mistakes. | The report at 784 and the output at R2 88. |
| One fault reproduced the original corruption through the command. | The report at 784. R2 97–98 show the altered build writing the UTF-8 bytes under the ISO-8859-1 header. |
| Five tests were added with recipes in their comments. | The diff from eef159e29 to fecf832ea. |
| Repairs left production logic unchanged. | The diffs from 3cb182b10 to 134813dfa and from d89815799 to 14943dd97 touch tests and prose only. |
| The final branches match the landed commits. | Both tree comparisons are empty. |
| The old primer addressed precedent. | `crates/agent-skills/content/PRIMER.md` at v0.12.0, line 203. |

I found no code defect in the landed diffs. That was a reading, without
running the suite.

## Lessons worth adding

1. **Ask what a success status describes.** Three notifications reported
   success over a failed gate run, a crashed mutation script and a cancelled
   platform job (277, 674, 918). Reading the output caught all three. The
   recurrence is stronger evidence than the single gate example.
2. **Separate an experiment that survived from one that never ran.**
3. **Keep the reason for a test case and drop the source edit.** The recipes
   obstructed their own experiments and needed rewriting within the same
   session. This supports the owner's preference with observed cost.
4. **Check advice given to a caller by following it.** The page already
   draws this lesson well. The false advice had passed through the proposal,
   the owner's agreement and the design subject before someone tried it.
5. **Record an intermediate result when its timing matters.** Otherwise a
   later reader must trust the reviewer's own account of its order of work.

## Limits

I had no access to the later owner discussion cited as Q1358–1369, except
through the project's summaries in `investigation.md` and `design.md`.
Statements about what the owner later confirmed, including their view of the
mutation comments, are therefore unverified. I did not test whether a
principle or assumption missed at 166 would have changed a decision. The
page's statement that none was found remains the author's finding. I did not
query GitHub, so platform results rest on the tool output in the session.
Nothing here establishes why Claude chose the old comment style or left out
the transcript review.
