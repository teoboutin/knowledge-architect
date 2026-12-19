# Transition registers and plans structurally `##register-transition`

Read `plan@plans@project-foundations` first. This slice builds on the harvested
[structural migration](../material/harvested/structural-migration/README.md). It opens the combined branch with the
phase 0 structural change and keeps older records readable through phase 1. The lighter
methods of 0a and the revised foundations of 0b depend on the goal level and plan reader
installed here. The phase 1 repairs depend on the migration inventory and on old entries
remaining resolvable while subjects migrate one at a time. The agent operations milestone
installs the handbook and takes ownership of the managed introduction. Later slices handle
the semantic migration of goals, rejected alternatives, tripwires and issues by subject.

## Builds

1. In `path@model@src/foundations.rs` change `FoundationKind::level` for goals from two to
   three so all three foundational registers use one level. Keep one level per register
   as `design@model@an-entry-is-a-heading-at-the-register-level` requires. If both levels
   were accepted, a reader could mistake a group heading for a goal missing its slug or
   overlook an incomplete goal. Goals keep their scope, their reference spelling and the
   absence of an applicability list. Move the existing goal headings mechanically in the
   same commit and keep their old identities and meanings. Update fixtures, examples and
   migration instructions that rely on level two. Leave quoted history untouched.
2. Make the goal switch, the new plan reader and the migration of current plans the first
   retained commit of the combined branch, as `design@check@every-commit-judged-by-the-tip-checker`
   requires for incompatible changes. Include the flag and enable it here.
   Include the old and new readers for the forms covered by the flag (steps
   3–7) so this tree checks under the eventual binary. Prepare and examine
   the pieces separately before combining what must land together. The
   inventory command and publication guidance can follow. Apply the new
   goal text in phase 0b.
3. Add one legacy flag to the manifest in `path@model@src/manifest.rs`. It is off for new
   projects and read from the selected tree. The handbook layout and the checker version
   do not affect it. Our branch must be able to enable it before the handbook exists. Add
   no general registry of past product versions.
4. While the flag is on, keep old rejected and tripwire definitions and references
   resolvable. Let their homes disappear one at a time as they empty. Keep diagnosing
   dangling references and duplicate definitions. Explicit location opt-ins stay readable,
   including a rules location that opts into tripwires. Keep both registers out of
   scaffolding and out of recommendations for new work.
5. While the flag is off, recognize the old `rejected` and `tripwire` spellings explicitly in
   `candidate` in `path@model@src/entity.rs`. Report each with advice to reconsider what
   the reference was for. Model this on the retired harness kinds under
   `SectionPolicy::Retired`. Today an unknown kind yields no candidate, so removing a
   register would silently drop the reference from every check. Keep unrelated text and
   historical evidence distinguishable from a live citation.
6. During the window accept both issue forms. Recognize an old Summary and Details body
   separately from a new introduction. Keep the old kinds distinguishable and assign them
   no new meaning. The flag must not let an invalid new-form entry pass.
7. Under the flag, accept old instruction citations temporarily and list them in the
   inventory as unresolved migration work. They carry no authority as live dependencies.
   Do not restore skill installation or relax ordinary citation checks.
8. Replace the spec, milestone, slice and harvested representation in `path@model@src/plan.rs`
   with one plan kind. The flag does not extend the old representation. Each plan is
   an identified directory directly under docs/plans with a README.md and a title, and a
   generated index lists the plans. A plan reference resolves the whole plan. Authors can
   give a heading an explicit identity, unique within the plan across its authored
   documents. Other headings stay unrestricted. Apply the existing anchor collision rule
   and also check for collisions with custom register names. Files under material/ add no
   definitions and stay outside ordinary content checks. Links into them must still resolve.
9. In the same commit migrate this repository's plans. The two plans driving this refactor
   must still work as current instructions when the reader changes. Keep their live
   content, update active references and move supporting evidence separately. Move other
   earlier plan directories intact under material/previous/ and give each a short README
   with its title, purpose, progress, remaining work and a link to the earlier material.
   The history commands plan is the model for this short form. Its remaining path rewrite
   needs to know which earlier commands and interfaces it can use. Before discarding old
   inputs, check their effect on old queries, generated indexes and the audit seed selector.
10. Add a read-only `klarch migration` command that uses the same typed observations as
    checking. Group results by migration subject and then by location. Group instruction
    references by old target and keep access to each site. Explain what still relies on
    compatibility and why. Include explicit manifest opt-ins to retiring registers even
    when their homes are empty. Report scan gaps as gaps rather than zero results. The
    command decides nothing about preservation and keeps no ledger of completed work.
11. In the release changelog, list the supported old forms and what the adopter still has
    to do. An adopter's first upgrade commit enables the flag and makes the structural
    edits together. These cover the goal level, the scope label and any missing home such
    as assumptions. Include the four-step plan move. First inventory active plans and
    their outside callers. Then move each continuing plan under docs/plans with its
    previous directory in material/previous/. Write the short README. Finally, update
    callers, regenerate the index and inspect extension inputs for moved directories.

### Mapping the two plans

Move each milestone to a plan of the same name directly under docs/plans.
Keep live slice READMEs as ordinary documents inside that plan. Keep
relative links that still work and repair the rest. To make a slice a
citation target, put its old slug on its title using the ordinary
backticked double-hash slug syntax. Use an item reference with the
enclosing plan name and that slug. For example, the worker exchanges
slice becomes `item@agent-operations@worker-exchanges`. Check for duplicate
slugs across former registers before assigning them. Keep one current
README and progress summary per plan. Move transcripts, earlier searches
and harvested material to material, redirecting any continuing citations
to maintained explanations. Remove the old generated indexes. Convert
references in the rest of the tree and regenerate the one plans index.
For any remaining search that used a slice heading as its seed, accept
an explicit selection of authored documents or subjects. Preserve the
ability to investigate changed premises without requiring the old
heading. Exercise actual callers before deleting the selector.

### Structural guarantees and test construction

**Represent observations before depending on them**

A model can faithfully describe conflicting definitions. It should be
hard to accidentally use one of those definitions as the unique meaning
of an identifier. A different problem arises when an entry is identifiable
but its applicability cannot be read. Its text can still help a reader.

| What the caller needs | What can establish it | What remains open |
| --- | --- | --- |
| The observed sites for a name | The entity inventory retains the sites it found. | Missing inputs and ambiguous definitions. |
| A unique entry in a structurally checked tree | The existing manifest, tree and definition checks succeeded. | Whether its scope and references are well formed. |
| The scope or direct premises an author declared | The relevant typed reader succeeded. | Whether the scope is appropriate or the dependency is true. |
| A conclusion for this change | Examine the argument, circumstances and contrary evidence. | State the remaining uncertainty where consequential. |

In an isolated Git index, two assumptions with the same identifier gave
definition findings at both sites and stopped the next phase. Giving the
second a distinct identifier exposed its invalid component in the scope
list. Preserve that order for checking. This exercise concerned the staged
checker. It establishes nothing about coverage of every query.

Today the foundation check builds anchors and entities and returns unit
on success. Some callers construct them again. The generic records listing
uses the first site per identity. An exploratory listing, such as issues,
can call it without the foundation check. Preserve useful exploration
during edits. For affected queries expose ambiguity with its sites when
it matters and avoid making a global check a condition of looking around.

The owner expects inconsistencies to be infrequent and generally easy to
fix. Limit improvements to affected queries where ambiguity matters.

Return a view from the successful structural check. Keep its
indexes with the model and manifest they describe. Accept that view in
operations that need the guarantee, starting with one real caller. Avoid
a second parsed project, an unrestricted constructor for the guarantee
or a requirement to migrate every query at once. Check whether an extension
can change the inputs after the view is built.

**Typed readings and small projects**

Use Stage I's foundation entries as an example. Keep the original record
accessible alongside a typed reading or located problems. For optional
reliance distinguish no declaration, a readable declaration and a broken
one. Treat an absent list as no assertion about dependencies. Add typed
access where the revised checks or exploration actually use the distinction.
Custom registers can still use the common record representation.

Extend the existing test project helper to express the cases needed by
these readers. Derive expected identities, locations and links from the
fixture declarations independently of the production indexes. Allow raw
source for malformed examples. Compare selected in-memory cases with real
Git trees, including staged variants. Keep the broader validator and public
construction interface deferred as in the earlier oracle investigation.

**Composing small fixtures (Q611–612)**

The owner suggested combining cases to test interactions. A checked-in
example already makes a single project easy to inspect. Composition earns
its keep where the same change can be applied alone and alongside several
others, especially when sharing a document or changing what a name resolves
to. Keep representative projects on disk for realistic layouts and Git
behaviour.

In a temporary Rust probe, adapt the test helper's imports to the built
model library and supply ordinary functions taking a mutable Project.
Each adds its declarations to one project with parser and compiler
components. Observe through the existing Markdown reader after all
contributions. Nine combinations gave the expected counts of definition
sites, duplicate findings and resolved edges where definitions were unique.

| Contributions | Observation |
| --- | --- |
| Parser syntax rules and a parser decision citing them | Two sites and one resolved edge. |
| A separate formatting decision in the same design document | One site alone. Combined in either order, three sites and the original edge. |
| A competing definition of the parser decision | One site alone. Combined with syntax, three sites and two duplicate findings. |
| A compiler decision citing the parser rules | No resolved edge alone. Combined with syntax in either order, two edges, even though the decisions use the same local id in different components. |

The probe used one manifest and checked the entity inventory and edges.
It did not check complete projects, merge manifests or test filesystem
conflicts. Preserve the useful comparisons as tests when changing those
readers. Assert the actual targets independently as well as counts.

Start by composing contributions before rendering. Give them a common
layout, pass in names when useful and allow one contribution to cite a
definition another supplies. Preserve conflicting declarations for the
reader to diagnose. For a test of duplicate definitions, inspect both
sites before asking for a unique entry. Two complete files claiming one
path need an explicit choice of contents. Avoid inventing merge rules
for finished Markdown, manifests, line numbers or derived indexes.

Use this as a worked example in the testing reference. Show how to vary
one input while predicting which results should stay the same, which
should change and which comparisons depend on source order. The examples
illustrate metamorphic testing without requiring a particular framework.

### Changes to the checker before the new methods rely on them

Allow a direct premise to appear solely in its reliance list. Retain
the typed target, list shape and resolution checks. Remove the uncited
premise finding and test the difference between two sites and a single
edge. Use the record slice's subject grouping and issue slice examples
when revising the builtin register definitions, diagnostics, scaffolding,
issue summaries and readers. Verify the migration window and strict mode
against the same project. Keep other file registers unaffected.

## Claims

- Goal headings. Check grouped and ungrouped goals in single and split homes. Cover a
  missing slug, a misplaced slug, a subheading and the final goal before a new group.
  Exercise the model, diagnostics, selection and individual retrieval. A level-two group
  heading without a slug must not produce a goal finding. Check the actual
  worklist text for a qualification in the second group's introduction.
  The file grouping in former crates/query/src/graph.rs collects only the prose
  before the first entry. Preserve later context without attaching a
  group's qualification to goals in another group.
- History across the boundary. Exercise four trees with the history commands. In the
  parent before the upgrade, references to entries removed by the upgrade must resolve
  without inferring live adoption from historical files. The first retained upgrade
  commit must check cleanly with the flag on. Mid-migration, mix old and new issues and
  references with converted plans in a working tree, a separate index and earlier
  commits. At the last transition the flag is gone. A message naming a just-removed
  record must still resolve against the parent, and a stale reference in current prose
  must fail.
- Cover references that resolve on one side only and references that fail on both sides.
  Check lints separately. Each commit is judged by its own declaration, and the tip's
  flag must never apply to the whole range.
- A parent with old plans must still supply unrelated references. The first transition's
  commit message must not depend on resolving a retired plan item from its parent.
  In the fixture remove one design entry at upgrade and name it in the
  message so that only the old tree can supply it.
  Goals retain their identities in the upgrade tree. Do not rely on the
  new reader discovering them under their old heading level.
- With the flag off, an old rejected or tripwire citation produces the explicit retirement
  finding. A new project needs neither home. A shared alternative, an alternative cited
  only by a principle and an explanation of a deliberate absence all stay discoverable
  while the flag is on.
- Issues. A new-form entry with an empty introduction fails with the flag on or off. Old
  Summary and Details bodies read under the flag and appear in the inventory.
- Plans. In a fixture, cite the plan named worker-execution and its item delivery-order. Put a Markdown survey under material/ that quotes a missing citation,
  and put the same broken citation in a plan document's own prose. Only the plan document
  should raise a finding. A link into material resolves. A duplicate slug in material
  beside a maintained item causes no collision.
- The new reader lets a contributor find what remains to implement in the two driving
  plans without reconstructing earlier work.
- The inventory, run on a staged tree that has removed a legacy home still present in the
  checkout, reports the staged state. Running the ordinary checker with the flag removed
  is the readiness test for leaving the window.

## Fixtures

Extend the existing test project helper with composable contributions. Each contribution
adds its declarations to one project, can cite a definition another one supplies and can
keep conflicting declarations for the reader to diagnose. Derive expected identities,
locations and links from the fixture declarations, independently of the production
indexes. Allow raw source for malformed cases. Check the resulting targets as well as
the counts. Compare selected in-memory cases with real Git trees, including staged
variants. Rehearse an adopter-shaped project with an additional register location that
opts into tripwires and has an old milestone and spec, plus a tree that predates the flag.
Thaum at its 0.12.0 pin gives the scale (13 level-two goals, 231 alternatives,
81 tripwires, 166 old-form issues and 381 instruction-reference occurrences).

## Audit subjects

Read `design@check@every-commit-judged-by-the-tip-checker`, `design@check@heading-register-two-shapes`,
`design@model@an-entry-is-a-heading-at-the-register-level` and `design@model@a-placed-name-reads-as-nothing-else`.
Check whether the first retained commit's message depends on anything it retires. Check
that the structural change precedes 0a in the retained history. Compare
the initial diagnostics saved before the switch with diagnostics at each checkpoint, so
expected migration failures stay separate from regressions. Read the inventory output as
an adopter would and confirm that every remaining compatibility use has a stated reason.

## Fails alone on

A retired kind that falls through to no candidate makes every old citation vanish from
checking while the tree still passes. A checker that applies the tip's flag to earlier
commits accepts or rejects history according to the wrong declaration. An inventory that
treats an unreadable home as empty claims readiness the ordinary checker would deny.
Each of these failures shows up in a single small fixture.

## Premises that expire

Disable the flag in our manifest at phase 7. That ends temporary acceptance
here. Keep support in the released checker for other projects. Reconsider
retiring the feature after both projects have upgraded. No date is set. The Thaum counts describe
one main checkout and show only textual leads. The current introduction stays usable until
the agent operations milestone installs the handbook with its manifest declaration. If
preserving every intermediate format proves disproportionate, the bounded history
exception is still available. Revisit the history requirement with the owner before
building a second plan reader.
