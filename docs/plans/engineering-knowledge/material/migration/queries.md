# Draft replacements for the Query design areas

## What is ready

Three replacement files are in the queries draft directory at their
repository paths, under `crates/knowledge/query/docs/design/general/`.

| File | Subjects before | Subjects now |
| --- | ---: | ---: |
| what-the-commands-answer.md | 9 | 9 |
| selecting-material-for-investigation.md | 2 | 3 |
| the-changelogs-of-a-project-s-dependencies.md | 6 | 6 |

Every existing subject identifier is kept, so no redirect is required. The
area names and area titles are unchanged, so the area maps need no edit.

The baseline is `implementation-gaps` at c6fd598d4. The drafts also follow
`knowledge-migration` at c5a484abb where a citation has since moved. For
example, `a-writer-refuses-over-an-incomplete-model` is now cited under
Check. On that branch the Query source differs from the baseline in two
comments only. Source line numbers below refer to c6fd598d4.

Four points deserve attention before integration.

1. `audit_inventory` has no caller outside its tests. The draft says so and
   leaves its future open.
2. One subject is new, `design@query@limits-of-direct-premises`. Three
   citations would serve their readers better if they pointed to it.
3. Some reasons in the drafts are mine. They are listed below.
4. The checker has not been run over the drafts.

## Corrections to the current account

| Current statement | What the evidence shows | Treatment |
| --- | --- | --- |
| A dependency of Query on Check passes every gate and only a reader would catch it | `crates/testing/tests/dependency_rules.rs:24` fails on it, directly or through another crate. The test dates from 86da2b430, 7 November 2026, one day after the crate appeared in 3c8c6125d | Corrected |
| `cli::run` is the caller that configures the manifest | Three places do. `crates/cli/src/cli/mod.rs:518`, `dispatch.rs:81` and `workflow/server.rs:143`. The named test in `crates/testing/tests/extension_api.rs:636` follows the first through `id` | Corrected, with the consequence for the typed alternative |
| The audit inventory supplies assignments to workers | Its last caller was `crates/cli/src/cli/ground/verify.rs:249` in the parent of 5f883f650. A search of the tree finds only the function, its re-export, its tests and prose | Stated in the subject |
| The register inventory answers over a broken record | True for registers of files. Subject registers refuse when opened alone, `show.rs:290` | Replaced by a table of cases |
| A partition ignores damage outside the selection | It also misses a principle defined in two selected components, as the code review of the gap branch reproduced | Gap widened and retitled |
| Matching headings are right for the registers examined | Not when two of those registers define the same principle, for the same reason | Removed |
| `changelog` writes nothing | True inside the project. Cargo can unpack a downloaded package into its own cache, as `grounding@cargo-reader@metadata-resolution` records | Qualified |

A few omissions were also worth filling.

- `show` opens the first of two issues sharing an identifier and says
  nothing of the second. `records` takes the first site
  (`crates/knowledge/model/src/records.rs`, function `records`). I
  established this by reading and did not run it.
- `changelog` is dispatched without the capture used for the other queries,
  so that it writes no local state (`crates/cli/src/cli/mod.rs`, the comment
  above `Command::Changelog`).
- The newest copy of a package is read when the graph holds several, on the
  premise that each release keeps the earlier sections (`changelog.rs`,
  function `select`). The draft names a publisher maintaining two series as
  the case that would break it. That case is an inference.

## Findings of the gap review and where they went

| Finding | Treatment |
| --- | --- |
| The inventory mark describes behaviour design registers lack | Table of cases in `inventory-before-validation` |
| Declarations sit inside marked sections and would vanish with the mark | The two in `audit-inventory` and the one in `register-partitions` now sit in ordinary sections |
| `issues --kind` omits an unreadable issue and no design in Query says so | Row in the same table |
| Duplicate declarations pass through selections | Named in both selection gaps |
| A missing premise goes unmentioned in an empty tag selection | Named in the tag selection gap |
| Unavailable premises appear under a heading about gaps, and equal titles are ambiguous | Explained in `limits-of-direct-premises`, with a citation of `issue@query@premise-limit-summary` |

The drafts carry five marked gaps, the same five subjects as before. I added
none. The generic path citation missing from reverse lookup is a defect, so
the draft cites its issue without a mark.

## What was recovered

- **A portion is not a reading obligation.** In the discussion of Q385 to
  Q389 the owner said that partitioning must not equal exhaustiveness and
  that a worker is not forbidden to reach outside. The current subject had
  lost this. It now opens the explanation of what a portion means.
- **Why a selection refuses missing identifiers.** At Q759 the first
  proposal was to include the malformed subject with a warning. The owner
  answered that investigation does not repair an ill-formed record and that
  the dispatcher should. Q760 and Q761 settled the introductions.
- **The flaw in answering over a broken record.** The older argument was that
  whatever `show` prints exists. The exchange before Q1322 pointed out that
  `show` could already print “referenced by nothing”, which is a claim about
  absence. The comment above `id` in `id.rs` still teaches the old argument.
- **Why the query classifies targets.** During 6719d7704 the command line
  still decided which targets could have declared applications. A review found
  that another display could then report none.
- **What the shorter issue reading must keep.** The message of 295007e2e
  explains the list of omitted references and why the default stays whole.
- **Why portions are balanced by bytes.** At v0.12.0 the rejected entry
  `bound-in-entries` gives mean sizes of 0.5 KB for a rejected alternative
  and 2.9 KB for an issue, over the record at ed9dd60.
- **What the citation-following search could reach.** The figures already
  live in `grounding@methodology@record-search-coverage`. The draft cites
  them and does not repeat them.

## Reasoning introduced here

These arguments are mine and should not be attributed to earlier contributors.

- The unequal cost of the two mistakes as the main reason to print an issue
  whole. The recorded reason leaned on the many instructions naming `show`.
- Being able to look for a free name while a citation still lacks its target,
  as a consequence of the gate `id` uses.
- That a query seeming to need a check may have found a fact the model should
  supply. This applies the agreed direction on validity to future commands.
- That three callers strengthen the case for a type that enforces
  configuration.

## New declarations of reliance

| Subject | Premise | Why |
| --- | --- | --- |
| `limits-of-direct-premises` | `design@knowledge@direct-reliance` | Stopping after one step follows from what a declaration asserts |
| `changelog-runs-cargo-locked-and-offline` | `grounding@cargo-reader@metadata-resolution` | The choice of flags rests on this measured behaviour |
| `changelog-reads-the-root-s-graph` | `grounding@cargo-reader@manifest-selection` | The same, for the manifest path |

No earlier declaration was dropped.

## Edits elsewhere that would follow

| Place | Suggested change |
| --- | --- |
| `crates/knowledge/query/src/premises.rs:3` | Cite `design@query@limits-of-direct-premises` |
| `crates/knowledge/methodology/docs/design/investigation-and-review/independent-scrutiny.md:115` | The same. The sentence is about the qualification reaching the reader |
| `issue@query@premise-limit-summary` | Add that citation |
| `crates/knowledge/query/src/id.rs`, comment above `id` | Remove the claim that `show` needs no gate |
| `crates/knowledge/query/README.md:7` | Stop presenting `audit_inventory` as the source of audit assignments |
| `crates/knowledge/query/README.md`, “What a program does with it” | `partitions` is the public name, and it returns its portions without printing |
| `docs/principles.md` | Regenerate, since it repeats the changed subject titles |

The old citations still resolve, and `register-partitions` points to the new
subject, so none of these blocks integration.

## Consolidation to consider

- `changelog-reads-the-root-s-graph` could join
  `changelog-runs-cargo-locked-and-offline`, since both explain how Cargo is
  called. I kept them apart because the failures differ and the command's
  README cites each. A merger would need edits there and in `changelog.rs`.
- `tripwire-guards-no-rejected-entry` can go when the conversion window
  does. Its callers are `crates/cli/README.md:181` and two comments in
  `crates/knowledge/model/src/records.rs`.
- If `audit_inventory` is removed, send its citations to
  `design@query@register-partitions`. Keep there the advice about unlisted
  and unresolved items if another exhaustive list is planned.

## Questions for the owner

1. **Should `audit_inventory` stay?** Partitioning covers design subjects in
   the same order. The function adds a check of the whole structure and the
   treatment of older entries. I lean towards removal once the common verdict
   exists, because partitions would then have the stronger guarantee.
2. **Does `id` fall under the common verdict?** The agreed direction says that
   every exploration starts from it. A contributor often looks for a name
   while the record is unfinished, and a citation awaiting its target would
   then block the command although its answer is sound. The draft describes
   today's gate and marks no gap.
3. **Is it time to enforce configuration by type?** The effect on `Manifest`
   for extension authors is still unknown.

## How this was checked and what was not

I read the Query source and its tests at the baseline, together with the
callers in the command line and the relevant parts of the model. I read the
Query record at v0.12.0, the commits named above and selected passages of the
design discussion. I ran the existing release build on the integration branch
for `show`, `anchors`, `id` and `tripwires`, which confirmed the outlines, the
twelve marked gaps in that tree and the exit codes for a malformed name and
an empty listing.

A script resolved every citation in the drafts against the integration
branch and the drafts together. It covered design, issues, grounding, goals,
principles and paths. It also confirmed that no subject identifier or
declaration was lost.

- I did not run `klarch check` with the drafts in place. That needs a tree
  under Git containing them, which this assignment excluded.
- I did not reproduce the damaged records again. Those cases rest on the two
  reviews of the gap branch and on reading the code.
- No independent reader has tried the drafts.
- The search of the discussion was selective, so a relevant exchange using
  other words may have been missed.
