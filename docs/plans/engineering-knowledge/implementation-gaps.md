# Let a design guide work before its implementation catches up

## Assignment

Implement the decisions in [the design discussion](recording.md#can-an-agreed-design-precede-implementation-open-after-q1331)
through Q1357. This page settles the scope for a separate implementation
branch. The earlier combined tags in [the outline trial](recording-navigation.md)
are historical examples. Keep the parent plan open.

A contributor may need an agreed direction to design a new operation
while another contributor needs to know what an existing operation
actually does. Requiring design to wait for implementation deprives the
first reader of the agreement. Stating only the agreement misleads the
second. Give both readers an accurate account in one subject.

| Question | What the answer establishes |
| --- | --- |
| What did the project decide? | The direction future work should respect. A proposal still under discussion can stay in a plan. |
| What can a caller use now? | Which behaviours exist today and where the agreed change still has to take effect. |
| Has someone undertaken the work? | A separate work commitment, if any. An accepted difference implies no priority, deadline, plan or issue. |

An agreed design can land first. Make marking a deliberate difference
an essential responsibility when recording it, even for an entirely
unbuilt solution. Explain both present behaviour and what remains.
Narrow the explanation as work lands. When retiring a mark, revisit
the affected knowledge and distinguish fulfilment from a changed decision.

A retrospective discovery that software failed an existing expectation
calls for defect investigation. Agreeing on a repair does not turn it
into an intentional gap. A prospective rule that leaves earlier work
acceptable creates no debt by itself. Absence of a mark proves nothing
about completeness.

## Heading model and diagnostics

Represent each design heading as ordinary, a principle, an assumption,
a warning or an implementation gap. Use the existing declaration syntax
at level three. Accept one trailing marker at most. The optional design
tags are `tag:warning` and `tag:implementation-gap`. Keep headings free
within the existing depth. A child has its own meaning. A declaration's
extent includes its subsections up to the next sibling or end.

Use mutually exclusive typed alternatives for valid headings. Preserve
malformed input as needed for diagnosis. Reject combinations in either
order, repetitions, unknown tags and misplaced declarations with useful
repairs. To qualify a principle or assumption, put the qualification in
a separate heading inside it. This keeps both purposes clear in outlines
and preserves the qualification in individual and generated readings
which reconstruct the declaration title and copy its body.

Remove `tag:alternative`. Direct authors to keep consequential comparisons
under ordinary headings alongside the decision. A reader reconsidering
a choice already has a reason to open the subject. No live heading here
uses the tag. Preserve the broader criterion in knowledge architecture.
Introduce a classification when independent discovery or another concrete
mechanical operation benefits from distinguishing it. The importance of
an explanation alone cannot establish that need.

## Selection and delivery

Extend `cargo klarch show`. Examples of the agreed interface

| Reference | Options |
| --- | --- |
| `register@*@design` | `--tag implementation-gap` |
| `register@methodology@design` | `--tag warning` |
| `design-area@knowledge@project-knowledge` | `--tag implementation-gap --bodies` |

Select by heading within the requested design scope, including nested
areas. Give a compact outline with component, complete subject citation
and matching headings in context. With bodies give each matching subject
once in authored order with its usual introductory context. Preserve
existing unfiltered queries. Reject unsupported selections clearly.
Use the normal validity checks for these records. A wider redesign of
exploration preconditions is separate work.

When delivering complete subjects through lookup or investigation
partitions, include the citation and gap headings of each explicitly
declared direct premise that carries a gap. Apply the same rule to a
declaration opened alone using only its own reliance statements. When
the target is a subject, inspect the entire subject. When it is a
principle or assumption, inspect only its extent. Keep sources clear
when multiple arguments use a premise. Keep existing grounding
applicability indications intact.

The reader judges whether the missing behaviour affects this use.
A mention, an indirect dependency or a warning alone brings no gap
indication. A dependent subject never enters an inventory solely by
relying on a marked subject. Do not infer completion or propagate status.

Share pure selection logic and a typed intermediate representation of
qualifications. Render separately for the consuming operations. Reuse
the model's identities and extents. Keep command parsing and output
formatting out of the decision about which headings apply.

## Deliver the change

Exercise the real case of `principle@validate-before-exploration` and
the existing operations it qualifies. Check today's behaviour before
marking the difference. Keep the issue for the wider validation work.
Do not attempt a general record migration.

Update affected durable explanations, public documentation and handbook
sources and regenerate their outputs. Teach investigation when the
inventory helps with planning, roadmaps, audit or release preparation.
Ordinary work can start with the relevant subjects. Reviewers should
ask whether a new difference was knowingly accepted, whether a caller
can tell what works, whether partial progress narrowed the mark and
whether a disappearing limitation was resolved, reconsidered or lost.
Leave automated revision comparison to `issue@query@warning-outline-for-review`.

Check representative valid and invalid records, scope boundaries,
nested matches, multiple matches in one subject, independent readings,
shared premises and exclusions. Verify actual command output and generated
copies as well as the selection logic. Run relevant project checks.
Commit coherent steps on the assigned branch. Report evidence, remaining
uncertainty and any conflict requiring a design decision. Independent
review and integration are coordinated by the parent session.
