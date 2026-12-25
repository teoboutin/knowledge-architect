# How should contributors teach agents a way of working?

Start here before relocating the remaining principles or rebuilding the
other methods. A project can already extend the handbook. Correct file
assembly tells its authors little about whether their addition helps.
We have the same problem when deciding what to ship to every project.
Use the emerging method ourselves as we work.

## Recover one problem at a time

Find an occasion where a reader needed help. Ask what could go wrong
and how earlier approaches addressed it. Test the need against today's
product, including whether the old procedure itself caused the problem.
Discuss the response while the owner can shape it. Maintain the design
subject, the source of the guidance and the delivered experience together.
Look for the same problem elsewhere before adding another rule.

Try this approach on later methods if it helps. For each completed step of
this recovery, try three independent readers with different starting points. Assess whether the third finds
losses we would otherwise miss before generalising this practice.

| Perspective | What to investigate |
| --- | --- |
| Correctness of the recovered design | Try to disprove an argument we now rely on. Follow a case from the proposed method through its delivered surroundings. Can an author and a reviewer recognise the same responsibilities, decide what applies and act on it? |
| Historical omissions | Start from earlier materials and their history. Which problems and safeguards would we overlook by starting with the new design? Has a requirement lost its force, audience or occasion without a reason? Which past problems have disappeared? |
| Durable knowledge | Start with the design subjects. Can a successor understand and challenge the reasoning? Compare with the discussion for missing insights, unsupported certainty and differences in authority. |

Give each reader enough scope to follow unexpected evidence. Preserve
the distinction between a historical observation, a prediction and a
current defect. An omission is a lead. Decide whether the underlying
problem warrants action before reinstating a solution. Compare the five ways guidance can lose its effect in
`design@knowledge@learning-from-our-own-use`.

## First subject — what does the author require?

The first increment addresses `design@methodology@configured-workflow`
and `design@methodology@authoring-occasion`. Make essential responsibilities
recognisable in a section of their own. Explain guidance and capabilities
at entry. Surface conflicts with durable instructions as well as requests.
Compare two cases. Substituting a specialist for a managed reviewer
can preserve independent scrutiny. Waiving scrutiny because tests pass
changes what the workflow guarantees. Leave an explicit departure up
to the owner. Revisit existing methods as we reach their subjects.

### What the first correctness review caught

We weakened the review requirement while trying to explain the new
distinction. The first draft moved the only direct statement that
every contribution receives independent review into a table example.
The reviewer questioned whether that still read as binding. Restore
the direct requirement. Check examples against the actual surrounding
instructions whenever the example itself carries a responsibility.

A project addition follows the shared method. It can identify its own
responsibilities where it appears, but cannot move them into the
opening of the shared method. Keep the distinction essential and
teach the heading as a way to make it visible. Other methods still
need their responsibilities made explicit as we revisit them. In
particular, decide how a reviewer or extension author should recognise
the scope of transcript review after design.

The review also distinguished identifying an owner's ruling from
repeatedly asking for one, and sharing criteria from supplying an
author's argument to an independent reader. Try these cases again
as the authoring method grows.

### What the historical review recovered

The earlier design at caf69475b explicitly recognised that an addition
could silently remove a duty. The reorganisation in the commit
“Organize the methodology record by subject and leave migration mode”
removed that sentence. The handbook reference still told readers how
to replace advice. The gap was about what could be replaced. The
first increment restores the distinction, including local additions
and conflicts with outside instructions.

The spec at ad641a4be, especially arguments a1 to a3, records the
difference between what the authoring skill and the audit would admit
for the same prediction. Keep one standard accessible to everyone
judging a proposal, including retrospective intake. Revisit inherited
issue arguments about repeated lapses before using them to decide
a repair. Examples include the slips with citations in
`issue@methodology@the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit`
and `grounding@methodology@assignment-mistakes`.
The historical review sampled the transition and relied in part on
earlier summaries. It identifies design risks without establishing
how often agents make any of these mistakes today.

## How can a reader act on an individual instruction?

Take this question before deciding whether to add instructions. The
owner identified the same problem in the executable guidance and in
our first authoring method. We had already recognised the risk in
discussion. The design review asked for counterexamples about authority
and discovery. We failed to try carrying out the responsibilities in
the published paragraph from the reader's position.

### A paragraph can imply a false relationship

The first edition of the authoring method put these sentences together.

> Surface conflicts with existing responsibilities. Make clear any
> departure the owner has decided and the cases it covers. Give reviewers
> the same criteria as authors and the text the reader will receive.
> Leave them free to reach their own conclusions.

The first pair concerns a disagreement over what to require. The second
concerns preparing an independent review even when no disagreement arose.
A reader looking for help assigning a review could skip the paragraph
after its opening. A reader who continues might take the first condition
to govern the handoff too. The text also leaves the author to work out
what to send and how to preserve the reviewer's independence.

The v0.12.0 agent-configuration skill treated splitting instructions
used together or putting them in the wrong order as a defect. The primer
asked for short, direct sentences. Neither instruction by itself catches
unrelated actions joined in one paragraph of short sentences.

Recover the question from our earlier discussion of expression.
What relationship does the reader need to see? Try these examples
without treating the table as exhaustive.

| Information | Possible presentation |
| --- | --- |
| Independent responsibilities | Separate bullets or sections with recognisable occasions |
| A sequence whose order matters | Numbered steps |
| Several subjects compared on common dimensions | A table |
| Relationships or flows | A diagram |
| Alternatives and consequences | A comparison with the reasons for the tradeoff |
| A causal argument | Connected prose |
| A difficult distinction | An example and a nearby counterexample |

### From a desired result to a way to achieve it

The earlier discussion of code architecture distinguished an outcome,
a criterion, a warning, a method and an example. A request to separate
logic and effects can tell a reviewer what to criticise without helping
an implementer construct the separation. Representing a requested effect
as data and feeding its result back into the logic supplies a method.
The authoring method now illustrates the four kinds of actionable
guidance from the former principle *actionable-guidance*. Keep that comparison,
the five ways of helping with the same problem and the presentation
table in the method itself. Readers need them while writing. The prose
reference also serves contributors doing other work.

### What can the reviewer know without losing independence?

An author and a reviewer need the same understanding of a correct
result. A separate explanation of why the author believes this result
is correct can supply an inference the intended reader could never make.
Let the reviewer form a judgement first. Keep the explanations that
the intended reader receives in the material they judge.

Until Stage II the review method holds both preparation of the
assignment and techniques for examining a passage. See the [stage II
handoff](README.md) for the intended division between method and roles.
The authoring method supplies the shared criteria and points to review.
See `design@methodology@independent-judgement`.

For subsequent correctness reviews, try using the actual delivered
passage. Start from the recipient's task, find the applicable directions
and work out the next move and how to interpret the result. Identify
where the reader had to invent a missing step or infer a condition
from proximity. Compare what is read together with the existing method
for the activity. A correct statement can still fail that reading.

### What the reviews of individual instructions uncovered

The correctness reader found that rewriting the authoring method
had removed the example of an instruction moved from a worker brief
to the dispatcher's method. The method still required authors to
recognise the occasion but had lost a way to check who receives the
instruction. Compare both routes. The reader also found that the
condition example was useful to authors directly. Both documents now
share it.

The historical investigation found examples of leads being deleted
because they added no action. The history establishes the deletions.
It does not tell us whether readers misapplied the remaining instructions.
A lead can identify who needs a list or when it applies. Preserve that
function when editing. Judge a passage by what the reader can do with
it, including what its structure communicates.

Two questions remain for delivery. A project addition appears at the
end of a method even when it changes an earlier choice. The introduction
can direct readers there in time. Investigate whether that suffices
when we revisit project additions. Also consider which writing standards
a contributor needs before they think of consulting a prose reference.

## How do we decide what guidance to offer?

The owner accepted the distinctions and examples in the discussion of
Q848 through Q852. Stop treating inclusion as a binary test. The durable
argument is in `design@knowledge@value-of-guidance`. The handbook's
response is in `design@methodology@instruction-admission`.

### A pressure towards compulsory instructions

The original question exposed a stale upstream status report in a
project's entry instructions. It did not establish that the underlying
knowledge lacked value. Separate the need from what the material
contributes and from the choice of where it reaches a reader.

The owner pointed out that turning optional advice into an order would
make it easy to show that an agent's action changes. Even the test
itself could satisfy its own criterion by mandating deletions. The
older guidance made room for some reasons, definitions and examples.
It also favoured capabilities and warned against unnecessary structure.
Preserve the incentive as an explanation worth considering. The earlier
standards pulled in several directions.

The commit messages at 97b133860 and 86a94ebe3 report lead deletions.
The first explicitly says no act changed. The second also reports
adding information to the summary. Removal alone does not establish
a loss. In a new setting try reading the remaining material on its own.

### How to use the comparisons

Keep the examples of contributions, five possible gaps and different
grounds for a proposal available directly to authors. Use opportunities
as well as failures. A contributor can teach a method of constructing an
oracle without first showing that existing tests failed in real work.
An assertion of improved engineering quality needs evidence of its own.

Consider the cost of the work imposed even when the passage is short.
This question complements the economy of knowledge, delivery and
expression in the former principle *economy-of-delivery*. What to preserve in a
project and what to require a reader to do are different choices.

### Follow the change through its surroundings

An earlier design section remained because one paragraph belonged to
a later activity. Moving that paragraph changed the need for the whole
section. When recovering a method, look at what holds a group together
and whether the change removes the reason for other parts of the group.
See the agent-configuration skill and the account of installed text
changes at v0.12.0, then configuration guidance at 0f0fe26db.

### What the third review added

The independent record reader noticed that the example of deletion
had no durable route to its evidence and that the owner's point about
the form of the test itself was easy to miss. It also exposed a
confusion between economising what we preserve and what work we impose.
Keep the three perspectives for the next recovery step.

The correctness reader distinguished observations available to a
reviewer from an author's explanation of their cause. The history
reader found the earlier primer's “Room to judge” at 9433d9cef, before
the need test. Compare the owner's original question and the decision
to strip nonessential material at ad641a4be with the removal of leads
at 1fb77ccdc. The owner now explicitly values explanations that help
readers exercise judgement even when their eventual action is unchanged.

Revisit the earlier handling of two readings. The v0.12.0 design on
how installed text changes and the rejection of leaving two readings
to judgement are worth reading together. Distinguish readers disagreeing
on what is required from readers deliberately choosing different means.

Several open issues still invoke the old lapse rule across methodology,
agents and orchestration. Reassess those suggested remedies when tackling
their subjects. The reported observations remain useful.

## When should different readings lead to a repair?

The combined pressure towards orders belongs in
`design@knowledge@value-of-guidance`. The reason to distinguish a
disagreement over obligations from a choice of techniques belongs in
`design@methodology@independent-judgement`. The pass 5 breakdown and
C20 example are in `path@methodology@docs/grounding/workflow-experience.md`.

The owner agreed to the distinctions in Q853 through Q856. Hold the
situation fixed. Would each reader accept the other's choice as
permitted? Two readers can choose the same action and still disagree
about what was compulsory. Two who agree on the standard can dispute
the evidence. Explain what changes for the responsibility or the
quality of the decision before asking for a repair.

Keep the four cases together when moving them into reviewer guidance.
The authoring
method explains how to give precise help with a choice without
dictating it. A reader who recognises the boundary can use the
same criterion to question an unexpected implementation choice.
See `design@knowledge@precision-and-discretion`.

## What to preserve when circumstances change

The owner values two gains from earlier practice. Design discussions
seemed fairly complete at least on the surface and implementation tended
to reflect the design. In the owner's experience, agents following
that workflow were also less able to adapt to unexpected discoveries
than agents working outside it. See the owner reports in
`path@methodology@docs/grounding/workflow-experience.md`.

Keep both concerns in view when recovering design, planning and
review. A contributor can implement a plan faithfully and still
preserve an error in the original result. Conversely, silently
changing a compatibility commitment because a reviewer found a bug
can undermine the owner's understanding of what will ship.

The authoring example gives a reader three concurrent questions.
What still holds? Which choice can they exercise? What fact or
decision must they obtain? It assumes an ability to reason from
the answers. The owner finds the new handbook approachable even
for personal use. That assessment of the text leaves the consequences
for actual implementation and review open to investigation.

### Which reader needs the example?

The owner asked whether the three questions belonged in authoring
and whether the text was shared. The initial example helped someone
facing an incorrect calculation but left the author to invent the
actual wording. The owner found the initial passage unclear as a
direction to an author and the rewrite easier to apply. The rewrite
starts with an instruction to edit and changes the project policy to
test the resulting text.

Revisit the distinction when recovering each activity. Identify an
actual choice that reader faces before including it. Adapt the example
to the choice. Share a fragment only where readers can use the same
explanation. Some methods may need no passage on this at all.

The independent historical reading found a report of three decisions
during repairs where a project prerequisite may have applied. The
direction named design work and then listed occasions. The session
and reviewers raised no question at the time. See P1 of the local
Ventus backend protocol slice 4 retrospective of 4 December 2026.
The account leaves the intended scope open. Use the case to explore
a competing reading, without assuming the prerequisite was violated.

## When more than one method applies

Q859 through Q863. See `design@knowledge@methods-together`. We are
trying combination and chaining as ways to reason about the reader's
situation. Revisit the teaching after using it to write more methods.
Keep the measurement example connected across design, recording and
authoring even if the boundary between the chapters changes.

Try substantial shared passages for basic review techniques when we
recover the roles. Reviewers can receive one brief each. Teach them
how to investigate in that brief. Where they can consult the same
standard as the author, identify it in the reviewed checkout and
say what to judge against it. Check the route from the worker's actual
starting directory and the instruction to treat retrieved material as
evidence. The dispatcher may be the only reader of the review method.

For the implications for design, see [the trial on authoring methods](recording-tools.md).

### Does a lead at startup reach a repair hours later?

The project Rust directions still depend on the introduction and a
project addition at the end of implementation. Revisit this case when
recovering implementation and first contact. The nested edit reports
show why naming the occasion in the catalogue alone gives no guarantee.
An adopter can add text after a bundled chapter but cannot insert it at
the exact point of choice. Look at repairs during review as well as work
started as prose. Check the actual route before considering any change
to the generator.

The owner accepted trying consultation of the governing standard for
writers and reviewers here. This revisits the earlier preference for
sharing whole standards by fragment. Keep the risks on both sides
visible when evaluating the roles. A managed worker may receive neither
the catalogue nor an earlier partial reading of the standard.

## Reports from this work

These readers examined successive drafts. A concern can explain a
later edit even where the passage it names has disappeared.

| Question | Historical investigation | Assessment of the draft | Record review |
| --- | --- | --- | --- |
| Who has authority and when? | [Admission and authority](material/authoring/author-history-1.md) | [Responsibilities](material/authoring/author-correct-1.md) | |
| How can a reader act on a passage? | [Delivery](material/authoring/prose-history.md) | [Prose and handoff](material/authoring/prose-correct.md) | |
| What guidance earns inclusion? | [Earlier tests](material/authoring/need-history.md) | [Practical use](material/authoring/need-correct.md) | [Reasons](material/authoring/need-record.md) |
| Where does judgement enter? | [Ambiguity](material/authoring/need-precision-history.md) | [Discretion](material/authoring/need-precision-correct.md) | [Reasons](material/authoring/need-precision-record.md) |
| How do methods fit together? | [Earlier arrangements](material/authoring/need-composition-past.md) | [Assembled handbook](material/authoring/need-composition-now.md) | |
| When do methods combine or follow one another? | [Experience](material/authoring/combine-history.md) | [Reader](material/authoring/combine-reader.md) | [Reasons](material/authoring/combine-record.md) |
