# What the old conventions enabled

Four parallel Claude investigations compared selected sources from
v0.12.0, 0f0fe26db and the branch at “Recover how a repair leads
back to its design”. The investigators had selected component snapshots
and bounded briefs. Only final reports were retained, so individual
reading coverage cannot be audited. We checked the following examples
against the sources and exercised current lookups and partitions.
These are examples of capabilities and failure modes. We have no
comparative measurement of the quality of the two workflows.

## Give the reader an outline

An editor's outline was itself an intended consumer. See
`design@model@statement-precedes-the-slug` and
`design@model@a-slug-elsewhere-defines-nothing`. Putting a decision in
a table row left it out of that outline. A title before the identifier
let someone scan it for meaning.

At that branch revision, run `cargo klarch partition design --bodies`. Count
level-four through level-six ATX headings within each returned body.
Only four of 617 subjects have such headings. All four are worked
examples on this branch. Before any final reliance list, 150 subjects
without internal headings contain at least 300 whitespace-separated
words. This describes the material. It supplies no length threshold.

Compare two actual reading tasks.

- Find why a filter once lost an owner's message in
  `design@transcript@transcript-labels-in-code`. The heading describes
  classification. The incident is buried among field and tag rules.
  A heading about losing an owner's message would expose a premise to
  someone searching for risks of a proposed filter.
- Find why a slug follows the statement in
  `design@model@statement-precedes-the-slug`. The answer currently
  fits in a sentence. Read this with the adjacent explanation of what
  the scanner accepts. A single account could explain both why authors
  put the title first and why the scanner still recognises a misplaced
  identifier. Adding a generic heading above each sentence would give
  the reader little.

The v0.12.0 agent-skills design on record search, “search-reads-a-selection”,
reports eleven misses from six of eleven workflow files on December 5
and 6, 2026. Sometimes the title omitted a relevant premise. Sometimes
the reader missed a visible clue. An outline can help with the first.
It cannot guarantee attention. Distinguish both from a reader who
examined the premise but misjudged it, as in
`issue@methodology@a-searcher-misjudges-an-entry-the-work-contradicts`.

Decide what a newly authored subject owes its readers and how an outline
exposes it. Keep this separate from moving existing files. A mechanical
move cannot recover the reasoning needed to supply meaningful headings.

### An actual miss behind the heading question

The deleted issue “The seed review leaves outside the selection entries
that bear on the work” at 323e7e171 reports a reader who saw both the
decision title and its rejected alternative. The work concerned why the
changelog writer would refuse an entry. The title attributed the words
of a cause to the resolver. A reviewer later recognised that the reason
extended beyond references. The title was accurate for the example it
named. A reader looking for the other application had little reason to
follow it.

Compare the parent of 7ef893a6d with that repair. The check and the
writer had duplicated diagnostic text, and the writer separately
determined the cause. The repair gave both callers the same cause
and text. A second review at cef9a6376 separated two questions.

| Question a future reader could ask | Where the answer survived |
| --- | --- |
| Who owns a diagnostic used by a checker and a writer that runs without the checker? | `design@model@cause-words-in-the-resolver` explains why both need the model to supply it. |
| Why does the placement rule itself return the reason for omission? | The comment on `place` in `path@model@src/changelogs/render.rs` explains how the writer could otherwise drop an entry it had accepted. |

An outline could expose the general problem and an application such as
“Why a changelog writer needs the same explanation as the checker”.
A heading called “Rationale” would tell readers where to find the
argument once inside the entry. It would give the person selecting
entries little help recognising its reach. A new application can
also arise before anyone thinks to name it. An investigator still
needs to reason from the underlying problem.

## Keep related material available without dictating the search

The old query graph grouped selected entries by level-two heading and
could bring related issues, rejected alternatives and warnings to the
same reader. It distinguished material to judge from context for that
judgement. See the opening description in the query crate's graph.rs
at v0.12.0. In the present partitioner a heading can filter the input.
At the same revision, `cargo klarch partition design --anchor methodology --partitions 3`
splits Investigation and review across the first two readers.

Preserve group membership, document order and source spans. Consider
keeping a group together when the load permits and exposing adjacent
subjects when splitting. Which entries belong together is separate
from which ones the work requires a reader to investigate. The old
fixed traversal did not settle relevance. See
`design@query@register-partitions`.

The old manifest option `search-whole-for` carried project knowledge.
The v0.12.0 model design on declared registers describes thaum's
interpretations of external rules. Work on engine behaviour could need
them even when the starting entries cited none. The CLI migration notes
direct projects to move these conditions into their investigation method.
When rewriting that method, show where to look for project-specific
coverage requirements. Consider the loss of mechanical selection in
`issue@knowledge@which-relations-should-guide-knowledge-selection`.

## Keep a route back from change

Changing meaning under a stable slug can leave every reference valid.
An editor needs to find affected explanations. An incoming file and line
left a contributor rebuilding the enclosing subject by hand, until `show` began to name it.
Finding the entries that a branch changed is still open, in
`issue@query@no-command-lists-the-standing-entries-citing-a-set-of-entries`.
Preserve enough source information to distinguish an area introduction,
a group introduction, an internal section and an implementation comment.
A historical account of a discarded solution may need its old context
preserved even if a current solution takes over the same subject.

A diagnostic also shapes what the next reader can find. Removing
backticks can silence an error and hide a relationship. A different
case in `issue@check@pointers-written-bare-to-clear-a-finding-reach-no-check`
involved twelve plain paths in thaum. The writers had no suitable
checked form. A migration then satisfied the deletion condition those
paths described and the checker passed. Ask whether a proposed repair
preserves the intended relationship and whether the language can
express it at all.

Recover the ability to find a warning when its premise changes. The
older review also swept separate warning registers. The historical
assessment in `path@methodology@docs/grounding/workflow-experience.md`
judged about 45 of 64 warnings redundant. Preserve the reason for
reconsideration alongside the affected choice where possible. That
evidence gives little reason to restore a universal sweep.

## What the deeper historical investigation changes

Six further Claude investigations started from “Recover what readers could find
through older record conventions” with Git
history, project tools and room for written reports. They examined
references, headings, implementation, maintenance, retrieval and the
checker. We followed selected findings back to the revisions below.
Treat the reports as leads. For example, an account of two false
passages after a versioning change described both as citing texts.
The original places one in the changed entry itself.

### A successful lookup after a move can hide a change of meaning

The objection to an unqualified slug at fc771f135 survives in
`design@model@an-entity-belongs-to-its-anchor`. A document moved to
another owner can refer to a different entity with the same local name.
The same problem can arise with a relative file link, even when both
owners meet the proposed local link rule before and after the move.

At 569559de8 subjects moved between the identically named paths-and-links
areas of check and model. As a separate example, 21 declared components
at the start of this investigation had a library root at the same
relative path. Copy a paragraph linking to the local library root
between two such areas and both lookups can succeed. The real move
establishes that subjects travel. The link failure is a prediction.
Changing the reverse index alone would faithfully index the new target.

Reconsider the tradeoff between navigation and explicit provenance
before implementing new links in records. A check comparing revisions
could find some moves but would have to infer correspondence for copied
or rewritten text. Navigation pages can intentionally point at the local
copy. A maintainer reusing an argument might intend the original target.

### Give a heading a reader

A scan for internal ATX headings in design documents at v0.1.0, v0.6.0,
v0.12.0, 0f0fe26db and b587c252d found none outside test fixtures.
A malformed fixture deliberately used a level-four heading. Allowing
headings alone gave authors little incentive while the workflow treated
individual choices as separate entries.

Compare the historical selection measurements in
`path@methodology@docs/grounding/workflow-experience.md`. A title scan
helped reveal subjects outside the initial selection. Reading whole
groups was considerably more expensive. For larger subjects, try an
outline that exposes the questions, applications and limits inside
them. A reader should be able to tell why to open an entry even when
the main title names a different application.

### What an author needs to trust about a citation

At 63b674506 the scanner gained support for balanced parentheses in
link targets to a limited depth. In another file, a repair suggestion
used angle brackets to handle such paths. Its comment cited the issue.
Closing the issue meant reconsidering the workaround. It still mattered
for deeper nesting, so the repair stayed and the explanation changed.
This is the value of connecting a local precaution to its cause even
when neither path looks relevant to someone working on the other.

The same applies to instructions. At c590b21c7, source comments at the
adversarial review brief followed the distinction between scoping the
review and letting the reviewer choose mutations. A pointer in a source
comment can explain which decision to reopen without repeating its
argument to everyone receiving the instruction. A contributor adding
a new command or activity may never touch any of those sites. When
recovering the old scoped instructions, look separately for occasions
that could only be recognised *before* there was a local site.

An author following the documented syntax can reasonably expect to
participate in that lookup. Try this at the investigation revision
named above.

1. Look up incoming references to `design@testing@binary-tests-in-testing`
   with the show command. Compare the comment on line 2 of worktree.rs
   under the testing component's tests. The lookup misses that comment.
2. Read the exclusion in the root manifest. It keeps intentional defects
   in fixtures and example strings out of the scan. The same exclusion
   covers real comments. See
   `issue@model@string-literals-in-code-may-not-need-reading-at-all`.
3. Compare the incoming references to
   `design@knowledge-architect@scratch-removed-by-a-guard` with a literal
   search of tracked TOML files. Thirteen files mention it, including
   the lint configuration. A move of the subject needs a way to find
   those readers too.

| Question | Evidence that helps |
| --- | --- |
| How do I write this reference? | The documented convention and a worked example. |
| Did the model record this occurrence? | The source location among incoming references, or an account of why that location is outside the scan. |
| Have I found every place that depends on this subject? | Check the scope of the index and investigate likely omissions, including uncited uses. |
| Is the scan boundary right? | Investigate why it exists, the implementation and examples on both sides. |

An agent who audits the scanner for the first question may be spending
effort that the tool could save. Someone answering the last question
has good reason to examine it. Revisit this with
`issue@methodology@verification-and-use-of-documented-tools`.

### What makes someone reconsider the meaning?

Three routes to a stale claim need different help.

| Change | What happened | What a reader needs |
| --- | --- | --- |
| Keep the identifier | The retrospective at 6b4743a2a reports that a versioning change left the closing paragraph of the same entry and a dependent sentence elsewhere false. | Read the changed account as a whole and follow incoming references. |
| Change the identifier | At b587c252d the explanation of staging generated files acquired the new citation to `design@check@safe-fix-definition`. At the investigation revision it still attributed a blanket refusal to touch Git to a rule now expressed in terms of paths, deletion and generated bytes. | Ask what the cited passage actually establishes today. A repair can preserve a sensible conclusion while losing its stated grounds. |
| Repeat an idea without its identifier | The issue on reversal repairs removed at 1c50685b4 tallied ten reports of missed texts. Its examples concern the old installation. | Look for other places that act on the old premise, including places that express it differently. |

This also changes the warning question above. Of six occasions in
thaum judged to need a warning, five were attributed to a reviewer
reading the list. See the historical measurements above. Suppose the
warning concerns shrinking scanner coverage. A successful check is
exactly what the reviewer might expect in both the good and bad cases.
Keeping that warning in a subject preserves its content. How will
someone encounter it when changing the scanner or its inputs? Try
recovering the occasion from an outline, a reference at the affected
site or an investigation prompt before reviving a separate register.
Compare the cost of each with the risk of missing the occasion.

### How the outline serves two readers

Give the outline two readers. Someone choosing a subject wants to
recognise an application. Someone already reading it wants to
distinguish a reported incident from the explanation and the response.
For example, compare these outlines of the case above.

| Role alone | Role and the content that matters |
| --- | --- |
| Problem | Why a correct citation in a test can disappear from lookup |
| Reason | How the fixture exclusion also hides real comments |
| Consequence | When a migration needs a second search |

Require internal headings with freely chosen names in the new design format. An opening
paragraph can present the problem directly. A single heading can
then introduce the distinction that matters. The three rows illustrate
possibilities, with no expectation that all three appear. Include the
internal titles in an outline without making them citation targets.
See [the outline trial](recording-navigation.md) and Q1013–1014 in
[Investigation](investigation.md) for the transition on older entries.

### How would a warning reach the person who could recognise it?

The recording method asks what observation would undermine an important
premise. The question left open is who could observe it while doing
something else. Compare three routes.

| Occasion | What a contributor sees | What the warning adds |
| --- | --- | --- |
| Changing the citation grammar | A migration passes. | Some formerly recognised citations could now be invisible. Look for lost occurrences independently of the new grammar. |
| Applying an existing rule | A reviewer corrects the grouping of a design entry. | Another contributor applied the same rule to produce that grouping. The correction calls the reproducibility of the rule into question. |
| Seeing a recurrence | Review catches an omission after the scope expands. | An earlier search also dismissed relevant material. Does the same explanation fit both misses? |

The first case is live in `design@model@at-span-candidate-rule`.
Its last instruction about reviewing a migration sits inside the
explanation of which spans stay silent. A heading can surface it when
someone investigates the grammar. An independent comparison must account
for intentional retirements as well as losses.

For the second, compare the warning on the premise test immediately
before ef3fede7b with the issue opened by that commit. An audit split
two entries written under the very rule it was applying. The person
able to observe the disagreement was editing individual entries and
might have no reason to investigate the design of the method.

For the third, c06a8adc6 records the second instance of a miss after
two searches passed verification. The issue it opened brings together
the circumstances of both. The work expanded after the second search.
The issue explicitly leaves that explanation uncertain for the first.
The review found the immediate problem.
Recognising a pattern also depended on retaining the earlier instance.
Both historical cases document action after a warning. Neither shows
that the warning was the only way anyone could have noticed.

Distinguish three responsibilities when designing for warnings.

| Responsibility | What would otherwise be lost? | Where to look for support |
| --- | --- | --- |
| Preservation | Why an observation could overturn a premise | The affected design subject, with a mechanically identifiable warning |
| Discovery | The opportunity to notice it during other work | An outline, a pointer at the affected site, a method or a review brief |
| Accumulation | A pattern across otherwise separate observations | An issue once there is a concrete lead, or reports brought together during investigation |

Distinguish the implementation under examination from the method used
to examine it. A contributor changing the scanner has a reason to read
the scanner design. A reviewer applying a grouping rule to the scanner
design can discover a defect in the rule without ever seeking the
methodology design. A list restricted to warnings in changed components
would miss that second route. Conversely, a consumer applying the
handbook may have no access to the design record of knowledge-architect.
Consider what the method itself should teach readers to recognise.

Let readers find subjects with warnings through the tagged headings
in their outlines. Read each subject whole to interpret the warning.
This leaves open how to bring it to the right reader. Revisit
`design@methodology@tripwire-admission-test` with both the measured
cost and the recovered evidence of benefit when revising the method.

## Reports from this work

The initial bounded investigations above left reports on
[homes](material/model-recovery/early-homes.md), [references](material/model-recovery/early-routes.md), [discovery](material/model-recovery/early-discovery.md)
and [maintenance](material/model-recovery/early-changes.md). The broader historical searches
examined the revision named “Recover what readers could find through
older record conventions”.

| Investigation | What survived |
| --- | --- |
| [Reference language and identity](material/model-recovery/identity.md) | Written report |
| [Structure and reading](material/model-recovery/structure.md) | Report and the [counting script](material/model-recovery/subjects.py) used with the earlier layout |
| [Implementation and documentation](material/model-recovery/implementation.md) | The worker timed out after writing this file. No final answer confirmed completeness. |
| [Search and selection](material/model-recovery/search.md) | Written report |
| [Maintenance across changes](material/model-recovery/maintenance.md) | Report from a follow-up after timeout |
| [Checker diagnostics and repairs](material/model-recovery/checker.md) | Report from a follow-up after timeout |

The [review of subject changes](material/model-recovery/subjects.md) and [layout trial](material/model-recovery/layout.md)
examined early drafts. The [register migration review](material/model-recovery/registers.md) and
[typed reader review](material/model-recovery/design-34-review.md) examined implementation steps.

Later evidence includes the [Markdown boundary finding](material/model-recovery/markdown.md) and its
[reassessment](material/model-recovery/markdown-repair.md), reviews of the [recursive reader](material/model-recovery/recursive-reader.md)
and [grounding migration](material/model-recovery/grounding.md), and the [history of custom registers](material/model-recovery/carriers.md).
Compare that history with the [retirement review](material/model-recovery/directory-retirement.md)
and the [review of reasoning after a goal changed](material/model-recovery/goal-repairs.md).

The layout review concerns the reorganisation in “Organize the
methodology register into six design areas”. The register migration
review concerns the draft leading to “Retire generated register listings
and allow empty homes”. Use the reports for the cases they uncovered.

After the directory review, “Guide repairs at the register and version
boundaries” corrected the advice about citing the register root and
explained the limit on checking migrations across versions. After the
goal review, “Follow the old promise to its other destinations and
correct the survey examples” repaired further uses of the old goal,
including in issues. See [the authority trial](recording-tools.md) for what
made those uses difficult to find.
