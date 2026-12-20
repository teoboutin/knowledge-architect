# Author instructions for agents

Use this method while deciding what an agent should do, when writing
the instructions and when judging proposed changes to them. It applies
to a project's own additions and worker briefs as well as shared methods.

- To edit sources or publish an addition, see [maintaining the handbook](../references/handbook.md).
- To prepare or carry out a review of instructions, use [review](../methods/review.md). Use the criteria here to judge the text.

## Essential responsibilities

- **Identify the occasion.** Tell the intended reader how to recognise
  when the instruction applies, early enough to act on it.
- **Make the obligation clear.** Say what the reader must achieve,
  which actions are essential in their own right and which choices
  remain open.
- **Give the reader a way to succeed.** Supply a way to reach the result
  and to tell whether it serves the purpose. Account for what the reader
  can reasonably be expected to know.
- **Preserve the meaning in the presentation.** Keep conditions with
  the actions they govern. Separate independent instructions so a reader
  can find and apply each one on its own.
- **Resolve conflicts with existing responsibilities.** Surface the
  conflict with the owner. Workers raise it with the main session.
  If the owner decides on a standing departure,
  identify the affected responsibility, the ruling and its scope where
  future readers will encounter the conflict.

## When will the reader recognise the need?

Start where the reader first has to make a choice. What can they
observe then? Describe that situation in the pointer they will see
before deciding. Someone who sees a directory left after a failed
checkout can recognise “before deleting a directory left by a failed
checkout” even if they have never heard of a worktree lease.

When moving instructions, trace both routes from the same starting
point. A worker may receive its brief without the method that dispatched
it. Moving a responsibility from the brief into that method can make it
disappear for the person who needs to fulfil it.

For a project addition, read the assembled method. An addition comes
at the end. If it changes an earlier choice, give readers a reason to
consult it before they act, for example in the project introduction.

## What must the reader do?

Imagine someone choosing a different way to achieve the purpose. What
would be lost? If the action itself matters, make it an essential
responsibility and explain why. Where several approaches work, offer
them as guidance and explain how to choose among them.

For example, a second reader can challenge an assumption the author
never thought to question. Repeating the author's checks alone can
miss the same assumption. That makes independent scrutiny essential.
Using a particular dispatch command remains a choice.

| In a method about review | What the reader learns |
| --- | --- |
| Essential responsibility | Obtain independent scrutiny before integration. |
| Guidance | For a calculation that changes a scientific result, look for a reviewer who can assess the underlying assumptions. |
| Capability | A managed worker can investigate a committed revision in a separate checkout. |

A project might require a domain specialist for particular calculations.
In that case, identify those calculations and explain the need for that
expertise. A recommendation to find a specialist leaves the choice open.

Group a method's essential responsibilities under a heading of their own.
A project addition can give its own requirements a separate heading where
it appears. If it replaces a suggested technique, say when the local
approach applies and what it still has to accomplish.

## How can the reader reach the result?

Start with a case the reader will face. Imagine they accept the aim and
recognise the problem. What might they still have to invent before they
could do anything useful?

Consider an author teaching someone to separate decisions from external
effects in code.

| What the passage supplies | Example |
| --- | --- |
| Intended outcome | Make the decision logic easy to test. |
| Evaluation criterion | A test can exercise a decision without starting a real process. |
| Warning | Starting a process inside the decision function can force every test of that branch to run the process. |
| Method | Represent the requested operation as data. Return it to a caller that performs the operation and feeds its result back into the logic as another input. |
| Example | A review coordinator returns a request to launch a worker. Feed it a launch failure in a test and examine whether it schedules a second attempt. |

The criterion can help someone reject a design while still leaving them
unable to construct a better one. The method gives them a design to try.
The example shows where to look for evidence that it worked. See
[implementation architecture](../references/architecture.md) for a fuller treatment.

### Match the help to the task

| Kind of work | What makes guidance actionable | Example |
| --- | --- | --- |
| Mechanical operation | Show how to perform it and interpret the result. | After editing a handbook source, run `cargo klarch generate`. Inspect the published passage. If the edit is missing, check which source `methodology.toml` names. |
| Investigation | Identify where to look and which observations distinguish explanations. | If a worker missed a rule, compare its actual brief with the published role. A rule absent from the brief could have been lost during delivery. |
| Judgement | Explain which considerations matter and when they change the conclusion. | A precision change can be harmless for display yet alter a decision if the rounded value is compared with a threshold. Trace which value the comparison uses. |
| Creative design | Give a way to generate alternatives and explore their consequences. | Move the decision about retrying a failed operation from the worker to its caller. Which one can tell whether repeating the operation would duplicate an effect? |

An experienced developer may already know how to trace callers. They
may have no way to guess which measurement is authoritative here. Give
them that project knowledge or a route to it, including enough context
to recognise when they need it.

## Which instructions belong together?

If two directions seem related, try a case where only one applies. Would
a reader looking for the second skip it because the first concerns a
different task?

For example, an author may need an owner ruling on a conflict. Someone
preparing a review needs to know what to give the reviewer even if there
was no conflict. Give each occasion a separate place. Put the review
directions in the review method and point to them from here.

Try the converse when a reader has to consult several passages to act.
Bring a term's definition to its first use. Put a qualification beside
the action it limits. If someone must save a worker's output before
releasing its checkout, teach those actions together in that order.
A warning first encountered after release comes too late.

Choose a form that shows the relationship the reader needs to see.
These examples can be combined.

| What the reader needs to understand | A useful form |
| --- | --- |
| Several independent properties or responsibilities | A bullet list, or separate sections when each needs explanation |
| A sequence whose order matters | Numbered steps |
| Several subjects compared on common dimensions | A table with the same questions answered for each subject |
| Relationships or flows | A diagram showing what connects to what and in which direction |
| Alternatives and their consequences | A comparison table followed by the reasoning behind the choice |
| A causal argument | Connected prose that explains how one event leads to another |
| A distinction that is hard to express abstractly | A concrete example and a nearby counterexample |

### How far does a condition reach?

Consider the sentence “If a check fails, save the log and tell the owner
what was verified.” Does the owner receive a report when all checks pass?
If the report is always due, separate the obligations.

- If a check fails, save its log before cleaning up.
- Report what was verified to the owner, including any gaps.

### What survives an edit?

Read a shortened passage without the original. Can a reader still
recognise the occasion, apply the exceptions and understand why the
order matters? Restore the lead that identifies who needs a list or
the example that makes a distinction usable, even if neither adds
another action.

For more help editing explanations, presenting an argument or expressing
uncertainty, see [working prose](../references/prose.md).
