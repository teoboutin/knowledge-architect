---
kind: design
---
# The head on the per-commit gate says a stricter checker fails every earlier commit of the branch, where it fails only a commit whose tree breaks the new rule

## Summary

`design@check@every-commit-judged-by-the-tip-checker` says, in its paragraph on a branch that makes
the checker stricter: "A new check, or a change to the manifest format, makes every earlier commit
of the same branch fail under the tip checker." A new check fails only an earlier commit whose tree
breaks the rule it adds; `primer@branch-commits` says of the same change "a tree that passed before
can fail". The ordering rule that follows, the change in the branch's first commit or the branch
squashed, is argued from the overstated sentence.

## Details

### What

Instances seen:

- The branch that fixed four small issues, its first commit "[model] `[changelog]` values the
  preamble writes refuse a line break": the commit refuses an `assembled-url` or an `assembled`
  path holding a line break, a stricter phase 1. No tree of this repository holds such a value, so
  no earlier commit of a branch fails under that checker; the commit was placed first anyway, at no
  cost.
- A searcher of that branch's record search met the sentence while grading the branch's placement,
  and reported it as wider than the reading of `primer@branch-commits` the work cited.

The owner reported, when that branch was planned, that the requirement of a first commit exists in
this repository only for changes that break parsing.

Suspected mechanism, in one sentence: the head states the worst case of a stricter checker as its
every case, so the rule it derives binds every stricter change, whether or not a tree of the branch
breaks the new rule.

Related: `issue@check@whether-stricter-checker-changes-are-rare-in-this-repository` asks whether
the premise on the frequency of such branches holds; this entry asks what such a branch makes fail.

### Why it matters

The sentence is false of most stricter changes, so a reader acting on
`design@check@every-commit-judged-by-the-tip-checker` reorders or squashes branches where no
commit fails, and the scope of the ordering rule, which the owner's report narrows, is stated
nowhere in the record.

### What would close it

The re-entry point: the next change under `skill@knowledge-architect-design` that makes the checker
stricter, or a design discussion opened on this entry. It closes when the head's sentence is made
true, that a stricter checker fails each earlier commit whose tree breaks the new rule, and the
scope of the ordering rule is argued again under `skill@knowledge-architect-design`, kept or
narrowed to the changes under which a tree of the branch fails, with
`primer@branch-commits` and `skill@klarch-development@gate-in-this-repository` brought to the
outcome where it changes what they say.
