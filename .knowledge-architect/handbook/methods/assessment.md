# Assess a project for opportunities to improve it

Use assessment when you want to discover what would be worth changing
in the existing project. Even a series of sound contributions can leave
an awkward interface, an expensive operation or a restriction nobody
needs any more.

If you already have a proposal to examine, [review](../methods/review.md)
can help you challenge it. If you need to understand how something
works, [investigate](../methods/investigate.md). You can draw
on both activities during an assessment.

## Essential responsibilities

These are mandatory whenever they apply. Only the owner can make an
exception, for the case at hand or as a standing one recorded with its scope.

- Establish what supports a finding and who would benefit from acting
  on it. Distinguish an observed problem from a promising idea.
- Keep conclusions within the scope of what you examined. Make
  consequential limits clear to anyone relying on the result.
- Respect the scope of the assignment. Discovering an opportunity
  gives you no additional authority to change the project.

## Choose a question you can learn from

An **axis** is the quality or concern you want to examine. A **subject**
is the part of the project or use you choose to start with. Vary either
to find a question worth pursuing.

| Axis | Subject | Question |
| --- | --- | --- |
| Simplicity | Importing measurements | Which conversions do users still need? |
| Performance | Importing measurements | What work repeats when importing a directory of files? |
| Performance | Displaying results | What does the program recompute when only the view changes? |
| User documentation | Displaying results | Could a first-time user tell a missing reading from a zero? |

Try replacing “simplify the importer” with a question that leaves room
to discover why a complication matters. Start where an answer could
change what you would examine next. A single conversion with an
unexpected result can give you a better lead than a catalogue of
every conversion.

### Where might a different question help?

Pick an angle that could change your understanding. These are starting
points. You can spend a whole assessment on one question, combine
several or bring a concern specific to your project.

| Axis | Questions to try |
| --- | --- |
| [Knowledge completeness, correctness and discoverability](../references/assessment/knowledge.md) | What would a newcomer have to rediscover? Which explanation would lead them to a wrong conclusion? Could they find the qualification that changes it? |
| Simplicity and maintainability | What makes an ordinary change touch so many places? Which responsibilities could disappear if we changed the [architecture](../references/architecture.md)? |
| Software correctness and confidence in verification | Which consequential error could pass every check? Do the implementation and its [test oracle](../references/oracles.md) share a doubtful premise? |
| Performance and resource consumption | Where does a user wait under a representative workload? Which costs multiply when several tasks run together? |
| Usability and public interfaces | What must a caller know before the interface reveals it? Which mistakes are hard to recognise or recover from? |
| User documentation | Can someone complete a real task from the published instructions? What might they wrongly conclude from a successful example? |
| [Development methodology and tooling](../references/assessment/methodology.md) | What do contributors repeatedly work around? Which useful practice has become an obligation even where it gets in the way? |
| Alignment with project purposes | Which intended users still struggle despite recent improvements? Which secondary concern has come to dominate our choices? |

If the last question casts doubt on what the project should pursue,
use [Foundations](../references/foundations.md) with the owner.
You can also find that the purpose still matters and the project
needs a different way to serve it.

### Look in two directions

**Challenge what exists.** Follow a real use. Where do people have
to repeat work, guess at a meaning or compensate for a limitation?
[Recover the reason](../references/knowledge/recovery.md) for a
surprising restriction before concluding it can go. Finding that it
still protects an important use can settle the question.

**Explore alternatives.** Given what you know today, how else could
you serve the same purpose? Try moving a choice to another participant
or starting from what a user wants to accomplish. An importer might
convert every measurement correctly. Could a user compare two series
in different units without first choosing a common unit for all the
stored data? Consider what the change would cost and what it could
lose before recommending it.

## What could another reader see differently?

When [delegating an investigation](../methods/investigate.md#when-should-the-main-session-delegate),
usually divide the questions first. Give each [investigator](../roles/searcher.md)
the concern, the relevant constraints and freedom to challenge your
starting assumptions.

Suppose several importers convert measurements to a common unit.
You suspect this complicates the software. Consider these assignments.

| Starting point | Question for an investigator |
| --- | --- |
| Cost | When we add a unit, which parts of the software have to change together and why? |
| Value | Who relies on every input already being in the same unit? What could go wrong if that changed? |
| Another approach | Starting from the comparisons users want to make, where else could we handle differences in units? |

Two readers might examine the same calculation and notice different
things. If you want a fresh approach, let the investigator form one
before showing your preferred solution. Share any decisions that
actually constrain the answer.

Start with one question or a small batch. Compare the evidence before
commissioning more. Learning that a shared library already handles the
conversions could redirect all three inquiries. Divide the material too
when its volume warrants it. Give readers room to follow a connection
into another part of the project.

## Let a discovery change the next question

Suppose the importer converts the same readings several times. Trace
one file. Are different consumers asking for different units? Are they
repeating identical work? Would avoiding it make a noticeable difference?

| What you could do next | When it helps |
| --- | --- |
| Investigate further | Measure a representative import if you cannot yet tell whether the cost matters. |
| Explore an alternative | If each consumer needs a different unit, consider where the choice should belong. |
| Try a change | If authorised, compare a small trial with the original on the same files. Check the results as well as the time. |
| Preserve a finding | An [issue](../methods/record.md#track-unfinished-work) can carry the observation and a promising lead while the remedy remains open. |
| Redirect or stop | If conversion costs little and waiting for files dominates, decide whether to pursue that delay within the assignment. |

You can combine these responses. A useful issue can be the whole result.
Bring consequential choices into [design](../methods/design.md)
while the owner can still shape them. Follow the methods for any change
you undertake, including verification and independent review before
integration.

After an agreed improvement, try the original use again. Did it become
easier or did the difficulty move to another step? Let the answer guide
your next question.

### When is an opportunity worth passing on?

Could someone decide whether to pursue the idea from what you have
learned? Explain what makes it promising, who could gain what and
which uncertainties could defeat it. For example, an opportunity
issue might say the following.

> Adding a pressure unit required the same change in three importers.
> Sharing the conversion could spare maintainers two edits and reduce
> the risk of inconsistent results. Before combining them, check
> whether the instruments require different rounding near zero.

The next contributor has a reason to look and a question that could
change the answer. They can still discover that sharing just the
test cases would serve better. Leave the choice and detailed design
to the work that takes up the opportunity.

### When does the question need wider coverage?

One public operation with an undocumented failure is enough to show
that users can be left guessing. To establish that **every** public
operation documents its failure conditions, identify the full set of
operations and check what readers actually examined. Look for entry
points the inventory could miss. See [search approaches](../methods/investigate.md#choose-a-search-approach).

## What keeps producing the problem?

If several findings look alike, follow one back to its cause.
After removing a misleading citation, would following the current
writing guidance put it back? Check whether a repair to a shared
premise invalidates conclusions elsewhere.

When assessing the record, ask what can safely disappear, what still
serves a purpose but misleads, and which constraints a reader could
miss. To make a first reading manageable, set aside material that seems
obsolete. Before proposing removal, check what a reader would lose
and [what depends on it](../methods/record.md#what-depends-on-the-passage-you-are-editing).
Check which [implementation gaps](../methods/investigate.md#find-the-knowledge-behind-the-answer)
still describe the software.

For agent instructions, use [authoring](../methods/author.md)
to weigh existing obligations as you would a proposal to introduce
them. Check what readers would lose if the instructions disappeared.

When readers disagree about a rule, compare their interpretations
on a few shared examples if the difference matters. Combine overlapping
reports without losing separate evidence. Verify uncertain claims
before committing to expensive changes.

Check repairs together where their effects meet. A new finding about
a repair may tell you more about the repair than about the original
project.

## When should you stop?

Ask what another pass could establish that would change what you
do next. You can finish when you have answered the question or
when the next useful step belongs to another activity, such as design.
Even with promising leads left, would the next hour be better spent
elsewhere? There may always be another opportunity to discover.

If time or resources run out, say what remains unanswered and where
you would pick up the search.

### When would working notes help?

If resuming would mean repeating substantial exploration, use a
[working document](../methods/plan.md#give-the-next-contributor-a-way-in)
under docs/plans/. Explain how the question changed, what you
established and which lead you would follow next. Link useful reports
in `material/`. You can start before you have any proposal to carry out.

When you finish, leave worthwhile open questions in issues and
[record](../methods/record.md) what future contributors will
need. A separate assessment report is optional.

### Returning to the same concern

Earlier findings can show where a problem keeps returning. Look at
what changed after the last assessment and whether the same cause
now shows up elsewhere.

If you suspect the earlier question itself hid something, try asking
a fresh reader to examine the concern before seeing the old findings.
Point out which reports, issues or working notes to leave until they
have formed an initial view. If they encountered earlier conclusions
anyway, take that into account when judging their agreement. Compare
what each approach brought to light and what each missed.

## Project addition · checker-rules

When assessing checker rules, give readers the checker's design
register and applicable project principles alongside its README.
Follow the rule into Knowledge for why it merits enforcement and
Model for what the checker can recognise.
Handle findings about our methodology in this repository.
