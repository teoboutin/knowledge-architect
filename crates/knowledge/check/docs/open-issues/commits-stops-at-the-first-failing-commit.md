---
kind: question
---
# `commits` judges every commit of a range and orders its findings by family, where stopping at the first failing commit, its tree before its message, would put each repair in the commit that introduced its defect

A commit introduces a defect and the later ones carry it. `commits` reports it once for each of them, and a reader may repair it in a later commit than the
one that introduced it. It judges every commit, groups the findings by family and then by commit, and puts a message before its files.

On 7 December 2026 we asked the owner in which order the findings over a range should come. They answered "keep what is built for now. I'm not sure what the current shape
is", and asked for an issue on what they find "the most natural shape":

- Go from the oldest commit to the newest and stop at the first that fails. Give its findings, and say that the following commits might have more.
- Within the commit, give the tree's findings before the message's, for the same reasons.

Their reason is that a commit after a failing one is likely to fail by carrying the defect. They called it "the only fix order" that guarantees a repair introduces no defect
and is not made in the wrong place. A finding of the tree can also explain one of the message.

## What to weigh

- `design@check@every-commit-judged-by-the-tip-checker` reports each commit on its own terms. Someone who examines old history, or a range that is
  not checked out as a pre-push hook does, would see the first failure alone.
- `design@check@findings-ordered-where-collected` keeps one family together, so that a reader can follow a repair that recurs. It has no strong
  reason for putting the message first.
- Ordering by commit first would already show the origin of a defect, without stopping.
- The owner has since doubted that this check is worth much, in `issue@check@which-historical-checks-justify-their-cost`.
