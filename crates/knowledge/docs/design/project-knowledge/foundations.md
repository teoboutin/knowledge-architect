# Project foundations

## Which choices require the owner to change direction? `subject:goal-authority`

A contributor sees a much better way to achieve the project's purposes.
It violates a stated goal. Should they discard the idea, change the goal
or ask the owner to reconsider?

### What treating a choice as a goal can hide

The owner recalls agents asking whether to reopen a goal when an
explicit request conflicted with it. A contributor instructed to
satisfy the goal has good reason to discard conflicting alternatives
before raising them. Without a request that exposes the conflict, the
owner may never hear about the idea that would have made them question
the goal.

Consider our focus on Rust. Supporting Rust projects matters to the
owner. Refusing to support every other language is a different commitment.
An offer to support another language without burdening Rust users could
be welcome even if we would spend none of our own effort on it. Treating
the current focus as an exclusive mandate would settle that question
without the owner. See `goal@rust-projects`.

### What would the owner still want?

Imagine a demonstrably better way to accomplish every other purpose
without the disputed property. Include the costs people would actually
bear. Would the owner still want the property? Their reason can explain
when the commitment matters. Having a good reason for a goal leaves the
owner just as free to insist on it.

The distinction turns on what the owner requires. An exact interface
can be a commitment to users. A broad architectural preference can be
open to revision. Even a useful test of success can become an obstacle
if it rules out a better way of achieving the outcome. See
`design@methodology@what-shows-a-goal-met-is-design`.

| If the disputed claim is a… | What a contributor can do |
| --- | --- |
| Goal | Explain the conflict and its consequences. Keep the commitment in force until the owner rules on changing it. Raise the question even when the owner did not propose the conflicting change. |
| Principle | Weigh the reasons in this case. Explain an exception or reconsider the principle under the project's ordinary design authority. |
| Operating assumption | Investigate whether the condition holds and what fails or becomes harder where it does not. Revisit choices that depend on it. |

An owner can reserve a particular decision. Reserving every revision
of every principle would give guidance much the force of a second
set of goals. Conversely, replacing a goal citation with a principle
citation can leave a promise in the surrounding prose. A reason to
automate repeated work cannot by itself establish that the project owes
users a particular command. Check what the owner committed to and what
the reader is still being promised.

### Why does no goal name the owner's authority?

It looks like a gap, and one stood there until January 2027. The owner replaced it. In their experience agents are already trained to be very sensitive to authority, and such a goal amplifies that. It led
to "almost the opposite" of what they want, both for design and for agents that work autonomously. Its first purpose was for them to see what agents decide, "more about information than decision attribution" as they put it in October 2026, and `goal@visibility-of-delegated-decisions` has that.
What has to hold stands in `goal@owners-get-the-project-they-intend`, namely that purposes, actions and commitments that cannot be undone, and any choice the owner keeps are theirs, to decide or to delegate.

### What if the reason of a goal seems to fail?

A goal can carry the owner's reasons, so that a reader can judge a case nobody mentioned. It still binds when a reason seems wrong, and the doubt goes to the owner. A goal without a reason is valid too.
The reasons are the owner's like the goal. An agent can help to find them, and never fills one in.

## How can a contributor discover a rule before knowing where it matters? `subject:discovering-foundations`

Someone adding a configuration format might never think to search
release design. Yet `principle@compatibility-and-converters-need-a-reason` can change their
first proposal. Which users have the previous format? Would they lose
a capability? Would a converter risk silently changing the meaning of
their work? The contributor can follow the principle back to the
tradeoff that prompted it.

### Why following existing applications can miss the problem

A proposal to exempt frozen plan files from reference checks exposed
a rule distributed across thirteen explanations in three components.
The scoped record search discussion at 6c4ac13c5 describes this as
case K16. The accounts concerned how references were checked in prose.
None needed to mention frozen files. A proposal can conflict with the
reason behind several choices without changing or citing any of them.

Marking each application as a principle would still leave readers to
assemble the rule. Even perfect agreement among the applications would
leave open why the next case should follow them. Give the shared
problem a design subject where someone can examine that argument in
full. A proposed exception can expose a genuine limit. Preserving an
old report as evidence, for instance, can require keeping a quotation
that would be a broken reference in an authored explanation.

### Three decisions that can vary independently

| Decision | Question | Consequence |
| --- | --- | --- |
| Classification | What claim is the reader entitled to act on? | Distinguish commitments, transferable reasoning and premises by how a contributor can challenge them. See `design@knowledge@goal-authority`. |
| Placement | Where can we maintain the explanation together with its grounds? | Keep goals together at the project root so a change of components leaves the owner's purposes intact. Let the design subject explaining a problem carry the principles and assumptions it establishes. |
| Accessibility | How can a reader find the claim before knowing which component to investigate? | Give each declaration a project-wide identity and collect declarations of each kind with their origins and direct applications. |

A separate register for each kind lets readers consult the declarations
together. It also asks an author revisiting a solution to maintain its
wider consequences somewhere else. A marked passage within the subject
can serve both readers if it has an identity of its own. Someone can
then declare reliance on a particular assumption without implying
dependence on the surrounding solution. A premise useful only for
understanding one choice can stay in that argument.

### What must travel with the declaration?

Give the reader enough reasoning to recognise the occasion, act in an
ordinary case and notice when to open the full subject. For an assumption,
explain what depends on it and the consequences of an exception. A list
of affected components cannot anticipate a new component or identify
which decisions within an existing one need the guidance.

The origin leads to the argument. Declared applications lead to uses
worth examining. An empty list leaves open whether anyone relies on
the claim. See `design@knowledge@direct-reliance`. Contributors and
independent reviewers can start with the same collection and reach
different judgements. A change of direction can make a previously
irrelevant declaration decisive.

### Why provide two ways to read the collection?

A contributor reconsidering an unfinished edit needs the declarations
and applications in the working tree. A new use can appear before
anyone regenerates a document. The live queries supply that reading.

An owner browsing a revision in an editor or on a forge can read the
generated Markdown without building the tools. Gathering the applications
by hand would require searching across the tree. The copies cost us
additional changes and potential merge conflicts. If people seldom use
them, reconsider publishing the copies separately from the ability to
retrieve the declarations together.
