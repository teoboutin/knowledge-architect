# Model design: Registers and their homes

## What can a reader trust about an area hierarchy? `subject:establish-subject-structure`

Suppose a contributor adds a document and forgets to mention it
in the parent map. Traversing the map alone would hide the document.
Reading the files alphabetically could present a specialised case
before the explanation it uses.

### Discover files first and take reading order from maps

The subject reader in `path@model@src/subjects/read.rs` collects files
by register-relative path. It checks each map against the immediate
children it found. It visits an unlisted child too, so a missing
navigation line cannot hide a duplicate subject identifier. A parent
map and its children can replace a leaf at the same path. Seeing both
at once leaves that area's identity ambiguous.

A successful read gives callers one hierarchy. Each area contains
either subareas or subjects. Specialise the type of the internal
headings so a caller examining grounding can find applicability
conditions without having to interpret design declarations.
Keep the original explanation alongside those landmarks.

An intended heading can fail to open a Markdown section. For example,
omitting the space after the hashes leaves the text inside the previous
subject, so an inventory can appear complete even with a missing
explanation. Report a trailing declaration on a hash-prefixed line
that opens no section. Leave examples in code blocks and ordinary
mentions of the marker in prose available to authors.

### What this establishes

A malformed register can still supply locations and reasons for repair.
Withhold the hierarchy if its structure fails validation. The model
can still examine other registers for diagnostic purposes. A well-formed
hierarchy alone cannot establish that its references resolve across
registers. See `design@knowledge@validity-for-exploration` for what
callers need before using the record to answer a question.

### Which explanation makes a claim about a premise?

A contributor can cite a trial in an assumption inside a design subject.
If we assign every claim to the subject, someone reading just the
assumption will miss the reason to check that trial. If we use the
closest heading, a heading such as “Measurements” can take the claim
despite having no identity readers can follow.

In the recursive reader, record the extent of each subject and each
declaration within it. Attribute a `relies-on` bullet to the innermost
identity enclosing its line. A new sibling heading can end an embedded
declaration and return ownership to the subject. Reject a repeated
premise from the same source but allow the two identities to rely on
the same finding separately. See `design@knowledge@direct-reliance`.

For a grounding subject the whole account makes the claim. An
applicability heading draws attention to a condition without giving
that condition a separate identity. Keep the claim visible when the
target is missing. Resolving it requires other registers and can
fail even though the source is readable.

### What if a heading carries two markers?

A design heading has at most one meaning, for the reasons in
`design@knowledge@heading-meanings`. The validated heading holds one
of several exclusive alternatives, so no caller has to decide which
of two classifications wins. The reader first collects the trailing
markers as written. It reports competing, repeated, unknown and
misplaced ones at their heading, and any report withholds the register.

Keep a sound declaration among the recognised definitions even when
another marker competes with it. Otherwise every citation of that
principle would be reported as dangling too, and an author would have
to find the one heading that explains them all.

### What happens halfway through splitting an area?

If a contributor copies a leaf into a child document before removing
the original, choosing either layout can conceal duplicate subjects.
Inspect both and retain all recognised definition sites separately
from the validated hierarchy. This lets a diagnostic identify the
competing sources even when consultation must wait for repair.

Key subjects and areas by their owning anchor. A principle declared
inside a component belongs to the project. Index it under the root
so the same name used in another component can be recognised as a
collision when the project combines the registers.

### What establishes that a register exists?

The files of a subject register can all be supporting material.
The scanned documents alone would then make a populated register
look absent and excuse a missing map. Use the same listing that
establishes anchors in the working tree or a Git revision. Retain
the files for path lookup even when excluding their contents from
the scan. Limit that exclusion to material belonging to the anchor
so a nested component can still be checked in its own right.

### What can wait for an editorial visit?

A missing internal heading makes the outline less useful. It leaves
the identity, text and boundaries of a design subject intact. Many
short explanations need reconsideration alongside related subjects.
Forcing a heading during a layout change can encourage repeating the
title just to pass the check.

The recursive reader collects those sites even if another problem
prevents consultation. The selected manifest's `legacy-records` flag
lets design defer that repair. The reader still requires the same
map, subject identities and section boundaries. Grounding needs
editorial work to identify its subjects in the first place, and a
project choosing the custom subject shape starts with that convention.
Both require internal headings immediately.

## A tree opts into old record forms independently of its instruction layout `subject:record-migration-window`

A project may replace its harness setup before revisiting hundreds of old arguments.
The manifest of the tree under inspection selects temporary compatibility through
`[project] legacy-records = true`. Inferring it from a binary version, an installed
handbook or the checkout would let one revision change how another is checked.

Disabling the flag here leaves the released checker available to adopters
still migrating. Revisit retirement after both this project and Thaum
have upgraded. See `issue@model@retiring-legacy-records`.

### What can still pass during the transition?

The reader has no test of whether a particular entry predates the
upgrade. The same allowances cover new entries until the project
closes the window.

- Allow missing internal headings in design subjects. Require the same
  area layout and declarations throughout the transition under
  `design@check@design-layout-migration`.
- Accept historical issue kinds and the earlier summary and details
  layout during migration.
- Tolerate a leftover index at the root of a file or plan register.
  The name stays reserved so a listing cannot become an entry.
- Keep old rejected alternatives and tripwires addressable where their homes still
  exist, including explicit locations. Discover each from the observed paths so a
  component can retire its last entry without leaving an empty home behind.
- Reserve the retired kind names in strict mode. Otherwise an old reference could
  silently disappear from checks or resolve to an unrelated project declaration.
- Recognize old instruction pointers separately from live entities in a
  project with shared instructions. Their text identifies migration work. It establishes no dependency on
  instructions that are no longer installed. Historical installed suites still have
  their own definitions.

## Which registers exist beyond the built-in ones is the manifest's `subject:registers-are-declared`

For the distinction between a register, a location and an area see
`design@knowledge@custom-registers`.

`[registers.<name>]` declares a register's `scope`, `shape`, `dir`, `level`, `sections`,
`metadata.<key>.values` and optional `discovery`. For an `opt-in` register, list the `components` that
carry it, per `design@model@a-component-carries-what-a-project-attaches`.
`[locations.<name>]` declares a directory and the registers it carries.
Every component carries `design`, `grounding` and `issue`. The root
alone carries `goal`. The plans directory carries `plan` and each plan
carries `item`, per `design@model@plan-register`. Reserve `principle` and
`assumption` for embedded declarations. Built-in registers accept only
the `kinds` setting on `issue`. A table for a plan register or an
item register is refused whole, and so is any of their names in a location's `registers` list, as
are `goal`, `principle` and `assumption` there, and a
component register whose home at the root would be the plans directory: the plans layout is the
tool's, and a declaration that changes it changes nothing a project can rely on. A declared
register named `path`, `planned`, `register` or a harness kind is refused too: a reference whose
kind segment is that word never reaches the register. Setting `scope`, `shape`, `dir`, `level`,
`sections`, `metadata`, `carries` or `components` on a built-in is a finding,
and the compiled value stands.

**Declarations go in the manifest because its header promises that what is checked is said in one
place.** Its bulk is comments, which is what a declaration owes a reader.

## How can we recognise a misplaced goals home? `subject:goal-register-carried-by-the-root-alone`

Goals remain project commitments even if the components change.
See `design@knowledge@goal-authority`. Give the built-in goal register
a fixed root scope. A manifest cannot attach it to another component.
A citation therefore needs no component name, as explained in
`design@model@root-register-reference-has-no-anchor`.

### Detect the home before interpreting individual entries

A goals file or directory under another component can contain useful
prose even if no heading declares a goal. Reporting only misplaced
identifiers would miss that case and leave the author to diagnose
the problem one heading at a time.

Check the listing of the selected tree for each misplaced home.
When any heading carries a slug, even at the wrong level, call for
examination of each entry. A project commitment belongs at the root.
A local choice may need a design explanation in that component.
Otherwise ask the contributor to preserve useful material before
removing the home.

## How can a principle move without breaking citations? `subject:design-principles`

A principle can guide work outside the component that first needed
it. A citation that includes that component would have to change
whenever the argument found a better home. See
`design@knowledge@discovering-foundations` for the two ways readers
approach the same passage.

### Preserve the definition site independently of the lookup key

Resolve `principle@<id>` under the project root. For the citation
form see `design@model@root-register-reference-has-no-anchor`. Retain the component,
subject and extent of the declaring section so readers can return to
the argument. Two components declaring the same principle identifier
compete for one identity. Report the collision even when both design
registers are locally unambiguous.

A query can collect these definitions without giving the principle
collection a register home. Reading a generated copy as another
source would introduce a second definition of each principle.

- `relies-on` `design@knowledge@discovering-foundations`

## How can a reader follow a disputed assumption to its uses? `subject:assumption-register`

A design can rely on an operating condition without adopting a
principle declared alongside it. If both were ordinary headings of
the same subject, a reader following incoming claims could miss which
arguments need rechecking when the condition fails.

### Preserve the kind at both ends of a lookup

Index `assumption@<id>` with the same project-wide scope as a
principle. Preserve the distinct kind when resolving the reference,
collecting assumptions and selecting direct applications. The enclosing
subject identifies where to read the grounds. An assumption can also
declare premises of its own under `design@model@relies-on-list`.

- `relies-on` `design@knowledge@discovering-foundations`

## Which claim depends on a premise? `subject:relies-on-list`

A design subject can depend on a premise that its embedded principle
does not require. A list at the end of the document can even fall
inside the last declaration, leaving the intended source unclear.

### Identify both ends at the point of use

Read a `relies-on` bullet inside a declaration as belonging to it.
Elsewhere in a design or grounding subject it belongs to that subject.
Each of those four kinds can supply a premise. Keep the optional
explanation with the item so a reader arriving from the premise can
see why it mattered. See `design@knowledge@direct-reliance` for what
readers can infer from the connection.

## How can readers agree on the scope of a declaration? `subject:foundations-read-typed`

An earlier record search extracted names from a list independently.
A misspelled component could silently remove a principle from an
otherwise successful worklist. Readers that repeat the parsing can
disagree even when the checker succeeds.

### Give each reader the same observations

Read the ordered hierarchy once into typed subjects and sections.
Retain each declaration's identity, source site and extent. Distinguish
reliance targets by kind, anchor and identifier. Preserve malformed items
with their locations for `design@check@labelled-lists-checked`. An absent
declaration has different consequences from a damaged one.

### Serving human and agent readers

Collect direct applications across components before rendering. A later
component can supply the only recorded use of an earlier assumption.
Render the live query and the committed reading copy from the same
collection. Exclude the copies from the source walk so they cannot
create new definitions or double the apparent uses. The ownership notice
distinguishes a reading copy from an earlier authored register at the
same path. Refuse to overwrite an unmarked original.

- `relies-on` `design@knowledge@discovering-foundations`
- `relies-on` `design@model@relies-on-list`

## An `opt-in` register declared with `dir = "."` keeps its home at its carrier's own directory, and that carrier carries no other register `subject:home-at-the-carrier-path`

A location at `<path>` carrying such a register is that register's home, so a subject
register can put its area map directly there. A heading register can
put its subdocuments alongside its README. Any other register the location
named would keep its home inside that one, one path with two meanings, so the location carries the
first such register it names and the others leave its row, each a phase-1 finding, per
`design@model@anchor-collisions-refused`. At component scope it is refused: every component would
keep the home at its own `docs/`, among its other homes. A register at `.` has no single-file
shape, which would be `<path>.md`, outside the location: a file beside the location is one more
document of the anchor holding it.

**It serves a home directly at a directory outside every Component's `docs/`**, such as game design at
game-design/ with an area in game-design/movement.md. Its nearest rival is an ordinary `dir`, which puts the
home one segment under the location, at `<path>/<dir>/`, a directory level the records do not need.
A home under a Component's `docs/` is placed by attaching the register to the Component, per
`design@model@a-component-carries-what-a-project-attaches`, with no location to name. This key is
kept beside that attachment rather than replaced by it, for the homes the attachment cannot place.

- `relies-on` `design@model@anchor-collisions-refused`

## A declaration that is wrong is a phase-1 finding, and absent from the configuration `subject:a-wrong-declaration-is-a-finding`

A declaration error must reach the caller as a finding. If loading
stopped without reporting the problem, a reader looking at the list
of findings could mistake silence for successful validation.
See `design@check@meaning-of-a-pass`.

So `Manifest::parse` resolves the declaration into a
configuration and a list of complaints, each in the shape a finding takes, and every complaint is
the first phase of a run, per `design@knowledge-architect@phases-gate-the-report`. What a complaint is about is not
in the configuration: a refused register is no register, a refused anchor is no anchor, a refused
row is not in its list, so nothing acts on it and its consequences are never reported as defects of
the tree. An extension's tables follow the same rule, per
`design@model@an-extension-claims-its-manifest-tables`: its complaints are phase-1 findings, and a
run that holds one stops before the extension reads anything.

- `relies-on` `design@knowledge-architect@phases-gate-the-report`

## An entry's frontmatter is a small subset, refused loudly outside it `subject:frontmatter-subset`

**The frontmatter subset is small and refused loudly outside itself**, per
`design@model@a-failed-parse-is-loud`: a block opened and closed by a line holding only `---`, at the
very top of the file, holding `key: value` lines with scalar values, no key written twice. A key
the register does not declare is a finding, so a typo in a key name cannot pass as an absent
optional. Frontmatter is required exactly when the register declares metadata, and refused when it
declares none — an undeclared block is metadata nothing checks.

**A blank line between the delimiters means there is no block**, which is what tells a block from
a document opening on a thematic break: a paragraph between two thematic breaks has blank lines
around it, and a block has none.

- `relies-on` `design@model@a-failed-parse-is-loud`

## An entry's frontmatter block is read as prose, outside the document's structure `subject:frontmatter-is-prose`

**The block is prose, entire, and its lines are marked as a fence.** That marking keeps a value
out of the document's structure — a heading, a slug definition, a navigation link — and buys
nothing else: a fence has never made its contents data here, per
`design@model@grammars-not-prefixes`. So a reference in a value is a reference, and an
extension that reads its own markers in prose reads them in a value too.

**The block is blanked byte for byte before the structure is read.** The closing `---` is a setext
underline for the `key: value` lines above it, so left in place a block would open the document
with a level-two heading nobody wrote. Each byte becomes a space rather than being removed, so
every offset the analysis returns is an offset into the file as written.

- `relies-on` `design@model@grammars-not-prefixes`
