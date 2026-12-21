# Model design: Entities, ids and headings

## Every citeable thing is an entity with a kind, an id, a definition site and, where its kind takes one, an anchor, held in one table built from the model, and every check that resolves a name reads that table `subject:one-entity-table`

**A kind is a register's name, or `path`, or `planned`, or `register`, or, in an installed Claude
snapshot, a harness kind**: `skill`, `agent`, `primer` or `instructions`, which is no register and takes no anchor, per
`design@model@harness-kinds`. The current registers supply `design`, `goal`, `principle`,
`assumption`, `issue`, `plan` and `item`. Projects can add their own.
Legacy trees can supply `tripwire` and `rejected` under
`design@model@record-migration-window`. A heading register's entities are slugs defined in the
register's home under an anchor, per `design@model@an-entry-is-a-heading-at-the-register-level`; a file register's are the
files under its instance directory, one per entry, per
`design@check@a-file-register-is-a-directory-of-entries`. `path` is defined by the tree itself and is
resolved against the survey, under the same anchors and with the candidate rule and segmentation
the table's resolver applies to every kind, and `planned` with it, per
`design@model@planned-path-form`. `register` names a register's home and is resolved against the
anchors, under the same candidate rule and segmentation, per
`design@model@register-home-reference`. The
table lives in
`path@model@src/entity.rs`, is built once per run from the model, and is what
the resolver resolves against.

**An anchor is a named directory carrying registers**, per
`design@model@anchors-are-components-and-locations`. It carries its register list and its home base
as data, so a component and a location are two constructors and not two resolvers. The deepest
anchor owns a document, as `design@model@an-entity-belongs-to-its-anchor` states.

**One table, because a notion of a name held per check drifts.** With one table there is one
resolver, one dangling check over every kind, one command that can print any entity given its
reference, and a one-pass rewrite of every reference into a link when the documents are
published. A check that resolves a name of its own is the shape this refuses: two resolvers
disagree the first time one of them is edited, and only the entities one of them knows can be
printed or rewritten.

## Each heading register declares the one heading level its entries sit at, and every heading at that level in its home carries a slug `subject:an-entry-is-a-heading-at-the-register-level`

**The level is part of the register.** `design`, `goal`, `principle` and `assumption` sit at
level three. This leaves level two available for grouping related goals so an owner
can read the whole set in one document. In legacy homes, `tripwire` uses level two and `rejected` level three.
A declared heading register states its level with the `level` key of its
`[registers.<name>]` table, from 2 to 6, and a file register takes none. Level one is the
document's title. With a declared level, "every heading at level N is an entry, and only those"
is a checked invariant, so the tool can tell a heading that is no entry from an entry whose slug
is missing. Without it, a decision written without a slug is defined nowhere, listed by nothing
and reported by nothing.

### What else a design heading can name

A design area can group level-three subjects under level-two headings.
The group identifier gives the collection its own address. Internal
headings outline the subject and remain part of its explanation.
See `design@knowledge@design-navigation` for the distinction.

### When a marker would disappear

Reserve group and tag spans in design headings. Consume the trailing
markers appropriate to that heading and report any left over. A tag
needs an enclosing subject even if its heading level looks right. An
additional title can close an explanation and leave following subjects
under a stale group. Report the interruption where it occurs. See
`design@knowledge@explicit-knowledge` for what readers
rely on when selecting by a declaration.

### Where a heading can define an entry

Read entries in the register file or the subdocuments of its directory.
Design requires a directory outside the compatibility window under
`design@check@heading-register-two-shapes`.
The directory's `README.md` is the head: it defines nothing and owes no slug, for every register
and not only design. A plan item may be defined by an explicit slug on any heading in an authored plan document. Which anchor owns a definition is where its document sits, per
`design@model@an-entity-belongs-to-its-anchor`.

**The historical section homes of the harness keep the same rule at level two**, a skill's, an agent's, the
primer and the root CLAUDE.md, per `design@model@section-homes-carry-slugs`: their entries are
the harness kinds', not a register's, and a slug at a level-two heading there defines a section.

A heading at the register's level with no slug in its home is reported, naming the heading. An id
has two segments or more, per `design@model@two-segment-ids`.

Two definitions of one id in one register instance are a finding at each site, each naming the
other.

**Which homes an anchor must carry is `tree`'s question, not the table's.** The
table defines from every home shape of every heading register the anchor carries, and reports a
definition that sits where none may; whether the home is there at all, and in which shape, is
`tree`'s.

## Entry identifiers have at least two segments `subject:two-segment-ids`

A register entry identifier follows `[a-z0-9]+(-[a-z0-9]+)+`.
Report a one-word slug at the definition so the author can distinguish
a missing identifier from one that needs another segment. Register
names and their directories can use one segment.

### When a single word can name a collection

Area and group names can use a single segment. Check their explicit
references without treating every use of a word like “execution” as
a potential bare identifier. Area and group names share one namespace
per component under `design@knowledge@design-navigation`.

### Why distinguish an entry from an ordinary word?

Two segments keep a defined id from being an ordinary word,
so the lints on ids, `design@check@backticked-bare-id` and `design@check@plain-word-lint`, report a
pointer and not a word: in the census of the design discussion, the one-word ids of thaum, its
issues named after a feature area and its argument items, drew most of its plain hits and its
ordinary words in backticks. A rename of the id is a migration, which costs a consumer no capability, per
`design@knowledge-architect@capability-cost-before-migration`: a two-word id
that names the subject without a claim, such as `combat-coverage`, keeps the stability a feature's
own name had. The nearest rival, one-word ids exempt from the lints, would report no ordinary word, but leaves
every mention of such an id unchecked for good: in thaum, 661 of the 713 plain hits fell on its
one-word ids, its argument items and its issues named after a feature area, such as an issue on
combat cited 68 times, and under the exemption no mention of such an issue would ever be checked. A second rival, plan items exempt
from the grammar since they are scoped to their plan, adds an exception justified by nothing but
that scope. The census figures are those of
the design discussion, kept in its spec, `path@elsewhere@docs/plans/specs/defined-ids-outside-references.md`. They are re-taken over a
tree that still holds one-word ids, as a project's at its upgrade, by counting the plain words and
the backticked words equal to each, `git grep -nwF` on each id, since the lints read ids of two
segments only. This serves `design@check@meaning-of-a-pass`.

- `relies-on` `design@check@backticked-bare-id`
- `relies-on` `design@check@plain-word-lint`
- `relies-on` `design@knowledge-architect@capability-cost-before-migration`

## An entry's heading puts its statement before its slug `subject:statement-precedes-the-slug`

**The statement precedes the slug in the heading**, so a document outline lists the entries
rather than a set of identifiers, and an editor's outline view is the index.

## A slug is read wherever it sits in its heading `subject:a-slug-is-read-anywhere-in-its-heading`

**The slug may sit anywhere in the heading.** A pattern that requires text after the slug matches
no heading carrying nothing but the slug, and every reference to such an anchor is then reported
as dangling while the definition sits in the file.

## A slug anywhere but at a heading of its register's level in the register's home defines nothing, and is reported as a misplaced definition `subject:a-slug-elsewhere-defines-nothing`

A slug anywhere but at a heading of its register's level in the register's home defines nothing
and is reported as a misplaced definition: at a heading of another level, level one included, in a
table cell, at the head of a plain line, in the middle of a line, as a second slug on a definition
line, in a file that is no register home and no section home of the harness — a Rust comment
included — or in a directory home's README.

- **A table cell defines nothing.** A decision written as a row has no heading, so the outline does
  not list every decision, and one register would have two definition sites.
- **A slug at the head of a plain line is reported, not accepted.** It is neither a definition
  nor a reference, so every pointer at it dangles and the site itself is named. Accepting it
  beside the heading form would leave the two indistinguishable, and a project moving off the
  line-head form could not tell which of its slugs are left to move.
- **A mid-line slug is a pointer written in the definition form**, and recording it is what makes
  such a pointer visible: a census found such pointers in thaum's design homes, checked by
  nothing, in the message of 86adaf6.

**A fenced heading is an illustration, so a fenced slug neither defines nor is misplaced.** A
definition site is a heading, and the scanner already reads no heading inside a fence; the one
stance covers both. This is the one place a fence still suppresses anything in the grammar —
references are live in a fence for every kind, per `design@model@a-reference-is-live-in-every-prose`.

## A heading is a line that opens with `#` marks, and a heading markdown reads in any other shape is reported `subject:headings-open-with-hash-marks`

The checker reads a heading where markdown reads an ATX heading at the start of a line: one to six
`#` marks, at most three spaces in, then a space or a tab, then text. A line indented four spaces
or more, or by a tab, opens no heading, so a slug on it is a mention and defines nothing; so does
a line whose marks are followed by any other character, a no-break space included. Every other
heading markdown reads is reported in phase 2, at its first line, in every markdown document of
the walk: a setext heading, a line underlined with `=` or `-`; a heading that follows a list
marker or a block-quote marker on its line; and a heading with no text. The repair is to write it
as a line that opens with `#` marks and holds text, with no list or block-quote marker before
them. Where a line of `-` or `=` under a paragraph is meant as no heading, as a thematic break or
as text, the repair is a blank line above that line, after which markdown reads no heading there.

### Which passage owns a declaration?

A line in a raw HTML block or metadata can have exactly the spelling
of a subject heading. Opening a section there would create an entry
a reader cannot find in the rendered document. It could also move
the following declarations into that entry.

Use the Markdown parser to decide where sections start and end.
Check the spelling on the original line at each section start.
The rendered title alone loses the distinction between text and
an identifier in backticks. A slug on a heading-shaped line outside
a section opening cannot define a heading entry.

Recognise metadata only at the document opening. The Markdown
extensions for plus and dash delimiters also accept blocks farther
down. Letting them do so can swallow a real heading between thematic
breaks, including the boundary of an issue supplement. Mask the
opening block without moving the byte offsets of the text that follows.

A file entry can start in frontmatter. Its body includes the sections
that follow the preamble. A heading entry takes its extent from its
section, including nested headings. Use that same boundary for checks
and consultation so a reader can see the premises the checker examined.

### What happens to unsupported headings?

Report unsupported forms in phase 2 under
`design@knowledge-architect@phases-gate-the-report`. An unsupported
section can hide an entry or change the enclosing section of a plan
item. Both can invalidate findings about identities. Requiring a
single line starting with hash marks also lets contributors locate
definitions with a line search.

Rust comments can contain Markdown, but their enclosing scopes are
Rust items. A comment underlined with dashes needs no heading repair.

- `relies-on` `design@model@an-entry-is-a-heading-at-the-register-level`
- `relies-on` `design@knowledge-architect@phases-gate-the-report`

## An entity of a register belongs to its anchor and is unique inside one register instance, and a reference to it names all three, `` `<kind>@<anchor>@<id>` ``, but where the tool fixes the anchor `subject:an-entity-belongs-to-its-anchor`

A definition is owned by where its document sits — the deepest anchor whose path holds it, and
the register whose home holds it — rather than by anything the line says, so moving a document
moves the entities in it. Two anchors may therefore each record an entity they call the same
word, and two registers of one anchor may too, which is what naming the kind and the anchor in a
reference buys. A reference with no anchor, read as one inside its own anchor, would name different
entries depending on the file it sits in, so moving a document would silently retarget it. The id of a heading-register entity is called a slug.

**A harness kind names no anchor**, per `design@model@harness-kinds-cited-without-anchor`: its entities live
where the harness puts them, one namespace per kind, so an anchor would carry no information.
**Nor does a register the project's root alone carries**, per
`design@model@root-register-reference-has-no-anchor`: its entities belong to the root's anchor,
which the tool fixes, and the reference is read there. The refusal of a reference that names no
anchor holds for every other kind.

**The separator is `@`, over `#`**, which entered the tree with the first migration to qualified
references carrying no argument of its own, and would have cost no migration of the slug
references. `#` loses on collision: it is a Rust attribute opener and a markdown heading marker,
both of which sit inside code spans in thaum's tree, and `:`, the other candidate, is a Rust path
separator; `@` meets almost nothing in Rust and only email addresses in prose, which never sit in
backticks here.

## A reference that resolves to nothing is reported, with the repair its failing segment needs `subject:an-unresolved-reference-is-reported`

Identify the part of the citation that needs repair. An unknown anchor needs
the list of anchors. An anchor lacking a register needs the carriers of that
register. A plan item named outside the plans needs the whole plan's form.
Only once the anchor and kind fit is a missing id the reader's problem.

In a file a glob of `[walk.citation-free]` matches, at either level, a span the level refuses is
not resolved, so it meets none of these ways: it is that level's finding, whose repair is a rewrite
in words, per `design@check@citation-free-paths`; at the level `all` the level refuses every span
that parses as a reference.
The third way is reached by any anchor that does not carry the register: a location that does not
declare it, or a component naming an opt-in register, as the `spec` register only the anchor
`plans` and the milestones carry. A kind resolved outside the table has ways of its own, each reported as the repair it
needs: `path` and `planned` against the tree, per `design@model@every-path-names-its-anchor` and
`design@model@planned-path-form`, and `register` against the anchors, per
`design@model@register-home-reference`.

**A suffix after the id is a case beside these, in every kind: a reference that resolves to
nothing as written is judged again without it.** An id or a path that ends in a line number or a
fragment, the shapes the unanchored lint reads after a path in
`design@model@path-shaped-span`, and resolves to nothing, cannot be repaired by
defining that id, since the id grammar refuses `:` and `#`, nor by repairing a path whose file
exists. Where the form without the suffix resolves, the repair is to drop the suffix and name the
point inside the target in prose; where it does not, the finding is the one that form meets, and
its repair says to drop the suffix too. A reference that resolves as written is kept, suffix and
all, as it would be with no suffix: a path the ignore rules cover, per
`design@model@ignored-targets-are-not-asserted`, a planned path whose target does not exist, per
`design@model@planned-path-form`, and a file whose name holds what reads as a suffix. A planned
path whose target exists once the suffix is dropped points into it, which the planned form cannot,
and is told the form that target is cited by, whatever its written form gives. The two
conditions the lint puts on a suffix, an extension before it and a letter opening a fragment, are
not asked: they tell another tool's notation from a pointer, and a span with an anchor is a pointer
whatever follows its id. An escaped path that names nothing here resolves as written, so it is not
judged again.

## A span read as a reference is recorded and reported when it resolves to nothing, never dropped `subject:an-unresolved-reference-is-never-dropped`

A span the candidate rule reads as a reference, in a file the walk reads, stays in the model
whatever it resolves to, and one that resolves to nothing is a finding, whose repair is
`design@model@an-unresolved-reference-is-reported`'s. In a file a glob of
`[walk.citation-free]` matches, at either level, a span the level refuses is not resolved and is
the level's finding whatever it names, per `design@check@citation-free-paths`, so none is dropped
there either. The scanner could require a resolvable shape
and see nothing without one, which needs no finding and no migration. It would also mean every
pointer written in an older form with an `@`, as `<anchor>@<path>`, stops being checked with
nothing saying so; the older form with no `@`, a slug with a hash sign, is read by no check, per
`design@check@hash-slug-span-read-by-no-lint`. A silent false negative passes a tree that does not
conform, against `design@check@meaning-of-a-pass`: a tree that passes the checker conforms to
the reference grammar in the texts the checker reads, save what a declaration switches off. The
frozen files of a harvested slice are none of those texts: they leave the walk, and are parsed for
their definitions alone, per `design@model@a-harvested-slice-is-frozen`. The
candidate rule that bounds this is `design@model@at-span-candidate-rule`.
