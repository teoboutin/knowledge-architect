# Area boundaries, declarations and their scope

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

### A missing internal heading is reported beside the other findings

Someone opening a long subject uses its internal headings to find their
way. Without any, the outline is weaker. The identity, the text and
the boundaries of the subject are all still there, so the reader returns it
with an empty list of headings and `check` reports it beside the other
content.

It used to count as a structural error. When we tried to migrate our own record,
294 subjects without a heading kept `check` from judging a single citation.
`show` refused every subject of the component around them, and `generate`
refused altogether. The tools stopped helping just when the record was being
rewritten. Ask of a new rule whether breaking it loses information. If it only
makes reading harder, report it and go on.

In a trial conversion to this layout, 598 of our 643 design subjects had
no internal heading, and 265 of those held a single block of prose.
Forcing headings then would have repeated titles just to pass.
`legacy-records` keeps the finding quiet for design. Grounding and custom
registers get no such allowance. Older grounding had no identified
subjects, so converting it already calls for an editorial decision, and a
custom register that chooses the subject shape starts with the convention.

### What a valid hierarchy leaves open

A malformed register still supplies locations and reasons for a repair,
and other registers remain available for diagnostics. A sound hierarchy says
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
