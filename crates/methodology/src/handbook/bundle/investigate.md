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
