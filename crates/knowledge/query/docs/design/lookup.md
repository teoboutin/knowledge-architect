# Finding entries and their uses

## What should opening a register show? `subject:inventory-before-validation`

Before describing a new problem, a contributor wants to see whether
an issue already covers it. A maintainer about to change a component wants
the titles of its design in the order the author gave them. Both can name
the register. For some time `klarch show` answered with its location and
the passages citing it, and left them to look through the directory.

### List each entry where it was written

Give the title, the citation and the source location of every entry,
with any metadata its register declares. The location matters when two
entries claim one identifier. A list built from resolved identifiers would
print a single row and hide the conflict. Say that a title or a value is
missing, because a blank could pass for the author's choice. The model
supplies these observations, as described in
`design@model@index-rows-from-walked-entries`.

### Follow the author's order in an explanatory register

An area can hold an introduction and no subjects yet. A list of subjects
would leave it out along with the conventions it explains. The outline
of such a register therefore includes every area in the order of the maps
and begins with the opening of the register. Under each subject it shows
the internal headings with their marks, since these can reveal a concern
the title never mentions. We put the same revealing heading under a vague
title in three registers. While only design showed it, someone scanning
grounding or a project's own register had no reason to open that subject.

Opening an area prints its own text after the introductions around it.
`design@knowledge@reading-in-context` explains what each reader needs.

### Show the introductions of a heading register between its titles

The list of goals used to leave out everything around them. A reader could
go through all the titles and never learn that one purpose yields to
another, or that a group is meant to be usable on its own. The owner
suggested showing the introductions here,
because reading the goals is important. They stand where the author wrote
them, by the rules of `design@model@shared-text-of-a-heading-register`.

With the introductions the answer looks like the register itself. A line
at the top says that it lists titles and names the file to read. It comes
first because a harness that shortens a long result can drop the end.

A design register still gives its own opening and only the titles of its
areas. Its areas are many and one lookup reaches each introduction.

### Summarise when the question spans every component

`klarch show 'register@*@design'` gives the home and the number of entries
for each component. Listing them all would hand several hundred titles
to someone who is still choosing where to look. In both forms the passages
citing the register follow the listing. Someone retiring a register can
then find the readers who were being sent there.

`klarch issues` serves another search. It looks across components for
words in a title or an identifier, or for a kind of issue. We kept it for that
when `show` learned to list a single register.

The list of our 200 issues was 69 kB, more than half of it spaces that lined the columns up with the longest title. A harness then shows the first
2 kB. The long columns now come last and are not padded, and a closing count tells a reader whether the list is whole. It is still too long for one result here, so search by words or anchor.

Each row also gave the date of the last change until 0.13. The record names no use for it, and the owner proposed to remove it: "it serves nothing", and
it takes room in the context of whoever reads the list. `git log` gives the date of one issue.

### Damaged registers get different answers `tag:implementation-gap`

These listings were also meant to help someone repair a register. We have
since agreed to leave repair to the checker and to require a sound record
before any exploration, under `principle@validate-before-exploration`.
Today the answer depends on where the damage is.

| What you open | What happens today |
| --- | --- |
| A design, grounding or custom subject register whose own map or identifiers are broken | The command refuses and names the repairs |
| The same register across all components | The damaged one is marked incomplete and the others are counted. The command exits 0 |
| A register of files, such as issues | It answers. An unreadable file appears with its title marked missing |
| A heading register | A missing slug can appear in the inventory. An unreadable file can hide its headings and a lookup can say a goal does not exist. |
| `klarch issues` by kind or title | An unreadable issue can disappear because its kind or title words are missing. |
| Any register while the damage is elsewhere | Nothing is said about it |

Run `klarch check` before concluding that something is absent. The model
should keep its observations for diagnostics when this changes. See
`issue@knowledge@validate-record-for-exploration`.

## When may a lookup leave part of an entry out? `subject:show-prints-whole-unless-asked-without-supplement`

Someone repairing a defect opens the issue and needs the steps that
reproduce it. Someone else is scanning a dozen issues for the one that
affects their change. The second reader would gladly skip the logs. If the
first never sees them, the repair starts from a guess.

### Print the whole entry by default

A shorter default with a notice at the end would rely on the person
repairing the defect to read the notice and ask again. The person scanning
loses only some time when they receive too much. The two mistakes have
such different costs that the reader who wants less has to ask for it.

When we introduced the option, many instructions also told agents to open
an entry with `show` in order to read all of it. A new default would have
changed what each of them meant without touching its text.

### Say what the shorter reading omits

`show --without-supplement` stops an issue at its `## Supplement`
heading. In place of the rest it gives the number of words, the references
they contain and the command that prints everything. The references matter
because a citation in the omitted part may be the very reason the issue
came up in a search. Without them the reader sees no connection and may
dismiss it.

Only an issue can have a supplement. Every other entry prints whole with or
without the option. So does an issue opened by its path, which is a request
for the file. What an author can safely put there is explained in
`design@methodology@an-issue-supplement-holds-what-no-verdict-needs`.

## Which arguments use this premise? `subject:reverse-lookup`

A maintainer has to correct a finding and wants to know what was built on
it. A plain list of files and lines would make them open every passage to
learn which ones matter, even where the author had already declared that
the argument depends on it.

### Separate declared uses from other citations

- `relies-on` `design@knowledge@direct-reliance`

`klarch show` first lists the passages that declare reliance on the entry,
each with its title, its citation and any explanation the author gave.
A principle inside a subject can make a narrower claim than the subject,
so the answer names the principle as the source and gives the enclosing
subject beside it.

The remaining citations follow with their locations. One may be an example
and another a dependence nobody declared, so they still deserve a look.
A subject can declare its reliance in one place and cite the same entry in
a comparison elsewhere. Only the declaration itself moves to the first
list, and the comparison stays visible in the second.

### Read an empty answer as a limit of the search

“Referenced by nothing” means that no scanned passage names the entry.
A configuration file outside the scan can still cite it, and an argument
can depend on it in words alone.

A citation written for every component counts for each of them. Someone
moving one README.md would otherwise be told that nothing mentions
it, while an instruction about every component's README does. Both the
homes of registers and the paths of files are found this way. A file that
belongs to a nested component counts for that component alone, as
`design@model@generic-anchor-names-every-component-copy` has it.

### Keep the answer usable by another display

A graphical reader could link to the source and to its enclosing subject
separately. If the query returned one line of text, that program would have
to parse it or repeat the search. `ReverseIndex` therefore returns the
identities, titles, locations and explanations as separate values, and the
terminal output is one way to arrange them.

The query also decides which kinds of entry can be relied upon. In the
first version the command line made that decision. A second display that
forgot to make it would have reported no dependants at all.

The rest of `show` still prints as it works. See
`issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`.

### Lookups still answer over a broken record `tag:implementation-gap`

We used to accept this because whatever a lookup prints does exist. That
is true of each location and says nothing about the list. With one of two
citing files unreadable, `show` lists the other and exits normally. With
the only one unreadable it reports that nothing refers to the entry.

Other damage has other effects.

- If another register of subjects cannot be organised,
  or two components declare the same principle, the
  lookup of a subject says that declared uses cannot be distinguished and lists every
  citation it found.
- The lookup of a principle or an assumption fails in that case, because
  its identity has to be established across the project. It still lists
  the citations for someone investigating by hand.
- If two issues of one component share an identifier, `show` opens the
  first and does not mention the second.
- A missing premise, one in a broken register or an ambiguous declaration
  can appear as unavailable even when the lookup succeeds.

`principle@validate-before-exploration` asks a lookup to refuse in all
these cases and send the reader to the checker, which names every one of
them. Until it does, run `klarch check` first. The change is tracked in
`issue@knowledge@validate-record-for-exploration`.

## What does a path of every component show? `subject:show-a-path-of-every-component`

A contributor meets `path@*@README.md` in an instruction and wants to know
which files it speaks about. The lookup used to answer that no anchor was
named `*`, although the checker accepts the citation.

- `relies-on` `design@model@generic-anchor-names-every-component-copy`

### List the copies and who cites them together

Name each component that has the file, with the citation that opens its copy.
Printing the text of every copy could bury the reader in twenty documents
they did not ask for. The passages listed below are those that use the
generic form. The ones that name a single copy appear when that copy
is opened.

### Refuse what the checker refuses

The answer comes from the same resolver, so a path no component has is
a negative answer with the checker's explanation.

## Is this name already taken? `subject:id-lookup-command`

A contributor wants to call a new subject `stale-cache-entry`. `show` can
only answer for a complete citation, so they would have to guess every kind
and component in which the name might exist.

### List every match and let the reader judge

`klarch id` takes names on their own, several at a time. For each it
prints the citation of every entry with that name, whatever its kind or
component, or says that the name is free.

Whether a match is a conflict depends on what is being named. Two
components can each have a subject of that name, and an issue can share it
with a design. A command that applied one of these rules would answer
wrongly for the others. Components and locations are places where
entries live and have no entry of their own, so a free name may still be
the name of a component.

### Refuse to call a name free when a source is missing

- `relies-on` `design@check@a-writer-refuses-over-an-incomplete-model`
- `relies-on` `principle@one-computation-per-answer`

An unreadable file could define the name. The command therefore requires
the first three phases of the check to succeed and exits with 2 otherwise.
It looks in the same table of entries as the checker, so a name reported
free is not one the checker already knows.

### A name can still appear free in a broken record `tag:implementation-gap`

A contributor can choose a name on the strength of this answer.
Apply `principle@validate-before-exploration` even when the caller
is repairing the record. Today a missing reliance target or a broken
ordinary citation can pass the first three phases. Under the common
verdict a contributor writing a forward citation would have to complete
the definition or remove the citation before checking names again.
See `issue@knowledge@validate-record-for-exploration`.

### A malformed name is one answer among several

`Cache`, which breaks the naming rule, gets its own line and the other
names are still answered. The exit is then 1, as for a name in use. Someone
who pastes a complete citation is told to give only its last part. See
`design@cli@exit-code-ladder`.

## Where does each component keep its records? `subject:anchors-listing-command`

The map in AGENTS.md tells a newcomer what each component is for. It
describes the tree it was generated from. After moving a component, or on
an unfamiliar branch, a contributor needs to know which names citations
accept here and where each register is kept.

### Compute the names as the checker does

- `relies-on` `principle@one-computation-per-answer`

`klarch anchors` works out the components, locations and plans from the
manifest and the files with the same code as the checker. A name it lists
is therefore one that a citation can use. It keeps the order and the
descriptions of the map, which `design@knowledge@project-map` explains, so
that a reader can move from one to the other.

### Show where a first entry would go

A component without open issues may have no issue directory, because Git
keeps no empty ones. Reporting nothing would suggest that issues have no
place there. The command prints the declared destination. When a home that
must already exist is absent, such as a component's design, it prints
`missing` and exits with 1.

A plan has no line for its named items. They are spread over the plan's
documents and have no home of their own to point to.

### A listing can still include a broken home `tag:implementation-gap`

The command asks whether the home is there. A design directory without the
README that maps it counts as present, and the checker reports the README.
Today use `check` to judge the result. The listing tells a contributor
which names and destinations to use, so it too should require
`principle@validate-before-exploration`. Preserve the missing home's
expected path in checker diagnostics. See
`issue@knowledge@validate-record-for-exploration`.

The printed form may change between versions, as
`design@knowledge-architect@printed-output-internal-unless-named` explains.
