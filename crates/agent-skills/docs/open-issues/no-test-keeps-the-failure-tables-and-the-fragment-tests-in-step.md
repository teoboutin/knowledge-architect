---
kind: defect
---
# No test keeps the reviewers' failure tables and the fragment tests in step

## Summary

`design@knowledge-architect@cause-text-by-fragment-unless-absence` keeps a fragment test on the
premise that every fragment the failure tables of `agent@knowledge-architect-routing-reviewer` and
`agent@knowledge-architect-standing-state-reviewer` quote is asserted by a test. That premise was
made true by one reading of the tables and of the checker's source; nothing fails when it later
turns false.

## Details

### What

The commit "Every fragment of a finding's words that the routing and standing-state reviewers'
failure tables quote is asserted by a test" read the 19 rows of the two tables, in
`path@agent-skills@content/agents/`, against the checker's source once, and extended 23 tests, each
holding the fragments it asserts as literals copied by hand. A backticked piece added to a row, or a
new wording of a row's finding in the checker's source, passes every gate with no test asserting
it. The code-shape review of the re-review before the merge of slice 2 of the milestone of the
consumer interface found this.

### Why it matters

The fragment test's premise can turn false with no gate failing, so a reworded finding can drop
out of every table row with nothing reporting it, against `goal@agents-get-a-complete-workflow`.

### What would close it

A test that reads the two tables' quoted fragments from the agents' source and fails where a
fragment is asserted by no test, or where a source form of a row's finding matches no fragment of
its row; or a decision, recorded in the head, that the premise is kept by review alone, with the
reason.
