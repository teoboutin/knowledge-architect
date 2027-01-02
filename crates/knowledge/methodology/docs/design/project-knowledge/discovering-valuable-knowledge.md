# Discovering valuable knowledge

## Recognize what another contributor could miss or have to rediscover `subject:recognise-valuable-knowledge`

### Why discoveries seem obvious afterwards

A contributor who has just solved a problem can read the solution with
the benefit of everything learned along the way. A newcomer sees only
the result. The owner observed sessions overlooking consequential
discoveries while preserving choices as minor as the name of a helper.
Asking for an inventory of decisions makes those small choices easy to
find and can miss discoveries that led to no change at all.

### When can a contributor recognise a discovery?

A correction during discussion makes the gap visible. What did the
owner know that made the earlier reading untenable? A contributor
can also learn something casually, without any disagreement. Which
machines operators share might seem obvious to the owner while
remaining invisible to everyone reading the repository.

A surprise in an investigation offers a similar opening. Capture the difference between
what we noticed and what we could establish while it is still possible
to test competing explanations. A reader who learns only that an import
failed and files were found afterwards might infer that the importer
left them there. An earlier run could explain them too.

What another contributor should inherit is a further judgement. The
questions can arise together and more than once. In particular a designer
can discover a missing premise by trying to explain the choice to the
next contributor. Waiting for a separate recording activity would lose
the opportunity to ask about it while alternatives are still open.

Investigation teaches how to notice these occasions and assess what
the evidence supports. Design draws on the same example to ask what
could change a future choice. A contributor using both chapters can
follow one discovery without reading the same table twice. Investigation
alone must still help someone preserve useful findings when there is
no change to design.

### What a future task can reveal

Start with a future task. What would someone need to notice, understand
or establish to carry it out? Look back at surprises, assumptions the
owner supplied and explanations that took work to assemble. Decide what
understanding to carry forward before choosing its kind and home.
A helper's name is usually plain in the code. What a caller must know
to use it safely may be apparent only to the person who wrote it.

Consider a contributor changing cleanup after Git fails to add a worker
checkout. Discovering that a failing hook can leave a registered worktree
changes how they interpret the failure. Preserve that possibility and
its consequences where they will look for the cleanup contract. They can
then check how it applies to their revision. A test exercising cleanup
when Git created nothing may itself explain the separate behaviour it
protects. Both cases warrant attention even though only one may need
additional prose. See `design@worktree-pool@take-resets-slot` for the
distinction between a failed creation and a released slot.

### Why give examples of value without an admission test?

A future task gives the writer a way to look for missing understanding.
It discriminates poorly as an admission rule. In a historical exercise
four readers applied such a test to 178 recorded decisions. Almost any
decision could govern future work under a broad reading. A narrow one
admitted almost nothing. See
`grounding@methodology@counts-on-the-old-rules-for-decisions`.

Part of the second result came from a rule we have since changed. Designs
awaiting implementation then had to stay in plans, which left the narrow
reading little to admit. An agreed design can now precede its
implementation. The readers would still have had to choose between the
two readings, and that choice decided the outcome.

An explanation can help a later reader in several ways.
Recognition and orientation can matter even before a reader knows
which choice to question. Understanding and judgement can help them
interpret an unfamiliar tradeoff. Reuse saves repeated investigation.
Challenge lets them revisit the grounds when circumstances change.
One well placed explanation may do all of this. Use the distinctions to
improve what a reader can recover. Requiring one example per benefit
would invite writers to invent applications or duplicate the account.

### A discovery beyond the immediate question

Bound the investigation by the question that justified it. When the
work also establishes something useful for another purpose, judge the
discovery on its own merits. A survey of an external tool can uncover
a costly detail about another operation. Someone working on that
operation later could use the observation and its limits even if no
change to it is planned today. See `design@knowledge@preserving-understanding`
for the cost of making every reader establish the same fact again.

### What independent review adds

A reviewer who reconstructs the explanation has evidence about the work
it took. Ask which clues made the problem visible and which steps a later
reader could avoid. Even a correct implementation can benefit from an
explanation established during review.

## What else needs attention when a passage changes? `subject:maintaining-affected-knowledge`

### A reference can survive the loss of its premise

Changing a commitment into advice can leave the original identifier
and every incoming reference intact. Even a reader who checks that
the two passages concern the same task may miss the lost commitment.
In this project a principle about dividing work between tools and
agents was used to justify an obligation to ship a command. The
obligation came from an earlier goal. See the change “Adopt the revised
foundations and reconnect dependent decisions” and its parent.

A tool can help a contributor find the passages to read. A rewrite
can also eliminate the occasion to see those passages at all. Make
checking the consequences a responsibility from the start of the
recording method, before an author may have discarded the original
passage or its identity.

### The technique is taught where the change is thought out

Who relies on a statement, and whether the record or the software is wrong, decides what to change. Someone who asks it first when they write the record asks too late. So Investigate teaches it, and Design asks what should survive. In the investigator's judgement, 53 of the
67 false statements in `grounding@knowledge@what-a-change-makes-false` could have been noticed while investigating or implementing. Every contributor reads those methods before a change, so the move takes the technique from nobody.

Record keeps what can only be done on the text or once the result is known. The author compares the two versions, reads the entry again as a whole, renames what would mislead, and looks for statuses that the result ended, which were 12 of the 67. They stand with the rules for a new entry, since a changed one
has to meet the same. A chapter of its own on changing entries would have parted rules for one and the same text.

### Look at the page itself first

Authors look for consequences elsewhere and miss them beside the edit. Of 67 statements that reviewers found false in `grounding@knowledge@what-a-change-makes-false`,
24 stood in a file that the author had edited, 6 of them in the same entry. Reading the page again needs no tool. For a long file it costs more than
it is likely to bring, so there the method asks for the entry.

A statement in passing about another part is the kind that goes false unnoticed. A citation lets whoever changes that part find it. The reviewer reads the citing sentences again, since 35 of the 67 were linked
and stood uncorrected.

### Follow the inference

Compare the conclusions warranted by the two accounts. If the change
affects what a caller can assume, follow that assumption into the code,
tests and other arguments, even outside the component. A correction
of spelling may leave the meaning clear without further investigation.
A change of authority may require finding uses that never cited the
source. A requirement to edit every citing passage would obscure this
distinction. See `design@knowledge@citation-purpose` for other reasons
to keep a link.

### When authors can identify the dependence

While forming an argument an author knows which part of a source
made a difference. Asked later to classify citations, even the author
might infer a different premise from the same conclusion. Introduce
`design@knowledge@direct-reliance` at the point of reasoning. Use the
declared applications in `design@query@reverse-lookup` to help the
next contributor start investigating.

Retiring a component can remove both the destination and the route
back to its uses. Fixing every dangling citation by deletion can
leave an unsupported promise indistinguishable from one whose
justification moved. Ask what survives before losing that route.

## Preserve the reasoning that actually informed a choice `subject:grounds-for-a-choice`

### How a plausible reason can mislead

The owner reports a particular risk when implementation settles a choice
left open in discussion. Asked afterwards for an argument, a contributor
can supply the first plausible one. The next reader may infer that someone
examined competing options and ruled them out. They may keep a weak
solution or reverse a sound one when that invented premise changes.

For example, suppose other programs can call a library without going
through its command line. That explains why invalid inputs need attention
beyond the parser. It leaves open whether the library should make invalid
combinations unrepresentable or reject them at run time. Evidence for the
first conclusion cannot settle the second. The premise needs checking too.
Here we had written it for our own library, and nobody could name such a
program. See `design@knowledge-architect@an-invalid-invocation-is-refused-while-parsing`.

### What an approval establishes

An owner may agree to try an approach while remaining unconvinced by
the proposed explanation. Recording that explanation as the owner's
preference can discourage reconsideration. Compare an attribution
with the question as well as the reply. A short answer can depend
entirely on the conditions in the question.

In this project a paraphrase turned an objection to reporting small
additions into an account of what the owner had observed across
sessions. The correction at d203dbcbc restores the request to look
for omissions. The distinction matters to someone deciding whether
the practical effect of reporting those additions is already known.

### Distinguishing original grounds from a new justification

Capture what mattered while the choice is open. Distinguish an examined
tradeoff, a weight that the owner gives to one side, a tie and a question nobody considered.
Challenge a consequential choice made during implementation. If the
original grounds are unknown, explain what supports the choice today
and what remains uncertain. A plausible new argument can justify
retaining it today without establishing why it was first made.

### A sound reason leaves the status of the choice open

A convincing argument can describe behaviour nobody has agreed to or
behaviour nobody has built. Its reader needs to know which. While an
option is under discussion, keep its reasons in the plan with the
alternatives. Once the project agrees, the design can enter the record
while the people who weighed it can still explain it. Say what the
software does today and mark what is missing, as in
`design@knowledge@design-ahead-of-implementation`. Waiting for the
implementation risks losing the reasons with an abandoned plan.

An account that conflicts with the implementation raises a different
question. Investigate which side needs correction. A project that agrees
to repair an old failure has still found a defect.
