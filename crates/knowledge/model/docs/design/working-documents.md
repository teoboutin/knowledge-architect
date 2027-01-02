# Model design: Working documents

A working document accompanies an undertaking from its first questions
to the end of the work. It is a directory under docs/work/. Its
participants write a README.md and any further Markdown documents. A
material/ directory beside that README can hold evidence they want to
preserve. For what a working document should contain and when it can
retire see `design@methodology@one-status-cannot-describe-a-whole-plan` and
`design@methodology@retiring-plans`.

A plan is one thing a working document can hold. An assessment often
starts with a question and ends with a plan, in the same document. The
directory is therefore named after the work. The identifiers of
the subjects below say `plan`, since the directory was docs/plans/ up to version 0.12.

## How can another contributor discover work in progress? `subject:work-in-progress-can-be-listed-and-cited`

Two sessions can design conflicting changes without either knowing
about the other. In a plan that is unchecked prose, a decision that nobody
has built yet appears in no listing, and nothing tells another branch
that it exists. Treat a working document as an entry with an identity
and a title, so it can be listed, cited and missed when it leaves.

### Keep one identity while the work changes size

A short proposal can grow into a refactor spanning several components.
One kind of working document serves both. Telling a specification for one branch from a milestone
coordinating several would ask authors to predict how the work
will divide, and that cannot always be known in advance. Reclassifying it later changes its location, references
and obligations without changing what a reader needs to learn. The owner
found that binary choice, which version 0.12 asked for, unsuited to much of the work. When the execution needs separate
documents, they sit beside the same README. The team can still talk
about milestones and slices without the tool having to know. Nor does a
document declare whether it is a survey, an assessment or a plan. The
owner wants to keep the organisation inside free, and where a document started says little about what a reader will need from it later.

### Show the whole set in one listing

A reader looking for work to continue should not need to guess how its
authors expected to divide it. The inventory gives the identifier and
title of every working document. It reads nothing else, so a title has to tell
a newcomer what the undertaking is about.

### Structure ends where discovery and citation are served

The checker establishes what listing and citing a document require. Whether
it asks the right questions and reflects the discussion takes a reader. Required sections do not replace one. When our plans owed eighteen in a fixed order, their presence gave
no assurance that another contributor could carry out the work, and
authors had to fit each subject to a heading chosen in advance.

A working document is not the only place to learn of an unbuilt decision.
An agreed design can enter the record with its gap marked, as in
`design@knowledge@design-ahead-of-implementation`. The working document
remains the account of an undertaking, including the order of the work and the
questions still open.

## Why do working documents always live in docs/work at the root? `subject:working-documents-live-in-docs-work`

A session starting in an unfamiliar project may need to resume some work
before it knows how to query anything. The handbook can tell it the
exact path. If each project chose its own, the instruction would need
a lookup, or the location would have to be substituted wherever the
handbook mentions it.

The cost falls on a project whose documents live elsewhere. It moves them
once at adoption. The location is a convention of the tool and says
nothing about any one project, so it stays compatible with
`design@model@nothing-of-a-project-is-compiled-in`.

### Only the root's directory is claimed

`work` is an ordinary word, and a component may already have a docs/work/
of its own. The tools read the one at the root and leave the others alone.
A register that a project declares cannot share the root's directory,
because each entry would then belong to two registers.

### Tell a project that its documents were left behind

Version 0.12.0 kept working documents in docs/plans/. A project that
upgrades would find them missing from the listing, and hundreds of
citations would fail without saying why. The checker therefore reports
the old directory once, with the new place and the new citations, before
it judges anything that depends on them. It recognises the directory by the
layout of that version, a subdirectory with a README.md or one called specs
or milestones. A project may use the name docs/plans/ for something else, such as
the floors of a building. Declaring a location there, or leaving it out of the
walk, ends the report.

### Most undertakings cross components

A document placed in one component would be hard to find from the others
it changes. Our own work on this layout touched three components
and the first release touched them all. One directory at the root gives
every reader the same place to look.

The owner reports two related observations, made about plans. So many should never
be open at once that dividing the directory would help. Plans also tend
to invalidate each other when one is designed before another is
implemented, and a common listing makes the neighbours visible.

A project with many independent long-running efforts could challenge the
first observation. Citations would then have to say which directory they
mean, so callers of each document that moved would need repair.

## What may authors arrange freely inside a working document? `subject:a-working-document-owes-only-a-readme`

A working document for a small repair can be one page. Another needs an architecture
sketch, a migration account and a report on each stage. Require a titled
README.md at the root of its directory and leave the rest to its authors,
at any depth.

### The README shows where the work stands

Someone taking over needs to know what remains, without comparing the parts that are done with those that are not. The README introduces the work and keeps a short account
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

## Which files establish that a working document exists? `subject:readme-establishes-a-working-document`

A contributor may save a survey under a new directory before
writing its README. Accepting it as a working document would hide the
missing introduction. Ignoring it would expose the survey to citation
checks, where its quotations could pass for definitions of this project.

### Share the rule for discovering documents across readers

An immediate child of docs/work/ holding a README.md file is a candidate.
The same discovery in `path@model@src/entity.rs` serves the layout check
and the construction of their anchors. If each read the layout by itself they could disagree on what a document is. Three places once did here, and no test compared them. The anchors are
taken from the listing of the tree under inspection, so an old commit
is judged against the documents it held.

### Keep unusable candidates visible for repair

A candidate whose name no citation can spell becomes no anchor.
Keep it, so the finding can address the name. Reporting each heading
inside it as misplaced would send the author to repair the wrong thing.
The layout check also reports a directory that has no README and could
never become a candidate.

Material is recognised by its position even while the README is missing.
See `design@model@material-is-not-checked-and-defines-nothing` for what that protects.

## What does the name of a working document identify? `subject:one-identifier-for-a-whole-undertaking`

Before retiring a document someone has to find everything that relies on it.
If its README could be cited by path, by kind and through its component,
each lookup would miss the uses written another way. Use
`work@<id>` for the whole undertaking and `register@work` for the list of
them. The reading of an undertaking starts at its README.

### The same form as a goal

Working documents belong to the project as a whole, as goals do. Both are
cited with a word and an identifier, `goal@<id>` and `work@<id>`, and listed
with `register@goal` and `register@work`. They share a
form because neither belongs to a component. A reader who knows one can also
guess the other. An anchor between the two would repeat the word and tell the
reader nothing.

### Reorganising documents leaves citations alone

A named heading is cited as `work@<id>@<slug>`, which continues the citation
of its document. Every authored document of the undertaking shares the
identifier, whatever its depth. A heading keeps its citation when it moves from
the README into a nested document. If each subdirectory had a namespace
of its own, moving a heading would change its citation, and the
subdirectories of two undertakings could compete for one name.

Someone who searches the text for `work@<id>` finds the citations of the
document and those of its headings together. `klarch show` lists both for the
same reason. Whoever retires the document needs to visit them all.

### Where a working document can be cited

Any document can cite a whole undertaking except the goals home. Goals should
not depend on work that will retire, as explained in
`design@check@goals-home-cites-only-goals-and-root-homes`. When the document
leaves, its citations dangle and each caller gets another look.

### Citations from the older layouts

A reference using one of the retired kinds, such as `spec` or
`thread`, could mean a standalone document, a step of a milestone or an
argument in a deliberation. The checker reports it, names the present forms
and cannot choose the replacement. Decide which part of the continuing work
each reader needs. A project may declare a register of its own under one of these
words, and the word then means that register. A citation under the old
anchor `plans` is reported the same way until a project uses the name for
something else.

## When does part of a working document deserve its own citation? `subject:work-headings-are-cited-only-by-working-documents`

The plan for our project foundations depended on successive stages
of a separate plan for agent operations. Its sequence table named four of them
in turn. Citing the other plan as a whole would have lost the order.

### Name a heading when a reader needs to reach it

Any heading of an authored document can end in a backticked double-hash
slug. Names are optional, and they must be unique within the working
document. When we required an identifier
on every thread and argument, and took its category from the section
holding it, authors spent effort naming passages that nobody cited and
fitting their purpose to the list.

The form is the same in every project and needs no declaration. The
handbook teaches it once. If a project could redefine it, a copied
example might mean something else there.

### Another undertaking can depend on one stage of this one

Allow a working document to cite the headings of another. The citation dangles when its target leaves, so
retiring one plan can force a detailed
redesign of the other at a moment that suits nobody. The owner raised this concern. We accept the cost
where the order of work depends on the distinction.

This is provisional. The owner said in December 2026 that they were "increasingly doubtful citation across plans is of much use". We have one known
use, the one above. Finding no other says little, since the tools refused such citations up to version 0.12. If you simplify working documents,
ask again whether anyone uses it.

Before retiring a heading, inspect the documents that cite it and establish
whether their premise still holds. Any redesign can wait for the people
carrying that work. See `design@methodology@retiring-plans`.

### Everything else cites the undertaking

A citation of a heading from anywhere else is refused, including one in
a commit message or in docs/work/README.md. Its repair names the whole document. Working documents leave,
and a maintained explanation should not rest on their interior. Move
lasting knowledge into the record and cite it there.

A writer can still mention a heading as `#<slug>` in plain text. Nothing
reads that form, so a reverse lookup misses the use. See
`issue@check@a-hash-slug-for-a-work-heading-is-unchecked`.

## How can a working document keep evidence as it was observed? `subject:material-is-not-checked-and-defines-nothing`

A survey may quote another project's conventions, broken links included.
Turning it into a maintained finding takes care that the work may not
have time for yet. Judging the raw survey by today's rules would ask
someone to change what was observed until it passed.

### Material keeps its place and loses its voice

Files of any kind can go in the material/ directory at the root of a working document.
They stay in the listing, so a link to one is checked. Their contents
stay out of the walk and define nothing, in the checkout, the index and
a commit alike.

A file that is exempt from most checks and still supplies definitions would be a trap. An obsolete document could collide
with a new heading or make a current reference look valid. The directory harvested/ of version 0.12 worked that way.
The name has no special meaning today.

### The position is what counts

Only material/ directly under the document's directory is recognised. A nested one is
ordinary space for authored documents, so a survey saved there is read
as part of the document. Subject registers recognise the name at every
depth. We have no recorded reason for the difference. A contributor who
learnt the convention from a design area could be caught by it.

### Carry the conclusion into a current document

A working document can link into its material. State there the
conclusion and the qualifications that the work relies on, and cite that
account from another undertaking. A later reader can then judge
whether the evidence still applies without treating the old report
as guidance.
