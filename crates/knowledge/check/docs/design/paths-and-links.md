# Check design: Paths, homes and links

## A backticked path-shaped span with no `@` is a finding only when its first segment names something this tree's listing holds `subject:unanchored-path-first-segment-here`

A backticked span with no `@` that is path-shaped, per `design@model@path-shaped-span`, is a
finding naming the grammar of `design@model@every-path-names-its-anchor` when its first segment
names a file or a directory this tree's listing holds. In a file a glob of `[walk.citation-free]`
matches, at either level, the finding's repair is a rewrite in words, per
`design@check@citation-free-repairs-name-admitted-forms`.

**A span whose first segment names nothing here is another tool's notation, and is silent**: a
media type `application/json`, a unit `km/h`, a git ref `origin/main`, the fixture path of a test,
a path on another machine. The first segment is read from the root, from every anchor that is a
directory, and from the document's own directory, a `..` climbing from each; a leading slash is
read from the root alone. Exclude a plan's directory and its descendants as bases for
this search. A plan anchor cannot supply the path citation the repair
would suggest. Within a plan, authors can use relative links to reach
nearby documents and supporting material.
Only the first segment is asked, so a pointer whose first segment is here and whose rest is not is
still a finding, and the anchored form it is rewritten in reports it dangling. A commit message is
judged against two trees, per `design@check@message-references-resolve-in-either-tree`.

**The listing alone answers; the ignore rules are not asked.** A pointer into an ignored directory,
such as a build output, is silent. Asking git costs one spelling per span and per place it is read
from, makes every root name a pointer under a whitelist `.gitignore`, and fails the run outright
for a spelling through a symlink, which git refuses.

Review of the proposed change reproduced those costs. A
spelling through a tracked symlink made `check` and `commits` exit 2 instead of giving a verdict.
Under a whitelist `.gitignore`, `/*` then its exceptions, `application/json` and `origin/main`
were findings again. A synthetic tree of 60 components and 20 000 distinct spans took about
nine seconds, against half a second when the listing alone answers.

**What it costs**: a pointer written after its first segment left the tree is silent, and so is
one whose first segment carries a typo or names an ignored directory; one written while its first
segment stood was reported then. **What it buys** is the silence of another tool's notation, which
is nearly every path-shaped span of a project new to the tool. Re-take it with `cargo klarch check`
over a foreign project carrying the required structure, counting the findings under each rule; a
census in which the silence hides a real pointer of this tree reopens it. The census that decided
it is in the message of the commit "Report an unanchored path or a retired slug form only where it
names something of this project". Reporting every path-shaped span
would let no backticked pointer pass unregistered, one written after its target's directory left
the tree included, with no read of the tree; in that census nearly all its findings were another
tool's notation, fixture paths of tests, paths on the user's machine and example paths in a
changelog, each to be rewritten or anchored at `elsewhere` before the project passed, and its one
real pointer, a stale one, is reported under this rule too. This serves `goal@accessible-adoption`.

Outside a file a glob of `[walk.citation-free]` matches, the repair of a span that carries a line
suffix or a fragment names the file and drops the suffix:
a reference is to a file, and a line number goes stale at the next edit.

- `relies-on` `design@model@every-path-names-its-anchor`

## A path reference names the deepest anchor that holds its target, inside meaning a proper descendant `subject:deepest-anchor-wins`

**The deepest anchor wins, and inside means a proper descendant.** A reference whose target
sits inside another anchor is refused with the right anchor named. What this buys is the
same property as `design@model@an-entity-belongs-to-its-anchor`. A contributor
moving a component can update its declared path while keeping citations
to files inside it. Searching for the anchor name can find these uses
even if the file names also occur in another component. An anchor's own directory is the one target with no
spelling under its own name, so it is named from an ancestor — a reference that names a
location, which a move is expected to break. A path reaching a plan or its contents gets a more
specific diagnostic first. A plan has its own form of citation and
cannot serve as a path anchor. See `design@model@plan-document-path-citation-refused`.

## Where can readers follow a relative Markdown link? `subject:links-are-navigation-rows`

A reader browsing a directory can follow links from its README.md or
index.md. Authored plan documents also support navigation. Elsewhere in
checked Markdown prose, a relative file link draws a finding. Check
navigation links against the linking file's directory.
For a heading register with a directory home, also check the reverse
question. Does the README link to every subdocument?

### Navigation within a plan

An author can divide a plan among several documents. A design sketch
may need to link directly to the measurements that inspired it.
Allow relative links from any authored document in the plan, including
a climb to the plan's own directory to reach another document or
supporting material. Check the target against the listing even though
the contents of supporting material stay outside the walk.

A link to a file checks the path, leaving any fragment unverified.
A fragment alone stays on the page. A citation of the undertaking
from elsewhere uses the plan's identity. See
`design@model@plan-document-path-citation-refused`.

### Which forms should a navigation check recognise?

The scanner recognises the inline form `[text](target)`, with an angle-bracketed target that may hold a space, and
with a title in double quotes, single quotes or parentheses after the target. It also reads the definition `[label]: target`
at the head of a line, which is the target a reference-style link `[text][label]` resolves
through; a label opening with `^` is a footnote, whose definition holds text. An image,
`![alt](target)`, is a link to its target.

**An HTML link, `<a href="…">`, is not read.** Markdown is where a row is written, and the
census of walked markdown finds no HTML link outside this paragraph:
`git grep -n -i --untracked '<a href' -- '*.md'`. One written as a row reopens this clause.

**Markdown documents only.** In Rust prose a markdown link is rustdoc's mechanism, resolved by
rustdoc against the crate namespace, and reading those as index rows would report every
intra-doc link.

One link shape alone, the plain inline form with a spaceless target, would keep the scanner one
pattern, but a row written in another shape was not silent: an angle-bracketed target was read
with its brackets and an existing file reported as missing, which a test in a navigation README
showed, and a README written with link definitions would have been reported as linking none of
its subdocuments.

That the backticked reference is the primary form of a pointer, and the link a second form for
navigation alone, is a design decision and no goal's: one primary form is easier to work with.
