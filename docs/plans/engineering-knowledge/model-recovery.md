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
`issue@knowledge-architect@which-relations-should-guide-knowledge-selection`.

## Keep a route back from change

Changing meaning under a stable slug can leave every reference valid.
An editor needs to find affected explanations. An incoming file and line
can leave a contributor rebuilding the enclosing subject by hand. See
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
