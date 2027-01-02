# Heading registers and declarations readers can rely on

## When should a heading register become a directory? `subject:heading-register-two-shapes`

A heading register keeps its entries as identified headings. Goals use
this shape, and so does a custom register declared with it. A short
collection reads best as one file. A long one can move to a directory
of the same name, whose README.md introduces the documents holding the
entries. A citation of the register names it in either shape, as
explained in `design@model@register-home-reference`.

### Two homes let a reader act on half the register

If goals.md survived beside goals/, a contributor finding one of them
would have no reason to look for the other. A new goal could land in
either. Require exactly one form for each component or location, and a README
in the directory form.

### An unlisted document is one nobody finds

The README links every document of the collection in reading order.
Report one it omits as well as a link that leads nowhere. Check the
documents in the walk, so an ignored scratch file needs no link. A link
inside a code example illustrates the syntax and lists nothing. A path
in backticks is a reference in prose and does not count as a row either.
For the accepted link forms see `design@check@relative-links-only-in-readmes-and-working-documents`.

The README itself defines no entry. An entry recorded there would
compete with the documents it introduces, which is the confusion
splitting was meant to end.

### Recognise the home by its owner

A definition counts when it sits in the home belonging to that anchor.
Matching file names by their ending would accept an identifier in any
document that happened to end in goals.md, including one inside a plan.

### Design and grounding use another arrangement

Their entries are subjects organised in nested areas, under
`design@knowledge@design-navigation`, which also explains why a design
register starts as a directory. Their maps list areas by citation. See
`design@model@files-found-first-maps-give-the-order` for how a map is read.

## What if a reader sees a declaration the tools silently ignore? `subject:retired-and-malformed-reliances-are-reported`

A contributor leaves a dependency in an old list under a bold “Relies on”
label. The reference resolves, so everything looks in order. A reverse
lookup never mentions it, because declared reliance is now written as
a bullet where the argument uses the premise. The next person to change that
premise trusts an incomplete answer.

### Report the retired labels wherever they survive

Look for the old labels for reliance and scope in every Markdown
document. A list can outlive the entry it described. Report a near
spelling too when it introduces a list. The same words in an ordinary
sentence declare nothing and pass. The author decides which relationships
still hold and explains scope in prose.

### Check the same observations readers receive

Judge current claims from the model's own reading. Report a malformed
bullet, a premise the same source names twice and a claim that names its
own source. The reference check separately establishes whether
the target exists.

- `relies-on` `design@model@a-relies-on-bullet-belongs-to-the-innermost-entry`
  Two declarations can use the same premise. Detecting a duplicate
  requires knowing which declaration each bullet belongs to.

### What a pass leaves unanswered

A well-formed claim can still be mistaken, and a premise can go
undeclared. The check also reads claims only in subject registers.
A bullet copied into an issue looks the same to a person and counts there
as an ordinary citation.

A bullet whose marker is spelled another way passes too, `issue@check@a-near-miss-of-a-reliance-passes`.
