---
kind: design
---
# The title listing split by search unit packs no unit with another, so each unit takes a seed reviewer of its own

## Summary

Where the whole title listing exceeds the bound less the words of the work, `worklist --titles`
writes one file per search unit, and the record search's workflow dispatches one seed reviewer per
file. No unit is packed with another, so a unit of a few hundred words takes an agent of its own,
while `worklist --out` packs its clusters first-fit-decreasing under the same bound. At the design
audit of slice 1 of `milestone@plans@history-commands`, 16 listings of 34055 words in all went to 16
seed reviewers, where two or three listings packed under the 18121 words the work left would have
held them.

## Details

### What

`--titles`, in the mode `design@query@worklist-writes-and-verifies-the-reports` and
`design@agent-skills@seed-review` state, writes `titles.md` where the listing holds no more words
than the bound less the work's words, and otherwise `titles-<search unit>.md` per search unit that
holds an entry. The workflow, `path@agent-skills@content/workflows/record-search.js`,
dispatches one `agent@knowledge-architect-seed-reviewer` per file.

The instance, the design audit of slice 1 of `milestone@plans@history-commands`, on 2026-12-05, at
the commit "[plans] Repair of the transcript review of the history milestone: D4 ruled everywhere,
the rebase mode of `move-commits` confirmed by the owner, the fallback (a′) given a home after the
milestone, and the reading of the scope goal named beside the replay with no hook", the default
bound of 40000 words:

- the work, the milestone's `README.md` and the slice's, held 21879 words (`wc -w`), which left
  18121, as the workflow's notices printed;
- the listing held 34055 words over 16 files (`wc -w` on the files `--titles` wrote), so it was cut
  by search unit;
- the files ranged from 349 words (`xtask`) and 504 (`worktree-pool`) to 16046 (`agent-skills`), and
  each went to a seed reviewer of its own: 16 seed reviewers.

Packed first-fit-decreasing under 18121 words, the 16 units fill two or three listings
(assumption: computed from the per-file counts, not by running a packing).

### Why it matters

Each seed reviewer pays a fixed start, its instructions and the work's 21879 words read whole, so
13 or more of the 16 starts bought no reading the packed listings would not have bought. The cost
falls on every search whose work is large, the slice audits of a milestone first, against
`goal@session-orchestrates-the-work`, whose agents carry the work at a cost the owner pays. It
strains no head that argues the unpacked split: the per-unit split is stated, in
`design@agent-skills@seed-review`, with no reason for leaving units unpacked.

### What would close it

A decision, under `skill@knowledge-architect-design`, on how `--titles` cuts a listing above the
bound: units packed into the fewest listings first-fit-decreasing gives, as
`design@query@clusters-packed-under-a-word-bound` packs the clusters, a unit above the bound alone;
or the per-unit split kept, argued in `design@agent-skills@seed-review`. Then the change, with the
listing files' names the workflow reads.

### Suspected mechanism

The split by search unit was written to keep each listing under the bound, and the packing that
`--out` does was not carried over to it.

### Re-entry point

The design discussion of
`issue@agent-skills@a-slice-audit-s-work-holds-what-the-search-does-not-need`, which weighs what the
work charges every agent, or the next change to `worklist --titles`, whichever comes first.
