---
kind: question
---
# Which relationships should guide knowledge selection and review?

## Summary

A citation alone rarely explains what one record assumes about another. Can explicit
relationships improve the knowledge delivered for a change without hiding relevant work?

## Details

### What

Consider a dedicated grounding register. Compare a premise supported by an
external survey with one that depends on a design remaining implemented.
Distinguish these from a decision relying on that premise. Examine how to
find dependants when the survey becomes obsolete or the implementation changes.
Revisit the shape of rejected alternatives separately, including multiple
supporters of different kinds.

Start from an actual selection that missed an important dependency or expanded too far.
Compare following all citations with following explicit reliance lists. Consider directions
such as which decision constrains an operation, which evidence supports a claim and what
change invalidates a prior judgement. Give each proposed relation a concrete consumer,
direction, authoring cost, failure case and check. Leave ordinary citations available.

### Why it matters

The agent judges what knowledge is worth recording. Better distinctions there could reduce
repeated investigation later. Mechanically selecting trustworthy material still leaves two
questions for review. Was the material applied correctly? What did the selection miss?
Try both questions within one axis before paying for separate agents. Consider changing
the axes themselves once the available evidence changes.

### What would close it

Compare actual work with and without each relation. Inspect misses as well as result size
and the burden of maintaining the relation. Decide when a scoped judgement can be reused
and what invalidates it. Explore whether generated registers and manifest rules requiring
verbatim quotations at particular destinations could cover cases like Thaum before
expanding the public Rust extension surface.

### Starting example

On the earlier plan at 0b9eb782, an independent Claude investigation suggested fourteen
records. Direct citations across the slices reached one, a further reliance step reached
six, a further ordinary citation step reached ten and the saved search reached thirteen.
That report contained 405 distinct goals, principles and decisions marked as constraints
to respect. This is overlap with one investigation. It cannot measure recall or establish
whether each suggestion applied. Try recovering earlier judgements with their original
scope and checking what changed before repeating the entire search.

In the same exercise, the earlier plan cited 102 records in 155 places. Delivering repeated
copies would have taken about 344 KB. Deduplicating while retaining identifiers and
locations took 231.8 KB in 18 responses with a 14,800-byte content allowance. One reliance
step raised this to 158 records, 338.7 KB and 25 responses. An ordinary citation step
instead reached 315 records, 686.4 KB and 51 responses. The investigator compared 115
extracted records and one further assembly record with the existing show command and
reported matching text. Keep multiple reasons for including a record while delivering
its text once per selection.
