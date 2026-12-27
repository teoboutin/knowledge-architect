# Imagine how a sound design could disappoint

%% See `design@methodology@design-premortem`.
Use this thought experiment while a promising direction can still change. [Design](handbook:methods/design.md#how-could-a-sound-implementation-disappoint)
says when it is worth the time.

> Suppose we implemented the design faithfully, verified that it
> behaves as intended and put it into ordinary use. Some time later,
> the owner considers it a failure. What happened?

Start with someone trying to do something they care about. Describe
what they encounter and trace how the proposed design could produce
that result.

Suppose a team divides an investigation among several readers. Each
returns a thorough report. One person has to compare them all before
a decision. As the team adds readers, the decision takes longer.
Every assignment succeeded. The team overlooked how much work it
was concentrating on the person making the comparison.

Try combining two sample reports. Where does the time go? If most
of it goes into reconciling overlapping accounts, dividing the questions
differently could help more than shortening each report.

| What the failure exposes | What to reconsider |
| --- | --- |
| A misunderstood need | Return to the owner and examine the intended use. |
| A false technical premise | Investigate what actually holds. |
| An interaction between individually sound choices | Reconsider the architecture as a whole. |
| An unacceptable cost in ordinary use | Compare alternatives under representative conditions. |
| A possible implementation mistake | Design a way to detect or prevent it. Then ask what could still go wrong if the code were correct. |
| A failure outside expected conditions | Examine whether those conditions deserve support. |

An imagined failure gives you a lead. Decide whether it warrants
action by examining how it could arise, who would bear the cost and
what a precaution could itself compromise. There is no need to prevent,
record or monitor every possibility.

Before you accept a risk that this shows, see
[who else could challenge the proposal](handbook:methods/design.md#who-else-could-challenge-the-proposal).
