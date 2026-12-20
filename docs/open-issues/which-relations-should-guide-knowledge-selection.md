---
kind: question
---
# Which relationships should guide knowledge selection and review?

A citation alone rarely explains what one record assumes about another. Can explicit
relationships improve the knowledge delivered for a change without hiding relevant work?

## Context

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

Also try assembling a broader explanation from individually useful
subjects. For example, how do isolation, disposal and incremental builds
work together in a reviewer checkout? Compare the reading order and
context that explanation needs with the material needed to judge a change
to the disposal policy. A dependency can matter to only one of those tasks.

For a necessary restatement, consider whether an exact quotation checked
against another maintained entry would help detect drift. Compare with
`issue@check@citation-regime-over-any-pinned-text`. A quotation can still
match when an exception elsewhere changes whether it applies.

### What ordinary citations used to promise

The agent-skills design at v0.12.0, in the subject
“a-reference-claims-a-revisit” in documents-point.md, treated citing an
entry as a claim that changing it should lead back to the citing site.
That gave maintainers a reason to run reverse lookup. A workaround
pointing to the issue that justifies it gives the person closing the
issue a chance to remove the workaround. An example illustrating a
method could remain perfectly good after the illustrated design changes.

Compare those cases before treating incoming references as dependencies.
For each proposed relationship ask what its spelling tells a reader,
what someone starting from either end can find, what needs reconsidering
when either end changes and which properties a tool can establish.
Preserve useful ways to investigate from code as well as documentation.
See `design@methodology@code-change-reads-its-record`.

## Why it matters

The agent judges what knowledge is worth recording. Better distinctions there could reduce
repeated investigation later. Mechanically selecting trustworthy material still leaves two
questions for review. Was the material applied correctly? What did the selection miss?
Try both questions within one axis before paying for separate agents. Consider changing
the axes themselves once the available evidence changes.

## Possible resolution

Compare actual work with and without each relation. Inspect misses as well as result size
and the burden of maintaining the relation. Decide when a scoped judgement can be reused
and what invalidates it. Explore whether generated registers and manifest rules requiring
verbatim quotations at particular destinations could cover cases like Thaum before
expanding the public Rust extension surface.

## Try a shared premise

Start with the hypothetical independent tools in
`design@knowledge@shared-premises`.
Compare the candidates for review after replacing one mechanism with
those after correcting the evidence about reflog expiry. Can a reader
recover both uses of the evidence without treating either application
as the authority for the other? Then add a promise by cleanup to honour
the recovery policy, as in our own history design. What should the
same queries now reveal?

## Starting example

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
