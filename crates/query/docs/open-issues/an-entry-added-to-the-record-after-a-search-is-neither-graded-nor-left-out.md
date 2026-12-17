---
kind: design
---
# An entry added to the record after a search ran is neither graded by it nor listed as left out

## Summary

A stored search snapshot cannot by itself grade additions after the search.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

`klarch worklist --left-out` lists the entries of the record as the search's snapshot held it, so
an entry that reaches the record after the search ran, by a rebase onto a main branch that added it
or by another branch's merge, is in neither the search's verdicts nor its left-out list. A
design-conformance finding on such an entry carries no label, and the count of what the selection
missed, which decision “search-reads-a-selection” keeps, does not see it.

## Details

### What

decision “verdicts-reach-the-conformance-review” has the design-conformance reviewer
run `klarch worklist --left-out` on each search's directory and label each finding on an entry of
that list "left out by the search". `left_out_of` in `path@query@src/worklist/left_out.rs`
computes the list from the snapshot `--out` wrote, "so the list is the search's whatever the tree
has become since", its module documentation says.

The instance: the third review of `milestone@plans@history-commands`, after the branch was rebased
onto a main branch that had landed the spec of the permanent worktree slots. The search's snapshot,
in the session's scratch space, holds neither `design@git@operations-in-modules-by-domain` nor
`design@git@git-is-asked-through-invocation`, and the left-out list the reviewer saved names 1107
of the record's 1399 entries, none of them holding `worktree`. The reviewer met one finding on
`design@git@operations-in-modules-by-domain` and labelled it "left out by the search" because its
brief said to, against what the command answered, and reported the disagreement under "Met outside
the task".

The suspected mechanism, in one sentence: the left-out list is defined over the snapshot, which
holds the record as the search read it, and no step of the workflow names the entries the record
gained after the snapshot.

### Why it matters

A finding on an entry added after the search is a miss of the work's grounding, not of the
selection; unlabelled, it is counted with neither, so the record of the reviews under-counts what
the work was not read against, and a branch rebased onto a main branch that changed many entries,
such as one that landed a Component's design home, is reviewed with no list of what changed under
it, against decision “verdicts-reach-the-conformance-review”, whose point is that what
the search did not read reaches the review.

### What would close it

A decision on how a review learns the entries the record gained after the search: a list computed
by `worklist` against the current record, beside the left-out list; a label of its own that the
installed design-conformance reviewer gives such a finding; a second search the rebase triggers,
as `issue@orchestration@a-record-search-misses-what-is-added-after-it` weighs for the work's side;
or a ruling that such entries need no list, with its reason, recorded in
decision “verdicts-reach-the-conformance-review”.

### Re-entry

The next design discussion that changes which entries the design-conformance reviewer reads as
left out, per decision “verdicts-reach-the-conformance-review”, or reopens
decision “one-record-searcher”, as the issue on what a search misses names.
