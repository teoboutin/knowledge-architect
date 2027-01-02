# Small instructions of 0.12

## What became of the small instructions of 0.12? `subject:fate-of-small-instructions`

The instructions that 0.13 replaced in December 2026 held many small orders, most of them without a reason. On 1 January 2027 we listed all of them and looked for each in the handbook
of that day, at b6b96b81a. The old texts are those of 25ec38900^ in this repository.

### What was done

1. Agents listed every instruction without judging any, and a script checked that no line was left out. That gave 6,630, and 76% of them had no stated reason. The same order often stood in several places and is counted each time.
2. Other agents said what became of each, with the present passage. They had to choose the worse answer when in doubt.
3. For each that was weaker, gone or replaced without a word, an agent looked up the commits that wrote it and searched reports of later sessions for a case. "It is small" and "no reason was given" were no grounds to dismiss one.
4. We merged what was left by hand, and another agent verified the case and the gap of each point that could cause damage or wasted work. The session then set about 75 of them aside. They had no case, belonged to the earlier way of working or asked for more procedure than they would save. It told the owner the number and these grounds, and
asked about the rest.

| Instructions, those with the same fate taken together | Number |
| --- | --- |
| Kept, done by a tool, or replaced and said so | 1,631 |
| Served only a mechanism that is gone | 161 |
| Weaker, gone or replaced without a word | 1,670 |

| Judged among the 1,670, once the same order within a share was joined | Number |
| --- | --- |
| Answered by the present texts after all | 833 |
| Excessive | 470 |
| Guarded something, and a case shows it | 151 |
| Guarded something plausible, no case found | 97 |

The last two rows came to 119 points. About thirty are back, mostly as a few words in a sentence that was there. The owner declined the ones in the table. The others were set aside by the session, so nobody has refused them, and a new case is reason enough to look again.

| Declined by the owner | Why |
| --- | --- |
| Take every number from its source again before you state it | See `design@methodology@how-sure-is-a-number`. |
| Ask for the words of a goal apart from other points | They think that it was specific to the workflow of 0.12. |
| Give the transcript reviewer every session that worked on the branch | The session gives its own transcript, and that is enough. |
| Have someone read the last commit message of a branch, which is often written after the reviews | It matters little, and rewriting a branch should not add steps to the work. |
| Write down the sign that would bring a choice back to the owner, and stop there when it comes | Agents are expected to act on their own here. One can find that the question no longer needs the owner. |
| "Could change on its own" is no reason for a crate, a published crate costs more, and one design says what users may rely on | They think that the trouble came with older instructions. |

The answers of the owner gave two questions that decided most of them. Does the failure still fit how we work today? Is preventing it worth what every later contributor has to do for it?

### How far to trust it `tag:applicability`

- Agents judged, under instructions that asked for a case. The verification found that about half of the cases it opened held as told, nearly as many held in part, and three were wrong.
- We sampled what nobody would look at again. Of 120 answers such as "kept", three were wrong in part. Of 120 dismissals three were wrong, one of them in a way that mattered, and the owner did not want that one back either.
- One reversal passed through as "excessive", the ban on quoting the owner, and came out only because the owner asked. See `design@methodology@quoting-the-owner`.
- A case shows that a failure happened. In several the old order was in force and had not prevented it.
- The list of the 1,670 is in the history of this repository, in the commit "Archive the list of the small instructions of 0.12 that were weaker or gone". Look there before you judge one of them again. It leaves out the instructions that were judged kept, and is without the cases that came from private reports or other projects, so
  many of its judgements refer to something that you cannot read, and the counts cannot be repeated exactly from it.

### Why the earlier comparison missed these

The comparison of 25 December 2026 asked its readers for safeguards against behaviour that agents had been seen to have, and told them to leave out mere form. A rule without a reason or a known case fell through. No reader
was given the directory of text fragments that several old pages shared. See `design@methodology@safeguards-lost-when-the-instructions-were-relaxed` for what that comparison did find.
