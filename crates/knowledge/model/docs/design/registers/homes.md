# Declaring a register and locating its entries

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
alone carries `goal`. It also carries `work`, the list of
working documents. The shared handbook tells a contributor where these
live and how to write them before that contributor has read anything
specific to the project. A project that moved its design home or gave
its headings another meaning would make those instructions wrong
without any sign of it.

Report a declaration that sets the storage, placement or discovery
question of a built-in register and keep the compiled value. Refuse
a table for `work` altogether, because no part of the layout of docs/work/
is open to a project. A location can carry neither `work` nor `goal`. `principle` and `assumption` are declarations inside design
subjects and have no register to configure.

The kinds of an issue are open because projects sort unfinished work
differently. A declared list replaces the default one. A project that
wants to add a kind repeats the defaults it still uses.

### A register needs a name its references can reach

A reference is interpreted from its first word. A register called
`path` or `planned` could be filled with entries that no citation ever
reached, since those words already mean something else. Refuse each
word the tool reserves, including those of `design@model@retired-instruction-kinds-stay-reserved`. A subject register called `methods` also needs `methods-area`
for citing its areas, so another register cannot take that name.

The same concern applies to directories. If two registers of one
anchor shared a home, one of them would answer for every entry in it.
Refuse the later declaration. A component register whose home at
the root would be docs/work collides with the working documents in the same way.

## What happens to a declaration that is wrong? `subject:a-wrong-declaration-is-a-finding`

Suppose a manifest gives two registers the same directory. Stopping
at that mistake would hide any others and leave the contributor to
discover them one run at a time. Carrying on as if the row were sound
would be worse. Entries of the refused register would look misplaced
one by one, and someone could start moving files to repair an error
in the manifest.

### Report the row and act as if it were absent

`Manifest::parse` returns a resolved configuration together with its
complaints. Some errors
drop a declaration, as with a retired directory shape. Others leave a
fallback such as an optional register or a file shape. Complaints form the first phase of a run, and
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

- `relies-on` `design@check@phases-gate-the-report`

## When can a register occupy a location's own directory? `subject:register-in-a-location-s-own-directory`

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

Our form keeps each value on one line. Other tools accept a value that
goes on to the next, and a reference broken there is not reported, as
`design@model@a-span-is-one-line` explains.

- `relies-on` `design@model@a-failed-parse-is-loud`
- `relies-on` `design@model@parsers-find-the-prose-in-source-files`
