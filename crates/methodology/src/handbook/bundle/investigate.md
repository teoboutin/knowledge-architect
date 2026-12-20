# Investigate

Start with the uncertainty that matters. Ask what different answers would
change for the reader, the proposed decision or the repair. Sometimes a
reproduction or a clear explanation is the whole task.

| Purpose | A useful question |
| --- | --- |
| Understanding | How does this input become a result? |
| Diagnosis | Why did this accepted input fail today? |
| Grounding | Which commitments and earlier choices constrain a repair? |
| Impact analysis | Who else uses the representation we might change? |
| Verification | Does the documented limitation still hold? |
| Exploration | What alternatives might remove the limitation? |

These purposes often overlap. Let the evidence change the question.
If a result surprises you, contradicts the record or took real effort
to establish, consult [recording](handbook:methods/record.md) while
the evidence is available, even if the request was just for an explanation.

## Find the knowledge behind the answer

%% See `design@knowledge@preserving-understanding`.
Choose a starting point by the question you need to answer.

| Where to look | What it can tell you | What to check |
| --- | --- | --- |
| Working document, often under docs/plans/ | What are people trying, what have they settled and what remains open? | Check for corrections and distinguish a proposal from a result. |
| Maintained project record | What should guide work today, and why? | Identify the kind of claim, its grounds and whether it applies here. |
| Historical material, including earlier revisions and saved exchanges | How did this understanding develop? | Recover the surrounding question, later corrections and the conditions at that revision. |

A measurement can appear in all three. A plan may explore whether it
explains a delay. A maintained account can give the limits under which
the result holds. An earlier exchange can explain why the team first
suspected that cause.

For a project decision, read the goals, principles and operating assumptions
together. Look for intended uses, priorities and conditions that change how
you would judge an alternative. Check local guidance for knowledge specific
to this project, including custom registers. Empty homes tell you little
about what the owner needs.

To recover how an earlier choice arose, try
`git log --diff-filter=A -- .knowledge-architect/history/` and read a
selection with `git show COMMIT:PATH`. Compare it with the project at that
revision before applying it today. For the current session try
`{{command}} journal search 'term'` and inspect the original with
`{{command}} journal show ID`. Missing results can reflect gaps in capture.

%% See `design@methodology@component-cut-grounds`.
When starting in one component, check the design maps of enclosing
components up to the project root. A shared assumption or obligation
can govern several implementations without appearing beside each one.
Follow the relevant behaviour across component boundaries. Search for
names from both sides of an interface, earlier names in history, and terms
a user would use to describe the effect. Read the relevant design subjects
for the reasons behind choices and alternatives set aside. Check issues for known limits.
Use `{{command}} show --help` to look up a record and follow its citations.
Look for readers of a changed contract as well as definitions.

Test a consequential premise before relying on it. A design entry describes
an intent, a test shows a particular expectation and a run establishes what
happened under particular conditions. If they disagree, identify what
would distinguish an implementation defect from a stale explanation.
Try an input on which competing explanations predict different results.
Ask the owner about intended applications or operating conditions that
local evidence cannot establish. For an external dependency, check the
relevant version and preserve the source or a reproducible observation.

%% See `design@methodology@recognise-valuable-knowledge`.
## Notice discoveries while the question is open

Once you know why something happened, it can be hard to remember
what made it surprising. Notice where your understanding changes.
These are examples of occasions to pause. Follow the questions that
help with the work. They require no inventory of discoveries.

| Occasion | Question to try | Example |
| --- | --- | --- |
| Surprise | What did I expect and why was it wrong here? | Git reported failure after registering a worktree. |
| Context the owner supplies | What did they take for granted that the project alone could never tell me? | Operators run imports on a shared machine, even though the examples all show one user. |
| Correction | What did we misunderstand? Did the project or its instructions lead us there? | The owner meant to discard edits in a checkout but reuse its build products. |
| Difficulty | What did I have to piece together? | Understanding an obscure validation rule took a comparison of three versions of an import format. |
| Disagreement | Which premises, priorities or readings differ? | A scientist wants the original samples preserved. An operator expects cleanup to remove all inputs. |
| Distinction | Which apparently similar cases need different treatment? | A failed import can leave an empty reservation or a partially populated dataset. |
| Compromise | Which desirable properties competed, and what decided the balance? | Operators accepted slower imports to keep the last complete dataset available. |
| Generalisable reasoning | Where else would this argument help? Where would it mislead? | Retaining the last good input helps recovery but may violate a deletion commitment. |
| Changed circumstances | Which conditions made the old solution reasonable? | A restriction dating from single-machine use now prevents shared access. |
| Unexpected consequence | Who else might have to reconsider something? | A change to rounding also affects a downstream alert threshold. |

### How far does the discovery take you?

Suppose a user asks whether a failed import could have left files behind. You find a partial dataset
under the expected name. Separate three questions as you investigate.

| Question | How the answer develops |
| --- | --- |
| **What have we noticed?** | The command failed and the directory contains some samples. A previous run might have left them there. |
| **What have we established?** | Repeating the failure in an empty destination leaves newly written samples. This establishes that this importer can leave partial output under these conditions. We still do not know which run wrote the files the user found. |
| **What should another contributor inherit?** | Someone adding retries needs to know what can survive failure, how to reproduce it and which assumptions about existing files still need checking. |

Choose separately how far to investigate, what to repair now and
what to preserve. Reproducing the partial output may answer the request.
A quick look at the next processing step might reveal a more serious
risk. Could it silently accept incomplete samples? If pursuing that
question would expand the undertaking, explain the risk to the person
who asked and discuss the scope before proceeding. Keep the observation
and the suspected consequence distinct when
[recording it](handbook:methods/record.md).

## Choose a search approach

| Approach | Use it to | Watch for |
| --- | --- | --- |
| Exploratory search | Follow promising leads and look for contrary evidence. | A distant dependency or a different vocabulary can hide an important connection. |
| Systematic examination | Answer a question across a stated corpus, such as every goal during a change of direction. | An exhaustive pass over a poor selection can miss the issue entirely. |

Start with exploration for ordinary investigations. If coverage matters,
define the corpus, including which project registers it spans. Separate the
requested scope, assigned material and reported coverage. Receiving
a report alone establishes little about what a reader understood. An
inventory can help readers navigate without prescribing a verdict per item.

When independent perspectives would help, give each [investigator](handbook:roles/searcher.md)
a question, the decision it informs and useful starting points. For example,
ask one to trace callers and another to find upgrade hazards. A partition
gives a reader somewhere to start. Say explicitly when every entry needs
attention. Allow the reader to follow leads outside it in either case.

On Linux, preview a distribution with `{{command}} operation start --help`
and a start command without `--launch`. Check the subject revision, tasks,
worker count and size of any partitions before spending quota. A concurrency
limit bounds simultaneous work, not the total number of calls. Check the
origin of any material supplied alongside the checkout.

## Decide when you know enough

Extend the search when the answer could change, an error could silently
affect other uses, or a small further check would settle a costly question.
Otherwise explain the conclusion, the evidence that supports it and what
remains uncertain. Combine worker reports in the
main session. Challenge their interpretations and follow up on gaps.

[Record](handbook:methods/record.md) useful discoveries while the reasons
are available, including costly findings beyond the original question.
A lead can stay tentative. For unresolved choices, take the evidence and
its limits into [design](handbook:methods/design.md).
