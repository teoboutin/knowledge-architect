---
kind: design
---
# `commits` judges every commit of a range and orders its findings by family, where stopping at the first failing commit, its tree before its message, would put each repair in the commit that introduced its defect

## Summary

A shape proposed in the review before the merge of the structured findings: `commits` judges a
range from its oldest commit, stops at the first commit that fails, prints that commit's findings,
its tree's before its message's, and says that the commits after it may hold more. The built shape
judges every commit of the range and orders the findings by family, then by commit, a commit's
message before its files. The built shape is kept until this entry is designed.

## Details

### What

What is built:

- `design@check@every-commit-judged-by-the-tip-checker`: every commit of the range is judged alike,
  the last one included, and the summary counts the commits that passed and failed;
- `design@knowledge-architect@findings-ordered-where-collected`: the findings of the range sorted
  once, by family, then by commit, oldest first, and inside one commit its message before its files.

The proposed shape, and the argument for it:

- stop at the first failing commit: a commit that follows a failing one is likely to fail too,
  carrying the same defect, and repairing from the oldest failing commit is the one order that
  guarantees a repair introduces no defect and lands in the commit that introduced it;
- inside that commit, the tree's findings before the message's, for the same reasons: a finding of
  the tree can explain one of the message.

The stop contradicts the first head, which reports every commit's failure as a finding. The
argument also ranks commit first over family first, even where every commit is judged, so it reopens
the fork the second head records; the order inside one commit reverses the second head's.

### Why it matters

A reader of a range with one early defect that later commits carry reads that defect once per
commit, under the built shape, and may repair it in a later commit than the one that introduced
it. It bears on `design@check@every-commit-judged-by-the-tip-checker` and
`design@knowledge-architect@findings-ordered-where-collected`.

### What would close it

A design discussion under `skill@knowledge-architect-design` that weighs the argument above against
each of the two heads: against the first, that a range not ending at the checkout, such as a
pre-push hook's or an audit of old history, would otherwise leave a failure unreported; against the
second, its ranking of family first. It ends with each head kept or reversed, the shape that loses
recorded as the recording tests of `skill@knowledge-architect-decision-recording` say.

### Re-entry point

The design or the planning of the next work that changes how `commits` judges a range or orders
its findings, in `path@check@src/commands/history.rs`.
