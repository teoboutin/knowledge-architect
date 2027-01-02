# Rename the entries whose identifier misleads or tells too little

An identifier should tell what its entry teaches, per `design@knowledge@identifiers-tell-what-entries-teach`. On 2 January 2027 seven investigators compared all 813 entries with their identifiers.
The owner read a summary with examples and the location of the list, and agreed to the renames below, on a branch of their own.

The list is [proposed-renames.md](material/proposed-renames.md), with the reports of the investigators beside it, names-a.md to names-g.md. Read the report of an entry too, since some remarks on titles are only there.
The readers of the citing passages wrote passages-1.md to passages-7.md, and the readers who saw the names alone wrote names-alone-1.md and names-alone-2.md.

## What the owner agreed to

- Rename both groups, the names that mislead and those that tell too little, except what stands below.
- Correct a title that misleads in the same way.

| Entry | What happens |
| --- | --- |
| `design@knowledge-architect@output-nobody-reads` | It keeps its name, since most places that cite it say in words what it holds. |
| `design@methodology@instruction-admission`, `design@methodology@review-axes`, `design@methodology@structure-the-flow`, `grounding@methodology@workflow-probes`, `grounding@methodology@audit-findings`, `design@knowledge@agents-stretch-rigid-rules`, `design@methodology@guidance-selection` | Held back. They may hold several subjects, so bring the owner a proposal for each, to split or to rename. The names in the list for them are not agreed. |
| `goal@common-way-to-run-verification-gates` and `goal@methods-and-knowledge-strengthen-each-other` | Agreed, and renamed. |
| `goal@documentation-stays-consistent` | It keeps its name. The owner decided this once they had heard the argument against the change: the places that cite it are about stale pointers and quotations, and the present name fits those. |

## How to do one

Follow "Choose an identifier that tells what the entry teaches" in the Record method. In short

1. Read the entry, and check that the proposed name is true of it today. The list gives proposals, and a better name may be found.
2. Rename it, with its title where that misleads too.
3. Read each place that cites it. Does the passage still hold, and did the old name hide that it does not? Correct what is wrong, and no quotation.
4. Search for the old name with `git grep -F`, which also finds excluded paths such as `path@testing@tests/` and shell scripts.

No script replaces step 3. It may change the citations once each has been read.

Two renames can touch the same passage, so work component by component, and commit each.

## State

The 171 agreed entries are renamed. Seven readers compared each name with its entry again and read the places that cite it, 621 in all. They proposed another name than the agreed one for 26 entries, and the owner was shown the list. Two readers who saw only the names then led to nine more changes. [Names that differ](material/names-that-differ.md) has all 34.
What they found wrong in the passages was corrected in a commit before the renames.

The issue on repetitions in the methods is now `issue@methodology@what-record-and-design-do-not-say`. It cannot close yet, since its four gaps are still there.
