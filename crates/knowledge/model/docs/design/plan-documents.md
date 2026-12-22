# Model design: Plan documents

A plan is a directory under docs/plans. Its participants write a
README.md and any further Markdown documents. A material/ directory
beside that README can hold evidence they want to preserve. For what
a plan should contain and when it can retire see
`design@methodology@plan-lifetime` and `design@methodology@retiring-plans`.

## How can another contributor discover work in progress? `subject:plan-register`

Two sessions can design conflicting changes without either knowing
about the other. When plans were unchecked prose, a decision that nobody
had built yet appeared in no listing, and nothing told another branch
that it existed. Treat a plan as an entry with an identity and a title,
so it can be listed, cited and missed when it leaves.

### Keep one identity while the work changes size

A short proposal can grow into a refactor spanning several components.
We used to distinguish a specification for one branch from a milestone
coordinating several. The choice asked authors to predict how the work
would divide. Reclassifying it later changed its location, references
and obligations without changing what a reader needed to learn. The owner
found that binary choice unsuited to much of the work, whose division
into branches and steps cannot always be known in advance.

One kind of plan serves both. When the execution needs separate
documents, they sit beside the same README. The team can still talk
about milestones and slices without the tool having to know.

### Show the whole set in one listing

A reader looking for work to continue should not need to guess how its
authors expected to divide it. The inventory gives the identifier and
title of every plan. It reads nothing else, so a title has to tell
a newcomer what the undertaking is about.

### Structure ends where discovery and citation are served

Plans once owed eighteen sections in a fixed order. Their presence gave
no assurance that another contributor could carry out the work, and
authors had to fit each subject to a heading chosen in advance. The
checker now establishes what listing and citing a plan require. Whether
it asks the right questions and reflects the discussion takes a reader.

A plan is also no longer the only place to learn of an unbuilt decision.
An agreed design can enter the record with its gap marked, as in
`design@knowledge@design-ahead-of-implementation`. The plan remains
the account of an undertaking, including the order of the work and the
questions still open.

## Why do plans always live in docs/plans at the root? `subject:plans-dir-fixed`

A session starting in an unfamiliar project may need to resume a plan
before it knows how to query anything. The handbook can tell it the
exact path. If each project chose its own, the instruction would need
a lookup, or the location would have to be substituted wherever the
handbook mentions it.

The cost falls on a project whose plans live elsewhere. It moves them
once at adoption. The location is a convention of the tool and says
nothing about any one project, so it stays compatible with
`design@model@nothing-of-a-project-is-compiled-in`.

### Most undertakings cross components

A plan placed in one component would be hard to find from the others
it changes. Our own work on plan layout touched three components
and the first release touched them all. One directory at the root gives
every reader the same place to look.

The owner reports two related observations. So many plans should never
be open at once that dividing the directory would help. Plans also tend
to invalidate each other when one is designed before another is
implemented, and a common listing makes the neighbours visible.

A project with many independent long-running efforts could challenge the
first observation. Dividing the directory would then have a price. A
citation names the anchor holding the plan, so callers of each plan that
moved would need repair. Citations of headings inside a plan would survive,
since they name the plan itself.

## What may authors arrange freely inside a plan? `subject:plan-document-directory`

A plan for a small repair can be one page. Another needs an architecture
sketch, a migration account and a report on each stage. Require a titled
README.md at the root of the plan and leave the rest to its authors,
at any depth.

### The README shows where the work stands

Someone taking over needs to know what remains. Under an older layout
they had to compare a milestone with its live slices and its completed
ones. The README now introduces the work and keeps a short account
of progress, revised as it advances. Earlier versions stay in Git.

### Lead readers to the other documents

The inventory and the check read the README alone. A nested document
that nobody links passes unnoticed, and a contributor resuming the work
may never learn of it. Link each document from the place where a reader
would want it. The freedom to add an exploratory note without maintaining
a map has this cost.

### Give any other file a stated purpose

A CSV file or a diagram beside the documents could be current input
or a leftover, and no check reads it. Refuse such a file outside material/.
Placing it there says that it is supporting evidence.

## Which files establish that a plan exists? `subject:plan-model-first-class`

A contributor may save a survey under a new plan directory before
writing its README. Accepting the directory as a plan would hide the
missing introduction. Ignoring it would expose the survey to citation
checks, where its quotations could pass for definitions of this project.

### Share the rule for discovering plans across readers

An immediate child of docs/plans holding a README.md file is a candidate.
The same discovery in `path@model@src/entity.rs` serves the layout check
and the construction of plan anchors. An earlier version read the layout
separately in three places, and no test compared them. The anchors are
taken from the listing of the tree under inspection, so an old commit
is judged against the plans it held.

### Keep unusable candidates visible for repair

A candidate whose name is invalid or already taken becomes no anchor.
Keep it, so the finding can address the name. Reporting each heading
inside it as misplaced would send the author to repair the wrong thing.
The layout check also reports a directory that has no README and could
never become a candidate.

Material is recognised by its position even while the README is missing.
See `design@model@a-harvested-slice-is-frozen` for what that protects.

## What does the name of a plan identify? `subject:plan-document-kinds`

Before retiring a plan someone has to find everything that relies on it.
If its README could be cited by path, by kind and through its component,
each lookup would miss the uses written another way. Use
`plan@plans@<id>` for the whole undertaking. Its reading starts at the
README.

### Reorganising documents leaves citations alone

The directory name also serves as the anchor of the named headings
in the plan, as in `item@<plan>@<slug>`. Every authored document shares
it, whatever its depth. A heading keeps its citation when it moves from
the README into a nested document. If each subdirectory had a namespace
of its own, moving a heading would change its citation, and the
subdirectories of two plans could compete for one name.

The name has to be free of other meanings for this to work. See
`design@model@a-placed-name-reads-as-nothing-else`.

### Where a plan can be cited

Any document can cite a whole plan except the goals home. Goals should
not depend on work that will retire, as explained in
`design@check@goals-home-cites-only-goals-and-root-homes`. When the plan
leaves, its citations dangle and each caller gets another look.

### Citations from the older layouts

A reference using one of the retired kinds, such as `spec` or
`thread`, could mean a standalone document, a step of a milestone or an
argument in a deliberation. The checker reports it and cannot choose
the replacement. Decide which part of the continuing work each reader
needs. The migration setting never makes the old kinds resolve, for the
reasons in `design@model@record-migration-window`.

## When does part of a plan deserve its own citation? `subject:plan-item-scope`

The plan for our project foundations depended on successive stages
of a separate plan for agent operations. Its sequence table named four of them
in turn. Citing the other plan as a whole would have lost the order.

### Name a heading when a reader needs to reach it

Any heading of an authored document can end in a backticked double-hash
slug, which defines an item of that plan. Names are optional, and they
must be unique within the plan. An earlier layout required an identifier
on every thread and argument and took its category from the section
holding it. Authors spent effort naming passages that nobody cited and
fitting their purpose to the list.

The form is the same in every project and needs no declaration. The
handbook teaches it once. If a project could redefine it, a copied
example might mean something else there.

### Another plan can depend on one stage of this one

Allow a plan to cite the items of another. We first refused this. The
owner's concern was timing, since retiring one plan would force a detailed
redesign of the other at a moment that might suit nobody. That cost
is real, because the citation dangles when its target leaves. We accept
it where the order of work depends on the distinction.

Before retiring an item, inspect the plans that cite it and establish
whether their premise still holds. Any redesign can wait for the people
carrying that work. See `design@methodology@retiring-plans`.

### Everything else cites the undertaking

An item reference from outside the plans is refused, including one in
a commit message. Its repair names the whole plan. Plans leave, and
a maintained explanation should not rest on their interior. Move
lasting knowledge into the record and cite it there.

A writer can still mention an item as `#<slug>` in plain text. Nothing
reads that form, so a reverse lookup misses the use. See
`issue@check@a-plain-hash-item-name-is-read-by-nothing`.

## How can a plan keep evidence as it was observed? `subject:a-harvested-slice-is-frozen`

A survey may quote another project's conventions, broken links included.
Turning it into a maintained finding takes care that the work may not
have time for yet. Judging the raw survey by today's rules would ask
someone to change what was observed until it passed.

### Material keeps its place and loses its voice

Files of any kind can go in the material/ directory at the root of a plan.
They stay in the listing, so a link to one is checked. Their contents
stay out of the walk and define nothing, in the checkout, the index and
a commit alike.

An older layout set completed work aside in a directory called harvested/,
which gave this subject its identifier. Its files were exempt from most
checks and still supplied definitions. An obsolete document could collide
with a new heading or make a current reference look valid. That directory name
has no special meaning now.

### The position is what counts

Only material/ directly under the plan is recognised. A nested one is
ordinary space for authored documents, so a survey saved there is read
as part of the plan. Subject registers recognise the name at every
depth. We have no recorded reason for the difference. A contributor who
learnt the convention from a design area could be caught by it.

### Carry the conclusion into a current document

A document of the plan can link into its material. State there the
conclusion and the qualifications that the work relies on, and cite that
account from another plan. A later reader can then judge
whether the evidence still applies without treating the old report
as guidance.
