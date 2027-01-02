# Check design: Paths, homes and links

Readers of a project meet file names in citations, in Markdown links and in
ordinary text. This area explains which of them the checker questions and
what a finding asks the writer to do. The meaning of the citations themselves
is explained in `design@model@every-path-names-its-anchor` and the subjects
around it.

## When does text in backticks count as a forgotten citation? `subject:unanchored-path-first-segment-here`

A writer puts a file name in backticks and forgets the anchor. The pointer
looks right and will never be checked. Ideally the checker would notice every
such case.

Backticks also hold media types, units, Git references and paths on other
machines. Text such as `application/json` has the shape of a path and is
nothing of the kind. A project trying the tools for the first time would meet
these first, and would have to rewrite sound prose before seeing a useful
result. This conflicts with `goal@accessible-adoption`.

### The first segment decides

The checker asks whether the first segment names a file or directory of this
project. If it does, the text is probably a pointer and the finding shows how
to cite it. The rest of the path is not consulted, so a stale path in an
existing directory is still noticed.

Writers shorten paths in different ways. The first segment is therefore tried
from the root, from the directory of each anchor and from the directory of the
document. The directories of working documents are left out as starting points because
their files cannot be cited by path. A relative link serves inside one.

When a file is configured to contain no citations, the finding asks for a
rewrite in words. A line number or a fragment is dropped in the suggested
citation, because the citation names a whole file.

### What remains silent

- A path whose first directory has been deleted looks like foreign text.
- A typing mistake in the first segment has the same effect.
- A path into an ignored directory is not questioned.

An existing citation of a deleted file is still reported, since its
form says that it is a citation. The gap concerns text that was never written
as one. `issue@check@pointers-written-bare-to-clear-a-finding-reach-no-check`
examines a related problem, where writers remove the marks from a citation to
silence a finding.

### Why the checker does not report every path

This was the stricter alternative. It would leave no backticked pointer
unnoticed. When the two rules were compared on a project that had not been
written for these tools, almost everything the stricter rule added was
another tool's notation. The one real stale pointer was found by both.

The commit message “Report an unanchored path or a retired slug form
only where it names something of this project” preserves the census.
That comparison covers one project. To repeat it elsewhere, run
`cargo klarch check` on a project with the required structure and examine what
stays silent. A real pointer of that project among the silent texts would be a
reason to revisit the choice.

### Why ignored files are not looked up

Asking Git about ignored paths would recognise pointers to build outputs. It
was tried and brought two problems. A project that ignores everything except
a list of exceptions made `application/json` a finding again. In the original
review a synthetic tree with 60 components and 20,000 distinct spans took about
nine seconds with the extra Git queries and half a second with the listing
alone. The list of the project's files answers without either.

- `relies-on` `design@model@every-path-names-its-anchor`
- `relies-on` `design@model@path-shaped-span`

## A path is cited through the closest anchor above it `subject:deepest-anchor-wins`

Components can be nested, so a file may lie below several anchors. The library
root of the model could be described from the project root, from the
`knowledge` component or from `model` itself. The checker accepts
`path@model@src/lib.rs` and refuses the longer forms, naming the accepted one.

### What a single owner makes possible

The citation tells the reader whose implementation is under discussion. The
longer forms would lead to the same file while presenting it as the
project's.

It also gives each file one spelling. A search for that citation finds the
uses that name the file, whatever words surround them. If the longer forms
were allowed, a contributor about to change the file would have to guess all
of them.

The same holds when a component moves. Citations through its name follow its
declaration. A path through the root contains its old directory and breaks.
`design@model@every-path-names-its-anchor` describes what a move still costs.

### The directory of the component itself

Closest means an anchor strictly above the target. A component's directory has
no path below itself, so it is cited from the closest anchor that contains it. Such a
citation speaks about where the component is, and moving the component breaks
it. We know of nobody who had to repair one after a move. If that becomes
a burden, the checker could accept a form under the component's own name.

Until 26 December 2026 the check accepted this directory through any anchor above, and `show` of one form did not list the uses of the other.

### Targets with a more specific citation

A file of a working document or the home of a register may also be below another anchor.
Correcting the owner of the path would lead the writer to a second refusal. The
finding goes directly to the form for the document or the register, as
`design@model@working-documents-cited-by-id-not-path` and
`design@model@path-to-a-home-is-reported` explain.

- `relies-on` `design@model@every-path-names-its-anchor`

## Where can readers follow a relative Markdown link? `subject:relative-links-only-in-readmes-and-working-documents`

Someone browsing a repository on a forge expects to click from one page to the
next. They may have none of our tools. A README.md or an index.md serves this
reader, and so do the files of a working document. Relative links are welcome
there and the checker verifies that their target exists.

In other checked Markdown documents, a relative link to a file is a finding.
Those documents hold explanations that are moved, quoted and searched, and a
link hides which component it depends on.
`design@model@every-path-names-its-anchor` gives that argument in full.

Links to web addresses are not followed. Links in Rust comments are left to
rustdoc, which resolves them against the names of the crate.

### What counts as a link?

The visitor clicks what the forge renders, so the Markdown parser decides. The
checker once looked for links with patterns, one line at a time. It missed every link
whose text went on to the next line, and it reported targets that a renderer
reads differently.

Brackets that Markdown leaves as text get no finding, even if their author meant
a link. An example is `[t](a(b)`, whose parenthesis is never closed. The page
shows the brackets, so its author can see the mistake.

### Two forms have a cost

The owner has noted that keeping both links and citations takes engineering
and has to be explained to each newcomer, while they rarely follow Markdown
links in the record themselves. The separation is worthwhile as long as the
two serve different needs. Links help a visitor move through pages. Citations
identify knowledge independently of the page. If citations became easy to follow
in the places where people read, part of the reason for links in the
record would go.

### Navigation within a working document

An undertaking may put its measurements beside its proposal. Its files move and
retire together, so a relative link remains correct throughout their life. Any
authored file can link to another, or to supporting material,
climbing no higher than the document's own directory. The target must exist even
when its contents are not checked.

From elsewhere, the document is cited by its identity. A README may also link
into it for a visitor. `design@model@working-documents-cited-by-id-not-path` explains
the citation and what such a link costs.

### A register's introduction must lead to its parts

When a register such as the goals is divided among several documents, its
README has to link to all of them. A missing link would leave part of the
collection unknown to a reader who starts there. Checking that existing links
work cannot reveal an omission.

Design and grounding collections present their areas with typed citations
instead. `design@knowledge@design-navigation` explains how readers move
through them.

### How far may a link climb?

A component's README may need to send a visitor to the project's introduction
or to a sibling component. The visitor cannot click a citation, so a link may
climb as far as the root of the project. A link to a page that moved is reported
like any other missing target.

If the README itself moves, a link with `..` can reach another page that exists,
and no finding says so. For example, a component's README links to the project's
introduction one directory up. Once the component is moved under another one, the
same link opens the README of that other component. Read the climbing links of
every README you move. Knowledge records use citations because of this silent
change, as `design@model@every-path-names-its-anchor` explains.

Two places allow less. In a working document a link stays inside the document, as
explained above. Among the goals it reaches only what lies below its file. A link
from a goal to a design would be the dependency that
`design@check@goals-home-cites-only-goals-and-root-homes` refuses.

A leading slash and a `.` segment are refused everywhere. The finding then gives
the same target as a plain relative link where one is allowed.

### The scanner also checks reference definitions outside the intended scope `tag:implementation-gap`

The intended scope is the ordinary inline link and image. We may limit the
forms the checker reads as long as authors can still express what they need, and
this form lets them, see `principle@conventions-for-modelled-knowledge`.
Fragments, HTML links and external addresses stay outside it. A link to a
heading can therefore survive the removal of the heading. Verifying fragments would mean reproducing
how each renderer builds its heading identifiers.

The checker currently also reads reference-style definitions, angle brackets
around a target and titles after it. Reference-style definitions go beyond the
intended scope. They were included because a README written with them would
otherwise appear to leave out all its parts. Whoever narrows the scanner should
consider that case first.

An HTML link to a missing file produces no finding. Handbook pages are
assembled from sources, so their links are checked where the pages are
published.

- `relies-on` `design@model@every-path-names-its-anchor`
