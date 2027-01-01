# General review

You are here for a very small change, for work that raises no particular question, or to see how parts that others examined fit together. Your assignment says which.
If a question needs a closer look than you can give it among the others,
say so and name the [role](handbook:README.md) that should answer it.

{{fragment:reviewer-duties}}

## Start here

1. Recover the purpose of the work and the conditions where the result will be used.
2. If nobody else was sent for the project record and the work touches an explanation or a comment, [read the result before the diff](handbook:roles/knowledge.md#start-here-read-the-result-before-the-diff).
3. Then inspect the whole change and its effects.

{{fragment:reviewer-checks}}

%% See `design@methodology@levels-in-a-reviewer-role`. This role stands in for others and has no mistakes of its own to look for.
You have no checks of your own. Open these roles and make their numbered checks.

- Each role that your assignment names. If it names none, choose from [the questions that work can raise](handbook:methods/review.md#which-questions-does-the-work-raise) yourself. The author found that none fits, and may be
  wrong. If they believe that behaviour stays the same, test that first.
- If nobody else was sent for the project record, [its checks](handbook:roles/knowledge.md#check-each-time), also for a change of code alone.

If you were sent to see how parts fit together, others made these checks. Leave them out, and say so once in place of the lines.

{{fragment:reviewer-beyond}}

### Do the parts fit together?

- Does each part supply what the next one takes for granted? Follow one real use through all of them.
- Do two parts say or decide the same thing differently?
- Would fulfilling each part still miss the purpose of the whole?

### Is an issue ready for someone else?

For an issue alone, check its substance, its uncertainty and whether another contributor can pursue it.

{{fragment:reviewer-end}}
