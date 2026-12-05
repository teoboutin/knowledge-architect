---
kind: design
---
# A slice audit's record search takes the whole milestone document as its work, which holds what the search does not need and grows with every slice

## Summary

A slice's design audit gives the record search the milestone's `README.md` and the slice's as its
work, and every agent of the search reads the work whole, its words taken out of the agent's bound.
The milestone's `README.md` holds every item more than one slice cites and the provenance of its
discussion, so it grows with the milestone and charges every agent of every slice's audit. At the
audit of slice 1 of `milestone@plans@history-commands`, the work held 21879 words of the 40000-word
bound, and about a quarter of the milestone's `README.md` served no part of that audit. The owner's
direction for the discussion: split the document into more files, give the content the search needs
a file of its own rather than emptying the `README.md`, and keep out of the search's work what
accumulates over slices.

## Details

### What

`skill@knowledge-architect-planning@working-a-slice` point 2 sends the record search with `work`
"the milestone's `README.md` and the slice's `README.md`, and no other file", per
`design@agent-skills@discussion-record-apart`. `skill@knowledge-architect-planning@spec-contents`
puts in the milestone document every item more than one slice's document cites, per
`design@agent-skills@milestone-split-by-lifetime`. `klarch worklist` takes the work's words out of
each agent's bound, since each agent reads the work beside its entries, per
`design@query@clusters-packed-under-a-word-bound`.

The instance, the design audit of slice 1 of `milestone@plans@history-commands`, on 2026-12-05, at
the commit "[plans] Repair of the transcript review of the history milestone: D4 ruled everywhere,
the rebase mode of `move-commits` confirmed by the owner, the fallback (a′) given a home after the
milestone, and the reading of the scope goal named beside the replay with no hook":

- the work held 21879 words (`wc -w`): the milestone's `README.md` 16441, the slice's 5438; which
  left 18121 of the 40000-word bound;
- the search selected 456 of the record's 1437 entries and packed them into 25 searchers; the seed
  review took 16 more, one per title listing, which
  `issue@query@the-title-listing-split-by-search-unit-packs-no-unit-with-another` holds;
- the sections of the milestone's `README.md` that served no part of slice 1's audit, by a count of
  each section's words (`awk` over the level-two and level-three headings; the inner splits of a
  section are estimates, assumption): the status's round table and assembly history, about 700
  words, read by the transcript reviewer; the instances of the task and the closed issue's content
  in "What the work is", about 600; the table of the discussion's own search verdicts in "What is
  already decided", about 900; the decided design of the replay, 757, and of the hook, 625, which
  slices 2 and 3 build; the slice 2 items of "New names, in one place", about 400. About 4000 of
  16441 words.

What was ruled out, by measurement:

- **The bound is not too low.** `design@query@worklist-bound-is-40000-words` reopens on a peak above
  250,000 tokens and takes a next raise on peaks well under it. Over the 44 agents of that search,
  by that head's `jq` command taking the largest turn of each transcript: minimum 45,316 tokens,
  median 116,553, maximum 198,502, the searchers between 148,789 and 198,502. A bound of 50,000
  words would bring the largest near 240,000.
- **Counting the work in the bound is not the defect.** The peaks above hold the work, since each
  agent reads it; a bound that left it out would no longer bound what an agent holds.
- **A finer cut of the milestone into slices lowers each audit's selection, not the work's
  charge.** Each slice's audit still gives every agent the milestone's `README.md`, so more slices
  pay that charge more times.

### Why it matters

The work's words are charged to every agent of the search, seed reviewers included: 41 agents at
that audit, about 900,000 words of the same two files read again, and each agent's share of entries
cut to 45% of the bound, which about doubles the searchers a work of a few thousand words would
need. The charge grows with each slice the milestone gains, since an item two slices cite lives in
the milestone document, against `goal@session-orchestrates-the-work`, whose agents carry the work at
a cost the owner pays. It strains `design@agent-skills@milestone-split-by-lifetime`, which names the
risk it was written against, a `README.md` "read whole at every slice's grounding" that "grows with
every slice", and `design@agent-skills@discussion-record-apart`, which makes the `README.md` the
document the searches read.

### What would close it

A design discussion under `skill@knowledge-architect-design` that decides what file of a plan
document is the search's work and what goes elsewhere, with the reversal check on the two heads
above, and the changes to the planning skill, the checker's plan layout and `--seeds-from` that it
decides. Then a slice audit's work measured again on a milestone with more than one slice, against
the figures above.

### Suspected mechanism

The milestone document is at once the document the search reads, the home of what crosses slices,
and the place of the discussion's provenance, so what one slice's audit needs and what accumulates
over the milestone share one file.

### Re-entry point

A design discussion the owner opens on it, or the next change to
`skill@knowledge-architect-planning@spec-contents` or to the work a design audit gives the search,
whichever comes first. The owner's direction, given when the issue was opened: the plan document's
`README.md` split into more files, the exact content the search needs in a file of its own rather
than the `README.md` emptied, and what accumulates over slices kept out of the search's work.
