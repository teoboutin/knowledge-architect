# Model design: Registers and their homes

A register collects one kind of knowledge, such as design or issues.
A component or a named location can carry registers, and references
name either one as an **anchor**. The **home** of a register at an anchor
is the file or directory holding its entries there. The subjects below
follow a register from its declaration to the entries a caller can use.
For when a body of knowledge deserves a register of its own see
`design@knowledge@custom-registers`.

## What may a project declare about its registers? `subject:registers-are-declared`

A game team wants to maintain the experience its players should have.
A rules engine needs a record of how it reads an external specification.
We cannot name those collections in advance. The project declares each
one in `[registers.<name>]` of its manifest and says which components
or named locations carry it. The declaration adds a word to the
reference grammar, so a citation such as
`game-design@<location>@player-momentum` can be resolved and checked
like a citation of a design.

### One place says what a run will check

Someone examining an old commit, or asking why two trees get different
findings, needs the vocabulary each tree used. Keep the scope, shape
and placement of a register together in the manifest of that tree.
A list of the components carrying an optional register belongs beside
its scope for the same reason. The groups of one file register are the
exception, explained in `design@check@groups-are-subdirectories`.

### Built-in registers leave almost nothing to declare

Every component carries `design`, `grounding` and `issue`. The root
alone carries `goal`. The plans directory carries `plan` and each plan
carries `item`. The shared handbook tells a contributor where these
live and how to write them before that contributor has read anything
specific to the project. A project that moved its design home or gave
its headings another meaning would make those instructions wrong
without any sign of it.

Report a declaration that sets the storage, placement or discovery
question of a built-in register and keep the compiled value. Refuse
a table for `plan` or `item` altogether, because no part of the plans
layout is open to a project. A location can carry neither of those
nor `goal`. `principle` and `assumption` are declarations inside design
subjects and have no register to configure.

The kinds of an issue are open because projects sort unfinished work
differently. A declared list replaces the default one. A project that
wants to add a kind repeats the defaults it still uses.

### A register needs a name its references can reach

A reference is interpreted from its first word. A register called
`path` or `planned` could be filled with entries that no citation ever
reached, since those words already mean something else. Refuse each
word the tool reserves, including the harness kinds that only old trees
use. A subject register called `methods` also needs `methods-area`
for citing its areas, so another register cannot take that name.

The same concern applies to directories. If two registers of one
anchor shared a home, one of them would answer for every entry in it.
Refuse the later declaration. A component register whose home at
the root would be docs/plans collides with the plans in the same way.

## What happens to a declaration that is wrong? `subject:a-wrong-declaration-is-a-finding`

Suppose a manifest gives two registers the same directory. Stopping
at that mistake would hide any others and leave the contributor to
discover them one run at a time. Carrying on as if the row were sound
would be worse. Entries of the refused register would look misplaced
one by one, and someone could start moving files to repair an error
in the manifest.

### Report the row and act as if it were absent

`Manifest::parse` returns a resolved configuration together with its
complaints. A refused register is no register, a refused anchor is no
anchor and a refused path is no path. Nothing downstream has to know
why a row is missing. Complaints form the first phase of a run, and
later phases wait for the repair, so a consequence of the missing row
is never presented as a separate defect of the tree. The tables of an
extension follow the same rule, and the run stops before the extension
reads anything.

### The configuration alone can look complete

A caller that takes the configuration and ignores the complaints gets
a plausible project with part of it missing. Silence there would read
as success. See `design@check@meaning-of-a-pass`. Any new entry point
to the manifest has to carry the complaints to whoever acts on the
result.

Some errors leave nothing to resolve. A file that is no TOML, or that
omits a required field, fails to load and the caller receives that
error directly.

- `relies-on` `design@knowledge-architect@phases-gate-the-report`

## When can a register occupy a location's own directory? `subject:home-at-the-carrier-path`

A game team keeps its design in game-design/, with an area in
game-design/movement.md. An ordinary home sits one directory below
the location that carries it, which would give this team
game-design/game-design/movement.md. Declaring an optional register
with `dir = "."` makes the location itself the home.

### The location can carry nothing else

The home of any other register would sit inside this one, and each of
its files could be read as an area or an entry of the wrong collection.
The location keeps the first register declared this way and the
manifest check reports the others. The consequence is easy to miss.
Such a collection cannot keep issues beside it. A project that wants
both gives the register an ordinary directory.

A register that every component carries cannot use this form. Its home
would be the component's docs/ directory, which holds all the others.
There is no single-file form either, since `<path>.md` would lie outside
the location.

### Attaching the register to a component is often enough

For a collection that can live under some component's docs/, name the
component in the register's own table. That needs no location and no
new name in citations. See
`design@model@a-component-carries-what-a-project-attaches`. A location
helps when the directory lies outside every component's docs/ or when
readers would look for the collection under a name of its own.

Only test projects use this form in our own repository. We have
no experience of maintaining a real collection with it. If adopters
turn out to be satisfied with an ordinary directory, dropping the form
would remove a special case from the placement of every home.

- `relies-on` `design@model@anchor-collisions-refused`

## How can we recognise a misplaced goals home? `subject:goal-register-carried-by-the-root-alone`

Goals say what the project is for, and that survives a change in how
it is divided into components. A goal kept in one component would
follow a design choice. See `design@knowledge@goal-authority`. The root
alone carries the register, and no declaration can move or attach it.
A citation of a goal therefore needs no component name, as explained
in `design@model@root-register-reference-has-no-anchor`.

### Detect the home before interpreting individual entries

A goals file under another component can hold useful prose even if
none of its headings declares a goal. Reporting misplaced identifiers
alone would pass over that file. Where there are identifiers, it would
leave the author to diagnose one heading at a time a mistake about
the whole document.

Look for the home itself in the listing of the tree under inspection.
That way each commit supplies its own evidence. Report a single file
or a directory under any component other than the root.

### The repair depends on what the author meant

An identifier on any heading, even at the wrong level, shows that
someone wrote an entry there. Ask for each to be examined. A commitment
of the project belongs at the root. A local choice may need a design
explanation in the component. Without an identifier, ask
the contributor to preserve any useful material before removing the
home. Suggesting deletion outright would treat unfamiliar prose as
waste.

## What can a reader trust about an area hierarchy? `subject:establish-subject-structure`

Suppose a contributor adds a document and forgets to mention it
in the parent map. Traversing the map alone would hide the document.
Reading the files alphabetically could present a specialised case
before the explanation it uses.

### Discover files first and take reading order from maps

The subject reader in `path@model@src/subjects/read.rs` collects files
by their path within the register. It checks each map against the
immediate children it found and reports an omission, a repeated row or
a row naming something else. It visits an unlisted child too, so a
missing navigation line cannot hide a duplicate subject identifier.

A successful read gives callers one hierarchy in which each area
contains either subareas or subjects. The type of an internal heading
depends on the register. A caller examining grounding can find the
conditions on a finding without interpreting design declarations.
The original text stays available beside those landmarks.

### A boundary Markdown missed can swallow the next explanation

Omitting the space after the hashes leaves the intended heading inside
the previous subject. The inventory then looks complete with an
explanation missing. The same happens to a heading written inside
a raw HTML block. Report a line that starts with hashes and ends in
a declaration when it opens no section. Authors can still show the
syntax in a code block and mention a marker in prose.

### What if a heading carries two markers?

A design heading has at most one meaning, for the reasons in
`design@knowledge@heading-meanings`. The validated heading holds one
of several exclusive alternatives, so no caller has to decide which
of two classifications wins. The reader first collects the trailing
markers as written. It reports competing, repeated, unknown and
misplaced ones at their heading, and any report withholds the register.

Keep a sound declaration among the recognised definitions even when
another marker competes with it. Its name and source remain available
to diagnose collisions. This does not make the heading fit for
exploration. A structural failure can stop checking before references
are examined.

### Halfway through splitting an area, two copies can coexist

A contributor turning movement.md into a directory may copy a subject
into a child document before removing the original. Choosing either
layout would conceal the duplicate. Read both and keep every recognised
definition site, separately from the validated hierarchy. The author
can then see the competing sources even though consultation has to wait.

Definitions are keyed by the anchor that owns them. A principle declared
in a component belongs to the project and is keyed at the root, so the
same name in another component shows up as a collision once the
registers are combined.

### A home can exist without a readable document

All the files of a register can be supporting material, whose contents
stay outside the scan. Judged by the scanned documents, that register
would look absent and its missing map would be excused. Decide presence
from the listing that also establishes the anchors, whether it comes
from the working tree or from a commit. A nested component keeps
its own files. A directory called `material` above it does not exempt
them.

### Why a missing internal heading can wait

In a trial conversion to this layout, 598 of our 643 design subjects had
no internal heading, and 265 of those held a single block of prose.
Forcing headings then would have repeated titles just to pass. The
omission weakens the outline and leaves the identity, text and
boundaries of the subject intact. The reader lists such subjects
even when another problem prevents consultation, and
`legacy-records` lets a project defer them.

Grounding gets no such allowance. Its older documents had no identified
subjects, so converting them already calls for an editorial decision.
A custom register that chooses the subject shape starts with the
convention. Both require internal headings from the start.

### What a valid hierarchy leaves open

A malformed register still supplies locations and reasons for a repair,
and other registers can be examined meanwhile. A sound hierarchy says
that the parts were read and identified. It cannot say that references
into other registers resolve or that the explanations are right. See
`design@knowledge@validity-for-exploration` for what a caller needs
before answering a question from the record.

## How can a principle or an assumption outlive the subject that declares it? `subject:design-principles`

A principle first needed by one component can guide work in another.
An operating assumption can fail for several designs at once. Readers
cite both without knowing which design explains them. If the citation
included the component, moving the argument to a better home would
break every use. See `design@knowledge@discovering-foundations` for
why the declaration stays inside a design subject.

### One name for the project, one place for the argument

Resolve `principle@<id>` and `assumption@<id>` under the project root
and keep the component, subject and extent of the declaring section.
A reader can go from the short name to the grounds. Two components
declaring the same name compete for one identity. Report the collision
even when each design register is sound by itself.

### Keep the two kinds apart in every lookup

A design can rely on an operating condition and reject the principle
declared next to it. If the condition stops holding, a contributor
needs the arguments that used it and none of the others. Preserve the
kind when resolving a reference, collecting declarations and listing
their applications.

### A generated copy defines nothing

Queries collect these declarations from the design subjects. There is
no principle register or assumption register to keep in step. The
committed reading copies lie outside the walk, because scanning them
would define each principle a second time.

- `relies-on` `design@knowledge@discovering-foundations`

## Which explanation makes a declared claim? `subject:relies-on-list`

A subject can depend on a trial that its embedded assumption never
uses. The assumption can also have premises of its own. We once kept
these claims in a list at the end of the entry. Once declarations moved
inside subjects, such a list could fall inside the last declaration
and seem to speak for either.

### The innermost identity around the bullet owns it

A `relies-on` bullet belongs to the principle or assumption whose
section contains it, and otherwise to the enclosing subject. A new
heading at the same level ends the declaration and returns ownership
to the subject. Using the nearest heading would go wrong, because
a heading such as “Measurements” would take the claim while having no
name a reader could follow.

The same source can name a premise once. The subject and a declaration
inside it can each rely on the same finding, since those are two claims
that can fail separately.

A grounding subject makes its claims as a whole. A heading marked
for applicability draws attention to a condition and gives it no
separate identity.

### Both ends stay visible when the target is missing

Design subjects, grounding subjects, principles and assumptions can
each make a claim and serve as a premise. Reading the source needs one
document while resolving the target needs the whole project. Keep the
claim with its location and its optional explanation when the target
is absent, so that a reader can see what the author meant and repair
it. For what the connection asserts see `design@knowledge@direct-reliance`.

### Custom subjects cannot yet participate in reliance `tag:implementation-gap`

A design that depends on a project's interpretation of a rule cites it
in prose. The reader reports a claim that names a custom subject as its
premise, and a claim written inside one. Someone revising the
interpretation therefore has to read each citation to tell a dependent
argument from a comparison. For the change we agreed see
`design@knowledge@custom-registers`.

## How can readers agree on the scope of a declaration? `subject:foundations-read-typed`

A record search we have since retired extracted component names from
the scope list of each principle by itself. A misspelled name silently
dropped the principle from an otherwise successful worklist. Readers
that repeat the parsing can disagree like this even while the checker
passes.

### Read once and keep what was damaged

Build the ordered hierarchy once, with the identity, source and extent
of every declaration. Preserve a malformed claim with its location.
A reader who sees no claim concludes that the author made none, whereas
a damaged one asks for a repair. `design@check@labelled-lists-checked`
reports from the same observations.

### Collect every use before showing any

The only recorded use of an assumption can sit in the last component
read. Gather the direct applications across the project first and then
render. The live query and the committed copy share that collection,
so an owner reading the file and an agent running the command see the
same uses for the same tree. If any design or grounding register is
malformed, refuse the collection. A shorter list would look like
evidence that fewer arguments depend on the claim.

A notice on the first line identifies a generated copy. An older
authored register can occupy the same path, and overwriting it would
destroy the original. Leave any file without the notice alone.

- `relies-on` `design@knowledge@discovering-foundations`
- `relies-on` `design@model@relies-on-list`

## What can the metadata at the top of an entry contain? `subject:frontmatter-subset`

An issue opens with a block giving its kind. A listing filters on that
value, so a block the tool misreads can take the issue out of someone's
search. General YAML has many spellings for the same data. We accept
one small form and report anything else.

### A mistyped key must not look like an omitted one

The block starts on the first line of the file with `---` and ends
with another such line. Each line between them is a `key: value` pair
with a plain value, and no key appears twice. A register that declares
metadata requires the block and reports a key it does not know.
A register that declares none refuses a block, since readers would take
its values for something the project checks.

### A blank line means the document opened with a rule

A Markdown document can begin with a thematic break, a paragraph
and another break. Paragraphs there are separated by blank lines and
a metadata block has none. We use that difference to leave such a
document alone.

### The block is outside the structure and inside the prose

Markdown reads the closing `---` as an underline that turns the lines
above it into a heading. Left in place, every issue would open with
a level-two heading nobody wrote. We replace the bytes of the block with
spaces before looking for structure, which keeps every later offset
pointing into the original file.

A value is still something an author wrote. A reference in it is
checked, and an extension that looks for its own markers in prose finds
them there too. No value can open a heading, define an entry or count
as a navigation link.

- `relies-on` `design@model@a-failed-parse-is-loud`
- `relies-on` `design@model@grammars-not-prefixes`

## How can a project adopt the tools before it has reworked its record? `subject:record-migration-window`

A project may want the new handbook now and have hundreds of old
arguments to reconsider. Requiring both together would delay adoption
or encourage a mechanical conversion that nobody examined. Setting
`[project] legacy-records = true` opens a window in which selected old
forms still pass.

### The tree under inspection decides

Read the setting from the manifest of the tree being checked, including
the Git index or an earlier commit. A binary version, an installed
handbook or the current checkout would let one revision change how
another is judged.

One lookup reaches further. The commit that opens the window can cite
in its message a record it removes, and that record exists only in its
parent, whose manifest predates the setting. When the parent says
nothing, read its old registers for that message. The parent gains no
compatibility of its own.

### What the window lets pass

| Old form | What still applies |
| --- | --- |
| Design subjects without an internal heading | Areas, maps and identities follow the current layout from the first commit. See `design@check@design-layout-migration`. |
| Issues with Summary and Details sections | They keep the subsections and the kinds they used to have, including the retired `todo`, `deferred` and `design`. An issue in the new form uses the current kinds. |
| Separate registers of rejected alternatives and tripwires | Each stays addressable while its home exists. A component can empty one without leaving a placeholder. |
| A generated index left at the root of a file or plan register | It is ignored. Its path stays reserved after the window too, so an old listing can never be read as an entry. |
| Pointers to instructions that are no longer installed | They identify work for the inventory and count as no dependency. |

The checker cannot tell a new entry from an old one, so the same
allowances cover both. A pass during the window says less than it
will afterwards.

### Old plans have to be moved

The window never enables the earlier plan layout. We considered
letting both coexist, because active plans in Thaum held hundreds
of references to individual threads and arguments. The owner preferred
instructions for moving a plan by hand. A plan's material/ directory
can take the old directory intact, so the cost to an adopter is small
compared with maintaining a second representation in the model.

### Retired words stay reserved

After the window closes, `rejected` and `tripwire` still cannot name
a project's own register. An old citation would otherwise resolve to
an unrelated entry, or stop being recognised and vanish from the check.

### When can the support disappear?

Turning the setting off ends the window for that project alone. We
did so once and opened it again when internal headings became
a requirement, which is why it is on here today. Removing the support
from the checker waits at least until Thaum has upgraded too. Old
commits that opted in will still need examining. See
`issue@model@retiring-legacy-records`.
