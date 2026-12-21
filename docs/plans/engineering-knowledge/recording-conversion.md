# How the intermediate layout was introduced

This sequence concerns the earlier conversion to area files and
groups. Steps 1–4 describe work already undertaken here. Do not
repeat that conversion to introduce recursive areas. Q1007–1009
in [Investigation](investigation.md) settle the later transition.
Keep the trials for their failure cases, reader expectations and
comparisons. Verify each capability in Step 5 before relying on it.

## The five steps proposed for the intermediate layout

### Implementation order for the earlier trial

Use the current repository as a migration trial. Keep changes on this
branch and review at the boundaries where a reader could lose knowledge.
Discuss the implementation of each step before writing its code.
Review steps 1 and 2 together, then 3 and 4 together. Review step 5
with its first substantial use in Stage II.

| Step | What to build together | What to compare |
| --- | --- | --- |
| 1. Register listings | Derive typed inventory rows from entries, including groups and metadata. Offer them on demand while committed indexes still exist. | Compare entries, titles, grouping and metadata with the old listings, including empty and custom registers. |
| 2. Register homes | Retire register index production and checks together. Allow absent empty homes and optional introductions. Update creation, lookup, staged checks and replay. | Close the last issue and reopen one in a fresh checkout. Check remaining generated files and preserve authored introductions. |
| 3. Design structure | Build the typed area, group, subject and heading representation over the current corpus. Add identities, tag diagnostics and lookup. | Compare subject identities, bodies, incoming citations and order before enforcing the new layout. |
| 4. Design migration | Preview and apply directory conversion, typed area maps and group identifiers. Run it here, then exercise the new scaffold and checker together. | Check old and new lookups in both directions. Surface missing landmarks for editorial work without inventing arguments. |
| 5. Exploration | Share model construction across working and committed sources. Select subjects by tag and show their outlines. | Compare a clean checkout with its commit, then exercise divergent trees and a missing comparison. Use the result for reviewer delivery in Stage II. |

The old listing loop in `path@model@src/index.rs` skips absent
directories. Derive the new inventory from declared instances first.
The same module excludes generated files from the walk. Retiring
generation without accounting for old files can expose a former index
to entry discovery. Test the transition on a tree that still contains
the old indexes, including a locally edited one. A generated changelog
and extension outputs still have consumers. See
`path@check@src/check/generated.rs` and
`path@check@src/commands/history/tree.rs`.

### Transition rules

- Preserve the read-only migration inventory. Extend the existing
  legacy-records window to admit subjects without internal headings
  and list those still needing editorial attention. Apply the strict
  rule when the window closes. The mechanical conversion cannot supply
  the judgement needed to name a useful landmark.
- Use Git to distinguish recoverable listings from local changes.
  The original trial compared each listing with the former renderer.
  A stale committed listing is equally recoverable. Keeping the old
  renderer solely to delete its output would couple migration to every
  change in how entries and metadata are read. Retire that renderer.
- Rename the regeneration command from index to generate. It still
  serves derived files such as the assembled changelog. Account for
  staged generation, guidance and repairs, including the project guide.
  Git's own index keeps its name.

### Step 1 — Register inventories

Try the show command with `register@plans@plan` and
`register@cargo-reader@issue`. Both used to resolve to a home and
list incoming references without showing the contents.
Compare the plan partition and the issues command. The first divides
an inventory for investigation. The second filters by kind, group and
text and adds dates across components. Neither is a general listing of
all metadata in an arbitrary declared file register.

Keep the inventory faithful to what a contributor can find on disk.
See `design@model@index-rows-from-walked-entries`. An entry in an
undeclared group still belongs in a listing. Two conflicting entries
can need two source paths even if their identities coincide. A missing
title should leave the entry identifiable. Avoid using the single
metadata value of the current record view as a substitute for all
declared columns. Compare `path@model@src/records.rs` with
`path@model@src/index.rs`.

Use one typed inventory per declared instance for the committed
renderer and the query. The show command lists the source and title
of each observed entry of a specific home, including heading entries.
Keep wildcard summaries short by counting entries per component.
See `design@query@inventory-before-validation`.

During the trial, regeneration preserved all 26 live indexes byte
for byte. A separate comparison checked the counts and the sources
and titles of 225 entries against their files, including the issue
kinds. The custom register test exercises two metadata keys, duplicate
identifiers and absent fields independently of the renderer. Step 3
still needs to expose the area map even where a document holds no
entries. See `issue@query@show-lists-no-subdocument-of-a-directory-home`.

### Step 2 — Retiring register indexes

Keep two operations distinct.

- `cargo klarch migration` lists remaining uses of legacy layouts.
  With `--staged` it reads the tree Git would commit. The selected
  manifest controls compatibility. Neither form changes files.
- `cargo klarch migration registers` previews a working tree conversion.
  Add `--apply` to perform the verified changes. A project can use this
  directly without opening a compatibility window. Reserve index.md at
  the root of each file, directory or plan register. Remove clean
  committed files there. Keep staged changes, local edits, untracked
  files and paths hidden from Git status for inspection. An archived listing inside a plan and an
  authored introduction remain the project's own files.

Keep compatibility at the checker and inventory boundary. Retire the
old command outright when generate takes over. No older writer is
needed. If enforcing the new layout across this branch's earlier
commits becomes expensive, consider reordering or squashing them near
integration. That temporary difficulty gives no reason for a permanent
exception in the checker.

#### Trial and review

All 26 live listings retired. A second preview found none. The checker
still counted 225 file entries across 55 instances. Tests exercise
a project with no issue or plan directory, closure and reopening of
its only plan, and a replay conflict in the assembled changelog.

An independent reviewer tried a declared location with a directory
register at its own path. Removing the last entry also removed the
location. The old anchor check demanded a directory Git could never
retain. Permit an absent location carrying only file or directory
registers. Keep the check for an obstructing file or missing authored
home. See `design@model@anchors-are-components-and-locations`.

The first 31 commits on this branch each fail the new history check
only on the 26 retired paths and the command in the assembled
changelog banner. Revisit their order and grouping before merge.

### Step 3 — Trial of design identities

Before adding the new kinds, the wildcard design inventory counted 618
subjects. A separate Markdown scan counted the same number of level-three
subject headings. Only seven subjects contained a level-four to level-six
heading outside fenced examples. This makes the migration window important
even for this project.

Try deriving a group identifier by lowercasing each level-two title,
replacing runs outside ASCII letters and digits with a single hyphen
and trimming hyphens at both ends. In this corpus the 89 results are
unique within each component. Seven coincide with the relative area
name without the Markdown suffix. In orchestration the group Independent
investigations yields the existing subject identifier
`design@orchestration@independent-investigations`.

Six group titles yield single words. Nine of the 40 existing area files
also have single-word stems. Consider how a tool distinguishes ordinary
words from incomplete citations before including these names in the
identifier checks in `path@check@src/check/references/ids.rs`.

#### Identity and discovery

Use separate citation kinds. An area uses `design-area@<component>@<relative-name>`
and a group uses `design-group@<component>@<slug>`. Keep subject citations
unchanged. A group belongs to the component for lookup. Moving it to
another area in that component should preserve incoming citations.

A short name can be enough to orient someone in a collection. A subject
identifier should convey the particular problem. Check explicit references
to all three kinds. Keep areas and groups out of the bare identifier
lint. Words like Dependencies and Execution occur in ordinary prose
without referring to a particular part of the design.

#### Shared names for navigation

All seven collisions in the trial are between an area and a group
inside it. Five groups are the area's only subdivision. Two are the
first of three groups in methodology. In the latter pair the name
suggests wider coverage than the group provides. For example, the
first group in investigation-and-review covers finding and keeping
knowledge from investigations. Independent scrutiny comes later.

Give areas and groups one namespace within each component. Both
orient a reader in a collection. A contributor referring to a landmark
by name in discussion should not have to specify its level to tell
two destinations apart. Subjects identify individual explanations and
keep a separate namespace. The reference kind still tells a tool which
level the author meant.

Preserve subdivisions and displayed titles during mechanical migration.
Reserve area names before assigning missing group identifiers. Give a
group a distinct identifier even when its title repeats the area's.
Changing titles can break saved heading selections. Revisit the titles
and dissolve redundant subdivisions when revising the content, when
someone can judge what a reader gains from the grouping.

#### Existing readers to reconcile

The inventory in `path@model@src/inventory.rs` keeps incomplete and
duplicate entries visible. It sorts by path and line. The record view
in `path@model@src/records.rs` takes the first definition per identity.
It can supply a subject's complete body but cannot enumerate documents
without subjects. The partition command in `path@query@src/partition.rs`
finds the containing group again from heading text. Adding an identifier
to that text without separating the title would break saved selections.

Preserve these useful distinctions when trying the new representation.
Compare a listing of everything observed with a lookup by identity on
the same incomplete register. Check reading order against the authored
map, including an area that has only an introduction.

#### Reading a register in transition

The trial followed [the outline](recording-navigation.md). Observation
preserves the locations and text even while someone edits the register.
For example, two subjects with the same slug are both visible. Resolution
can report an ambiguity by pointing to both without building another
copy of the hierarchy. Keep the generic register reader for other kinds.

An area takes its identity solely from its relative path without the
Markdown extension. A nested path such as `storage/transactions` names
one area. Each segment and each group identifier uses lowercase ASCII
letters and digits separated into words by hyphens. One word suffices.

Give groups a free title followed by a distinct marker, for example

```markdown
## Establishing project knowledge `group:investigation`
```

This keeps the group title useful for readers and existing selections,
while keeping subject definitions distinguishable at a glance and by
the existing scanner. Preserve subject spelling. Compare both readings
on the current tree before requiring any of the new markers.

#### Trial against the existing register

The first parallel reading matched all 618 subjects on component, slug,
site, title and complete body. Those keys reached 3,455 incoming sites
through the existing citation index in the trial. The index itself was
unchanged. The four maps gave the expected order for all 40 listed
documents. Within each document the subjects followed source order.
Only seven subjects already had internal headings. Adding meaningful
landmarks to the rest requires editorial judgement.

The model tests also cover an introduction without subjects, an unlisted
area, two definitions sharing a slug, a missing slug and nested tags.
The first-definition listing alone would have hidden two of the three
subjects in the incomplete example.

#### Readers of the new names

The existing entity table now resolves the two collection kinds.
On this tree its count grew from 904 to 944, exactly the 40 named
areas. Its bare-name lint still leaves short collection names alone.
Opening a specific design register shows the map location, every area
and the groups and subjects in order. A wildcard still gives counts.

The audit inventory independently read Markdown links, including
links to a heading within a file. Converting a map to typed references
would silently have sorted the assignments by path. Use the same
area order here and in the outline. The audit fixture now exercises
both spellings against the same assignments. Accepting a historical
link for ordering leaves the decision about permitted links to the
checker.

#### Context for a reader starting inside a group

The fourth portion of a trial dividing “Working with owners and agents”
among four readers held only the 637-byte verification subject. The area
introduction explained who retained responsibility for judging a worker's
conclusions. The register introduction qualified how much to infer from
earlier experience. A reader starting at the subject alone missed both.

Include all three levels of introductory context once per reader where
applicable. See `design@query@register-partitions` and
`design@methodology@partition-by-argument`. A dispatcher can repair a
missing identifier directly. Refuse an incomplete selection before
dispatch, even when the expected report is ordinary prose. Leave the
outline available for locating the repairs.

A separate question for later is how well the main session understands
what the investigator received. See
`issue@orchestration@visibility-of-investigator-context`.

#### Following a citation

Use the reader's entry point to choose context. See the table in
`design@knowledge@design-navigation`. A subject lookup includes
the local premises even when they are lengthy. The map stays one step
away. The trial measured a record about to undergo substantial revision,
including many groups with no introductory text. Those sizes cannot
predict the cost after migration or justify a cutoff. Revisit delivery
with examples from the rewritten register if readers have difficulty
finding the requested explanation among its premises.

### Step 4 — Converting to the intermediate layout

The intermediate command `cargo klarch migration design` previewed
authored changes independently of retiring indexes. After inspection
the trial used `--apply` and staged the directory moves together.
Q1007–1009 retire this command for the next migration. See `design@check@design-layout-migration` for the tradeoffs.

Treat the single file as one area named general. Reserve area names
and existing group names before giving missing identifiers to groups
in reading order. Give a conflicting name the first available numeric
suffix starting at 2. This keeps the displayed title available to
existing heading selections. The first preview found seven such
collisions and an incoming link from the journal README.

Compare subject bodies and inbound citations before and after the
mechanical conversion. Keep the subsequent editorial work separate.

#### Trial and compatibility

The trial moved 20 single files, updated 40 map rows and gave names to
89 groups. Comparing the 619 subjects before and after the move preserved
their order, titles, bodies and incoming citation sites after translating
the moved paths. The journal's public README now follows the relocated
area. A second preview proposed no edits.

The compatibility window is open here for authors to give existing
subjects meaningful internal headings as they revisit them. The first
inventory after the conversion reported 608 such subjects. Keep
mechanical conversion distinct from editorial completion. The migration
inventory and strict checker share the test for what remains.

#### Independent review of the reader and conversion

The reviewer compared the conversion diff and exercised new project
fixtures. The move here preserved subject text. The checker now
reports misplaced heading markers and interruptions to the area
hierarchy. Partitioning refuses an interrupted hierarchy because a
worker could otherwise receive another group's premises.

Apply `principle@migration-by-hand` to target projects. The converter
points out a map link with a fragment for manual repair. The upgrade
notes ask adopters to repair invalid area names and revisit links to
headings when group identifiers change. A rendered anchor can change
even within one file. We have no general check of such fragments.

Revisit the breadth of the compatibility window while old subjects
gain headings. It also tolerates discontinued records. Inspect mechanical
group names before relying on them in new citations, especially those
derived from numbered headings.

#### An area mentioned before navigation

In a strict two-area fixture, put a bullet asking readers to consult
Network between two premises in the register opening. List Storage
then Network after a level-two heading. The register lookup omitted
the bullet and the following premise and returned Network first.
Removing Network's navigation row still passed the checker. The
partition with bodies also dropped the premise and returned Network
first. The trial used the same typed references on both lines.

After applying `design@knowledge@design-navigation`, the
strict checker reported the missing row despite the earlier mention.
Restoring the row cleared the finding. Lookup and partition both
preserved all three bullets and listed Storage first.
