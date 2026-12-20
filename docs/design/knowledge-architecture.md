# Knowledge architecture

A contributor replacing a solution needs to discover which problems it
solves, what others have already established and which conclusions might
change. The organisation of the record determines how much of that
understanding survives the replacement.

| Design question | Where to follow it |
| --- | --- |
| What can a project express and what can another reader recover? | This area |
| How can a contributor recognise, establish and maintain that knowledge? | `design-area@methodology@project-knowledge` |
| How do tools represent, check and deliver it? | `register@model@design`, `register@check@design` and `register@query@design` |

## Reading and maintaining explanations `group:reading-explanations`

### Keep an engineering problem recognisable when its solution changes `##design-subjects`

A decision can cease to apply while the problem that motivated it
remains. When we replaced installed skills, we could account for where
the instructions about checked references went. We still left a reader
able to encounter a reference before learning how to interpret it.
Tracing the fate of each old instruction missed the question that
mattered. What must a newcomer know on first encountering a reference?

Make a **subject** the unit someone can cite and read to understand one
such question. Include the opportunity or difficulty, the response,
why it fits and what could change the judgement. A replacement can then
revise the response while preserving what we learnt about the problem.
If the difficulty came from the old solution itself, reconsider whether
anything still needs to address it.

#### How much belongs in one subject?

Independent arguments can explain different sides of one tradeoff.
The owner observed that splitting on each change of argument encouraged
repetition and chains of references. A search could return just one
side. Keep the explanation together until readers can use its parts
independently. A larger account can still be easy to navigate if the
reader can see its outline.

#### What a title can hide

A search for work on changelog refusals once passed over a title about
the resolver. The reasoning also applied to the writer and checker
explaining the same refusal. The repair made one operation determine
the cause and supply the explanation to both callers. Someone choosing
what to read needed a clue to this wider application.

Require an internal heading so authors can expose distinctions inside
a subject to someone scanning an outline. Leave the titles and order
open. Prescribing a section for alternatives, for example, would invite
an author to invent one even when the important distinction was between
two applications. A heading can expose a premise to a searcher. Only a
reader can judge whether it helps.

### Let the record grow without losing the premises of an explanation `##design-navigation`

Contributors may enter through a map, a direct citation or an assignment
partway through a document. A reader starting at the third subject can
miss a qualification obvious to someone who started at the top. Copying
it into every subject makes it easy to leave one copy wrong.

| Scope | What readers can expect |
| --- | --- |
| Register | A map introducing the collection and directing readers to its areas |
| Area | A document bringing together subjects people approach through a common concern |
| Optional group | A named subdivision within the area |
| Subject | An explanation with the local consequences of any shared premises |
| Internal heading | A landmark within that explanation |

Keep common premises in the closest enclosing introduction that reaches
the intended readers. A citation lookup carries the area and group
introductions. The register opening orients someone approaching the
collection. A premise needed across areas merits its own subject when
a reader must be able to follow it directly. See
`design@query@inventory-before-validation` for what each reader receives.

#### Why make room before the record grows?

The owner observed that agents often keep extending a single file.
Making room for a new area would first require reorganising the old
material, work easily judged outside the task. Begin design in a
directory so adding an area takes a new document and a map entry.
This removes an obstacle to subdivision. A directory can still contain
one unwieldy file.

#### Why give a group a name before anyone cites it?

An author who needs to refer to an unnamed group faces a similar
choice. Amending someone else's record first can make an imprecise
pointer seem more attractive. Give each explicit group an identifier
when it is written. Keep it independent of the containing area so
moving the group within the component preserves references.

Areas and groups share a namespace within the component. Someone
discussing a landmark by name should be able to tell which collection
it denotes. Short names can orient a reader even when they would say
too little about an individual problem. A typed reference distinguishes
a request for a collection from a request for one explanation.
