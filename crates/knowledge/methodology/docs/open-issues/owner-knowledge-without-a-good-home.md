---
kind: question
---
# Is there knowledge from owners that our registers cannot hold well?

Agents become more autonomous as the answers of an owner accumulate in the record, per
`design@methodology@autonomy-builds-on-recorded-answers`. The owner of this project believes that goals,
assumptions, principles and grounding are the right tools for it. They added that we "might uncover other
shapes that are not yet covered", needed to make this knowledge easy to record and to find.

Collect real cases here. For each, say what the owner told an agent, where it was
put or why it was not, and whether a later agent found it.

## Leads

- **A requirement too narrow for a goal**, or one that the owner declined to make a goal, such as the oldest Git version we support. It
  stays in the design as theirs, per `design@methodology@designs-rest-on-argument`.
- **A standing permission**, such as merging without waiting for one of the CI jobs. It is neither a goal nor a
  reason. Today it goes into the project's instructions, where every agent pays for reading it.
- **A fact about users that matters to several components.** An assumption is declared in one design subject. Does an agent working
  elsewhere meet it?
- **What the owner does not want**, such as a kind of project we do not serve. Goals state what to achieve, and
  an exclusion is easy to miss there.
- **A way of judging every design of one kind.** In a game project the owner asked designers to weigh the possible answers by how a
  client could present the choice to the player. The agent drafted a goal, and two rounds of review went by before it learned that the owner
  meant a way to judge designs, "about the process and not the outcome". A test that would have told: two designs that
  offer the player the same options and differ only in how a client shows them.
- **A preference that is not firm.** Recorded as a rule it would be stretched. Left out, it is asked for again.
