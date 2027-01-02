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

We tried this on an earlier plan, as the branch `plan-supported-harnesses` holds it in its commit "Preserve parked work and repair the harness milestone after review". An investigator had suggested fourteen records for it.

| Followed from the plan | Of the fourteen | Records reached | Text |
| --- | --- | --- | --- |
| Its citations | 1 | 102 | 232 KB |
| One step of declared reliance more | 6 | 158 | 339 KB |
| One step of ordinary citations instead | 10 | 315 | 686 KB |
| A saved search | 13 | | |

It compares with one investigation. It does not tell whether each suggestion applied.

## What real misses showed

In December 2026 we looked at 49 pairs of entries that one change had made us correct, and at 67 statements that a reviewer found false because of a change, in `grounding@knowledge@what-a-change-makes-false`. The owner looks for relationships
that help agents see this while they investigate, implement and review. No single new one would have led to many of the cases, so we add none for now and first see what the
present links give when somebody follows them. About half of the cases were two accounts of the same behaviour. A plain citation at the repeated fact would have fitted
11 of the 26 pairs of one sample. In the other, no author could have foreseen 11 of 23. Of the 67 statements, 35 were linked and still missed.

- **Two obvious candidates did badly.** "Describes this command" would mostly be absent where it was needed and crowded where it is easy to write. "States a fact that this entry owns" says no more than a citation there. The finding has
  the counts. Links between code and entries exist already as citations in comments.
- **Two candidates remain.** An author may know both while writing, more often than a reliance. "This is an exception to that rule" fitted two cases. In one the author had not thought of the rule, and
  in the other the exception was discovered later. "This holds until that issue closes or that version arrives" fitted
  14 statements. Six of them waited for an occasion that one could name, and four of those already cited an issue for it. Nearly all the others said something like "nobody has measured this". Whoever measures it later must still think of
  looking, so leaving out an undated status can help more.
- **Whatever we add has to be written.** Agents forget to declare a relationship, and in another project an optional field that no instruction mentioned stayed nearly empty. The owner does not take that as a reason against one. It means that reviewers have to check whether links
  and declared relationships are there where they belong, as they do for `relies-on`.
- **A command that starts from a change** can use the links that exist. `klarch search --change` does, and we try it as authors, per `issue@query@does-a-list-of-affected-places-help`.

## What to try

- Start from a real selection that missed something or grew too large. Look at what was missed as well as at the size, and at the cost of maintaining the relation.
- Take two tools that rely on the same evidence, as in `design@knowledge@shared-premises`. Change one mechanism, then correct the evidence. Can a
  reader find both uses in the second case, and only one in the first?
- A reader who wants to understand how several subjects fit together needs another selection than one who judges a change to one of them.
- Following declared reliance alone reached far less than following every citation, in the finding above. That counts entries changed in the same commit, and few entries declare a reliance yet. Compare again on real misses once reviewers have looked
  for missing declarations. A pointer can cost attention without uncovering a constraint, and a dependence explained only in prose is missed if one follows declarations alone. The samples in `design@knowledge@direct-reliance`
  are older than the present declarations, which were rewritten together with the record.
- An exact quotation, checked against the entry it comes from, could show drift. See
  `issue@check@a-quotation-beside-a-reference-is-not-checked-against-its-entry`. It can still match when an exception elsewhere changes whether it applies.
- When may an earlier judgement be reused, and what makes it invalid?
- Rules in the manifest that require a verbatim quotation at some destinations might cover the case of Thaum. See
  `issue@knowledge-architect@distribution-without-rust-extensions`.

Code should lead to its record too, per `design@methodology@code-change-reads-its-record`.

## Why it matters

Better distinctions while recording could spare later investigation. A selection made by a tool still leaves two questions for a person. Was the material applied
correctly, and what did the selection miss?
