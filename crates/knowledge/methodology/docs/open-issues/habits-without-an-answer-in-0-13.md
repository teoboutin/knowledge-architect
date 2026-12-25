---
kind: question
---
# Which other habits of agents lost their safeguard in 0.13?

The search of 25 December 2026, described in `design@methodology@observed-habits`, found about fourteen habits that 0.12 answered and 0.13
answers less or not at all. Six went back to the reviewers. The ones below did not, because the owner agreed that the six were more
urgent for a quick release. Nobody has decided what to do about them, and some may need nothing.

| Habit | What 0.12 had | What is left |
| --- | --- | --- |
| The work settles an open issue, or meets the event it waited for, and nobody notices. Work added after the first search does this too. | A reviewer read the open issues and warnings against each change. | The author searches at the start. The owner found that such triggers often pulled unrelated work into scope, which speaks against acting on each of them and not against noticing. |
| Part of a review is dropped, mostly the second claim of a finding, a gap in coverage or a remark outside the question. | Every item of a report got an outcome. | Each finding is owed a judgement. The transcript reviewer is sent last to see it, but its role does not say to look. On 25 December 2026 a reviewer reported that a permission of the owner had been removed. The session acted on other points of the same finding, and merged without this one. |
| The finished work contradicts itself in two places. | A reader for this alone. | Only the instructions reviewer looks for conflicts. |
| A reason is copied to several places, and one copy is corrected later. | One home for each argument, and a reviewer who counted. | A reference on organising subjects. The change was argued for the author. Nobody gave a reason for the reviewer. |
| Backticks are removed to silence the checker. | The rule was read by every session, and it happened all the same. | See `issue@check@pointers-written-bare-to-clear-a-finding-reach-no-check`. |
| Modules grow and logic is mixed with effects, and the author does not say so. | A reviewer of the shape of code, sent for every change to code. | The author is taught. The architecture reviewer comes only when others rely on what changed. |
| Old names and paths are kept for users who do not exist. | A flat rule against it for internal items. | A softer sentence in the Implement method. |
| A path that runs often gets slower and nobody measures. In another project one change cost 84% on a benchmark. | A rule for paths that a project had declared. That project had declared none, and a recorded warning caught it. | See `issue@methodology@improving-performance-has-no-activity`. |
| Implementation is handed to agents that lack the design. | Advice against it. | See `issue@methodology@cost-of-implementation-delegation`. |

What each entry needs may differ. A question for a reviewer, a line in a method, a check or a better tool are all possible. Read
the choice against `register@agents@habit`, since a rule for each would bring back what made 0.12 heavy.
