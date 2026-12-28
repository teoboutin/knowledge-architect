# Accounts of changes

## How much of our design record tells changes, and does a rule prevent it? `subject:accounts-of-changes-in-the-record`

### About a seventh of the text, on 28 December 2026

One agent classified every passage about the past in the 117 design files at commit 69b979595, 206,590 words without headings. A passage is a paragraph, a list item or a row of a table, and
counts whole even if one sentence of it tells a change.

| Passages | Share of the words |
| --- | ---: |
| Only tell a change | 3.1% |
| Tell a change together with something else, in two thirds of the cases by words an experience | 11.6% |
| Tell an experience, such as a failure, a trial or a measurement, as their main content | 12.7% |

One file, on the rewriting of the methods, held 42% of the first group. 351 passages were of the second. In several of the hardest, the reason survived a rewrite in the present, and only that it had really happened was lost.

The agent read the files of `methodology` whole and elsewhere the passages that a broad search found. It classified once and alone, so the shares are good to a few points.

### It grew after the instructions against it were dropped or weakened

Up to 0.12 two instructions spoke against accounts of changes, and reviewers looked for them.

- Writers were told to describe a design "as if the design had always been so". This went on 17 December 2026 in commit 25ec38900, with the rewrite of the workflow. We found no sign that anyone decided it.
- The guide of this repository asked for "Current reality only: no history of changes outside a crate's CHANGELOG.md". Commit 660f098f2 of 22 December relaxed this on purpose, so that an incident could explain a design. The new wording allowed an
  "earlier failure, comparison or measurement" and did not say that an account of a change stays out.

A count of wordings such as "used to", "no longer" and
"we removed" in the design files gives a rough trend.

| Edition | For each 10,000 words |
| --- | ---: |
| 0.12, 14 December | 1.0 |
| 20 December | 2.0 |
| 22 December, just before the guide was relaxed | 2.6 |
| 22 December, at the end of the day | 5.1 |
| 0.13, 24 December | 8.7 |
| 28 December | 8.8 |

The survey counted more wordings and found the same direction, from 3.1 to 21.0. Many of the hits are innocent. Nearly all the record was also rewritten between 20 and 25 December, and its subject was often our own rewriting, which invites such accounts. So
what the instructions no longer said is one explanation among several.

### The rule did not hold by itself

The commit messages up to 0.12 tell again and again of repairs after a review, such as "Three issue entries narrated this change" and "a paragraph that narrated the deliberation: rewritten in the present tense". We did not count them against
the entries that needed none. Some repairs changed single words, which is a cost of judging by the tense.

After 0.12 the guide of this repository still asked to "make clear what holds today". The file with the most such passages was written under it and passed several reviews. Their readers were asked what a reader learns from each statement, with an example of how things used to be, and not whether a text tells the change.

## Do writers tell changes less after reading how to write for the present? `subject:trial-of-writing-for-the-present`

### Yes in one of two small trials, on 28 December 2026

Fresh agents each read one edition of the Record method and then brought the record of a made-up project up to date. The old edition is the one at commit cbf48072f. The new one added "Explain why it is this way now" in a draft,
before reviews changed some of it.

In the first trial a tool changes when it deletes a file, and the task asked for the entry "as it should stand after this work". Three writers for each edition all described the present.

In the second a page of instructions was cut and reworded, and the entry already had a table of what had left another page. The task asked to bring the record up to date. Four writers used each edition.

| What the entry has | Old edition, 4 | New edition, 4 |
| --- | ---: | ---: |
| A table of what left and what stayed | 2 | 0 |
| A table of the wording before and now | 3 | 0 |
| A move or a new wording told as a change | 4 | 0 |

So the wording of the task and the entry already there seem to matter, and the new edition helped where both invited an account of changes.

### A condition can go with the change

All eight entries of the second trial kept the figures. With the new edition, one writer gave the count of missing calls to the office without saying that the page had then only suggested to call. A reader would conclude that technicians ignored the
order. A second writer left the same out about gloves. The other two, and all four with the old edition, kept it. Record now asks for the condition.

### What this leaves open

The author of the new text judged the entries and knew which was which. The second case resembles an example in that text. Each writer had just read the method, and did one small task. In a long session the reading is hours old. The texts were not kept in the project.
