# Project knowledge

A contributor replacing a solution needs to discover which problems it
solves, what others have already established and which conclusions might
change. The organisation of the record determines how much of that
understanding survives the replacement.

Design how people and tools can structure, interpret and explore
knowledge together. A reader following a citation needs the same
premises whether arriving through a command, an investigator's brief
or a future graphical view. Keep the reason for delivering those
premises here so a new reader implementation can recover it.

Consider four perspectives on a design. A single problem can involve
all four. Keep the explanation together when separating them would
hide why a distinction matters.

| Perspective | Question | Example |
| --- | --- | --- |
| Semantics | What does the author assert? | A warning identifies an observation that could overturn a premise. |
| Organisation | Where can a reader find it in context? | The warning belongs inside the subject it qualifies. |
| Exploration | What should a reader recover from an operation? | A warning search should identify the matched heading and lead to the whole explanation. |
| Integrity | What must be checked mechanically, why, and what judgement remains? | An unknown tag can silently defeat selection. Checking the spelling cannot establish whether the risk is credible. |

Keep the design of an exploration algorithm here when the choice affects
what readers can infer from the answer. For example, following only
declared dependencies answers a different question from following every
citation. An optimisation that preserves the answer can be explained
with the implementation. Likewise, keep the reason a property needs
mechanical enforcement here even if several tools could enforce it.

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

#### What establishes reading order?

If mentioning an area made it a navigation entry, a suggestion to
consult that area in the opening could silently cut off later premises,
move the area ahead of its neighbours and disguise its absence from
the map. The same citation can legitimately occur many times in prose.

Give placement a distinct meaning. Begin one bullet per area with its
typed citation. These bullets establish the order. The first such row
or level-two heading ends the opening. A second row leaves readers
guessing which position the author intended. Check for both omissions
and duplicates against the actual areas. Fenced examples demonstrate
the form without declaring an order.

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

### What can a reader infer from the absence of a match? `##explicit-knowledge`

A reader looking for a warning might find a heading about a migration
that lost citations. The same words could introduce a historical account,
a condition worth monitoring today, or both. Searching the words can
find candidates. To select a meaning reliably, give authors a way to
declare it.

#### When readers need every item

A contributor assigning design subjects to investigators expects the
selection to include even a subject whose author forgot to identify it.
Recognise the subject by its heading level independently of its slug.
Otherwise the same omission could hide it from the inventory and the
check intended to catch it. Keep the observed subject visible for repair.
Require an unambiguous identity before using it to assign work. See
`design@model@an-entry-is-a-heading-at-the-register-level` and
`design@query@register-partitions`.

#### When authors choose what to signal

An author can mark an internal heading as a warning or an alternative.
A warning calls attention to a sign that could undermine the design even
when ordinary checks succeed. An alternative helps someone reopening a
choice find a competing approach and the grounds for deciding between
them. A reader can use either distinction without requiring every subject
to contain both kinds of reasoning.

Use a controlled vocabulary so authors and tools can agree on the
question a tag answers. An unrecognised spelling would otherwise look
like an absence. Each heading carries its own declarations. A parent can
give a match context without classifying every child the same way.

Select by the marked heading, read and cite by subject. Show which
headings matched and return the explanation once even when several
match. This keeps the premises and qualifications available and lets
authors reorganise the explanation without breaking citations. An empty
selection can establish at most that no matching declaration was found
in the material examined. A design may still carry an unrecognised risk.

#### Why check the declaration?

Asking every successive reader to notice a malformed declaration
defeats the purpose of relying on selection. A reviewer given only
matching subjects may never see the author’s attempt. Check the form
where the record is written. When reserved syntax makes an attempted
declaration recognisable in a position where it has no effect, point
the author to that site. A tag before a heading title, for example,
can look convincing to a reader while going missing from every search.
Ordinary prose can still discuss the syntax. Leave the significance of the observation,
the soundness of the argument and the possibility of missing knowledge
to readers able to investigate them. See `design@check@meaning-of-a-pass`
for the scope of a check.

## Interpreting connections `group:connections`

### Which arguments depend on a premise? `##direct-reliance`

A contributor who changes a premise needs to know which arguments to
examine again. Following every incoming citation brings in examples,
comparisons and navigation too. Ignoring citations because many are
incidental risks overlooking the argument that needs attention.

A stratified sample reported in the scoped record search discussion
at 6c4ac13c5 classified 46% of 80 citations between design entries here
and 50% of 50 in Thaum as expressing reliance. The investigators judged
only 35% and 34% respectively to be firm cases. These judgements about
older records illustrate the ambiguity a reader faces when inferring
a relationship from prose.

#### What the author can tell the reader

Declare direct reliance when an argument uses a premise whose loss
would require reconsidering that argument. The same conclusion may
still follow from the remaining grounds. A reference to a related
implementation or a comparison with an alternative conveys less than
this declaration. A short explanation can identify which part of
a broader account matters.

A design can rely on an operating assumption. An assumption can itself
depend on an implemented design. For example, expecting two callers
to agree may depend on their sharing a computation. A principle can
also lose its justification when a premise changes. Each step is a
separate claim. If a reader follows two steps, they have found a reason
to investigate whether the effect propagates.

#### What the model can tell us about a connection

| Connection | Question it answers | Example |
| --- | --- | --- |
| Containment | Where can I read this in context? | A design subject belongs to an area. |
| Citation | Where does the author direct my attention? | A comparison points to another subject that took a different approach. |
| Semantic relationship | What does the author assert about the two entries? | The argument for one subject relies on a premise in another. |

The distinctions matter when finding the consequences of change.
Moving text can change its surroundings while preserving what the author
claims. A citation in a comparison can remain useful even if the other
approach changes completely. Treating every pointer as reliance leaves
the reader to rediscover which arguments actually need reconsideration.

#### What to look for in each direction

From the dependent entry, follow the declaration to question its
premise. From the premise, inspect declared uses to see how contributors
have applied it and which conclusions may need revision. A new use can
fall within the same reasoning even if no previous application resembles
it. A missing declaration cannot establish independence.

A declaration is already a citation. Requiring a second mention in prose
can repeat the pointer without explaining the reasoning. Check whether
the reader can recognise the connection and explain it where needed.
The model's reading of the current form is in `design@model@relies-on-list`.

#### When the route leads back to the starting point

A cycle is a reason to question how the account was written. Try stating
the problem and the argument for the solution without the division into
entries. If the parts answer one question together, separating them may
have forced each to borrow its justification from the other. Keep the
reasoning together. If the parts address independent problems, ask in
each direction which premise would be lost. One direction might only
point to an application of the other.

A cycle alone cannot decide this. Two independently useful arrangements
can each need reconsideration if the other changes. The author still
owes the reader grounds for the arrangements beyond their mutual fit.
