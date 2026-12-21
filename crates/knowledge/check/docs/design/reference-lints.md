# Check design: Reference spans and their lints

## Reference spans and their lints `group:reference-spans-and-their-lints`

**The assembled CHANGELOG.md at the root is read by none of the lints**: it is a generated file,
outside the walk. Each crate's CHANGELOG.md is in the walk, at the citation-free level `all`, per
`design@knowledge-architect@changelogs-hold-no-citation`, where every span shaped as a reference is
a finding, per `design@check@citation-free-paths`.

### A slug written with a hash sign in backticks, `#<id>` or `<word>#<id>`, is read by no lint `##hash-slug-span-read-by-no-lint`

A backticked `#<id>` or `<word>#<id>` is text. It holds no `@`, so it is no reference, and no lint
reads it, whatever its id and its word name: an entry of this project, an anchor, a kind, or
another tool's notation such as an issue number `#123`. A pointer written in that form is checked by
nothing, and goes stale unseen when its entry moves or leaves.

It was the slug reference before the `<kind>@<anchor>@<id>` grammar, and no released checker read it
as a reference: the grammar landed in the commit "[knowledge] The entity table and the
`<kind>@<anchor>@<id>` grammar: one resolver over design, goal, tripwire and path; slugs and paths
become the references family", which the tag `v0.1.0` contains, as `git tag --contains 5d2ae499`
lists. So no project that adopts a released checker ever wrote the form as a pointer, and the
histories that hold it are this repository's, before that commit, and thaum's, at least 500 commits
back on the owner's report. A target project that never used the form loses nothing by the silence, so
`design@knowledge-architect@development-scope`, which forbids removing coverage because a current target project
does not need it, does not rule against it: the reading taken is that the histories holding the form
are a closed set, fixed before the first release, rather than a need of the projects that exist
today.

The owner reported a span copied from that far back as unlikely, and a slip of the same shape, such
as a thread's name written as a backticked `#<slug>` in a plan document, as very likely caught by
review. The form read by no lint over a lint that reports it, which no goal ranks: the owner's
ranking. The lint not kept reported the span wherever its id was an entry some register defines or its word
an anchor or a kind, so that a slug reference the migration to the `@` grammar missed, or one copied
out of a history that holds the form, would be checked. thaum's history holds the form in 63 of
the 500 messages before its commit e95c4210, "[knowledge] Record the core and family split: three
new heads, five rewritten in place", as this command counts, run in thaum:
`git rev-list -500 e95c4210^ | while read c; do git log -1 --format=%B $c | grep -qP '\x60(\.?[A-Za-z0-9][A-Za-z0-9._-]*)?#[a-z0-9][a-z0-9-]{2,}\x60' && echo; done | wc -l`.
One reporting every such span, another tool's notation included, found a single finding in the
census of the commit "Report an unanchored path or a retired slug form only where it names
something of this project", an issue number. Another tool's
notation stays silent so that a project that never used the form does not rewrite its own notation
to pass, which serves `goal@accessible-adoption`. A span of this form that reaches the
main branch past a review, naming a live entry, defeats the owner's premise and reopens the choice.

### The interpretation register's old entry numbers are read by no lint `##interpretation-numbers-read-by-no-lint`

A bare `R` followed by digits, the entry number of an interpretation register, is text. The numbers
were thaum's own, and a lint naming them would belong to thaum's extension rather than to `check`.

### A reference-shaped token outside backticks is a finding in every prose region the checker reads, unless a backticked reference to an issue entry stands in the same paragraph `##reference-shape-outside-span`

A token outside every backtick span and every quotation, in a document, a Rust comment, an unbound
string literal outside the checker's own source or a commit message, fenced blocks included, is a
reference written without its backticks when it starts with a kind the entity table knows and has
the segments a reference of that kind takes, as `design@model@at-span-candidate-rule` segments a
backticked span, each in its grammar: an anchor name or `*`, and an id of two segments or more, per
`design@model@two-segment-ids`, a register's name for the `register` kind. So an email address, a
URL or a git remote never matches: its head is no kind, or its last segment is no id. The token
starts after a character that is no letter, digit, `@`, `/`, `.` or backtick, and ends at
whitespace, at a `]`, which closes a link's text, or at an apostrophe, which opens a possessive,
less the punctuation that ends a sentence or a clause and the markdown that closes an emphasis or a
quotation around it. A token holding an angle
bracket is a placeholder, and is silent. The finding names its repair, the token in backticks, and,
where the token names nothing of this project, a rewrite of the sentence; in a file a glob of
`[walk.citation-free]` matches, it names the rewrite in words alone at the level `all`, and at the
level `entries` where the level refuses the token's span, while a token whose span the level
admits keeps the token in backticks, per
`design@check@citation-free-repairs-name-admitted-forms`; `check --fix` writes
nothing for it, as for the other lints on ids, per `design@check@id-lints-write-no-fix`.

**Beside a backticked reference to an issue entry, in the same paragraph, the token is silent.** It
is then the first exception of recording guidance: text in the checker's
syntax that no checked form expresses, written beside the issue that records the missing form. The
check reads the exception mechanically rather than leaving it to review, so the escape stays
available and nothing else clears the finding. **A quotation is read by none of the lints on ids**,
per `design@check@quotation-read-by-no-id-lint`.

The token is the same defect in any prose, so the check reads every region the scanner reads,
fenced blocks included, as `design@model@a-reference-is-live-in-every-prose` reads a fence. A
harvested slice's files are read by none of the lints on ids: they are read for their definitions
alone, per `design@model@a-harvested-slice-is-frozen`. The
nearest rival, the check limited to the `%%` comment lines of the shipped text, adds a rule with no
reason behind it: a token written without its backticks in a design home dangles as silently as one in a comment line. The census taken in the design
discussion, kept in its spec, `path@elsewhere@docs/plans/specs/defined-ids-outside-references.md`,
found such tokens in this repository, every one a pointer, and none in thaum. Re-take it with
`cargo klarch check` over a tree that has not rewritten such tokens, such as another project's at
its upgrade, counting this lint's findings: a finding on a token that is not meant as a pointer
reopens the regions the lint reads. The lint reports a token a writer stripped of its backticks,
which is the evasion
`design@knowledge-architect@plain-text-is-no-repair` refuses, and serves
`design@check@meaning-of-a-pass`.

**Relies on:**

- `design@knowledge-architect@plain-text-is-no-repair`
- `design@model@a-reference-is-live-in-every-prose`

### A backticked span that is exactly a defined id is a finding, whose repair names every reference the id can take `##backticked-bare-id`

The scanner records every backticked span that is one word in the grammar of one segment or more,
a span wrapped across a line break at one of its hyphens joined, outside a quotation, per
`design@check@quotation-read-by-no-id-lint`. A lint of the last phase
reports such a span when the entity table defines its id: a register entry's id, a plan document's,
a slice's, in historical installed snapshots a skill's or an agent's name, a section slug of a skill, an agent, the primer or the
root CLAUDE.md, and an item's id inside its own plan, the only place an item may be cited, per
`design@model@plan-item-scope`. An id a harvested slice's frozen files define is defined like any
other, per `design@model@a-harvested-slice-is-frozen`. Its repair is the entry's reference, or, in a file a
glob of `[walk.citation-free]` matches, at either level, a rewrite in words, per
`design@check@citation-free-repairs-name-admitted-forms`. A section slug is in scope as a
register's id is: the census of the design discussion, kept in its spec,
`path@elsewhere@docs/plans/specs/defined-ids-outside-references.md`, found 34 plain hits on 10
section slugs in this repository, most of them pointers written in words. Under `harness = []` the table defines no harness
kind, per `design@model@harness-kinds`, so their names and slugs are silent. A commit message is
judged as every lint is, per `design@check@message-references-resolve-in-either-tree`, so a span naming an
entry the commit deletes is reported against its first parent's tree, and the candidates of both
trees are listed in one finding.

**A bare id can look like a reference.** Readers may recognise the
intended entry while a reverse lookup misses the use. Renaming or
deleting the entry can then leave a stale pointer. A checked citation
identifies the kind and anchor and makes the use discoverable from
the target. See `design@knowledge@citation-purpose`.

The nearest rival, no finding and a
listing of such spans in `show`, leaves every such pointer silent until a reviewer reads it: the
census found the bare ids to be pointers, one here and about 11 in thaum, against 3 in thaum that
were not.

**The match is exact against the table.** A crate's name, an id of another project and an id whose
entry has left are silent, so the lint reports no span that names nothing here. Every id has two
segments or more, per `design@model@two-segment-ids`, so no ordinary word in backticks is a
defined id. Rename a hyphenated term that collides with one, per
`design@check@plain-word-lint`. A project skill can collide only in an
installed snapshot, per `design@model@harness-kinds`. The census of the design discussion found few spans that
were no pointer, in thaum thread names backticked in a plan table against a rule of design
guidance. Re-take the false positives with `cargo klarch check` over a tree that has not
rewritten its bare ids, such as another project's at its upgrade, counting this lint's findings: a
finding on a span that is not meant as a pointer reopens the exact match.

**An id that several entries define gets one finding, which lists every reference it can take and
chooses none.** A skill and an agent of one name, and an agent's section slug shared by three agents,
are among the cases the census found, 18 such ids here and 41 in thaum, in the spec named above. Choosing the nearest definition would make the checker supply a meaning the writer did not
write, so the writer chooses. The same holds for the plain-word lint.

**Relies on:**

- `design@model@two-segment-ids`

### A plain word that is exactly a defined id is a finding `##plain-word-lint`

A word outside every backtick span and every quotation, per
`design@check@quotation-read-by-no-id-lint`, in every prose region the checker reads, that is
exactly a defined id, as `design@check@backticked-bare-id` defines one, an id a harvested slice
defines included, per `design@model@a-harvested-slice-is-frozen`, is a finding. A word is bounded as
an id is: no letter, digit, hyphen, `/`, `@`, `#` or brace on either side, and no `.` followed by a
letter or a digit after it, so a file name, a path, a reference, a slug with its hashes and a
template's placeholder holding an id are no word, and an id that ends a sentence is one. A URL and
an HTML comment inside a line hold no word. The value of a frontmatter `name` line is the name a
skill or an agent is defined by, not a mention, and is not read. Its repair names the reference, and
adds what to do where the word is meant as an ordinary term: the entry, a design entry as any other,
is renamed so that its slug is not an ordinary word, since a slug that is an ordinary word collides
with the prose that uses the word; a goal is renamed by the owner, through its project's
goal-setting, since a goal changes only through the owner, per `goal@owner-direction-and-authority`. A slug has
no reason to be used as an ordinary word, and that is the only way the lint reports a wrong use
reliably. In a file a glob of `[walk.citation-free]` matches, at either level, the repair names a
rewrite in words in place of the reference, and adds the same rename, per
`design@check@citation-free-repairs-name-admitted-forms`. For historical installations the
table also contains the installed section slugs. A reference can
dangle there just as in a project document. Under the shared
entry, those slugs supply no identifiers.

A word meant as an ordinary term probably shows a slug wrongly chosen and not specific enough. The
census of the design discussion, kept in its spec,
`path@elsewhere@docs/plans/specs/defined-ids-outside-references.md`, bore it out in thaum, where it
sorted the hits: every plain hit that was no pointer came from a subject slug, and every other hit
was a pointer written in words. Its scripts are in no tree, and the built lint is the instrument:
re-take it with `cargo klarch check` over a tree that has not rewritten its plain ids, such as
another project's at its upgrade, sorting this lint's findings; a finding on a word that is no
pointer and whose slug names no subject reopens the repair that renames the entry. The rival, a
listing of such words in `show`, rested on the noise of a first census, 713 plain hits in thaum
and none meant as a pointer in the sample, and would leave those pointers unchecked; it is the
first candidate where the owner rules a finding of this lint to be on a word that is neither a
pointer nor a subject slug. A slug kept as a concept index,
so that a term's mentions read as its pointers, buys little: a pointer should be a
reference, and `show` lists every citation of an entry. Its cost is bounded by
`design@check@id-lints-cost-bound`.

### A quotation is read by none of the lints on ids `##quotation-read-by-no-id-lint`

A quotation is text between `"` and `"`, or `“` and `”`, within one paragraph, or a blockquote
line. None of the three lints on ids, `design@check@reference-shape-outside-span`,
`design@check@backticked-bare-id` and `design@check@plain-word-lint`, reads one. A quotation is
someone else's words, such as the owner's ruling on a thread named by its slug, or the rules text of
a specification, which its writer may not respell, so a finding there would have no repair the
writer may make. A quotation left open ends at its paragraph, which ends at a blank line, a heading,
a fence's edge, a list item or a table row, the blocks a renderer shows apart, so it cannot silence
the rest of a file. A pointer someone writes inside a quotation goes unchecked, which is what the
exemption costs. The nearest rival, no exemption, would report words the writer may not change.
This exemption applies the exception that recording guidance makes for quoted text.

### `check --fix` writes nothing for the lints on ids `##id-lints-write-no-fix`

The three lints on ids, `design@check@reference-shape-outside-span`,
`design@check@backticked-bare-id` and `design@check@plain-word-lint`, report, and none has a fix:
no respelling of a hand-written file is among the fixes `design@check@fix-scope` admits, per
`design@check@safe-fix-definition`. No recorded decision admits respelling a span into its
reference.

**Relies on:**

- `design@check@fix-scope`
- `design@check@safe-fix-definition`

### The lints on ids make a check over this repository no more than 10% slower than one without them `##id-lints-cost-bound`

The lints on ids are `design@check@reference-shape-outside-span`, `design@check@backticked-bare-id`
and `design@check@plain-word-lint`. **They cost little time.** The bound is re-taken with
`klarch check` over this repository, release build, median of five runs on one machine, against the
same commit built with the lints' arms and the scanner's reading for them removed: a run that takes
more than 10% longer than that one reopens the scan. That baseline is the second of the two that
the commit "[core] A defined id written outside its reference form is a finding, every id has two
segments, and the spec's design audit" took, the one it marks as outside its acceptance criterion's
observable, which removed the arms alone. No tree holds its patch; it removes, in `judge_part` in
`path@check@src/check/references.rs`, the arm on `Observation::BareName`, `Observation::PlainWord`
and `Observation::UnquotedReference`, and, in `scan` in `path@model@src/scan.rs`, the call to
`outside_backticks`, its result replaced by an empty list. The bound of 10% over another, which no
goal ranks: the session's ranking.

### A file the manifest declares citation-free holds no reference at the level `all`, and none naming the project's own entries or anchors at the level `entries` `##citation-free-paths`

Which files a project declares, at which level, by which globs, is
`design@model@citation-free-globs`. The rule over each level is this head's, written in
`path@check@src/check/citation_free.rs`.

**At the level `all`, every span that parses as a reference is a finding, whether or not it
resolves, and no span of the file is resolved.** Such a file faces a reader that no reference
reaches, as a crate's crates.io page does, per `design@knowledge-architect@crates-io-page-file`: a
reference that resolves in the tree names nothing where the file is read, so whether it resolves
tells that reader nothing.

**At the level `entries`, a span's kind and its anchor give its verdict. A span the level admits is
resolved as anywhere else in a walked file; one it refuses takes the level's finding alone; in an
installed copy no span is resolved:**

| span | verdict |
| --- | --- |
| `skill@<name>`, `agent@<name>`, `primer@<slug>`, with a section where the kind takes one | admitted |
| `instructions@<slug>` | a finding: it names a section of the project's own root CLAUDE.md |
| a `path` or `register` reference under a reserved anchor, `*`, `plans` or `elsewhere`, `register@goal`, `register@principle` and `register@assumption` | admitted |
| a `path` or `register` reference under any other anchor, one the project declares or the checker constructs: a Component's, a location's, a plan document's, a directory entry's | a finding |
| `planned@<anchor>@<path>` | a finding: the form is legal only in a plan document |
| a reference to an entry of any register, a plan item included | a finding |

The anchor `plans` is reserved, though the checker constructs it, so a reference under it takes the
row of the reserved anchors.

The level distinguishes portable references from targets specific
to one project. The installed kinds in this table apply only to
historical installations per `design@model@harness-kinds`. A refused
span needs rewriting, so resolving it would give a second finding
whose repair the first undoes. Resolve admitted spans in walked files.
For historical copies apply `design@check@installed-copies-read-at-the-level-entries`.

**At both levels a placeholder passes**: a span holding an angle bracket is an illustration, which
the scanner does not read as a reference. A commit message is matched by no glob.

The cost accepted: a file at the level `all` cannot print an existing path of the tree in
backticks, and one at the level `entries` only in a form the level admits. How the findings of
other checks name their repair in such a file is
`design@check@citation-free-repairs-name-admitted-forms`.

**The declaration adds obligations and removes none**, so it is a member of
`design@check@the-regime-has-no-opt-out`: a matched file that passes would pass unmatched. This serves `design@check@meaning-of-a-pass`: a file a project
holds free of citations is held so by the check, not by a reading. One level refusing every reference would also reject
portable references such as the goals home and, in historical snapshots,
citations between the installed copies.

### A finding raised in a citation-free file names no repair that the file's level refuses `##citation-free-repairs-name-admitted-forms`

The lints on ids and the unanchored-path lint keep reading a citation-free file, and no repair a
finding names there is a form the file's level, per `design@check@citation-free-paths`, refuses,
since following it would raise the level's own finding in place of the old one. In a file at the
level `all`, every finding a span or a link raises names a rewrite in words, or a placeholder
where the sentence illustrates a form, since that level refuses every reference. In a file at the
level `entries`, so does every finding of a lint, of a malformed span, of an anchor in the kind's
position and of a link, and that of an admitted `path` or `register` reference that resolves to
nothing, each of whose repairs elsewhere names a form of the project's entries or anchors; the
repair may also name a form the level admits. Three findings keep their repair there, since it
names only admitted forms: a harness reference's that resolves to nothing, and a wrapped span's
and a reference's outside backticks whose span the level admits. No repair is the span with its
backticks removed, which `design@knowledge-architect@plain-text-is-no-repair` refuses and
`design@check@reference-shape-outside-span` would report.

The nearest rival, each finding naming in a citation-free file the repair it names elsewhere,
sends the reader to a form the level reports, so its repair trades the old finding for the level's
own. It serves `design@check@meaning-of-a-pass`: conformance is established by running the
checker and following its findings, not by a reader who knows the level's rules, so each repair a
finding names clears that finding rather than raising another.

**Relies on:**

- `design@check@citation-free-paths`
- `design@knowledge-architect@plain-text-is-no-repair`
