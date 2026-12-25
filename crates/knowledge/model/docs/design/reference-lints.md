# Model design: Reference spans

Technical prose is full of text that resembles a citation. This area
explains which spans the model reads as pointers and which it leaves alone.
Both mistakes matter. Missing a real pointer lets it go stale unnoticed,
and claiming ordinary notation makes authors rewrite sentences that were
fine. What a recognised citation may name is explained in
`design-area@model@entities-and-headings`.

## Recognise a citation by the word before its first at sign `subject:at-span-candidate-rule`

Authors put email addresses, Git remotes and package versions in backticks
as readily as citations, and all of them contain an at sign. The model needs
a way to tell which ones make a claim about this project's record.

The word before the first at sign usually settles it. If it is a kind the
project knows, the author has started a citation, and anything wrong with
the rest deserves a finding. If it names an anchor, the author probably left
out the kind, which is how paths were written before kinds were required.
Otherwise the span is left alone unless the rest of it reads as a citation, so
a package version such as `serde@1.0` or an email address needs no special
treatment.

The scanner records every span that contains an at sign and no space,
backtick or angle bracket. It cannot judge them because it doesn't know the
project's registers and components. The resolver has that knowledge and
applies the rule. Keeping the undecided spans in the model also lets someone
investigating a suspected miss use `cargo klarch model` to see whether the
scanner noticed the text at all.

### Why does the number of segments depend on the kind?

A citation usually has three segments, the kind, the anchor and the id. Two
exceptions follow from what the kinds mean. A path may itself contain an at
sign, so everything after its anchor belongs to the path. An entry of a
register that belongs to the whole project has no anchor to name, under
`design@model@root-register-reference-has-no-anchor`.

The arity comes from the kind and never from counting the segments first.
Counting would let a forgotten anchor turn one valid form into another. With
the kind known, `design@<id>` is a design citation with a segment missing,
and the finding can say so.

### What happens to words that used to be kinds?

A project upgraded from an older release may still cite retired registers or
the old kinds of plan entry. If those words became unknown, every such
citation would fall silent on the day of the upgrade. The rule keeps
recognising them so that the finding can ask what the citation was for.
`design@model@harness-kinds` reserves the retired instruction kinds for the
same purpose.

### What if the kind is misspelled?

A span such as `desing@<anchor>@<id>` with real names in it once passed the
check in silence and was absent from the target's list of uses. Thirty
citations in one plan were written with a shortened kind, and only a reviewer
reading the text found them.

An unknown first word is therefore reported if the second is an anchor or a
working document and the third has the shape of an entry's id or of an area's
path. The finding gives the kinds to choose from. The same rule reports the
citations that remain after a project removes a register of its own.

An email address with a plus tag has one at sign, and a version such as
`serde@1.0` has no anchor in it, so both stay silent. We looked for false
findings in this repository and in Thaum in December 2026 and found none. We
do not compare the word with the known kinds, because the names after it say
enough, and a distance would leave the question of how many letters may differ.

#### What still escapes? `tag:warning`

A citation without an anchor has a single at sign, like an email address. A
misspelled kind therefore still passes in silence before the id of a goal, a
principle, an assumption or a working document, and so does a misspelled
`register` in `register@goal`.

A typo in the anchor as well as in the kind leaves nothing to recognise. So
does a misspelled `path` before the name of a file, since a file name with an
extension has not the shape of an id, and a misspelled kind before an id that
a `#` follows. If you meet such a span, look for others like it, because no
run will point to them.

### Where does the rule claim too much?

The first word can be an anchor by coincidence. This repository has a
component called git, and the usual address of a GitHub remote starts with
that word and an at sign. Writing such an address in backticks here gives a
finding about a missing kind, while the same text passes in most projects.
A placeholder for part of the address avoids it.

### What if nothing stands before the at sign?

An author can forget the kind and write `@<anchor>@<path>`. The span is
reported as a citation with an empty kind if the word after the first at sign
is an anchor and a second at sign follows.

We once reported every span with an empty kind and a slash, because
`@<path>` had been an escape for paths. Other tools use the same shape. A
scoped package of the JavaScript ecosystem such as `@types/node` got a finding
about a citation nobody wrote, and so did an import line in agent
instructions. The narrower rule leaves both alone. A project that still
holds the old escape no longer learns of it.

### Why not read the lookalikes of the at sign?

The fullwidth sign used in East Asian typography is an example. Accepting
lookalikes would add every script's punctuation to the grammar for a mistake
nobody has reported.

## Recognise an unanchored path by its shape `subject:path-shaped-span`

An author who writes `docs/<file>.md` in backticks with a real name is
probably pointing at a file. Without an anchor, the reader has to guess
which component is meant, and the pointer goes stale when the file moves.
The model needs to notice such spans even though nothing in them announces a
citation.

It looks for at least two segments of path characters. A single segment is
more often the name of a crate, a command or a file being discussed, and
would report far more names than pointers. The checker then decides which
path-shaped spans concern this project under
`design@check@unanchored-path-first-segment-here`.

### When is a colon or a hash part of a path?

Editors print a location as a path followed by a line number such as `:12`.
A web address can end in the name of a heading. Both still point into a
file, and ignoring them would let an author escape the check by being more
precise.

The same characters mean something else in container images and issue
trackers, where a version or a number follows a name with a slash in it. A
file extension separates the cases well. The ending is read as a location
only after a name with an extension, and a fragment must open with a letter.

### What is left alone?

- Plain prose may mention a path. The backticks are what presents text as an
  exact name.
- A span with a space may be a command or a phrase. A path containing a
  space is missed along with them.
- A span starting with `~/` or an environment variable names a place on
  someone's machine, outside anything the checker can see.
- A path written with backslashes is missed. No checked project was found to
  use them.
- An angle bracket marks a placeholder, so documentation can show the shape
  of a path without needing an exemption.

A survey of the projects then using the checker supported leaving out the
first four. If one of them turns out to hide real pointers, count what the
wider shape would report in a project whose citations are already sound.
That count estimates the false findings authors would have to live with.

## Report a pointer broken across two lines `subject:a-span-is-one-line`

Wrapping a paragraph can split a long citation in the middle. A renderer
joins the halves with a space, so the reader sees a damaged name. The model
reads spans line by line and sees no complete span on either line. The
citation would leave both the check and the list of uses while the text
still looked deliberate.

The scanner joins the two halves and reports them when the result would be a
citation or a path. The author puts it back on one line. A wrapped command
or phrase loses nothing by the line break and stays silent.

### Why not simply accept the joined text?

Accepting it would let the check pass over a citation that readers see
broken. Search has the same difficulty, since a fixed-string search for the
target finds neither half.

### What if the backticks are misread?

The Markdown parser says which backticks form a span, so what we join is what
a reader sees as one name. A stray backtick can still pair with the opening one
of a citation.

Citations complete on one line are therefore recognised line by line, without
asking the parser. If they came from its spans, a stray backtick would silently
remove the next citation from the check.

### Where is a broken citation not reported?

The parser marks no span in a code block, in a block of raw HTML or in the
metadata at the top of a file. A citation broken there leaves both the check and
the list of uses, while one complete on its line is still checked.

A page shows a code block as it was typed, so its reader does not see a damaged
name. In a block of HTML such as `<details>` the reader does, since a browser
turns the line break into a space. We accept that loss. The reader of backticks
that we had before reported such a citation, and we found none when we compared
the two on this repository and on a project that uses the tools.

## Check citations inside code blocks `subject:a-reference-is-live-in-every-prose`

A code block looks like an obvious place to stop checking. In design records
it often holds a sketch of real code whose comments name the decisions
behind it. Treating fenced text as data was tried during the parser's
development and lost 34 citations from design sketches. They would have gone
stale while the sentences around them were kept current.

A citation is therefore checked wherever the text is prose, fences included,
and for every kind. The meaning of a name doesn't change with the frame
around it.

### How can documentation show a form without using it?

Put a placeholder in angle brackets, as in `design@<component>@<id>`. The
scanner skips it, and a reader can see that a value has to be supplied. An
invented name that looks real would be checked and might one day exist.

### Which text is not prose?

Program data is not. A Rust string bound to a name is read as data under
`design@model@grammars-not-prefixes`, while other strings are currently read
as prose. The files that a plan preserves as supporting material lie outside
the check, as `design@model@a-harvested-slice-is-frozen` explains. A project
can also declare that a file's readers cannot follow citations. Its spans
are then judged under `design@check@citation-free-paths`.

## Cite project-wide knowledge without an anchor `subject:root-register-reference-has-no-anchor`

A goal belongs to the project as a whole. Requiring an anchor would make
every author write the project's name in each citation of a goal, and the
name would tell the reader nothing. It would also defeat text shared between
projects. Our methods tell contributors to read `register@goal`, and that
instruction works in every project because no project's name appears in it.

A goal is cited `goal@<id>` and the collection `register@goal`. Principles
and assumptions are cited the same way, although they are written inside the
design of a particular component. They can move to another subject when the
reasoning is reorganised, and their citations survive the move. The model
keeps the place where each is defined, as
`design@model@design-principles` explains.

### Why can the anchor be omitted here and nowhere else?

The tool itself gives these kinds a single namespace, and no project setting
changes that. A register declared by a project may have one carrier today
and gain another with an edit to the manifest. If its citations had omitted
the anchor, they would all become ambiguous at that moment.

A heading of a working document keeps the identifier of its document for a related
reason. Many documents can each have a heading with the same name, so the document
is part of what is being said. See `design@model@plan-item-scope`.

### Why is the anchored spelling refused?

Accepting `<kind>@<anchor>@<id>` for a goal as well would seem harmless. A
search for the uses of a goal would then need both spellings, and a rename
could miss one. The finding gives the shorter form as its repair, so there is
only one way to name each entry.

### What else was considered?

The owner chose this form among several that would have worked.

- The generic `*` could have stood for the root. Under `path` it means every
  component's own copy, so one sign would have carried two readings.
- A reserved word could have named the root in every project and given files
  at the root a shared spelling too. Whatever word is reserved is lost to
  component names, and an ordinary login such as `root@<host>` would have
  become a finding.
- The goals could have been mentioned in words. Nothing would then have
  shown which text depended on a goal.

A shared spelling for files at the root of any project is still missing. It
is one of the needs collected in
`issue@check@pointers-written-bare-to-clear-a-finding-reach-no-check`.

## Name historical Claude instructions by kind alone `subject:harness-kinds-cited-without-anchor`

This concerns trees made when knowledge-architect installed skills, agents
and a primer for Claude. Where the rest of the layout passes today's early checks,
these citations still need a stable reading. See
`design@model@installed-entities-from-the-tree`. Current projects cite a decision of their
own or refer to a method by its activity, as `design@model@harness-kinds`
explains.

Claude gave each kind of instruction one place in a project. A skill was
unique by name, and there was one primer. An anchor would have repeated
what the kind said.

| Cited passage | Form |
| --- | --- |
| A skill or an agent | `skill@<name>` or `agent@<name>` |
| One of its sections | `skill@<name>@<slug>` or `agent@<name>@<slug>` |
| A section of the primer | `primer@<slug>` |
| A section of the root CLAUDE.md | `instructions@<slug>` |

### Why does a section carry its owner's kind?

A separate kind for sections would have given every kind a single meaning.
The citation would no longer have said whether the section belonged to a
skill or an agent, a distinction the owner considered important. The kind is
read first, so no anchor may take one of these names, under
`design@model@anchor-names-unique`.

The `instructions` kind describes the role of the old CLAUDE.md. It never
names a section of AGENTS.md. Someone converting such a citation has to find
the decision or the activity that the passage supported, because no
mechanical replacement preserves that meaning.

- `relies-on` `design@model@anchor-names-unique`

## Give sections of historical instructions stable names `subject:section-homes-carry-slugs`

In projects with those instructions, records cited individual sections of
the installed instructions. Section titles were edited and reordered often.
A slug on each level-two heading let those citations survive, and a renamed
slug showed which records had depended on the section.

The root CLAUDE.md, the primer, the skills and the agents are read this way
in such a tree. Every level-two heading outside fences and metadata needs a
slug that is unique in its document.

### Who has to repair a missing name?

Projects received copies of our instructions that they couldn't usefully
edit, since the next upgrade would restore them. A finding on a section of a
copy would have asked them to repair our text. The copies therefore define
sections without being judged for missing names, while sections written by
the project are. What is still checked in a copy is described in
`design@check@installed-files-outside-the-walk`.

The shared introduction, the generated handbook and a project's additions to
it define no sections that can be cited.
