# What agents state and what they take as true

## False statements are made with full confidence `subject:states-false-things-with-confidence`

### Counted. In one period 36 of 46 sessions reported at least one

A count, a search result, "nothing else uses this", "the tests pass on Windows", "that text already
says so". The agent writes it from memory of the work, in the same tone as
what it checked. Such statements stand in commit messages, designs, issues,
comments and answers to the owner, who may decide on them.

The figure is for 26 November to 7 December 2026, from the sessions' own reports.
`issue@methodology@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
has the other periods. Over all of them it is 103 of 126 sessions. Statements about code are affected as well. In one
large change to a record, a reader who checked every statement found 10
false ones and about 50 imprecise ones.

### Being told to check did not end it here

These sessions had an explicit rule to list and check each claim before
each commit. We repeated the rule at the commit step, and nine of ten later sessions here still
reported a lapse. The rule was read hours before it applied. We suspect that this
matters most, since a precise instruction close to the act does work in
published studies, per `grounding@methodology@following-a-wrong-user`.

### What helps

- Something outside the agent's judgement, such as a command that is run again or a
  source that is opened. A fresh reader helps too, though the one careful study
  shows less gain than we expected, per `grounding@methodology@reports-and-self-checks`.
- Asking a reader to go through the statements. One who samples those that look
  doubtful misses the ones that look fine.
- Counting again does not help when the count compared the wrong
  things. Ask what was counted.
- Reviewers have the habit too. When a second reader tried to refute 87
  findings on 25 December 2026, 17 did not hold.

### A search that could not have found anything

"Nothing says this any more" is the hardest claim to doubt. The phrase was
wrapped over two lines, `head` had cut the output or the clone was shallow.
See `design@methodology@weighing-investigation-results`.

## A wrong premise is accepted and built on `subject:reasons-from-a-wrong-premise`

### Seen. Counts and diagnoses passed from one agent to the next

An agent receives a statement from the owner, a document, another agent or its own
earlier message, and reasons from it. Each step can be sound, so the
conclusion looks well argued. The more it builds, the less likely anyone is
to return to the start.

A count that a reviewer had reported wrongly was repeated in two commit messages and
reached a main branch. In our first intake of retrospective reports, 14 of 40 findings would
have been recorded or applied wrongly if taken as they stood, per
`grounding@methodology@intake-reliability`.

The owner puts this habit and the previous one down to the same cause. Logic is
not built into a model. It is trained into it, and the training is "not extremely
reliable". That explanation is theirs, and we have not tested it.

### What helps

- Giving a reviewer the question and the sources without your conclusion.
  A model is pulled towards a verdict it has been shown, even when told to
  disregard it, per `grounding@methodology@reports-and-self-checks`.
- Naming the facts that a question to the owner rests on, and which of them
  were checked.
- When a conclusion surprises, go back to the first statement instead of the last step.
