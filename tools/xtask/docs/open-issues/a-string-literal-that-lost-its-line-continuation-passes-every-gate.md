---
kind: question
---
# A Rust string literal that lost its line continuation passes every gate

## Summary

A double-quoted string literal of the Rust source that holds a line break with no backslash before
it keeps the line break and the next line's indentation in its value. Rustfmt, clippy and the test
suite pass it. Can a gate or a test refuse such a literal without refusing those that mean their
line break?

## Details

### What

The instances, in the changelog-command branch of this repository, 2026-11-27, P2 of
2026-11-27-knowledge-architect-changelog-command-slice: two messages written in the branch held a
run of 14 spaces where a `\` continuation was missing. Five reviewers of one review round found the
first; the repair of the first wrote the second, which three reviewers of the next round found. No
test read either message across the gap, and every gate passed both. Both were repaired in the
branch.

Two earlier instances, found in the messages of commits on the main branch: the commit "[review]
Repairs of the checkpoint reviews of the record search's audit options: ...", 2026-11-10, repaired a
refusal message of `worklist --seeds-from` that "lost its line continuation and held 22 spaces";
the commit "[model] Repairs of the review of slice 1's work: the P3 clause, the plan layout's
repairs and the tests the mutants survived", 2026-11-13, repaired the text of a finding on a plan
directory named no id to hold "no run of spaces", with a test that catches the continuation's
backslash removed.

The gates are the list of `path@xtask@src/gates.rs`, per `design@xtask@gates-list-primary-home`;
none reads a literal's layout.

The experiment: count, over the workspace's Rust source, the double-quoted literals that hold a line
break not preceded by `\`, and of those, the ones whose value means the line break, such as an
expected text in a test. Where the second count is zero, or each such literal can be written another
way at no cost, a test in the workspace that refuses the first kind is cheap; otherwise the rule
that tells the two apart is the question.

### Why it matters

A finding's or a message's text is part of what a consumer reads, and a lost continuation puts a run
of spaces into it that no gate reports; each of the four instances cost a review finding.

### What would close it

The count above, and then a test or a gate that refuses a lost continuation, with a test of its own
shown to fail on a literal that lost one; or the count showing that no rule tells the two kinds
apart at an acceptable cost, recorded in the commit that deletes this entry.
