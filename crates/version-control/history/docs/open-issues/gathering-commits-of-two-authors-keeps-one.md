---
kind: opportunity
---
# Gathering the commits of two authors keeps one and does not say so

`squash-scattered` over commits by two people writes one commit with the author of
the anchor. The other name is gone from the branch. The backup ref still has the
old commits.

`git rebase` keeps one author as well when it squashes. Ask whether the plan
should name the authors it drops, or offer a `Co-authored-by` line.
