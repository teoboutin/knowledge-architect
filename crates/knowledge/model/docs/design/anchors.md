# Model design: Anchors and Components

A citation such as `design@model@anchor-names-unique` contains the name of a
place, here `model`. That name is an **anchor**. It tells the reader whose
knowledge is meant and tells the tools where to look for it.

A **component** is a part of the project with its own design, grounding and
issues. The project root is one, and the others are directories listed in the
manifest. A **location** is a directory that needs to hold some records without
being such a part. Working documents have anchors of their own.

These subjects explain which directories get a name, what each must then carry
and why some arrangements are refused. Where to draw the boundary of a
component is a question for `design@methodology@component-cut-grounds`.

## What can a contributor expect to find in any component? `subject:components-carry-the-same-documents`

A contributor who has worked in one component should be able to start in
another. Each has a README.md that introduces it and a place for its design,
its grounding and its issues. Shared instructions can then say where to look
without knowing the project.

Projects divide their work differently, so the manifest declares which
directories are components. What the word component means is the same for all
of them and is built into the tools.

### A component is a subject of work, not a package

The manifest lists directories. A component needs no Cargo package of its own,
and one that groups others can hold the design they share. This project's
`knowledge` component does so for the checker, the model, the queries and the
methodology. A reader looking for a shared reason goes up to the enclosing
component.

A directory that happens to contain a README.md does not become a component.
Guessing from file names would create obligations nobody chose, and would make
a component vanish without a finding when its README was deleted.

### Why a project cannot remove part of the minimum

If a project could drop a register from the common set, every incomplete
component could be made to pass by declaring what it already had. A passing
check would no longer tell a newcomer what to expect. The owner treats
these registers as what the workflow needs in every component.

The minimum does not depend on workers being configured. The owner expected
that most projects without an agent harness would still have people following
the workflow, and they look for the same knowledge.

A project can add to the set. A register declared for every component extends
it everywhere, and `design@model@a-component-carries-what-a-project-attaches`
describes adding one to chosen components. Enabling changelog checks asks for
a CHANGELOG.md in the crates concerned, as `design@check@changelog-opt-in`
explains.

### What is owed only in some places

The goals belong to the whole project and are kept at the root. So is the
introduction that agents read first, checked under
`design@check@shared-entry`. Version 0.12.0 also expected a CLAUDE.md in each
component. We no longer ask for one, even in an old commit, because a project
removing the old layout would be told to write the file it just deleted.

An empty design register is still introduced by its README. Grounding and
issues can have no directory until the first entry is written.
`design@model@record-migration-window` states what is tolerated while a
project adopts the current record.

- `relies-on` `design@model@nothing-of-a-project-is-compiled-in`

## Why can a directory have records without being a component? `subject:anchors-are-components-and-locations`

Some knowledge belongs to no part of the software. This project keeps issues
about its own agent configuration beside that configuration. Making the
directory a component would oblige it to introduce itself, explain a design
and gather grounding that nobody needs. Listing its issue file as an extra
tracker would let the checker read it, but no citation could name what it
held.

A declared location gives the directory a name and only the registers it
asks for. Its issues are cited like any others, as in
`register@agent-config@issue`.

| | Component | Location |
| --- | --- | --- |
| What it stands for | A part of the project that people work on | A place where certain records are kept |
| What it owes | An introduction and all the common registers | The registers named in its declaration |
| Where the registers live | Below its docs/ directory | Directly below its own directory, or at that directory |

A location's directory is already documentation, so a further docs/ level
would only lengthen the path. `design@model@home-at-the-carrier-path` covers a
register kept at the directory itself.

### Records closest to their subject win

A location can sit inside a component. An issue in that location then belongs
to it and is cited under its name. The same rule makes a component inside
another own its files. It is applied to paths by
`design@check@deepest-anchor-wins`.

### Which directories may be absent

Git keeps no empty directory. A location that holds only issues disappears
from a clone when the last issue closes, and its declaration still says where
the next one goes. An absent directory of this kind is accepted. A component,
or a location that keeps a register in one authored file, has something to
show at all times, so its absence is a finding.

### Working documents bring their own anchors

The tools provide the anchor `plans` for docs/plans/ and one anchor for each
plan directory. The second lets items in several documents of a plan share
one namespace, as `design@model@plan-document-kinds` explains. Neither has to be
declared, because the layout fixes the first and contributors create the
others by starting a plan.

The set of plans therefore depends on the revision. When the tools examine a
commit message, they take the names of plans from that commit. Taking them
from the working tree would accept citations of plans that did not exist yet
or reject those that did.

A location cannot claim the project goals or a plan register, whose places
are already fixed.

- `relies-on` `design@model@an-entity-belongs-to-its-anchor`

## Which arrangements of anchors would misplace a record? `subject:anchor-collisions-refused`

Nesting is ordinary. A component can contain another, or a location, and the
deepest one owns the file. Some declarations leave no such answer, or give an
answer that surprises everyone who reads it. They are refused when the
manifest is read, before the records are judged.

### A mistake in the manifest that looked like broken records

A location was once declared inside the issue directory of a component. The
checker read the location's files as malformed issues of the component and
reported each of them. None of the messages mentioned the declaration that had
caused them all. A contributor following the messages would have edited sound
documents.

The checker now reports the declaration alone. The refused anchor is left out
of the configuration, so it owns nothing and produces no further findings. See
`design@model@a-wrong-declaration-is-a-finding`.

### Arrangements that create this confusion

| Declaration | What would become ambiguous |
| --- | --- |
| Two anchors for the same directory | Neither is deeper, so nothing says which owns a file there |
| An anchor in, or at, the home of another's register | Each file could be an entry of the outer register or belong to the inner anchor |
| An anchor above another's register home, such as a location at a component's docs/ | Being deeper than the component, it would take ownership of the component's own records |

When two declarations conflict, the one closer to the root is kept and the
other is reported. At equal depth a component is kept before a location, and
`plans` before either, since a project cannot change where plans live.

### Components inside locations

This arrangement is also refused. The reason once recorded was that a document
would have two candidate homes. That reason is incomplete, because the deepest
anchor would own the document, as it does when the nesting is reversed. A
project with a real need for it should prompt a fresh look at what the
refusal prevents.

### Attached registers follow the same reasoning

A register attached to a component must have a directory that no other register
of that component uses. The conflict is reported under
`design@model@a-component-carries-what-a-project-attaches`.

- `relies-on` `design@check@deepest-anchor-wins`

## What else could an anchor's name be taken to mean? `subject:anchor-names-unique`

A citation gives one word for the owner. The reader should not have to know
the order in which the tools try its possible meanings. A name is refused when
that word would already mean something else.

### Two places with one name

Components are named by the last segment of their directory. Two directories
called `parser` in different parts of a project would both be `parser`, and a
citation could mean either. One of them has to be renamed.

Qualifying the name with part of its path would allow both. It would lengthen
citations and make them depend on where the component sits, for the benefit of
projects whose names say too little. Two components called `parser` probably
need more specific names for human readers as well. A project unable to choose
its directory names could challenge this judgement.

### Names of kinds

Citations begin with a kind, such as `design` or `path`. Earlier records also
used a short form that began with the anchor. With a component named `design`,
the first word of such a text could be read either way, and the diagnosis
of an old or mistaken citation would be misleading. Names of kinds are
therefore refused for anchors, including registers declared by the project and
kinds kept from older harness support.

This means that adding a register can conflict with an existing component. The
finding appears in the manifest, where both names can be seen.

### Names of plans

A plan's directory supplies its name, and that name is used twice. It
identifies the plan in `plan@plans@<id>` and serves as the anchor of the items
within the plan. In a project with a component called `worktree-pool`, a plan
of the same name would give the word two owners, and the reader of an item
citation could not tell which was meant. Plan names have at least two words
joined by hyphens, which already separates them from most components. They
are also compared with kinds, reserved words and declared anchors.

These names come from the tree rather than the manifest. They are checked
against the revision under examination, and the conflict is reported on the
plan. The contributor who created the directory can rename it, while the
component keeps its established name.

### Which one has to change

For declared anchors, the first in the order given by
`design@model@anchor-collisions-refused` keeps the name. The order makes the
report predictable and says nothing about which name is better. The project
can rename either.

- `relies-on` `design@model@reserved-anchors`

## When should a project add a register to a component? `subject:a-component-carries-what-a-project-attaches`

The common registers cannot anticipate every domain. A game might record the
design of its world, separately from the design of its code. A project declares such a register itself, as
`design@model@what-the-model-represents` allows, and then has to say where it
lives.

The owner set the general rule. Every component carries the registers that
the workflow needs, and a project may add any kind of register to any
component, including the root. An addition brings obligations and removes none.

### Attach it or give it a location

Attach the register when its entries are about the component. The declaration
lists the component, the entries live under its docs/ directory and their
citations carry its name. A reader of the component's work can then find them
under a name they already know.

Use a location when the directory has a meaning of its own, or when it has to
remain outside docs/. A location for each component that needed the register
would add a second name for something already named.

### Why the placement is written with the register

The register's own table carries `components = ["game"]`. Someone asking
where this kind of knowledge can appear finds the whole answer beside its
scope and directory. Listing registers under each component would answer a
different question and would divide the register's description among them.

### What cannot be attached

Attachment applies to registers the project declares for this purpose. The
common ones are already present everywhere, the goals belong to the project as a
whole, and plans have a fixed place.

An unknown component name is reported. So is a directory that another register
of the component occupies, or that would make the whole docs/ directory one
register, since a document there could then belong to two collections.

- `relies-on` `design@model@components-carry-the-same-documents`
- `relies-on` `design@model@registers-are-declared`
