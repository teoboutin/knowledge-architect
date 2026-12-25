---
kind: question
---
# Should the plan of a rewrite name another branch or tag inside the range?

Such a ref keeps the old commits. A branch started from them brings them back when it
is rebased, and nothing in the plan tells its owner.

`tcfd`, the tool these commands were ported from, refused such a range without
`--allow-other-refs`. The owner ruled that refusal out here, since slots of the pool usually sit on
commits of the branch, per `design@history@range-and-base`. A line in the plan would not refuse
anything. Nobody is known to have been surprised by such a branch, and the line would also
appear where the ref does not matter.
