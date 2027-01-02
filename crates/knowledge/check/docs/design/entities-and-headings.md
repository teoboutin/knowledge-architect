# Check design: Entities, ids and headings

A citation can resolve and still create an unwelcome dependency. This area
explains the one place where the checker judges what a document may cite,
and why it leaves the direction of citations free elsewhere. How entries get
their names is explained in `design-area@model@entities-and-headings`.

## Keep goals independent of the designs that serve them `subject:goals-home-cites-only-goals-and-root-homes`

A goal says what the owner wants. Suppose it cites the design that currently
achieves it. When contributors replace that design, the citation breaks and
they have to edit the goal to make the check pass. A technical change has
reached into a statement that belongs to the owner, under
`goal@owners-get-the-project-they-intend`.

The dependency also affects how the goal reads. If a goal points at a
component, readers may take that component for part of the commitment. The
owner might be happy to see it split or replaced as long as the purpose is
met.

Documents in the goals home may therefore cite another goal or a register kept
at the project root, such as `register@goal`. Everything else is
refused, including designs, issues, files, principles and registers of other
components. The rule covers the introduction to the goals as well, since an
owner reads it as part of the same statement.

### Why is this left to the checker?

The syntax of a citation already shows what kind of thing it names, so
finding these citations needs no judgement. Whether a goal's wording depends
on an implementation does need judgement, and it can do so without citing
anything. Removing the mechanical part lets a reviewer give attention to
that. The rule applies in every project under
`design@check@no-switch-turns-off-a-rule`.

### What should the author do with a refused citation?

Usually the goal can state the need in its own words, and the design can
cite the goal. The connection remains available to readers in the direction
that lets the design change.

Removing only the backticks would leave the dependency and hide it from the
check, which `design@knowledge@plain-text-is-no-repair` refuses.
Other findings on the same text must respect this too. The usual advice for
an unanchored path is to add its anchor, and in a goal that would produce
the next refusal. Findings here offer a form the goals home admits or ask
for a rewritten sentence.

A path is judged by this rule without also being resolved, because no
correction to the path would make it acceptable. Other refused citations
can produce a second finding if their target is missing.

### What would reopen this?

The rule rests on goals changing for different reasons than the work that
serves them. A goal that can't be understood without a particular design
would be worth discussing with the owner. It may describe a chosen means
where the project needs an end. A legitimate need to cite evidence for a
commitment would challenge the list of admitted forms instead.

- `relies-on` `design@check@no-switch-turns-off-a-rule`

## Leave the direction of other citations free `subject:no-citation-direction-rule`

A design can cite the failure that motivated it, and the issue about a later
failure can cite the design. Both links help. Someone reading the design
learns what it protects against, and someone investigating the issue finds
the choice it calls into question. A rule that citations flow from goals
through designs down to issues would forbid one of them.

Such a rule was considered. Its benefit would have been a graph without
cycles, which matters only to a tool that groups entries by following
citations transitively in one direction. The search being designed at the
time read them both ways. Against that, a trial count found 287 citations in
this repository and 591 in the first consuming project that would have had
to go, including designs that cited the alternatives they had rejected.

### What does a citation's direction tell a reader?

It shows who wrote the link and nothing about which statement depends on the
other. A tool that needs dependence can use the explicit reliances of
`design@model@a-relies-on-bullet-belongs-to-the-innermost-entry`, whose direction the author chose on purpose.
A tool that computes something needing an acyclic graph would be a reason to
look again at those reliances before restricting ordinary citations.

Goals are the exception, for the separate reason given in
`design@check@goals-home-cites-only-goals-and-root-homes`.
