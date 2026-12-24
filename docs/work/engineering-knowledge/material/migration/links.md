# Paths, links and anchors in the model and check designs

This report accompanies three draft files under `target/migration/drafts/links/`,
which mirror their repository paths.

- crates/knowledge/model/docs/design/paths-and-links.md
- crates/knowledge/model/docs/design/anchors.md
- crates/knowledge/check/docs/design/paths-and-links.md

The baseline is the tip of the branch `implementation-gaps` (c6fd598d4). The
check component has no anchors.md there. Between that commit and the later
working branch head 6301f243f, no design file of either component changed.

## What needs a decision

1. **The new implementation gap on README links.** The draft marks the
   refusal to climb above a README's directory as agreed behaviour not yet
   built. The authority is the agreed text in
   docs/plans/engineering-knowledge/recording-navigation.md, section “How
   precise should a pointer be?”, which allows climbing within the repository
   and asks for that scope to be explained in this subject. I found no later
   reversal. Confirm it before integration.
2. **The four mergers below.** They remove four incoming identifiers.
3. **Components inside locations.** The refusal is real and its recorded
   reason does not hold. The draft says so. Someone should decide whether to
   keep the refusal.

## Consolidation and redirects

| Retired subject of model | Destination | Reason |
| --- | --- | --- |
| `plans-is-a-reserved-anchor` | `reserved-anchors` | All three words answer which names the tool keeps |
| `foreign-file-names-its-project` | `escape-anchor-elsewhere` | Someone citing a foreign file needs the escape and the project name together |
| `kind-names-refused-as-anchors` | `anchor-names-unique` | Same question about what a name could be confused with |
| `a-placed-name-reads-as-nothing-else` | `anchor-names-unique` | Same question for names that come from plan directories |

Sites to change, at the baseline.

- `plans-is-a-reserved-anchor` in model docs/design/reference-lints.md:118.
- `foreign-file-names-its-project` in check src/check/references/tests/paths.rs:388
  and src/check/references/tests/planned.rs:163.
- `kind-names-refused-as-anchors` in model docs/design/reference-lints.md:127
  and 141, src/entity.rs:179, src/manifest/tests/anchors.rs:92 and 159.
- `a-placed-name-reads-as-nothing-else` in model src/entity.rs:799,
  src/entity/finding.rs:171, src/entity/tests.rs:1500 and
  src/tree/plans_tests.rs:392, and in crates/testing/tests/model_over_mocks.rs:604.

**The checker does not report the last site.** With the drafts applied and
no redirects, it reported twelve citations and omitted model_over_mocks.rs. A
text search is needed to complete the redirect.

Two sibling drafts also use retired identifiers and need the same change.

- The language draft of model reference-lints.md, lines 260 and 267, uses
  `kind-names-refused-as-anchors`.
- The registers draft of model plan-documents.md, line 156, uses
  `a-placed-name-reads-as-nothing-else`.

The table in docs/plans/engineering-knowledge/material/model-recovery/identity.md
(line 291) names a retired subject as historical evidence. It is plan
material and can stay.

I kept `register-home-reference` and `path-to-a-home-is-reported` separate.
Both concern homes, but one explains the form and the other why the
alternative is refused. The second is cited by the resolver and by tests, and
used as a teaching example in the methodology design. They remain the best
candidates for a further merger.

## Historical evidence

| Conclusion used in the drafts | Evidence |
| --- | --- |
| A renamed file left references to it in live documents while every check passed | Module documentation introduced in 1d94f7614 |
| Bare paths silently named the project's file instead of the component's | ac96ac649. Twelve candidate sites in one component, nine wrong |
| The old escape mark had several meanings and was invisible to the scanner | ac96ac649 and the baseline text of `reserved-anchors`. 75 uses with three meanings |
| Moving a document could silently change an unqualified target | Argued in fc771f135, when components took ownership of documents |
| Subjects moved between two components with the same library path | 569559de8. The move happened. The relative link that would have changed target is hypothetical |
| A missing form in a repair message pushed a writer into prose | 6c0771f37 |
| An escape silenced a path relative to its document | 3eb0d595a |
| Reporting all path-shaped text mostly found foreign notation | 09df9cfa0. Fifteen findings became one in the project examined, and that one was a stale pointer |
| Registers needed a form independent of their shape | 1488d5570 and 6f1cf860b |
| Planned paths were given their own kind | a9a7254b4, which records the escape and use outside plans as rivals |
| Locations replaced a list of extra trackers whose entries could not be cited | a9ea4f28a and d262a5b7d |
| A location inside an issue directory produced findings against the outer register | e0012217a |
| Registers may be attached to any component, above a common minimum | 345ee6eab and 0d4055a7a |
| Anchor names are unique | b418d52ad and 5ad45d418 |

The owner's positions stated in the drafts were compared with the preserved
design discussion. They are the initial view that anchored paths were
excessive ceremony, the later agreement to keep them in records, the remark
on the cost of two syntaxes, the preference for the word `register`, the doubt
about `*`, the minimum for every component and the agreement on links within
plans. Agreement to keep anchored paths was tentative in tone. The
drafts present it as the current decision without calling it a goal.

## Corrections to the current account

- **A move is not one manifest edit.** Several baseline texts say or suggest
  that it is. In a trial, moving a component kept `path@two@...` and
  `register@two@design` valid after one edit. A path through the root and a
  README link broke, and twelve generated files needed regeneration. Renaming
  the last directory segment changed the anchor and broke its citations. The
  finding for a path that reaches inside another anchor still promises that a
  move edits “no document”. Its wording should be corrected with the code.
- **An anchor search is incomplete.** It misses generic citations, Markdown
  links and files outside the walk. The drafts limit the claim.
- **Two homes for a document do not explain the refusal of a component in a
  location.** Ownership by the deepest anchor decides this nesting as it
  decides the reverse.
- **The generic path proves little.** One component is enough. The names
  README.md and CLAUDE.md are accepted unseen, even though new installations
  no longer expect CLAUDE.md.
- **An HTML census in the link subject** had become a search that matched only
  its own paragraph. The draft states the scope directly.
- **Absence is allowed for more locations than one might expect.** In a trial,
  locations holding only issue or subject registers could be absent and their
  register citations still resolved. One with a register in an authored file
  could not.
- References to retired harness kinds, required CLAUDE.md files and generated
  register listings were reduced to the cases that still apply.

The drafts declare some relations that the baseline argument already used.
Collisions rely on ownership by the deepest anchor, which relies on the
anchored form. Both were noted in
docs/open-issues/heads-stand-on-heads-they-do-not-cite.md. The other new
relations are these.

- Link navigation relies on the anchored form.
- Generic citations rely on the common documents.
- Ignored targets rely on the meaning of the slash.
- Unanchored text relies on the definition of a path-shaped span.
- Anchor names rely on the reserved words.
- Attached registers rely on the common minimum and on declared registers.

### Details left out deliberately

- Exact figures of the performance trial for ignored paths. The three reasons
  remain and the figures are in the baseline.
- Internal order of resolution, except where it changes the message a writer
  receives.
- The remark that no compiled document lies under docs/, which explains why
  one kind of collision cannot occur and helps only someone editing that code.
- The former condition for revisiting planned paths. It was removed in
  a6b37e81e without having fired. The draft replaces it with a current question
  about designs recorded before their implementation.

## What was checked

A copy of the baseline was exported to scratch space and its own checker built
there, because this repository accepts only a checker built from the checkout
being examined. The unmodified export passed. With the drafts it reported the
twelve citations described above. After the redirects it passed with no
findings. `klarch show` listed the warning on the escape and the gap on README
links. The sibling drafts were not applied in this trial.

Small trial projects, with components called one and two, established the
following except for the first and the two generic path cases, which ran in the
exported repository. Nothing was run against a consumer project.

| Case | Result |
| --- | --- |
| A path through an enclosing anchor | Refused, with the deepest anchor named |
| A generic path held by one component | Accepted |
| A generic path held only by a location | Refused |
| The escape for a local file | Refused, with both the local and the foreign form offered |
| The escape for an ignored local path | Accepted, as the warning says |
| An ignored directory cited with a slash | Accepted when absent |
| The same directory without a slash | Refused when absent and accepted once built, which reproduces the known issue |
| A generic register citation for an attached register | Refused |
| A file cited as a directory, and the reverse | Refused |
| A planned path outside plans | Refused |
| A link or image from a component README to a parent | Refused, with a path citation suggested |
| A link to an absent fragment, or an HTML link to a missing file | Silent |
| A reference-style definition with a missing target | Refused |
| A plan link that leaves the plan and returns | Refused |
| Two components with one directory name | Refused in the manifest |
| An attached register using an occupied directory or an unknown component | Refused in the manifest |

Limits remain. The history was searched selectively. The census behind the
first-segment rule was read from its commit and not repeated. The performance
trial was not repeated either.

## Defects and open questions

1. **A repair suggests a refused form.** When a plan links to another plan's
   README, the finding suggests a path citation. Plans cannot be cited by path,
   so the repair should name the plan. The first part was observed. That the
   suggestion would then be refused follows from the rule and was not tried in
   that exact case.
2. **`klarch show` does not connect generic paths with files.** Showing a
   README reported no references although a generic citation existed. The query
   issue `show-answers-otherwise-than-the-check-on-some-references` appears to
   be the place for it. Confirm that it covers this case.
3. **Narrowing link syntax needs care.** The agreed scope excludes
   reference-style definitions, which the scanner reads today. A register
   README written with them would appear to omit its parts if they were simply
   dropped. The draft does not mark this as a gap, because removing a working
   check is a different matter from adding a missing capability.
4. **Designs written before their implementation have no form for a future
   file.** Is prose sufficient, or should they accept `planned`? The drafts
   leave this open and do not mark a gap.
5. **Is `*` clear enough?** I found no evidence that the owner's doubt was
   tested with new readers.
