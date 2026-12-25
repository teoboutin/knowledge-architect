# What slips when attention lapses

The owner finds these mostly small and "not particularly specific to agents". They are "just about lapses and occasional loss of
attention, happens to anyone", and they "still matter though". We record them because someone could imagine that an agent, which reads everything it is given,
does not have such limits.

The counts are of retrospective reports from October to December 2026, written under 0.8 to 0.12 in this repository and in two projects
that use our tools. Sessions chose what to report, so they give no rate. We did not count the older half of the reports about the shared method,
from October and November, so a habit may be older than its first date here. The reports are private.

## Part of a report gets no answer `subject:drops-part-of-a-report`

### Seen. About ten sessions of December 2026, and again on the 25th

A reviewer or an investigator returns several points. Some get no word at all, and nobody decided to drop them. Most of
the December cases were results of a search in the record, remarks outside the question and questions meant for the owner. The second claim of a
finding gets lost too, once the first is repaired.

In December every point owed an answer from a fixed list, and it still happened. On 25 December a reviewer reported that a permission of the owner had
been removed. The session repaired other points of the same finding, and merged.

### What helps

A last reader who compares the reports with what became of them. Such a reader found several of these. It has to be told to look, and
to get the reports themselves.

## Work put off is not recorded where someone will look `subject:puts-work-off-without-a-trace`

### Seen. 8 reports

The session moves a piece of work to a later step or to another issue, and the receiving place does not say so. Or it keeps a lead in its scratch
directory until the closing commit, and forgets it by then. Work left for after a merge stood only in a commit message until reviewers
noticed. In one case the commit message said that each moved item had been noted at its new place, and three had not.

### What helps

Writing it at the place that receives it, at the moment it is put off. An issue keeps the work and reminds nobody. In one session
the owner had to ask for work that had an open issue. Once an issue is replaced by a plan, a table of where each
item went let several readers check that none was missing.

## A copy is written where a pointer would do `subject:copies-instead-of-pointing`

### Seen. About thirteen sessions

A rule, a list, a default or a measurement is written out in full in a second place. The copies then drift apart, often
because the second drops a condition of the first, or because only one is updated. One correction took repairs in ten places. A
search for the identifier found half of them, since the others used other words.

It happened while our instructions said that every decision has exactly one home.

### What helps

Naming the command that prints a list in place of the list. Otherwise a pointer, with the one sentence that
a reader needs without following it.
A pointer also lets `cargo klarch show` find the place when the source changes.

## A test is trusted because it catches one fault `subject:trusts-a-test-by-one-fault`

### Seen. Clear in one session, partly in two others

The agent writes a test, breaks the code in one way, sees the test fail and concludes that the test protects the behaviour. It chose the
fault that it had in mind when it wrote the test. In the clear case ten new tests had each caught one fault, and a reviewer then found
eight others that the whole suite let through.

Requiring a recorded fault for each claim did not prevent this. It also produced tests that nobody needed, see `habit@agents@applies-a-rule-too-far`.

### What helps

Faults chosen by someone else. The correctness reviewer tries some of their own.
