# Report on the reference language drafts

This report accompanies four proposed files, stored beside it in the
migration area under `drafts/language` at their repository paths.

- `crates/knowledge/model/docs/design/entities-and-headings.md`
- `crates/knowledge/model/docs/design/reference-lints.md`
- `crates/knowledge/check/docs/design/entities-and-headings.md`
- `crates/knowledge/check/docs/design/reference-lints.md`

The baseline is `implementation-gaps` at `c6fd598d4`. Revisions below
resolve in this repository unless noted. No tracked file and no Git state
of the repository was changed.

## What needs a decision

1. **Accept or refuse the three removed identifiers.** The redirects are in
   the next section. One Rust comment must change with them.
2. **Decide what the level `entries` is still for.** It was built for
   installed instructions that have since been retired. This repository no
   longer uses it. It is a public manifest key, so the draft keeps it and
   explains it through templates copied into other projects, the example the
   checker's README gives. No adopter's use was established.
3. **Decide whether to keep reporting an empty kind before a slash.** It
   reports scoped JavaScript package names. This is new evidence for an
   existing issue, described under “Findings to carry into issues”.
4. **Decide whether 10% is a useful limit for the lints.** Its own
   measurements straddle it.

## Redirects

| Removed id | Destination | Why |
| --- | --- | --- |
| `design@model@a-slug-is-read-anywhere-in-its-heading` | `design@model@statement-precedes-the-slug` | Both answer how the title and the id share a heading. The earlier recovery in `docs/plans/engineering-knowledge/model-recovery.md` suggested the merger. No live record or source cites the old id. |
| `design@model@anchored-root-register-reference-is-malformed` | `design@model@root-register-reference-has-no-anchor` | Its only independent content was that one entry should have one spelling. That is now a section of the destination. `crates/knowledge/model/src/entity.rs:918` cites it. |
| `design@check@interpretation-numbers-read-by-no-lint` | none | It recorded that the checker ignores an entry number used by one early project. Nothing cites it. |

At `entity.rs:917-918` the comment already cites the destination on the
preceding line, so the second citation can be deleted instead of redirected.

All other identifiers are unchanged. Titles have changed, which affects
passages that quote a title. I did not search for quoted titles.

I kept `an-unresolved-reference-is-reported` and
`an-unresolved-reference-is-never-dropped` apart. One is about the advice a
finding gives and the other about what a grammar change can hide.

`harness-kinds-cited-without-anchor` and `section-homes-carry-slugs` describe
only historical trees. They might sit better in the model's agent
configuration area. I left them in place since that area is outside this
assignment.

## Corrections to the baseline

| Baseline statement | What the evidence shows |
| --- | --- |
| Matching two at signs would report every address with a plus tag | Such an address has one at sign. `issue@model@a-span-whose-head-shortens-a-kind-passes-the-check-silent` already says so. |
| Any span whose head is neither a kind nor an anchor is silent | A head that names a retired kind is reported, as are design groups and an empty head before a slash. See `candidate` in `crates/knowledge/model/src/entity.rs`. |
| A Git remote is silent | It is reported where a component is called `git`, as here. The checker caught this in my own draft. |
| A slug may sit anywhere in its heading | This holds for the double-hash notation. Subject, declaration and tag markers must end the heading. Reproduced in a trial project. |
| The 10% limit is “the session's ranking” | The discussion behind the lints shows the owner accepting it as a default the session proposed. |
| The lints cost little, stated as a fact with a limit | Three measurements gave ratios of 1.094, 1.106 and 1.088. `issue@check@the-lints-on-ids-may-cost-as-much-as-their-bound` calls the result unestablished. |
| Setext headings are refused | The original reason was partly that the scanner read one line at a time (`41e4fe9f3`, `eb0d28411`). The Markdown parser has since become the authority on sections (`11dcc78a3`, `6aae6282f`). The draft rests on one searchable and teachable spelling. |
| No goal refines another, “per goals guidance” | The current foundations reference contains no such statement. The draft drops it. |
| A census is found in the message of `86adaf6` | That revision does not exist in this repository. The draft keeps the finding and drops the locator. |
| The lints have no fix because no decision admits one | This is circular. The draft gives a reason, described under “Reasons I supplied”. |

## Historical evidence

### One table and anchored names

`5d2ae4999` introduced the entity table and the current grammar. The record
at that revision, `tools/knowledge/docs/design.md`, says the table replaced
five separate notions of a name and that only tracker entries could be
printed by title. The baseline had lost that case.

`fc771f135` rejected an unqualified name read inside its own component,
because moving a document would silently change what its names meant. The
draft keeps this argument.

### Headings and slugs

`de820a4f8` moved the slug into the heading after its statement, so an
outline would list entries. It also records the pattern that failed on a
heading holding only a slug and blamed every citation of it.

The rule that every heading at the entry level needs a slug came from
`cf9d13bba`, `1439e49d7` and `49a02fd4a`, with its rejected alternatives in
`d109ab744`. The gap was found while a reviewer verified instructions against
the tool and was reproduced in a constructed project. At that time all 108
real entries of the register had slugs. It should not be described as an
incident in which an entry was lost. An earlier version of my draft made
that mistake.

The loss of headings between thematic breaks was likewise reproduced by an
independent reviewer. The account is in `markdown.md` and
`markdown-repair.md` under
`docs/plans/engineering-knowledge/material/model-recovery`. No regression was
found in the project's real records.

### The lints on ids

The specification `docs/plans/specs/defined-ids-outside-references.md` is
readable at the parent of `e30bc8bd5`. Reviewers had found three names of
deleted entries on two branches and fifteen citations without backticks.
`12e07a8ab` built the lints.

| Survey result | Figure |
| --- | --- |
| Plain matches in the first consuming project | 713 |
| Of those, matches on its 28 one-word ids | 661 |
| Backticked ids that were pointers, here and there | 1 and about 11 |
| Backticked ids that were not | 0 and 3 |

The owner proposed the two-segment grammar and argued that a word needed in
its ordinary sense shows a badly chosen id. The owner also approved the
exemption for quotations.

The timing at `12e07a8ab` was 431 ms without the lints, 474 ms with them and
445 ms once lines that could not match were skipped.

### Hash signs

`8b9087e8c` and `6e14d8894` retired the lint on a backticked hash form by the
owner's choice. The slips since then concern a different habit, naming a
plan heading with a hash sign. They are listed in
`issue@check@a-plain-hash-item-name-is-read-by-nothing`. I found none that
reached main and misled a reader, so the baseline's condition for reopening
has not clearly been met. The warning in the draft says what has been seen.

### Files free of citations

The rule came with the milestone on changelogs per crate, readable at
`9a2440331`. It began with crates.io pages, whose restriction had until then
been only a sentence in a design. The second level was approved because
installed instructions usefully cited one another.

### Direction of citations

The counts of 287 and 591 citations come from the baseline. The scripts are
in a commit message it names. I did not run them again.

## Reasons I supplied

These are present-day arguments. The history does not state them, and they
should not be attributed to earlier contributors.

- Paths and register homes stay out of the entity table because the tree and
  the anchor list already hold the answer.
- Competing definitions are all kept because choosing one would depend on
  the order of reading.
- Automatic repair of an id is refused because a match does not establish
  what the author meant. The case of fifteen redirected sentences in
  `issue@check@a-bare-id-repair-retargets-a-span-that-names-a-removed-entry`
  supports this. In that case a person followed the suggestion by hand.
- Joining a wrapped citation silently would leave readers with a broken
  rendering and defeat a fixed-string search.
- A goal that cannot be understood without a design would be a reason to
  reopen the restriction on goals.

## A change to the recorded reliances

The baseline has `two-segment-ids` rely on the two lints while
`backticked-bare-id` relies on `two-segment-ids`. The draft keeps the first
direction, since the grammar exists to make the lints usable, and turns the
other into an ordinary citation. Dropping the lints would remove the reason
for the grammar. Shortening the ids would only make the lints noisier. All
other reliances are preserved, except the one from the merged subject to its
destination.

## Findings to carry into issues

- **Scoped package names are reported.** In a trial project, backticked spans
  of the form at sign, scope, slash and package gave “the kind segment is
  empty”. A project documenting JavaScript dependencies would meet this
  often. It belongs in
  `issue@model@a-span-with-an-empty-head-is-malformed-against-its-head`,
  which records only an import line.
- **A component's name can claim another notation.** The `git` component
  makes GitHub's usual remote address a finding here. I found no issue that
  records it.
- **Malformed citations without backticks pass.** A goal written with an
  anchor is reported in backticks and silent without them. This fits
  `issue@check@pointers-written-bare-to-clear-a-finding-reach-no-check`.
- **Quotations are only partly protected.** A complete citation of a removed
  entry is reported inside quotation marks and blockquotes. The exemption
  covers the three lints on ids. The slug case already has an issue. I found
  none for this case.
- **The name of an entry can change working code.** Two sessions of one
  project renamed code because of the plain-word lint. The draft carries
  this as a warning beside the lint.

The three warnings in the drafts mark signs that a premise may be failing.
None of the four files marks an implementation gap, since none describes an
agreed design that the software has yet to reach.

## Verification

I exported the baseline to a scratch directory, built `klarch` there from
the same sources and ran `check`.

| Tree | Result |
| --- | --- |
| Baseline | Passed |
| Drafts alone | One finding, the citation at `entity.rs:918` |
| Drafts with that citation redirected | Passed |

`klarch show` lists the warnings of the two check files under their
subjects. Every subject has an internal heading and no heading has two
markers. Trial projects confirmed the behaviour described for wrapped
citations, competing definitions, single and double quotation marks,
misplaced markers, unsupported headings, retired kinds and both
citation-free levels.

I did not run the project's test suite or gates, and no independent reader
has reviewed the drafts. The trial runs that preceded the scratch build used
an older local binary whose exact revision I did not confirm. This affects
the competing definitions, unsupported headings and citation-free cases.
The surveys and timings were read from the record and not repeated.

## Gaps

- The first consuming project's repository was unavailable, so its figures
  rest on this repository's records.
- Whether any adopter uses the level `entries` is unknown.
- What a wider rule for misspelled kinds would wrongly report has never been
  measured. A survey of spans whose first word is close to a kind would
  settle it.
