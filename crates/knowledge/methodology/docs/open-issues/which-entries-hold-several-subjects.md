---
kind: question
---
# Do three more designs hold several subjects?

The readers who went through all entries in January 2027 thought that each of these may answer more than one question. Nobody has looked further, and their present names mislead nobody that we know of.

| Design | What it seems to hold |
| --- | --- |
| `design@methodology@behaviour-discussed-first-and-then-the-code` | The order of a discussion, and what binds in an example |
| `design@methodology@which-choices-the-owner-takes-part-in` | Who takes part in a choice, and the weight of an earlier decision |
| `design@methodology@investigate-again-when-the-work-changes` | When to search again, reading an entry as if the change had shipped, and having a selection challenged by a second reader |

They wrote this in passages-3.md and passages-5.md, under docs/work/rename-misleading-entries/material/ before the commit “Retire the plan of the renames”. `git log --oneline -- docs/work/rename-misleading-entries/` lists the commits.

## How to tell

Read the entry and the passages that cite it, and sort them by the question that each reader brings. Divide the entry if every part can be understood by itself. That a part has no citation yet is no argument against that, and the length of the entry is none for it.
When a division follows each change of argument, a search finds one side of a tradeoff without the other, per `design@knowledge@design-subjects`.

Look at the neighbours first. A part can already have its entry elsewhere, for example in `register@agents@habit`. The owner thinks that two of the entries divided in January 2027 had become mixed through many small updates, which began before that register existed.
