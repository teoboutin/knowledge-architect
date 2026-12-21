# Establish or reconsider project foundations

Use this when starting a project, changing direction or examining the
foundations as a whole. For one disputed commitment use the same tests
and owner ruling in the surrounding [discussion](handbook:methods/design.md).
An incomplete record is a starting point. Establish enough for the choices
ahead and identify consequential unknowns.

## Discover the purpose

Ask the owner to describe a person using the project successfully. What
can they do, where, with whom, and why is it worth enabling? Try a case
near a boundary. Which outcomes take priority if they conflict? Ask what
would disappoint the owner even if the proposed features worked.

Classify claims by what a reader can do with them. A single explanation
can contain several kinds of knowledge.

| Kind | Reader's question | Response to contrary evidence |
| --- | --- | --- |
| Goal | What does the owner independently require or want? | Explain the conflict. Obtain the owner's ruling before changing the commitment. |
| Principle | What reasoning should guide similar choices? | Apply it, explain an exception or revise through ordinary design authority. |
| Assumption | Which conditions or expectations do we rely on, and where? | Check applicability and reconsider dependent choices. |
| Grounding | Who observed, reported or inferred what, under which conditions? | Verify at source, qualify, refresh or correct. |
| Design | How does this work, which choices are intentional and why? | Compare current alternatives and consequences within the authority available. |

**Test a proposed goal.** If a better solution served every other purpose
without this property, would the owner still want it? Include the actual
operating cost. A separate service might offer identical search while
adding a second system to maintain. A stated preference can itself be
binding. A reason for wanting something helps readers interpret it.

**Test a boundary.** Would the owner welcome a compatible contribution
extending support without burdening intended uses? Distinguish required
support, cases outside the support promise and cases the owner positively
excludes. Depending on Git today need imply no objection to another
version control system tomorrow.

**Try a different implementation.** A website might help readers navigate
project documentation. Would an interactive viewer serve them better?
Ask whether publication also matters. Preserve both purposes if it does.
Leave rendering open unless the owner independently requires a form.

**Try the reasoning elsewhere.** A principle should tell a reader when
to act, how and why. Test a second application and a counterexample.
Outside its scope, leave it alone. For an exceptional cost, explain the
departure. For repeated exceptions, reconsider its scope. If its premise
fails, revise the reasoning and revisit choices that depended on it.

**Separate expectation from evidence.** Observed short discussions may
justify expecting most to fit one session. Describe what that expectation
allows, how to recover from exceptions and what would undermine future
reliance. A condition required for correctness deserves a stronger warning
than an ordinary case. Keep a premise used by one choice with that choice.

Declare a principle or assumption within the design subject that
explains why the project needs it. In the declaration itself include
enough context to judge when to apply it, even when reading the whole
collection separately. Check that reading with `{{command}} show principles`
or `{{command}} show assumptions`. Edit the source subject and regenerate
the reading copies with `{{command}} generate`.

## Examine the proposed commitments

Give the owner a coherent reading of the whole goal home. Use a short
purpose, optional level-two groups and level-three goal headings ending
in stable slugs. Let a list expose several outcomes where a compressed
sentence could hide one. Include explanations that clarify intent.
Keep separate technical claims traceable to their sources.

Seek [independent examination](handbook:roles/foundations.md) against the
owner's original statements and their context, sibling commitments and
what downstream readers might conclude. For an individual change, focus
on the affected meaning and its interactions. For a redirection, look
across the whole set for lost purposes.

When two readings seem possible, show how they affect what the project
promises or how a contributor would judge a concrete case. Two designs
can both fulfil the same commitment. Try recovering expressed intent, separating
a mechanism or recognizing deliberate discretion. When a real conflict
remains, explain the consequences and ask the owner which commitment to
retain or reopen. Do the same when a binding goal seems harmful or
unachievable. Keep it in force pending a ruling. Work on independent
questions while waiting.

Show the resulting text and its consequential implications together.
Establish what the owner accepts. Faithful editorial improvements can
proceed without another ruling on each phrase. Recheck substantive changes
and interactions. Bring material disagreement or a stalled decision back
to the owner.

Whenever you revisit goals, reread the opening of AGENTS.md. Would
a newcomer form the right idea of the project's purpose, users and
conditions of use? If that understanding has changed, revise the
[project introduction](handbook:references/handbook.md) and check the
regenerated page. Keep the full commitments in the goal home.

Follow incoming references and search for the underlying concept beyond
explicit citations. Reconcile displaced knowledge, affected decisions and
instructions. A newly approved goal can precede its implementation. Make
the gaps visible in issues or a plan. For substantial reconsideration,
retain a short account of context, examination, rulings and where displaced
knowledge went in the branch history.
