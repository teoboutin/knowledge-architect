---
kind: design
---
# `commits` judges every commit of a range, where the owner proposes it stop at the first failing commit, its tree before its message

## Summary

The owner proposed, in the review before the merge of the structured findings, that `commits`
judge a range from its oldest commit, stop at the first commit that fails, print that commit's
findings, its tree's before its message's, and say that the commits after it may hold more. The
built shape judges every commit of the range and orders the findings by family, then by commit, a
commit's message before its files. The owner ruled to keep the built shape for now.

## Details

### What

What is built:

- `design@check@every-commit-judged-by-the-tip-checker`: every commit of the range is judged alike,
  the last one included, and the summary counts the commits that passed and failed;
- `design@knowledge-architect@findings-ordered-where-collected`: the findings of the range sorted
  once, by family, then by commit, oldest first, and inside one commit its message before its files,
  a fork the session ranked.

What the owner proposed, and the owner's argument for it:

- stop at the first failing commit, since a commit that follows a failing one is likely to fail too,
  carrying the same defect, and repairing commits from the oldest failing one is the only order
  that guarantees a repair introduces no defect and lands in the commit that introduced it;
- inside that commit, the tree's findings before the message's, for the same reasons.

The proposal contradicts the first head: a stop leaves the later commits unjudged, where the head
reports every commit's failure as a finding. It reverses the order of the second inside a commit.

### Why it matters

A reader of a range with one early defect that later commits carry reads that defect once per
commit, under the built shape, and may repair it in a later commit than the one that introduced
it. It bears on `design@check@every-commit-judged-by-the-tip-checker` and
`design@knowledge-architect@findings-ordered-where-collected`.

### What would close it

A design discussion under `skill@knowledge-architect-design` that weighs the owner's argument
against the first head's: that a range not ending at the checkout, such as a pre-push hook's or an
audit of old history, would otherwise leave a failure unreported. It ends either with the two heads
reversed and the shape built, or with the heads kept and the owner's proposal recorded as a
rejected design.

### Re-entry point

The design or the planning of the next work that changes how `commits` judges a range or orders
its findings, in `path@check@src/commands/history.rs`.
