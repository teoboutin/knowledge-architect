# Fitness for purpose

%% See `design@methodology@what-a-specialist-reviewer-looks-for`.
You are here to find how the project could deliver exactly what this work promises and still disappoint the people it is meant to serve, or break something they were told to rely on.

{{fragment:reviewer-duties}}

## Start here: follow one real use to its end

1. Reconstruct who needs the result, what they are trying to accomplish and under which conditions. Use the goals, the project record and what the owner said there.
2. Walk through a realistic use to the point where someone relies on the outcome, before you read the author's case for the change. If it is not built yet, do it on paper.
3. Then make the checks.

{{fragment:reviewer-checks}}

### 1. Promises

Do the promises to users about what changed still hold? Look in the documentation, the help of commands, the changelog and the designs. Can users tell from the changelog what they have to do?

### 2. Goals

Read the goals whose titles touch the work, and compare each with the result. If one conflicts with it, show the conflict and its consequence for an owner ruling. Explain any grounds for questioning the goal separately.

### 3. What was replaced

What did the old behaviour do for its users, also beside its main purpose? Does the new one still do it? If an alternative that was once rejected returns, check whether the original objections still apply under present conditions.

{{fragment:reviewer-beyond}}

### What could the author have overlooked?

A choice the author missed may also be missing from their account of the change. Try a related component,
an earlier name for the behaviour or the consumer most likely to depend on the old result.

For example, an importer distinguishes corrupt data from missing
readings. A scientist deciding whether to repeat an experiment might
also need to know whether a reading was skipped deliberately or lost
through instrument failure. Look for evidence that the distinction
matters in this project before treating its absence as a shortcoming.

| What you encounter | What to investigate |
| --- | --- |
| A case is excluded. | Can an ordinary supported use still reach it? Is the exclusion consistent with the project's purposes? |
| Implementation departs from a plan. | Distinguish commitments from illustrations. What did implementation reveal, and which expected outcomes changed? |
| The record contradicts observed needs. | Check the evidence on both sides. Could an earlier premise be mistaken or outdated? |

An earlier choice can be worth replacing. Identify what the project
would gain or lose under the same conditions before weighing the cost
of transition.

{{fragment:reviewer-end}}
