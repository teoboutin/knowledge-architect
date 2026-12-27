# The consequences of a change

Three investigators examined real cases on 26 December 2026, each without the results of the others. Another read what other fields
report. Nearly all the changes date from the second half of December 2026, while this record was being rewritten. In each of the two projects, one main session directed most of them.

## What connects a change to the statement that it makes false? `subject:what-a-change-makes-false`

### Two entries usually described the same behaviour

Two investigators each took 60 pairs of entries that one commit of this project had corrected, and that no citation connected. They sorted out 71 pairs that the commit
had edited for separate reasons. 49 remained in which one change had made both corrections necessary, or the new content of one entry had made the other wrong.

| What connected them | First sample, 26 | Second sample, 23 |
| --- | ---: | ---: |
| Both describe what one command, rule or page does, and that changed | 11 | 18 |
| A list or a summary gained or lost a member | 6 | |
| Something open was settled, or a new finding made advice wrong | 5 | 3 |
| One is an exception to the other | | 2 |
| Other | 4 | |

The statement was often a remark made in passing, such as a row of a table. Neither investigator found a new relationship that many cases would have needed. In the
first sample, a plain citation of the entry that owns the repeated fact would have fitted 11 of 26. No citation present before the change led to 8 of these, and a reasonable author would have thought of citing
the owner in 6 of the 8. In the second sample, 6 of 23 were linked already in a way that the selection had overlooked, 6 could plausibly have been declared, and 11 no author could have foreseen.

### Two relationships that look obvious

- **"Describes this command, option or file."** The largest group suggests it, but the statement usually mentioned the command in a remark, where nobody would think of declaring it. It would have joined 2 of the 23 pairs
  firmly and 5 generously. 229 of our 758 entries name one of our commands, `check` alone in 116, so following it from there leads to a crowd. The other direction exists: comments in code,
  configuration and the sources of the instructions cite 363 of 472 design subjects.
- **"States a fact that this entry owns."** It would have fitted the 11 above, and a plain citation at the sentence says the same. Declared everywhere, it would take some 1,500 to 3,500 declarations, against 282 of
  `relies-on` at the time. That is a rough estimate from five entries, chosen because they had gone wrong.

### Many false statements were linked already

The third investigator collected 67 statements that a reviewer had found false because of a change, in 41 changes of this project and one other.

| At the time of the change | Statements |
| --- | ---: |
| A citation, a comment or a path connected the statement with something the change touched | 35 |
| No link, but the statement stood in a file or an entry that the author edited | 14 |
| Neither | 18 |

For 14 of the 35, a tool had printed the false line to the author's session in the ten hours before the review. Whether it was read is unknown. In one
case the author deleted a reason from a comment and left it in the design that the comment cites. In another an implementer reported the outdated count and left it, since
the assignment did not cover it.

Of the 18, about seven authors could naturally have cited something, by the investigator's judgement. Five would have needed unusual foresight, and six could have declared nothing.

By the same judgement, 26 of the 67 could have been noticed while investigating, 27 while implementing, and 14 only once the result was known, such as "nobody has
measured this". Reviewers found about 27 by searching for words or names, 23 by reading whole pages and 11 by following a citation.

### What each way of looking would reach

For the 49 pairs, the question was the change of the commit without the corrected entry. "Links" are the entries that cite something the commit changed, and those cited in the changed
lines, about 10 for a commit. The last row flatters itself, since some messages were written after the correction and mention it.

| Way of looking | Corrected entry in the first 10 | First 20 | First 50 |
| --- | ---: | ---: | ---: |
| Links | 39% | 43% | 43% |
| Ranking by the words of the whole change | 43% | 55% | 73% |
| Links together with that ranking | 55% | 61% | 82% |
| Links together with a ranking by the commit message and the change of the main entry | 59% | 65% | 78% |

An earlier trial started from changed code. It took 158 commits with a change in Rust code, and counted every entry that the commit also corrected, edits for other reasons included.

| Way of looking | Corrected entries found | Entries to read, on average |
| --- | ---: | ---: |
| Designs cited by the changed function or type | 19% | 4 |
| Designs cited anywhere in the changed file | 29% | 17 |
| Ranking by the commit message, first 20 | 59% | 20 |

The 67 late statements are harder, probably because the author had already corrected what was easy to find. They also include comments and documents.

| Way of looking | Reached, of 67 | What else a reader meets |
| --- | ---: | --- |
| `relies-on`, from a changed premise to what relies on it | 1 | One entry |
| What cites something the change touched, and what a comment near a changed line cites | 23 | 66 entries in the median change, 21 in small ones |
| Rereading whole each entry and file that was edited | 24 | The rest of the text |
| Both of these | 43 | |
| Ranking by the changed lines, first 20 | 13 of 63 | 19 or more |

### What the finished command reached

On 26 December 2026 we ran `klarch search --change` on the same late statements, each at the revision that its reviewer had read. The command did not follow links or look for lost headings then. 13 of the 52 statements of this project lie in revisions with an older
layout that the command refuses, and for 2 the base was newer than the branch. For 23 of the other 37, one of the lists had a place in the entry that holds the statement, or that entry's title. In code and in
documents that are no entry, a place had to be within 30 lines of the statement.

| List | Statements |
| --- | ---: |
| Places that cite what was changed | 9 |
| Entries cited in the change or near it | 8 |
| The ten closest by words, in the record and elsewhere | 6 |
| None | 14 |

The statement itself was shown less often. In a slightly earlier version, the line or one within eight lines of it was among the rows for 11. The second list shows titles only. With twenty rows in place of ten, the third list had 8.

The median change had 23 places in the first list and 27 entries in the second, and the largest 750 and 186. We did not choose the settings of the command by these cases.

### Declared reliance led to little, because few declare it

We looked at the 171 commits made since `relies-on` came into use that changed 2 to 15 entries, one of them clearly. From that one, which other changed entries does each way reach? There were 619.

| Way of looking | Changed entries reached | Entries listed |
| --- | ---: | ---: |
| `relies-on`, one step in either direction | 22 | 127 |
| Any citation, one step in either direction | 98 | 800 |
| Ranking by the changed words, first 20 | 214 | 3,420 |

An entry changed in the same commit need not have been made false. In the two samples above, 71 of 120 such pairs had nothing to do with each other. Reliance hit a little more often than citations in general, by too little to conclude from.
Fewer than half of our design subjects declare one.

### Entries that share a rare name or changed together before

Neither needs an author. Over the same commits, entries with the same rare code name as the changed lines held 10% of the other changed entries, and entries that had changed together in an earlier commit held
15%. Added to citations and a ranking by words they gained one percent.

### What other fields report

- In 60 public decision records, 16 of 58 premises were never mentioned by the record that depended on them ([a study of premises](https://arxiv.org/pdf/2611.21367), 2026).
- In a memory tool for agents, the field for "this replaces that" was rarely filled in while no instruction mentioned it, in 9 of 390 decisions. Nobody knows how many should have had it. The authors then explained it to the agents, and
  say that 17 days with 4 of 119 are too few to show an effect. In two scripted trials the agent filled it in ([ProjectMem](https://arxiv.org/pdf/2606.12329), 2026).
- Language models that were given a decision and a list of candidates found its unstated premises with an F1 of 0.76 to 0.80, where comparing words gave 0.47. The same study of premises says so.
- A tool that asked for an update of a README was wrong for 1.3% of the changes that needed none, and still only 28% of its alerts were right, taking it that one change in a hundred needs an update
  ([README maintenance](https://arxiv.org/pdf/2603.00489), 2026). A command that lists consequences of a change will meet the same difficulty.
- Links can help a model find what a change affects. On three small sets of requirements for cars, a graph with four kinds of link, checked by hand, raised the share of affected requirements found from 81% to 87%
  ([DRILS](https://arxiv.org/pdf/2610.33920), 2026). The gain was not split by kind.
- Developers given correct links from requirements to code were 24% faster and had 50% more correct solutions, by [the abstract of an experiment with 71 people](https://research.jku.at/en/publications/do-developers-benefit-from-requirements-traceability-when-evolvin/).
  Keeping the links up to date was not part of it.
- In ten open source projects, 13% of the comments that waited for an issue were still there over a year after it was resolved ([on-hold debt](https://arxiv.org/pdf/2009.13113)).
- No study was found that compares kinds of link by what they were worth.

### Limits when judging a new relationship by this `tag:applicability`

The samples hold what somebody corrected or noticed. What is still false today may be connected differently. The 49 pairs leave out those that a citation already connected, so they say nothing about how often
citations succeed. Reviewers who follow citations find linked statements more easily, so the 35 of 67 are probably too many and the 18 too few. Which pairs were real, and whether an author could have foreseen a connection, is one reader's judgement each time. The first reader puts the uncertainty at about 4 of the 26, and the second calls 4 of the 23 weak. That an existing relationship reached little does not show what another one would do if authors wrote it and
reviewers looked for it. The figures of other fields come from other kinds of project.

Nearly all our own cases come from this repository, where one session directed the work and much of the record was being rewritten. Another project can differ. The list of the 67 statements is not kept here, since some come from a private
project.
