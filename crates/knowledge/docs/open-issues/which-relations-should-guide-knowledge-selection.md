---
kind: question
---
# Which relationships should guide what we read before a change?

A citation says where to look and rarely why. `relies-on` says that one text would have to be reconsidered if another changed. Would more such
relations help find the knowledge that a change needs, without hiding some of it?

## What a citation used to promise

At v0.12.0 citing an entry meant that a change to it should lead back to the place that cites it. That gave people a reason to look at incoming
references. Some uses fit it. A workaround that names an issue tells whoever closes the issue to remove it. Others do not. An example that illustrates a method stays good when the
illustrated design changes.

For each relation, ask what it tells a reader, what someone finds from either end, what to reconsider when an end changes, and what a tool could establish.

## One comparison

We tried this on an earlier plan, at 0b9eb782. An investigator had suggested fourteen records for it.

| Followed from the plan | Of the fourteen | Records reached | Text |
| --- | --- | --- | --- |
| Its citations | 1 | 102 | 232 KB |
| One step of declared reliance more | 6 | 158 | 339 KB |
| One step of ordinary citations instead | 10 | 315 | 686 KB |
| A saved search | 13 | | |

It compares with one investigation. It does not tell whether each suggestion applied.

## What to try

- Start from a real selection that missed something or grew too large. Look at what was missed as well as at the size, and at the cost of maintaining the relation.
- Take two tools that rely on the same evidence, as in `design@knowledge@shared-premises`. Change one mechanism, then correct the evidence. Can a
  reader find both uses in the second case, and only one in the first?
- A reader who wants to understand how several subjects fit together needs another selection than one who judges a change to one of them.
- Follow declared reliance alone and compare it with following every citation. A pointer can cost attention without
  uncovering a constraint. A dependence explained only in prose is missed if one follows declarations alone. The samples in `design@knowledge@direct-reliance` are older than the present
  declarations, which were rewritten together with the record. Measure again before relying on them.
- An exact quotation, checked against the entry it comes from, could show drift. See
  `issue@check@citation-regime-over-any-pinned-text`. It can still match when an exception elsewhere changes whether it applies.
- When may an earlier judgement be reused, and what makes it invalid?
- Rules in the manifest that require a verbatim quotation at some destinations might cover the case of Thaum. See
  `issue@knowledge-architect@distribution-without-rust-extensions`.

Code should lead to its record too, per `design@methodology@code-change-reads-its-record`.

## Why it matters

Better distinctions while recording could spare later investigation. A selection made by a tool still leaves two questions for a person. Was the material applied
correctly, and what did the selection miss?
