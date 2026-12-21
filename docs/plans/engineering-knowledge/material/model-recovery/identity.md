# Reference language and identity: a historical investigation

Input revision: `9fc1055f8dc3b93a893e6503f315ecf6ab3ce6ff` ("[plans, knowledge-architect, query,
methodology, model] Recover what readers could find through older record conventions").
Checkout: `.git/klarch/worktrees/6`. All revisions below resolve in that checkout unless marked
*not in this repository*.

Scope: how anchored paths, links, slugs, generic and special anchors, prose scanning, the
ownership of references and the detection of bypasses evolved, from the thaum import through
v0.12.0, the executable guidance at `0f0fe26db` and the foundations refactor, to the current
branch. The report also tests the proposal in
`docs/plans/engineering-knowledge/recording.md` ("How precise should a pointer be?"), which would
allow simple relative links to ordinary files under the same owner and require named anchors or
typed citations across ownership boundaries, against actual hard cases.

Evidence labels used throughout:

- **[incident]**: something that actually happened, reported in a commit message, an issue or a
  retrospective analysis committed to the tree.
- **[measurement]**: a count taken by someone, with the source named. Counts taken for this report
  are marked **[measured here]**.
- **[mechanism]**: a proposed mechanism or reproduction that nobody reports seeing in real work.
- **[inference]**: my own reasoning from the evidence.
- **[owner]**: an owner ruling or statement as the record reports it. I did not read transcripts.

---

## 1. Main findings

1. **The anchored grammar was a response to measured silent defects. It was not a stylistic
   choice.** The founding case of path checking was a rename that left nine references to a
   deleted file in live documents while every checker passed [incident, pre-import, reported in
   the module comment of `tools/knowledge/documentation/src/check/paths.rs` at `1d94f7614`]. Bare
   paths were then resolved first beside the document and then from the root. Because every
   component carries the same required document names, a bare `docs/open-issues.md` written inside
   a component silently named the project's file. In one component the hand count found twelve
   candidate sites, nine of them wrong [incident + measurement, the defect entry deleted by
   `ac96ac649`]. A suffix whitelist that omitted `.rs` let every Rust path in the documents go
   unchecked. When nine test suites were relocated, the sweep had to be driven by grep
   [incident, same commit].

2. **"An unqualified reference read inside its own owner" was rejected on day one, for exactly the
   hazard that the proposed same-owner links reintroduce.** Commit `fc771f135` (2026-08-13)
   recorded this losing argument: "the same text would name different decisions depending on which
   file it sits in, so moving a document between components would silently retarget every
   unqualified reference in it." The argument survives today in
   `design@model@an-entity-belongs-to-its-anchor`. It was written about slugs. Its mechanism applies
   to relative links whenever the moved document lands at the same depth beside a file with the
   same name.

3. **That hazard is concrete in this tree, not hypothetical** [measured here]. Of 338 backticked
   same-owner `path@` references in Markdown records, 69 name a component-relative path that also
   exists under another owner (`src/lib.rs`, `Cargo.toml`, `README.md`, design-area files and
   others). `crates/model` and `crates/check` share 11 design-area filenames, `paths-and-links.md`
   among them. Subjects really are moved between those two areas: `569559de8` moved
   `every-path-names-its-anchor` from `crates/check/docs/design/paths-and-links.md` to
   `crates/model/docs/design/paths-and-links.md` [incident]. A relative link inside such a moved
   subject would keep resolving, now in the other component. Nothing would report it.

4. **The reverse lookup ignores Markdown links today, and it is lexical by anchor**
   [measured here]. `cargo klarch show path@model@docs/design/paths-and-links.md` prints
   "referenced by nothing", although `crates/model/docs/design/README.md:10` links to that file.
   `cargo klarch show path@model@README.md` also prints "referenced by nothing", although
   `path@*@README.md` appears at four sites. `Inbound::build` in `crates/model/src/records.rs` keys
   only `Observation::Span`. Converting the 338 same-owner citations to links would therefore
   remove them from `show` unless links are indexed by resolved destination. That confirms the
   model-recovery warning with a reproduction.

5. **The owner ruled against relative links outside navigation once, for a reason that no longer
   holds.** The adoption census on sharkdp/fd (`09df9cfa0`, 2026-10-04) found two relative links
   outside a navigation home. According to `7f283d816`, the owner ruled that "relative links
   outside a navigation home stay as they are, since the primary target is new projects". That
   premise came from the adoption goal as it then stood. The current
   `goal@accessible-adoption` (since `b587c252d`) covers "new and existing projects". The proposal
   therefore reverses an owner ruling whose premise has changed. The plan should cite both.

6. **`design@check@links-are-navigation-rows` records that one primary form of pointer is a design
   preference, not a goal**: "is a design decision and no goal's: one primary form is easier to
   work with". The rival "one link shape only" lost because the other shapes produced wrong
   findings, not because they were needed (`rejected@check@single-link-shape` at v0.12.0). Both
   are reversible. The plan's "diagnose likely alternatives and give the accepted spelling"
   answers the single-shape objection directly.

7. **Bypasses happen when a diagnostic names no usable form. The record shows this repeatedly.**
   The issue `issue@check@pointers-written-bare-to-clear-a-finding-reach-no-check` lists ten
   instances [incident]. In several of them the checked form existed but the finding did not name
   it. `c330d844a` closed a case in which a session wrote "this milestone's `deliberation.md`" in
   words because the refusal did not mention the relative link [incident]. The current refusal of
   a link outside navigation still gives only the placeholder `path@<anchor>@<path>` rather than
   the computed form (`crates/check/src/check/references/finding.rs:367-372`).

8. **The delivered guidance no longer teaches the grammar.** The v0.12.0 primer section
   `checker-model` stated the reference grammar, the path rules, the link rule and the "repair in a
   checked form" rule. The executable guidance at `0f0fe26db` compressed those rules to "Cite
   checked references wherever a change requires revisiting the text" (`recording.txt:23`) and
   scattered forms. The current AGENTS.md, guide and handbook contain no statement of
   `<kind>@<anchor>@<id>` (§6). For any redesign of the language, the first-contact question
   matters as much as the syntax.

9. **The plan's own precedent for bounded same-owner links is the plan directory**
   (`a93779630`, `plan_link` in `crates/model/src/resolver.rs:420-448`). Its premise is that a plan
   moves, is harvested or is deleted as a unit. Components do not behave like that. Subjects and
   issues move between them routinely, and design homes change shape (`246d7966c`, `439acbf63`). A
   precedent that works for plans transfers to components only if moves within and between owners
   remain detectable.

10. **There is also counterevidence favouring relative links.** When code and its record move
    together, as when a component is split off, a relative link survives untouched. Anchored paths
    must be rewritten: the model split re-pointed 95 files by script
    (`issue@knowledge-architect@no-command-renames-or-moves-an-entry-or-a-component`). The
    argument that anchored references make relocation "one manifest edit" now rests on a bound
    that no head argues (`issue@check@the-cost-of-a-relocation-is-bounded-by-no-argued-head`). The
    goal that once carried it is gone.

---

## 2. Timeline with recoverable revisions

| Date | Revision | Subject (abridged) | What changed in the reference language |
| --- | --- | --- | --- |
| 2026-08-13 | `1d94f7614` | The design of an MTG rules engine, and the system that records it | Thaum import, filtered to `tools/`. Slugs defined by `` `##slug` `` at line head or in a table cell. References were `` `#slug` ``. Paths needed a slash and a suffix in `md\|txt\|py\|sh\|tsv`, and resolved beside the document, then from the root. Fences guarded slug definitions only. |
| 2026-08-13 | `fc771f135` | Components own the documents and the slugs | `<component>#<slug>`. Slugs became unique per component. An unqualified reference was recorded and reported, never dropped. Two losing arguments: a project-unique slug, and an unqualified reference read inside its own component. Fixed a fence defect: references inside fences had been read while definitions were guarded. |
| 2026-08-13 | `1c42c6d89` | path now resolve relative to a component, new syntax | Owner commit. `component@path` arrived. Old bare paths were reported as "old path reference". No rationale was recorded. |
| 2026-08-15 | `de820a4f8` | rework how the knowledge tool parses documents | `tree-sitter-rust` and `pulldown-cmark` replaced the line-prefix scanner. Four prefix defects were recorded. Measurements showed that the narrower readings of "data" lost 34 fenced citations and 32 assertion messages. An adversarial *evasion* review axis was introduced. The slug moved into the heading, statement first. |
| 2026-08-29 | `2db34f510` | the design README's index is markdown links | Owner direction: a README index uses `[title](file.md)` so that a reader can follow rows where a renderer shows the page. `Link` became an observation, fence-guarded. |
| 2026-08-29 | `ac96ac649` | the tree speaks the anchored grammar | 712 spans rewritten, 632 of them mechanically. Five tracker entries closed, including the bare-path collision and `.rs` suffix defects. New heads: `every-path-names-its-anchor`, `reserved-anchors` (`elsewhere`, `*`), `trailing-slash-claims-directory`, `ignored-targets-are-not-asserted`, `links-are-navigation-rows`. The `@`-prefix escape was retired on a census of 75 spans with three meanings. |
| 2026-09-05 | `5d2ae4999` | The entity table and the `<kind>@<anchor>@<id>` grammar | One tokenizer and one resolver. Path got its kind prefix. The `#` forms retired. 3023 findings followed on this tree by design: 1483 slug references, 344 R numbers and 1195 old path forms. Losing arguments: paths without a kind prefix, a configurable separator, a register reference with no anchor, fenced references as illustration. |
| 2026-10-04 | `09df9cfa0` | Report an unanchored path or a retired slug form only where it names something of this project | First-segment rule. Census on sharkdp/fd: path findings went from 15 to 1, with 2 relative-link findings left. The owner kept the link restriction (`7f283d816`). |
| 2026-10-12 | `1488d5570`, `6f1cf860b` | Register references | `register@<anchor>@<register>`, because a `path` to a home dangles when the home changes shape. |
| 2026-10-20 | `12e07a8ab` | A defined id written outside its reference form is a finding | Lints on ids: reference shapes outside spans, bare ids in backticks, plain words. Censuses on this tree and thaum. |
| 2026-10-25 | `d21eac140` | a span whose head shortens a kind's name passes the check silent | An `arg@…` instance was found by a reviewer, not by the checker [incident]. |
| 2026-10-31 | `3eb0d595a` | The escape anchor's target is read where the unanchored lint reads it | Closed a bypass: `elsewhere` had silenced a path relative to its document [mechanism, reproduced. Real use not established]. |
| 2026-11-13 | `0b13d175d`, `518cf47ca` | Plan documents as directories | Plan READMEs reach files beside them by relative link. |
| 2026-11-26 | `569559de8` | The heads on the path grammar … move to the model | A cross-component move of subjects between two files both named `paths-and-links.md` [incident, relevant to the retargeting hazard]. |
| 2026-12-07 | `c330d844a` | A `path` reference at a plan … is told the relative link | A diagnostic repair after a session fell back to plain words [incident]. |
| 2026-12-14 | `496e6a506` (v0.12.0) | Release | Agent-skills design `documents-point.md`: `a-reference-claims-a-revisit` and `plain-text-exceptions`. The primer `checker-model` taught the grammar. |
| 2026-12-19 | `0f0fe26db` | Executable guidance | Grammar reduced to fragments in `src/guidance/*.txt`. |
| 2026-12-19 | `a93779630` | Open the register transition and move active plans together | All plan documents became navigation. Links within a plan may climb no further than the plan's directory. |
| 2026-12-19 | `07b47c5f4` | Check handbook links from each published location | "Resolving beside its editable source imposed the wrong base" [incident]. |
| 2026-12-20 | `f08f7f97d` | Account for repeated judgement when choosing record conventions | The plan proposes limiting relative links to the same owner and giving groups identities. |

Coverage note: the repository's history is the extracted `tools/` part of thaum. Thaum's root
`CLAUDE.md`, its other components and the thaum hashes cited in records (`86adaf6`, `e95c4210`,
`e98e296`) do not resolve here (`git cat-file -t 86adaf6` fails).

---

## 3. Paths: from ambiguous bare paths to the anchored grammar

### 3.1 The original resolver and its silent failures

At `1d94f7614`, `tools/knowledge/documentation/src/check/paths.rs`:

> "Slugs were checked and paths were not, so a rename once left nine references to a deleted file
> sitting in live documents while every checker reported green. A pointer with no enforcement is a
> guess."

The resolver tried "Relative to the naming document first, then to the project root — a document
points at a sibling far more often than at the root." `PATH_REF` required a slash and a suffix in
`md|txt|py|sh|tsv`, and skipped spans containing a space or starting with `/`.

Defects recorded before `ac96ac649` (from `git show ac96ac649 -- tools/knowledge/docs/open-issues.md`):

- **"A Component-relative document name resolves against the project root and is never
  reported"** [incident + measurement]. "every Component is required to carry the same document
  names … So `docs/open-issues.md` written inside `crates/thaum-engine/` names the project's file,
  the file exists, and the path check passes." Twelve candidates and nine outstanding instances
  were found in one component. One row pointed into a *different* component, so the collision was
  "not only 'the project carries the same names'". The entry also recorded that "a hand-written
  list of sites went stale within one review". **Implication:** the required document set causes
  name collisions by construction. Any resolution scheme whose result depends on where the
  document sits is exposed to it.
- **"The path scanner's suffix set omits `.rs`"** [incident]. "The relocation of the nine
  game-driving suites to `tools/thaum-testing` moved every `.rs` test path named across five
  knowledge documents, and the checker reported none of them; the sweep had to be grep-driven."
- **"The document presence test cannot tell a file from a directory"** [mechanism]. This led to
  `trailing-slash-claims-directory`.

### 3.2 The rivals and why they lost

From `rejected-alternatives.md` at `ac96ac649` and `5d2ae4999`, carried into
`crates/model/docs/rejected.md` at v0.12.0 and since folded into design subjects (`47230a406`):

- **Bare root-relative path with a targeted collision check.** Lost on the 12/9 count. "A targeted
  check patrols the collision; retiring the form makes it unrepresentable, and an anchored
  reference is what a fixed-string grep can find."
- **`@` prefix as the root-relative or escape spelling.** Lost on a census of 75 spans: about 65
  meant "every component's copy", a handful meant outside the tree, and three were Java
  annotations. The scanner registered none of them, "so a typo'd escape was invisible by
  construction". A further reason: "a second spelling for the root would put two shapes on one
  meaning". This is the earliest statement of the *one shape per meaning* argument, later reused
  in `design@model@anchored-root-register-reference-is-malformed`.
- **Paths without the kind prefix (`<anchor>@<path>`).** Lost because it would leave two grammars
  in the scanner, told apart by segment count. "Five characters at every path reference bought one
  tokenizer and one candidate rule."
- **`#` as separator.** Lost on collision with Rust attributes and Markdown headings inside code
  spans. The record notes that `#` "entered the tree with the first migration to qualified
  references carrying no argument of its own".
- **A configurable separator.** Lost because every instruction "and the future link preprocessor"
  would be parameterised. Note that rendering references as links was already envisaged in
  September 2026.

### 3.3 Deepest anchor, greppability and relocation

`design@check@deepest-anchor-wins` (then in `ac96ac649`'s `every-path-names-its-anchor`) states two
gains: relocation "edits its one line of the manifest and no document", and "one fixed-string grep
per anchor is a component's complete inbound-reference list".

Counterevidence on both:

- The relocation bound is now unargued.
  `issue@check@the-cost-of-a-relocation-is-bounded-by-no-argued-head` reconstructs the deleted goal
  text (`goal@core@relocation-is-one-manifest-edit`, last touched in `7516c1390`) and finds that "No
  fact found defeats that rival", namely repairing reference by reference from the checker's list
  of dangling references. `issue@model@a-reference-to-an-anchor-s-own-directory-breaks-when-the-anchor-moves`
  is the known exception. Its grep found zero instances.
- The "complete" grep was never complete. It misses Markdown links, `path@*@…` generic sites,
  backticked spans stripped to plain text, and references in files the walk does not parse.
  `issue@model@references-are-read-in-markdown-and-rust-only` reports three incidents in which
  reviewers found YAML or TOML comments by hand. The repository's own `knowledge-architect.toml`
  says its comments write "a path relative to this file's own directory", a convention nothing
  checks.
- **Greppability is used in practice.** No rename command exists. Sessions rename by `git mv`,
  `sed`, Perl and scripts. `issue@knowledge-architect@no-command-renames-or-moves-an-entry-or-a-component`
  lists nine instances [incident]. Among them: "the first regular expression … rewrote too much,
  and it broke one code line", a `perl` interpolation of `@goal` "emptied ten spans … with no
  error", and "33 lines of bare paths" that the checker did not find. Fixed-string anchored forms
  are what made the scripted renames feasible. This investigation also relied on stable anchored
  spellings in `git log -S` (for example `-S'every-path-names-its-anchor'`).

### 3.4 The first-segment rule: tolerating other tools' notation

`09df9cfa0` narrowed the lint on unanchored paths to spans whose first segment names something in
the tree. Census on fd: 15 findings became 1, and the one kept was a stale pointer. The rival
"every path-shaped span reported" lost on adoption noise.

The cost is accepted and stated in `design@check@unanchored-path-first-segment-here`: "a pointer
written after its first segment left the tree is silent". Reviewers of the narrowing found that
asking git cost about 9 s against 0.5 s on a synthetic tree, and made a symlinked spelling stop the
run.

**Implication for bypass detection:** backticked unanchored paths are caught heuristically. Paths
in plain text are caught by nothing (see §7).

---

## 4. Slugs, entity identity and ownership

- **The definition site follows the heading.** It moved from the line head to the heading in
  `de820a4f8` (`a-slug-is-a-heading`): "The statement precedes the slug in the heading, so a
  document outline lists the decisions rather than a set of identifiers". A line-head slug was left
  to "define nothing" deliberately, so that the migration stayed visible.
- **A slug in a list item could not define** (open issue at `1d94f7614`, "A slug definition is not
  recognised in a list item"). The entry adds that "an unanchored decision cannot be cited or found
  by `git log -G`". This is an early statement that identity serves historical search.
- **Ownership by location.** "A definition is owned by where its document sits … so moving a
  document moves the decisions in it" (`fc771f135`, now `design@model@an-entity-belongs-to-its-anchor`).
  The rival read an unqualified reference inside its own component:

  > "It would leave a pointer inside a component as short as it was before components existed, and
  > qualify only the crossings. It loses on what a reference has to carry by itself: the same text
  > would name different decisions depending on which file it sits in, so moving a document between
  > components would silently retarget every unqualified reference in it."

  This is structurally the current proposal: short same-owner pointers, qualified crossings. For
  slugs, the retarget happens only when the destination component defines the same slug. For
  relative file links, it happens whenever the destination has a file at the same relative
  location. Because of the required documents and the mirrored area names, that is common (§8.1).
- **A register the root alone carries, and harness kinds, take no anchor.** The tool fixes the
  single carrier (`design@model@root-register-reference-has-no-anchor`,
  `design@model@harness-kinds-cited-without-anchor`). The anchored form is malformed rather than a
  second spelling ("One shape per meaning").
- **Mention versus claim.** At import, "The interpretation register has no mention form, so naming
  an entry counts as citing it" [incident: a draft that named entries as examples inflated an
  index's citing counts]. Rule numbers had `CR~` for a mention. `de820a4f8` retired the mention
  form. Entity references never had one. v0.12.0's
  `design@agent-skills@a-reference-claims-a-revisit` made every reference a claim of dependence.
  The current plan's "distinction between navigating to a document and citing the knowledge used"
  reopens this question. History shows that a mention form was tried for one kind of citation and
  retired, and that conflating mention and dependence distorted a work list. The two lessons pull
  in opposite directions.

---

## 5. Generic and special anchors

| Form | Introduced | Problem it addressed | What a relative link could not express |
| --- | --- | --- | --- |
| `path@elsewhere@<path>` | `ac96ac649` | Deliberately unresolvable paths: surveyed layouts, deleted files, hypothetical locations. It replaced a mute `@` prefix. | A link to a non-existent target is just a dangling link. |
| Escape honesty check | `ac96ac649`, widened in `3eb0d595a` | "the escape is the cheap way to silence the unanchored finding on a real path" | — |
| `path@elsewhere@<project>/<path>` | `design@model@foreign-file-names-its-project` | A foreign file sharing a relative path with a local one, such as a dependency's `src/lib.rs`. | Cross-project pointers have no checked form at all (`issue@check@cross-project-references`: thaum had 113 lines in 35 files pointing into the checker's decisions [measurement in thaum]). |
| `path@*@<path>` | `ac96ac649` | "every component's own copy". About 65 of the 75 `@`-prefixed spans meant this. | No link can mean "each component's copy". |
| `register@<anchor>@<register>` | `1488d5570` | A home that changes between file and directory dangles every `path` to it. | A link to `docs/design/README.md` dangles when the home changes shape. A link to `docs/goals.md` likewise. |
| `planned@<anchor>@<path>` | plan register work | Paths a plan will create. Converted by its kind word when the work creates them. | — |
| `plans`, plan anchors, directory-register entry anchors | `272e5330c` and later | Each plan or entry is its own namespace. | They change what "same owner" means (§8.6). |

Counterevidence on `*`: the owner "reported still finding it a little confusing"
(`design@model@generic-anchor-names-every-component-copy`). Reverse lookup does not connect
`path@*@README.md` to `path@model@README.md` [measured here, §1 item 4].

---

## 6. Links: navigation rows, shapes, plans and the handbook

- **Owner origin.** `2db34f510`: "A link is a row a reader can follow where a renderer shows the
  page, and a table grows painful to edit". Links began as navigation, fence-guarded so that "a
  fenced example discharges nothing".
- **Restriction.** `ac96ac649`'s `links-are-navigation-rows`: a relative link is legal only in
  `README.md` and `index.md`, reported elsewhere, and "in prose, a pointer is a backticked anchored
  path". A hand-written navigation link may not climb. The generated indexes may, because
  "generated text cannot go stale, which is what the upward ban on hand-written links exists
  against". The path rule gives the underlying reason: "An upward path … is the shape that breaks
  when the referencing file moves".
- **Shapes.** The tool first accepted only the plain inline form. An adversarial review then found
  that other shapes produced *wrong* findings: false "links to nothing", or "not linked" for a
  linked subdocument [incident in review, deleted entry at `ac96ac649`]. The design changed to
  reading every shape (`rejected@check@single-link-shape`). Supporting every shape has had its own
  ongoing cost: `63b674506` ("A bare link target holds balanced parentheses"), the open
  `issue@model@a-link-target-s-escapes-and-a-title-s-parentheses-are-read-unlike-commonmark`, and
  `crates/model/docs/grounding/commonmark-link-destinations.md`. **Implication:** the plan's
  "require simple inline links and diagnose likely alternatives" addresses the original objection,
  wrong findings, provided the diagnostic recognises each shape it refuses.
- **Plans.** `a93779630` made every authored plan document navigation and allowed `..` up to the
  plan's directory: "Readers then know that moving the whole plan preserves its local links." This
  is implemented by `plan_link` (`crates/model/src/resolver.rs:420-448`), and `is_navigation`
  (`:1658`) now includes plan documents.
- **Handbook sources.** Since `07b47c5f4`, links in `.knowledge-architect/handbook-src` resolve at
  each publication site and are skipped at source (`Anchors::handbook_source`,
  `crates/model/src/entity.rs:447-450`; `navigation` in `crates/model/src/edition.rs:108-152`).
  Commit message: "Resolving beside its editable source imposed the wrong base." The doc comment
  adds: "A fragment included twice can have two different base directories." [incident].
  **Implication:** "a link whose document supplies that directory" is false for assembled text.
  The *published* page supplies the base, and it can supply several.
- **Asymmetries that persist.** Links are fence-guarded while references are live in fences.
  Links are read in Markdown only; a link in Rust is rustdoc's. Link fragments are dropped
  unchecked (`crates/check/src/check/references/paths.rs`: "on a file target a fragment rides
  along and is dropped before resolution"). Commit messages carry no base directory.
- **Current usage** [measured here, Markdown excluding test fixtures]: 290 relative links in
  README or index files, 68 in handbook output (41 of them climb), 21 in plan documents, and 27 in
  other files. The other 27 are AGENTS.md's 17 generated links plus 10 that are code spans or
  examples, not real links. **No knowledge record contains a real relative link today**, so the
  proposal would introduce a new convention rather than legalise an existing practice.

---

## 7. Prose scanning and bypass detection

### 7.1 What is scanned

- **Grammars, not prefixes** (`de820a4f8`, now `design@model@grammars-not-prefixes`). Four prefix
  defects were recorded [incident]. Measurements rejected three over-broad readings of "data"
  [measurement].
- **Fixture self-reference.** At import, "The tool's own fixtures are indistinguishable from real
  content" was observed seven times, among them "two relative paths". The standing workaround was
  to build literals from parts. The comment at `1d94f7614` paths.rs says: "Built from parts: a path
  literal in a walked file is a reference this project's own check would then have to resolve."
  This was a deliberate evasion of the scanner, later replaced by
  `design@check@checker-source-literals-are-data`.
- **Candidate rule** (`design@model@at-span-candidate-rule`). A span is a reference candidate only
  if its head is a known kind or anchor. A typo inside the kind is silent. The `arg@…` instance (30
  spans) was found by a reviewer [incident, `d21eac140`]. The issue notes that the plus-tag
  argument for the boundary is weak: a mailbox has only one `@`.

### 7.2 Bypass detection that exists

| Bypass | Detection | Evidence |
| --- | --- | --- |
| Backticks stripped from `kind@anchor@id` | `design@check@reference-shape-outside-span`, silent beside a backticked issue reference | Census in `defined-ids-outside-references` (`12e07a8ab`): "found such tokens in this repository, every one a pointer" |
| Bare id in backticks, or a plain word | `backticked-bare-id`, `plain-word-lint` | Origin [incident]: reviewers found three bare slugs of deleted entries on two branches (C3 of 2026-10-07). Census: about 11 of 14 bare ids in thaum were pointers |
| `elsewhere` on a real path | Escape honesty check, widened by `3eb0d595a` | [mechanism], "Not established: whether a session has silenced a real pointer that way" |
| An unanchored path-shaped span | First-segment lint | fd census |
| A wrapped span | `design@model@a-span-is-one-line` | — |

### 7.3 Bypasses that remain open

- **Plain-text paths and names.** `issue@check@pointers-written-bare-to-clear-a-finding-reach-no-check`
  lists ten instances [incident]. Among them: 17 plain paths standing beside an issue in thaum, and
  twelve horizons rewritten after a migration "satisfied the deletion condition those paths
  described and the checker passed". The suspected mechanism is stated in one sentence: "a writer
  who meets a finding with no form it recognises removes the backticks". **In several instances
  the checked form existed but was not named** ("whose checked form already existed"). A report of
  bare paths was ruled out "added to `check` alone, which finds them and rewrites nothing" (in the
  rename issue).
- **Repository URLs.** Links with a scheme are passed over (`has_scheme`). The tree uses absolute
  GitHub URLs only in citation-free crates.io pages and release instructions, as designed
  (`design@knowledge-architect@crates-io-page-file`). I found no misuse in records. This is an
  [inference] about a possible future evasion if cross-owner links are refused.
- **Link fragments** (§6).
- **Other languages** (`issue@model@references-are-read-in-markdown-and-rust-only`).

### 7.4 Diagnostic repairs as the main lever

- `design@check@finding-names-the-repair`, `design@check@citation-free-repairs-name-admitted-forms`
  ("No repair is the span with its backticks removed").
- `c330d844a` added the relative-link clause after an incident. Its follow-up issue,
  `issue@model@the-refusal-of-a-plan-file-by-its-path-names-no-relative-link`, is still open.
- `LinkOutsideNavigation` currently answers with a generic placeholder
  (`finding.rs:367-372`): "a relative link is an index row and lives in a README.md or an
  index.md; in prose, point with a backticked `path@<anchor>@<path>` reference". The finding does
  not compute the anchor, although the resolver can.
- The history of evasion reviews (`de820a4f8`: "adversarial evasion" axis, roughly 40 findings,
  "the second round found two regressions introduced by the first") gives a method for testing
  any new restriction.

---

## 8. Stress test: same-owner relative links plus explicit identity across boundaries

The proposal (recording.md lines around 296-330): require simple inline area links in README
reading order. In knowledge records, allow simple relative links to ordinary files under the same
owner, and name the anchor across ownership boundaries. Navigation pages may link across
components. Rust comments use anchored paths. Design areas get a typed reference. Every explicit
level-two group gets a citation identity. Typed citations are required for identified knowledge.

### 8.1 Hard cases

| # | Case | Evidence class and source | Outcome under the proposal | Severity |
| --- | --- | --- | --- | --- |
| H1 | A subject moved between components whose area files share names | [incident] `569559de8` moved heads check→model, `paths-and-links.md` → `paths-and-links.md`. [measured here] 11 shared area filenames between model and check; 69 of 338 same-owner targets exist under another owner | A relative link resolves silently in the new component. The reverse lookup moves with it. No finding. | High: silent and wrong. The failure class `fc771f135` rejected. |
| H2 | A design home changes from file to directory, or an area is renamed or split | [incident] `246d7966c` (core) and `439acbf63` (agent-skills). [measured here] 15 same-owner `path@core@` spans in the pre-conversion `crates/core/docs/design.md` | Every relative link changes depth. Most would dangle loudly; anchored paths are unaffected. | Medium: loud, but manual work. No rename command exists. |
| H3 | Code and record split out together as a new component | [incident] model split: "62 heads, 34 `rejected` entries, 3 tripwires and 10 issues moved, re-pointed over 95 files, by a script" | Relative links survive unchanged. Anchored paths need rewriting (loud). | Favours the proposal. |
| H4 | Plan harvest: text moves from a plan into a component's design | [incident] routine. Every plan harvests. | Anchored paths written in the plan become same-owner in the component. Either two spellings coexist, or the harvest must respell them. | Medium: one shape per meaning versus migration churn. |
| H5 | Extracts: `show`, `partition --bodies`, worker briefs, quotations in commit messages | [measured here] `partition` prints `file:line` per entry. Commit messages have no base directory. | A reader of an extract must compute the base. A pasted quotation loses it. The plan already says "The same relative path in two documents can resolve correctly in both and still hide that difference from someone reading an extract." | Medium: comprehension, not checking. |
| H6 | Assembled or published text: handbook sources, rendered sites, crates.io pages | [incident] `07b47c5f4` | The source file does not supply the base. A fragment included twice has two bases. | Exclude these from "records", or define the base per venue. |
| H7 | Cross-component navigation: root README, harnesses README | [measured here] root README links into `crates/*/README.md`, `docs/goals.md`, `docs/design/README.md` | Must stay legal. These are downward links from navigation pages. | Low, if navigation is defined separately from records. |
| H8 | Links to register homes, entries, areas or groups | Root README links `docs/goals.md` and `docs/design/README.md` (homes). `register` kind rationale (`1488d5570`) | A link bypasses typed identity and drops out of `show` for that entity. The checker must refuse it in records and name the typed form. | High if unchecked: it bypasses identity. |
| H9 | Fragments into an area, `[x](paths-and-links.md#every-path-reference-names-its-kind…)` | [measured here] fragments are dropped unchecked | Deep links to subjects by heading-derived fragment bypass `design@…`. The fragments are long and change with titles. | High: a silent, natural-looking bypass. Refuse fragments in records, or resolve them to subject ids. |
| H10 | `*`, `elsewhere`, `planned`, cross-project references | §5 | No link equivalent. These stay backticked. | Low: the grammar remains mixed regardless. |
| H11 | Reverse lookup | [measured here] links and `*` are invisible to `show` | Same-owner links vanish from `show` unless indexed by resolved destination. | High until implemented. |
| H12 | Renames and history search | [incident] nine scripted renames. `git log -S` on anchored spellings | Relative spellings vary with depth, so fixed-string search and history recovery weaken. | Medium |
| H13 | Rust comments | `links-are-navigation-rows`: "In Rust prose a markdown link is rustdoc's mechanism" | Keep anchored. A subject moved from code comments to Markdown changes notation. | Low |
| H14 | Fences | Links fence-guarded, references live | A fenced example link would be unchecked. A fenced sketch citing a file would be live only in the anchored form. | Low to medium |
| H15 | Ownership granularity | `design@model@anchors-are-components-and-locations`. Plans and directory-register entries are anchors. `.knowledge-architect` is the location `agent-config` | Sibling directory-register entries are different owners. Handbook sources sit under a location but link relative to root output. Nested components (harnesses/claude) are separate owners. The rule needs an exact owner definition: deepest anchor of the citing file *and* of the target. | Medium |
| H16 | One shape per meaning | `ac96ac649` (@ prefix), `design@model@anchored-root-register-reference-is-malformed`, `links-are-navigation-rows` ("one primary form") | Either refuse same-owner anchored paths in records (migrating 338 Markdown sites [measured here]) or accept two spellings. Each choice needs an argument. | Decision needed |
| H17 | Owner ruling of October 2026 | [owner] `7f283d816`, `14d2215de` | The premise ("primary target is new projects") changed with `goal@accessible-adoption`. | Cite it as reconsidered |

### 8.2 Where the proposal is strong

- **Readers and renderers.** A link is clickable where a renderer shows the page. That was the
  owner's original reason for links (`2db34f510`), and `goal@human-exploration` and
  `goal@publish-documentation` support it now. The older idea of a preprocessor that renders
  references as links (`issue@knowledge-architect@the-documents-do-not-render-as-a-site`, and
  "the future link preprocessor" at `5d2ae4999`) is a rival route to the same benefit that keeps
  a single identity.
- **Moving an owner wholesale** (H3), as the plan precedent shows.
- **Adoption.** Existing Markdown projects already use relative links. The fd census found two in
  a small project.
- **The original bare-path collision is not reproduced by relative links.** A link has one base,
  the file. The plan's "Keep the old distinction between a bare path with an ambiguous starting
  directory and a link whose document supplies that directory" is historically accurate, but only
  for static text (H1, H6).

### 8.3 Minimum conditions suggested by the evidence [inference]

1. Resolve every record link to a project path and index it **by destination** in `Inbound`,
   alongside the anchored spans. Test it from both ends, as the plan says, including after a move.
2. Decide the owner of the citing file and of the target by the deepest anchor. Refuse a link
   whose target has a different owner, and **compute** the anchored form in the repair. Refuse a
   climb past the owner's directory, as `plan_link` does for plans.
3. Refuse record links that point at a register home, an entry, a design area or a group, or that
   carry a fragment. Name the typed form.
4. Add a move check for H1. When a record file's owner changes between parent and child commit,
   report its relative links. The `commits` command already judges both trees. Alternatively,
   restrict same-owner links to targets outside the mirrored layouts (`docs/` and the required
   documents).
5. Keep anchored spans mandatory in Rust, in commit messages and in any text that is assembled or
   published.
6. Decide H16 explicitly and record the reversal of `rejected@check@single-link-shape`, of
   `links-are-navigation-rows`' "one primary form" sentence and of the October owner ruling.
7. Restore a first-contact statement of the grammar and link rule (§9). The v0.12.0 primer
   taught it; the current handbook does not.

---

## 9. What the delivered guidance kept and lost

- **v0.12.0** (`crates/agent-skills/content/PRIMER.md`, lines 335-420 and 545-600): the grammar,
  the anchors, `*`, `elsewhere`, the path rules (no `..`, trailing slash, deepest anchor), "A
  relative markdown link … is legal in a `README.md` or an `index.md` only", "A reference anywhere
  else is found by grep", "A finding is repaired in a form the checker judges, never by moving the
  pointer into plain text", and "show path@<anchor>@<file>" before a code change.
- **0f0fe26db** (`crates/methodology/src/guidance/*.txt`): it kept "Cite checked references
  wherever a change requires revisiting the text" (`recording.txt:23`), plan item forms
  (`planning.txt:13`), "Use show on affected references for entries and incoming links"
  (`session.txt:25`), and "search files beyond the checked walk" on splits (`components.txt:21`).
  It no longer stated the grammar or the link rule.
- **Current tree**: `AGENTS.md`, `.knowledge-architect/guide.md` and the handbook pages contain no
  statement of `<kind>@<anchor>@<id>`. The only remaining hints are `item@<id>@<slug>` in
  `methods/plan.md:22` and `cargo klarch show --help` (`methods/investigate.md:40`) [measured
  here]. The design side survives in `design@methodology@code-change-reads-its-record` (the
  starting-point table). The remaining fragments are
  `design@knowledge-architect@plain-text-is-no-repair` (`docs/design/tools-and-workflow.md:338`)
  and `design@methodology@plain-text-exceptions`.
- **Actual use of reverse lookup** [incident]: intake analyses used
  `cargo klarch show path@agent-skills@docs/grounding/crate-boundaries.md` to show that a
  hand-written list of citing heads was incomplete. Six sites were listed against the three named
  (`6b2ceac8e`). Another analysis notes that an implementing agent "did not read the entries
  citing that file" (`3f03e53ff`). This shows the route was used and that it was also missed.

---

## 10. Implications for the decisions in the plan

1. **"How precise should a pointer be?"** Cite `fc771f135`'s losing argument and its current home
   (`design@model@an-entity-belongs-to-its-anchor`) as the strongest historical objection. Answer
   it with a mechanism (move detection or target restriction, §8.3 item 4) rather than with the
   plan precedent alone.
2. **Reverse lookup.** Treat link indexing as a precondition, not a follow-up. Today's lookups
   already miss links and `*`, demonstrated with two commands.
3. **Identity for areas and groups.** The `register` kind is the direct precedent. A pointer to a
   container that changes shape needs a typed identity. Also record that group identities created
   "only at first use" invite shortcuts, which the plan already argues.
4. **Diagnostics.** Every refusal introduced must compute the accepted spelling. The bypass record
   shows that otherwise writers fall back to plain text, which nothing reads.
5. **Fragments and links to identified knowledge.** Refuse them in records (H8, H9). This is the
   bypass most likely to arise once links become ordinary in records.
6. **Owner ruling and design preferences being reversed.** Name them: the October ruling,
   "one primary form", `single-link-shape`.
7. **Teaching.** Whatever grammar results, deliver it before the reader's first encounter. This is
   the same loss the plan already identified for checker-model-in-primer.

---

## 11. Counterevidence and uncertainties

- The H1 hazard is shown structurally and by one real move of headings. I found **no incident**
  of a relative link silently retargeting, because records contain no relative links. The
  severity is an [inference] from the mechanism and the counts.
- The 69 of 338 count measures whether the same relative path exists under another owner, not
  whether the relative link would land on it. That also depends on the citing file landing at the
  same depth. Design areas and issue files do sit at fixed depths (`docs/design/<area>.md`,
  `docs/open-issues/<id>.md`), which makes the correspondence likely but not certain.
- The "cross" count of 327 includes root-anchored and location-anchored references written from
  inside components, and component references written from the root. I did not classify them
  further.
- A move check (§8.3 item 4) is a proposal I did not prototype.
- I did not verify that `partition --bodies` or `show` keeps relative links resolvable in practice
  for workers. I only verified that they print `file:line`.
- Owner rulings come from commit messages, not transcripts.
- The relocation argument for anchoring is weaker than the design text implies (§3.3). Weigh it
  accordingly.

---

## 12. Coverage gaps

- Thaum's own repository: its root `CLAUDE.md` with the "three-syntax section", the 712-span sweep
  outside `tools/`, the census commit `86adaf6` and the commits `e95c4210` and `e98e296`. None is
  in this history.
- Session transcripts and retrospective files outside the tree. Only their committed analyses
  were read.
- I did not read all 3088 commits. I sampled by `log -S/-G/--grep` on reference terms.
  Executable-methodology plan details beyond the reference topics were skimmed only.
- I took no census of relative links in other projects beyond the fd figures in `09df9cfa0`.
- I did not check `rejected.md` entries at v0.12.0 for components other than check and model.
- No builds or tests were run beyond `cargo klarch show` and `cargo klarch partition` on the
  existing release build.

---

## Appendix: reproduction commands

```sh
# Reverse lookup ignores links and generic-anchor sites
cargo klarch show path@model@docs/design/paths-and-links.md   # ends "referenced by nothing"
grep -n 'paths-and-links' crates/model/docs/design/README.md  # line 10 links it
cargo klarch show path@model@README.md                        # "referenced by nothing"
git grep -n -o '`path@\*@README.md`'                          # four sites

# Historical sources
git show ac96ac649 -- tools/knowledge/docs/open-issues.md      # bare-path collision, .rs suffix defects
git log -1 --format=%B fc771f135                                # unqualified-reference rival
git show fc771f135 -- tools/knowledge/design.md                 # Losing arguments
git show 5d2ae4999 -- tools/knowledge/docs/rejected-alternatives.md
git show v0.12.0:crates/model/docs/rejected.md                  # lines 20-28, 61, 137-145
git show v0.12.0:crates/check/docs/rejected.md                  # lines 79-85 single-link-shape
git show v0.12.0:crates/agent-skills/docs/design/documents-point.md
git show v0.12.0:crates/agent-skills/content/PRIMER.md          # lines 335-420, 545-600
git log -1 --format=%B 09df9cfa0 7f283d816 14d2215de c330d844a 07b47c5f4 3eb0d595a 569559de8
git show 3eb0d595a^:crates/core/docs/open-issues/the-escape-anchor-silences-a-path-relative-to-its-document.md
git show c330d844a^:crates/model/docs/open-issues/the-refusal-of-a-path-inside-a-plan-names-no-relative-link.md
```

The counts marked [measured here] were taken with short Python scripts run with `-I` over
`git ls-files`, using `knowledge-architect.toml`'s component list for ownership and excluding
`crates/testing/tests` and `docs/plans`. Path references were matched by
``r'`path@([^@`\s]+)@([^`\s]+)`'`` and links by `r'\]\(([^)\s]+)\)'`.
