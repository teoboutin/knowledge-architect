# Assess a project for opportunities to improve it

Use assessment when you want to discover what would be worth changing
in the existing project. Even a series of sound contributions can leave
an awkward interface, an expensive operation or a restriction nobody
needs any more.

If you already have a proposal to examine, [review](handbook:methods/review.md)
can help you challenge it. If you need to understand how something
works, [investigate](handbook:methods/investigate.md). You can draw
on both activities during an assessment.

## Essential responsibilities

%% See `design@methodology@how-much-authority-an-instruction-has`.
{{fragment:mandatory}}

- Establish what supports a finding and who would benefit from acting
  on it. Distinguish an observed problem from a promising idea.
- Keep conclusions within the scope of what you examined. Make
  consequential limits clear to anyone relying on the result.
- Respect the scope of the assignment. Discovering an opportunity
  gives you no additional authority to change the project.

%% See `design@methodology@assessing-existing-work`.
## Settle the direction with the owner

Look around briefly first, enough to know which questions the project raises. Open issues and an earlier
assessment can already name some. Then show the owner up to three
that are worth pursuing. Say of each what made you think of it, what an answer could change and roughly how much
work it is. Recommend one, and discuss them. Start once you have agreed on a direction. If the owner gave you a precise question, that is
the direction. [Keep notes](#keep-working-notes) from here on.

If the owner will be away, or lets you carry on alone, settle with them before that how far you may choose or change the direction, and
whether you decide when to stop. Without such an answer, go on with what lies in the agreed direction and leave the rest for their return. If no direction was agreed,
have the questions ready for them.
If another agent launched you, the assignment is your direction. Bring to that agent what this page brings to the owner, and
write where the assignment says.

Ask a question that leaves room to discover why a complication matters. “Simplify the importer” has decided
the answer already. “Which conversions do users still need?” has not. Name the concern, such as simplicity, and
the part of the project where you will start. The same part can be looked at for its speed or for its
documentation, and one concern can be followed through several parts.

%% See `design@methodology@assessing-existing-work`.
### Where might a different question help?

These are starting points for the questions you propose. One can fill a whole assessment.
Add concerns specific to your project.

| Concern | Questions to try |
| --- | --- |
| [Knowledge completeness, correctness and discoverability](handbook:references/assessment/knowledge.md) | What would a newcomer have to rediscover? Which explanation would lead them to a wrong conclusion? Could they find the qualification that changes it? |
| Simplicity and maintainability | What makes an ordinary change touch so many places? Which responsibilities could disappear if we changed the architecture? |
| Software correctness and confidence in verification | Which consequential error could pass every check? Do the implementation and its test oracle share a doubtful premise? |
| Performance and resource consumption | Where does a user wait under a representative workload? Which costs multiply when several tasks run together? |
| Usability and public interfaces | What must a caller know before the interface reveals it? Which mistakes are hard to recognise or recover from? |
| User documentation | Can someone complete a real task from the published instructions? What might they wrongly conclude from a successful example? |
| [Development methodology and tooling](handbook:references/assessment/methodology.md) | What do contributors repeatedly work around? Which useful practice has become an obligation even where it gets in the way? |
| Alignment with project purposes | Which intended users still struggle despite recent improvements? Which secondary concern has come to dominate our choices? |

Two rows link to a page of their own. Read it before you examine that concern.

If the questions on the project's purposes cast doubt on what the project should pursue,
read [Foundations](handbook:references/foundations.md) before you discuss it with the owner.
You can also find that the purpose still matters and the project
needs a different way to serve it.

### Look in two directions

**Challenge what exists.** Follow a real use. Where do people have
to repeat work, guess at a meaning or compensate for a limitation?
Before you conclude that a surprising restriction can go, read
[how to recover its reason](handbook:references/knowledge/recovery.md). Finding that it
still protects an important use can settle the question.

**Look for another way to serve the purpose, and not only for defects.** Ask how you would
do it with what you know today, also where nothing is wrong. Try moving a choice to another participant,
or start from what a user wants to accomplish. Before you recommend a change, consider what it would
cost and what it could lose.

%% See `design@methodology@delegating-investigations`.
## What could another reader see differently?

When [delegating an investigation](handbook:methods/investigate.md#when-should-the-main-session-delegate),
usually divide the questions first. Give each [investigator](handbook:roles/searcher.md)
the concern, the relevant constraints, freedom to challenge your
starting assumptions and a starting question of its own. One can ask what a part costs to keep, another who relies on it, and
a third how else its purpose could be served.

Two readers might examine the same calculation and notice different
things. If you want a fresh approach, let the investigator form one
before showing your preferred solution. Share any decisions that
actually constrain the answer.

Start with one question or a small batch. Compare the evidence before
commissioning more, since the first answers can redirect the others. Divide the material too
when its volume warrants it. Give readers room to follow a connection
into another part of the project.

%% See `design@methodology@an-audit-can-find-problems-its-repairs-made`.
## Let a discovery change the next question

Follow one real case before you go on, and choose what to do next from what it shows.

| What you could do next | When it helps |
| --- | --- |
| Investigate further | You cannot tell yet whether the problem matters. Measure or follow a representative use. |
| Explore an alternative | Another way could serve the purpose better, for example because the users of one part need different things from it. |
| Try a change | You are authorised to. Compare a small trial with the original on the same input, the results as well as the cost. |
| Preserve a finding | The remedy is still open. An [issue](handbook:methods/record.md#track-unfinished-work) can carry the observation and a promising lead. |
| Set a lead aside | It matters less than it seemed. Note why. |
| Follow the cause elsewhere | The trouble does not lie where you started. Go on if it still answers the agreed question. If it would take you to another question, settle that with the owner. |

You can combine these responses. A useful issue can be the whole result.
Bring consequential choices into [design](handbook:methods/design.md)
while the owner can still shape them. Follow the methods for any change
you undertake, including verification and independent review before
integration.

After an agreed improvement, try the original use again. Did it become
easier or did the difficulty move to another step? Let the answer guide
your next question.

### When is an opportunity worth passing on?

Pass it on when someone could decide from it whether to pursue the idea. Say what makes it promising, who would gain
what and which open question could defeat it. Leave the choice and the detailed design to the work that takes it up.

### When does the question need wider coverage?

%% See `grounding@methodology@unread-work-lists`.
One case is enough to show that a problem exists. **Before you say that something holds for all cases or for none, list the
cases and say which were examined.** A case that nobody looked at leaves no sign, so the claim sounds the same with or without it. Look for cases that the list could miss. If the cases cannot be listed, such as users outside the repository, limit
what you say to those you saw. A type or a proof that covers every case needs no list. See [search approaches](handbook:methods/investigate.md#choose-a-search-approach).

%% In the fifth pass of our first audit 30 of 38 findings concerned words written during the audit, 16 of them in repairs, per `design@methodology@an-audit-can-find-problems-its-repairs-made`.
## What keeps producing the problem?

**When several findings look alike, look for a common cause before you repair any.** Follow one back to where it came from, and see whether that explains the others. They may
share none. A repair that cannot wait goes first.
After removing a misleading citation, would following the current
writing guidance put it back? Check whether a repair to a shared
premise invalidates conclusions elsewhere.

For agent instructions, use [authoring](handbook:methods/author.md)
to weigh existing obligations as you would a proposal to introduce
them. Check what readers would lose if the instructions disappeared.

When readers disagree about a rule, compare their interpretations
on a few shared examples if the difference matters. Combine overlapping
reports without losing separate evidence. Verify uncertain claims
before committing to expensive changes.

Check repairs together where their effects meet. A new finding about
a repair may tell you more about the repair than about the original
project.

%% See `design@methodology@assessing-existing-work`.
## When should you stop?

Look for these signs.

- The question is answered.
- Another pass would no longer change what you do next.
- The next useful step belongs to another activity, such as design.
- The next hour would be better spent on something you already found. There may always be another opportunity to discover, so do not wait for a pass that finds nothing.

If the owner asked a precise question and it is answered, report the answer and you are done. Otherwise, when you see a sign, tell the owner what you found, what stays unanswered and which leads are left. Say whether you would stop or
go on, and let them decide, unless they left that to you.

If time or resources run out, say what remains unanswered and where
you would pick up the search.

### Keep working notes

Keep them from the start, in a
[working document](handbook:methods/plan.md#give-the-next-contributor-a-way-in)
under docs/work/. Write down the direction you agreed on, how the question changed, what you established, what you ruled out
and which lead you would follow next. Link useful reports in `material/`. A few lines do for a small assessment.

When you finish, leave worthwhile open questions in issues and
[record](handbook:methods/record.md) what future contributors will
need. Then [retire the notes](handbook:methods/plan.md#what-must-survive-when-a-plan-retires). A separate assessment report is optional.

### Returning to the same concern

Earlier findings can show where a problem keeps returning. Look at
what changed after the last assessment and whether the same cause
now shows up elsewhere.

Decide whether a fresh reader should examine the concern before seeing the old findings. It helps when
the earlier question itself may have hidden something.
Point out which reports, issues or working notes to leave until they
have formed an initial view. If they encountered earlier conclusions
anyway, take that into account when judging their agreement. Compare
what each approach brought to light and what each missed.
