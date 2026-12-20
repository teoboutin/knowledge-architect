# Knowledge architecture

A contributor replacing a solution needs to discover which problems it
solves, what others have already established and which conclusions might
change. The organisation of the record determines how much of that
understanding survives the replacement.

Design how people and tools can structure, interpret and explore
knowledge together. A reader following a citation needs the same
premises whether arriving through a command, an investigator's brief
or a future graphical view. Keep the reason for delivering those
premises here so a new reader implementation can recover it.

| Question a maintainer brings | Where to follow it |
| --- | --- |
| What does a record mean? What should an exploration reveal? Which distinctions must a tool be able to check? | This area |
| How can contributors recognise knowledge, interpret it in their work and exercise the judgement a check leaves open? | `design-area@methodology@project-knowledge` |
| How do we represent what we read, including incomplete or ambiguous material? | `register@model@design` |
| How does a query select, assemble and present an answer from that representation? | `register@query@design` |
| How are violations detected and reported and repairs offered? | `register@check@design` |

For a choice that spans several rows, keep the problem and its reasoning
together where a replacement would have to answer the same question.
Follow the local consequences into the affected tools and methods.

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
the intended readers. A premise needed across areas merits its own subject
when a reader must be able to follow it directly.

#### What a reader needs when entering partway through

Someone following a citation already has a reason to read one explanation.
Requiring them to open the whole map to find its qualifications makes
even a precise citation an unreliable way to deliver knowledge. Giving
them all the navigation on every lookup makes the explanation harder
to find. An investigator starting midway through an assignment may
also lack the conventions for interpreting the collection. Delivering
those once to a different investigator cannot help this one.

| Starting point | Context to recover |
| --- | --- |
| Discover a register | Its opening, map location and organised inventory, including areas with no subjects yet |
| Follow a subject citation | The enclosing area and group titles and introductions, with a route to the map |
| Receive a portion of the design | The register opening and all applicable area and group introductions once per reader, with a route to the map |

The surroundings qualify the selected explanation. Receiving a group
introduction does not imply an assignment to investigate every subject
in that group. See `design@query@register-partitions` for how the
selection and accompanying material travel together.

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
