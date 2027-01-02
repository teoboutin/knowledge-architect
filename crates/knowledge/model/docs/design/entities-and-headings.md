# Model design: Entities, ids and headings

A citation is useful only if everyone who follows it arrives at the same
passage. This area explains how the model decides which passages can be
cited, what name each one has and what happens when a name leads nowhere.
For the spelling of citations in prose see
`design-area@model@reference-lints`. For why projects record connections
at all see `design@knowledge@citation-purpose`.

## Resolve every name of an entry through one table `subject:one-entity-table`

Someone renames a design subject. The checker has to find the citations
that no longer work, `klarch show` has to print the subject under its new
name, and a future renderer would have to turn each citation into a link.
All three ask what a name refers to, and they need the same answer.

Early versions of the checker gave each kind of name a check of its own.
Slugs, paths, the numbered entries of one project and two kinds of link
were each resolved separately, and only issues could be printed by name.
Two resolvers can agree when they are written and part company the first
time only one of them is edited. The checker could then accept a citation
that another command cannot open.

The model therefore builds one table of entities from the project files,
once per run, in `path@model@src/entity.rs`. An entity has a kind, an id
and the places that define it. Most also belong to an anchor. Checks and
commands ask the resolver, which reads this table. A new check that
interprets names by itself would bring back the old divergence even if
its first version happened to agree.

### What supplies the entries?

Registers supply most kinds. A heading register such as the goals defines
entries at marked headings. A subject register such as design does so at
its subjects and at the principles and assumptions declared inside them.
A file register such as the issues has one entry per file, under
`design@check@a-file-register-is-a-directory-of-entries`. Plans supply
themselves and their named headings. A project can declare further
registers, and their kinds join the same table.

### Why are paths and register homes resolved elsewhere?

A citation of a file asks whether the tree holds that file, and a citation
of a register asks where an anchor keeps it. The tree and the list of
anchors already hold those answers. Copying them into the entity table
would create a second account to keep current.

These citations still share the rest of the machinery. They are recognised
by the same rule, split into the same segments and looked up under the same
anchors, so an unknown component produces the same explanation whether the
citation names a file or a design. The differences that remain are
explained with `design@model@planned-path-form` and
`design@model@register-home-reference`.

### Why keep competing definitions?

Two headings can claim one identity after a careless merge. The table keeps
every site, and each is reported with the location of the others. Taking
the first would make the meaning of existing citations depend on the order
in which files are read. The author has to say which passage the citations
were about.

## An entry belongs to the place where it is written `subject:an-entity-belongs-to-its-anchor`

Two components can both explain their error handling and choose the same
short name for it. Each choice is sensible where it was made. Requiring
project-wide uniqueness would make every author search the whole project
before naming a subject, and would lengthen names with the component they
already sit in.

Ownership comes from location. An entry belongs to the deepest anchor whose
directory contains its document, and to the register whose home contains it.
Its id has to be unique only there. The entry itself never states its owner,
so moving a document to another component moves its entries with no line to
update inside it. Citations of those entries then fail to resolve and show
which passages depended on them.

### Why must a citation name the owner?

It is tempting to let a citation inside a component omit the component.
The sentence would be shorter and the owner looks obvious. The same sentence
would then mean different things in different files. Moving it to a component
that defines an entry of the same name would silently redirect it, and the
checker would see a perfectly good citation.

Writing `` `<kind>@<anchor>@<id>` `` makes the meaning travel with the text.
The kind is needed as well as the anchor, since a design subject and an
issue of one component may share a name. A complete spelling also lets
someone find or rewrite every use with a fixed-string search, which
contributors have relied on for renames that no command performs.

### When is there no owner to name?

Goals, principles and assumptions belong to the whole project. The tool
fixes that, so an anchor would repeat what the kind already says. See
`design@model@root-register-reference-has-no-anchor`.

### Why an at sign?

The separator has to be rare inside the backticked text of a software
project. A hash sign opens Rust attributes and Markdown headings. A colon
separates Rust paths. Both appear in code spans constantly. An at sign has
ordinary uses too, in email addresses, Git remotes and package versions, but
their first word is seldom the name of a kind or an anchor.
`design@model@a-citation-is-known-by-its-first-word` uses that difference to leave them
alone and describes where it falls short.

## A heading register reserves one level for its entries `subject:an-entry-is-a-heading-at-the-register-level`

Suppose a goal is added without its slug. If headings of any level may or
may not be entries, the checker can only assume that this one is an ordinary
section. The goal can't be cited, no listing shows it and nothing is
reported.

A reviewer found this gap in a register of conditions that were meant to be
re-examined periodically. The people re-examining them worked from the
command's listing. In a trial project, an entry without a slug passed the
check and was absent from that listing, so nobody responsible for rereading
it would have had a sign that it existed. No real entry is known to have
been lost this way.

Reserving a level removes the ambiguity. Every heading at that level is an
entry and owes an identity. Headings at the other levels organise the page.
A missing slug can then be reported at the heading that lacks it.

### Why does the register choose the level?

Goals sit at level three so that level-two headings can group them. An owner
reads the whole set in one document and needs those groups more than a flat
list. Another register may want its entries directly under the title. A
project declares the level of its own heading registers with the `level` key,
from 2 to 6. Level one remains the title of the document.

A register with two permitted levels would accommodate both layouts and
lose the property that makes a missing identity visible.

### How do design headings differ?

Subject registers have more to express than a list of entries. An area
file holds its subjects at level two. A missing subject marker is reported
at that level even though the text could be read as a continuation of the
previous subject, for the same reason as above.

Headings inside a subject are free to organise the explanation. Some also
declare a principle or an assumption, or carry a tag such as a warning. A
reader of these headings needs to know which are landmarks and which can be
cited, so each has one meaning under `design@knowledge@heading-meanings`.
`design@model@files-found-first-maps-give-the-order` gives the structure the model
reads.

A marker the model doesn't recognise is reported, as is one placed where it
has no effect. An author who writes a warning with its marker in the wrong
position has every reason to think it will be found. Without the finding,
the search for warnings would omit exactly the passage they meant to expose.

### Which documents can define entries?

A register can live in one file or in a directory of them. The README of a
directory introduces the collection and defines nothing, so readers can
treat it as orientation. A named heading in a working document can be
cited at any level because the outline is left to its author. See `design@model@work-headings-are-cited-only-by-working-documents`.

Whether an anchor must have a given register, and whether its home has the
right shape, are questions about the tree. The table defines entries from
the homes it finds.

## Which shared text applies to an entry of a heading register? `subject:shared-text-of-a-heading-register`

A goals file says more than its goals. The opening can rank them, define
the words they use or name whom they serve. A group can state a condition
once for all its members. `design@knowledge@reading-in-context` asks that
a reader of one goal receives what governs it. A program then has to know
which text that is, and no marker in the file says so.

- `relies-on` `design@model@an-entry-is-a-heading-at-the-register-level`
  Entries can be told from the headings around them only because they
  have a level of their own.

### A section with entries speaks for them alone

A heading above the entry level that holds entries is a group. Its title
and introduction apply to those entries and to no other. Someone reading a
goal about offline work must not be told that it holds only while online
because a neighbouring group says so.

### A section without entries speaks for everything around it

An author can write “When goals compete” or “Terms” as a section of its own
instead of a paragraph of the opening. It holds no goal, so it belongs to
the heading above it and applies to every entry there. This also catches
an empty group, whose introduction then reaches entries that have nothing to
do with it. We accept that. The reader sees its title and can dismiss it,
while a priority left out would leave no sign.

### A split register adds its README and keeps its documents apart

The README applies to every entry. We pass it on whole, with its list of
documents, because no rule says where its introduction ends. A sentence
below the list can matter as much as one above it. A document's own opening
applies to the entries of that document alone. A document that holds
only shared text is reached through the README's link.

The links also give the reading order. Before, entries were listed by file
name, which no author had chosen. A document the README omits comes last,
and the checker asks for its link.

### Why the inventory carries it

`RegisterInventory` returns the shared text beside the entries, each passage
with the entries it applies to. A lookup, a listing and an assignment then
agree on what governs an entry. The same rules serve the heading registers
that a project declares.

## Put the statement before the identifier `subject:statement-precedes-the-slug`

Editors and documentation viewers build an outline from headings. When each
heading opens with what the entry says, the outline doubles as an index that
a newcomer can scan. Identifiers are written to be understood too, per
`design@knowledge@identifiers-tell-what-entries-teach`, but they have neither
spaces nor punctuation, leave out conditions and are slower to read in a column.

The identifier still belongs on the heading. Beside the statement it moves
with the passage when text is rearranged, and a search for it lands where
the explanation starts.

### Should the reader accept another order?

The two notations answer differently. Design and other subject registers
require the marker at the end of the heading, separated from the title by
whitespace. A marker anywhere else is reported as misplaced.

The older notation of goals, headings of working documents and declared heading registers,
`` `##<id>` ``, is accepted anywhere in the heading. An early pattern
required text after the slug. It failed to see a heading that consisted of
the slug alone and then reported every citation of that entry as broken,
while the definition sat plainly in the file. The author was sent to repair
citations that were correct.

Either strictness or tolerance avoids that trap. What matters is that a
heading whose identifier can't be used is reported at the heading, before
its citations are blamed. Statement first remains the convention for both
notations, although for slugs the checker leaves it to the author.

## Report a slug that cannot define an entry `subject:a-slug-elsewhere-defines-nothing`

The span `` `##<id>` `` says that an entry is defined here. Away from a
heading that can define one, the claim is false, and the author may not know
it. The model records the span as a misplaced definition and the checker
reports it.

Three ways of ending up there call for different repairs.

- Someone writes an entry as a row of a table, or puts the slug in front of
  a paragraph. Neither appears in the outline, so readers scanning the
  register would miss it. The entry needs a heading.
- Someone puts the heading at the wrong level or in a file that belongs to
  no register, such as a Rust comment or the README that introduces a
  collection. The entry needs to move.
- Someone means to point at an entry and uses the defining form in the
  middle of a sentence. A census of the first consuming project found such
  pointers in its design files, checked by nothing. The sentence needs a
  citation.

### Why refuse the forms a project is leaving?

Slugs were once accepted at the start of a plain line and in table cells.
Continuing to accept them beside headings looks like a kindness during a
conversion. It would leave the project unable to tell which entries still
had to move, and the conversion with no recognisable end. Reporting the old
form turns the remaining work into a list.

### What do a code fence and a quotation change?

A heading inside a fence shows readers what a heading looks like. It opens
no section, so it defines nothing, and a slug inside a fence isn't reported
either. Citations inside a fence are still checked, for reasons given in
`design@model@a-reference-is-live-in-every-prose`. A sketch may name real
entries on purpose, whereas a sample definition cannot be meant as a second
definition of a real one.

A slug in a quotation isn't reported either, whether double quotation marks or
a blockquote show that the words are someone else's. The repair would be to
move or delete it, and the writer may do neither to the words of another
person. In one record a session removed the backticks from the owner's message
to satisfy the check. Quotations are recognised as in
`design@check@quotation-read-by-no-id-lint`. The slug at the end of a heading
still counts, or a quotation mark left open in a title would hide an entry.

## Give entries names that ordinary prose rarely uses `subject:two-segment-ids`

If an issue about combat is called “combat”, every sentence about combat
looks like a reference to it. A checker that reports such words becomes
unbearable, and one that ignores them can't help when the issue is closed
and dozens of passages still speak of it.

An entry id therefore has at least two segments joined by hyphens, following
`[a-z0-9]+(-[a-z0-9]+)+`. The issue could be called `combat-coverage`. That
name still avoids committing to a diagnosis that may change, and few
sentences contain it by accident. The rule makes it practical for
`design@check@backticked-bare-id` and `design@check@an-id-used-as-a-plain-word-is-reported` to
examine exact matches, which is its purpose.

### What supported the choice?

The survey behind the lints counted words equal to an entry id in the first
consuming project. Of 713 matches in plain text, 661 fell on the project's
28 one-word ids. Among the ids of two segments or more, the matches that
were not references came from entries named after a subject and never from
an accidental compound.

The owner proposed the grammar on that evidence. If a word matches an id and
the author meant the ordinary word, the name was probably too general.

### Why not exempt the short names?

Leaving one-word ids out of the lints would have spared the project a
migration. Every mention of those entries would then have stayed unchecked
for good, and they were the most frequently mentioned. Renaming has a cost
that ends, consistent with
`design@knowledge-architect@capability-cost-before-migration`.

Headings of working documents could have been exempted because only working documents cite them.
Their scope says nothing about how often their names occur in the
surrounding sentences, so the exemption would have had no reason of its own.

### Where does the reasoning stop?

Names of registers and their directories may have one segment, as may each
segment of an area path. An area is a place to look, and people naturally
call it by an ordinary word such as “execution”. The lints ignore area names
for that reason, and `design@knowledge@design-navigation` identifies an area
by its whole path.

A hyphen doesn't make a name unique in the language. Technical compounds
can match an id, and so can strings in a program. Contributors to one
project twice renamed working test data because a string equalled an entry
id, although no reader would have taken the string for a citation. That
evidence bears more on where the lints should look than on this grammar. It
is weighed in
`issue@model@string-literals-in-code-may-not-need-reading-at-all`. A steady
supply of accidental matches in prose would challenge the grammar itself.

A one-word id is reported where it is defined and still resolves. Otherwise
the author would receive one finding about the name and a broken-citation
finding for every use of it, though a single rename answers them all.

- `relies-on` `design@check@backticked-bare-id`
- `relies-on` `design@check@an-id-used-as-a-plain-word-is-reported`
- `relies-on` `design@knowledge-architect@capability-cost-before-migration`

## Let Markdown decide sections and ask for one heading spelling `subject:headings-open-with-hash-marks`

The model uses headings to decide what an entry contains, where its reliance
applies and where an issue's supplement begins. If it disagrees with
Markdown about a heading, readers see one document and the tools act on
another. For example, a premise can be attributed to the preceding subject
because the model missed the heading above it.

The Markdown parser therefore decides where sections begin and end. The
project adds a narrower rule about how a heading may be written. The line
starts with one to six hash marks, preceded by at most three spaces and
followed by a space or tab and some text.

### Why refuse other valid headings?

Markdown also permits a title underlined with dashes, a heading inside a
list item or quotation, and a heading with no text. The parser can read them
all, so parsing difficulty is no longer the reason to refuse them. It was
when the choice was made, since the scanner then read one line at a time and
could only learn from the next line that a title was a title.

The reason that still holds is that one spelling serves everyone who isn't a parser. A
contributor can list definitions with `git grep '^#'`. Guidance has one form
to teach, and each tool that shows or edits a heading has one form to handle.

These headings are reported before entries are examined, under
`design@check@phases-gate-the-report`. An unread heading might
have been an entry or might have ended one, so later findings could blame
the wrong passage. Where a line of dashes was meant as a separator, a blank
line above it prevents Markdown from taking the preceding text as a title.

Rust documentation comments are exempt. Their sections come from the items
they document, so an underlined title in one changes no boundary.

### When does a line only look like a heading?

A line inside raw HTML can have the exact spelling of a subject heading.
The rendered page shows no heading there. Creating an entry would give
citations a destination that a reader of the page can't see, and would move
the following declarations into it. The same goes for a line inside
metadata.

Matching the text of a line is thus insufficient. A heading counts when the
parser opens a section at that line. The original line is still consulted
for the marker, because a rendered title no longer distinguishes an
identifier in backticks from the same characters as text. In a design file,
a line that carries a marker without opening a section is reported, since
its author evidently meant to declare something.

### Why is metadata recognised only at the start?

A pair of dashed lines can delimit metadata at the top of a file. Farther
down they are usually thematic breaks. The parser's metadata extension
accepts both, and when it was first adopted it swallowed headings between
two breaks. A review showed the checker passing over a design entry that had
disappeared, and `klarch show` printing an issue's supplement it had been
asked to leave out.

The model blanks the opening block before parsing and leaves later ones to
be read as Markdown. Blanking preserves the position of every following
character, so findings still point at the right place. An ordinary document
that opens with a thematic break remains ambiguous, and a heading or a link
between it and the next break can be lost in silence. A design area escapes this
because the checker requires it to open with its title.

An issue can begin with metadata. Its entry is the whole file, including
the sections that follow. A heading entry extends over its section and the
headings nested in it. Checks and `klarch show` have to use the same extent,
or a reader could be shown a different passage from the one examined.

- `relies-on` `design@model@an-entry-is-a-heading-at-the-register-level`
- `relies-on` `design@check@phases-gate-the-report`

## Say which part of a broken citation failed `subject:broken-citation-says-which-part-failed`

A message that a citation resolves to nothing leaves most of the work to the
reader. The entry may have been renamed, the component may be misspelled or
the register may live somewhere else. These lead to different places, and
the resolver already knows how far it got.

It reports the first part that fails.

| What failed | What the author needs |
| --- | --- |
| No anchor has this name | The names of the anchors |
| The anchor exists and doesn't carry this register | The anchors that do |
| A heading of a working document is cited from a file that belongs to none | The form that cites the whole document |
| Everything fits except the id | To read the passage again if the entry was renamed, moved or removed, and then cite its new name or place. Only if the entry is gone, cite what replaced it or say it in words. Otherwise to correct the id, or to write the entry |

Saying that an id is undefined when the component is misspelled invites the
author to create a duplicate entry in order to satisfy the checker. Paths,
planned paths and register homes fail in ways of their own, with repairs
described in `design@model@every-path-names-its-anchor`,
`design@model@planned-path-form` and `design@model@register-home-reference`.

### A rename is the first case that the repair names

Renaming or removing an entry on purpose is an ordinary way to get this finding, and the citations are then the list of places to revisit. The finding is there to help with that.
A repair that opens with "define it" suggests instead that the rename was a mistake, and someone who follows it brings the old name back. "Repair the reference" alone invites a replacement by script, and the passage around the citation goes unread. So the repair starts with the reading, and offers to write the entry last.
The same text serves a citation of a working document and of a heading in one.

The finding still fails the check. Until each place has been handled, a citation leads nowhere.

- `relies-on` `design@knowledge@identifiers-tell-what-entries-teach`

### What if the citation points inside its target?

Editors print locations with a line number, and web links use fragments. An
author can naturally append either to a correct citation. No entry can have
such a name, so advice to define it would be impossible to follow.

When a citation fails and ends with a line number or a fragment, the
resolver tries again without the ending. If that succeeds, the repair is to
drop the ending and describe the place in words. If it fails, the finding
explains the remaining problem and also asks for the ending to be removed.

A citation that resolves as written is left alone, because a file name can
legitimately contain such characters. The same tolerance reaches forms that
resolve without an existing file, such as a planned path or a path covered
by `design@model@ignored-targets-are-not-asserted`. A planned path is
examined further if dropping the ending reveals a file that already exists,
since planning no longer describes it.

### Where should the advice differ?

Some files are read by people who cannot follow any citation. Advice to
correct the id would replace one unusable citation with another there. Such
a file gets the finding of `design@check@citation-free-paths`, and a
citation refused by it is never resolved.

## Keep a citation that resolves to nothing `subject:an-unresolved-reference-is-never-dropped`

The scanner could recognise only citations that resolve. Everything it
reported would then be valid, and the most important case would vanish,
because a citation that stops resolving is how a rename or a deletion
becomes visible to the passages that relied on the old text.

Whatever the candidate rule accepts stays in the model, whether or not its
target exists. If it fails, it becomes a finding. A pass can then be read
under `design@check@meaning-of-a-pass` as saying that the recognised
citations were examined.

### What does this mean when the grammar changes?

Paths were once written `` `<anchor>@<path>` ``, without a kind. When the
kind was added, dropping the old spelling would have needed no migration at
all. The tree would have looked clean on the first run while hundreds of
pointers went unchecked. The old spelling is recognised and reported so
that every use is accounted for.

Before narrowing what the scanner accepts, ask which existing citations
would leave without a trace. The rule protects only what is recognised.
The spans that never become candidates are the concern of
`design@model@a-citation-is-known-by-its-first-word`.

### What stays outside?

The supporting material of a working document preserves reports as they were written.
It neither defines entries nor owes citations, under
`design@model@material-is-not-checked-and-defines-nothing`. An old survey can then keep the
names that were true when it was made.
