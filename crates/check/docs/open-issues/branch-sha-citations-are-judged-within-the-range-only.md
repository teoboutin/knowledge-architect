---
kind: todo
---
# `commits` sees a citation of a branch commit by SHA only when the cited commit is in the range it judges

## Summary

Under `[commits] refuse-branch-shas = true`, `commits HEAD~1..HEAD` cannot see a message that cites
an earlier commit of the branch by SHA, because that commit is outside the range. The finding
appears first at the merge gate, `commits <main>..HEAD`, after the commit was pushed, and the repair
is then a history edit of pushed commits. This repository's instructions run the check after a
commit over the whole branch. The checker itself could judge citations against the branch whatever
range it is given.

## Details

### What

`commits` in `path@check@src/commands/history.rs` judges a citation against the SHAs of the commits of the
range it was asked for. A session that follows the usual after-commit check, `HEAD~1..HEAD`, passes
a message citing the SHA of the branch's previous commit. Reported by thaum's retrospective of
2026-10-04, on knowledge-architect 0.2.0, and not re-observed here: two review-record commits copied
a reviewed range, written with SHAs, into their messages. Both passed `HEAD~1..HEAD` and were
refused by the merge gate after the push.

The work: with the option on, judge SHA citations against the commits of `<main>..HEAD`, whatever
range was asked. `commits` does not know the name of the main branch, so the work needs a way to
learn it: a manifest field, or a command-line option. That choice is the design question this
entry leaves open. A smaller alternative is a note printed when the range judged is narrower than
the branch.

### The cost of the whole-branch check, and a shape that moves it to the merge

Measured on the branch of the permanent worktree slots, 2026-12-05, with the release binary built:
`klarch commits origin/main..HEAD` over 40 commits took 27.2 s of wall time, 26.6 s of it user time
on one core, against 1.0 s for `HEAD~1..HEAD` and 0.6 s for `klarch check`. The cost grows with
the branch, about one check of a tree per commit of the range, and the instructions pay it after
every commit: at that rate, an agent that wrote 13 commits on that branch, as the range grew
from 22 to 34 commits, spent about 4 minutes in it. Retaken by
`/usr/bin/time target/release/klarch commits origin/main..HEAD` on a long branch.

The owner proposed a shape that needs no change to the checker: after each commit and before each
push, `commits` over the commits not yet pushed, `origin/<branch>..HEAD`; the whole range once,
before the merge, where `cargo x gates --require-rebased` already runs it. A citation of a branch
commit's SHA is then found at the merge, and repaired by a history edit of pushed commits rather
than an amend. The commands of the history milestone, planned on another branch, would make that
edit cheaper. This shape changes the root CLAUDE.md's `## Verify mechanically` and `## Git`, and the
restatement of `design@check@branch-shas-are-refused` there.

### Why it matters

`design@check@branch-shas-are-refused` exists so that the rule against such citations is kept by
running `commits`, per `goal@documentation-stays-consistent`. A check that lets the
violation through at the moment a session runs it, and catches it only after the push, turns a cheap
amend into a history edit of a pushed branch. Until this is done, every project with the option on
must run the after-commit check over the whole branch, as this repository's root CLAUDE.md says.
That costs judging every commit of the branch after each commit.

### What would close it

`commits` refuses a citation of any commit of `<main>..HEAD` when the option is on, whatever range
it judges, with a test in `path@testing@tests/binary.rs` that commits a message citing an earlier
branch commit and runs `commits HEAD~1..HEAD`. Then the instructions return to `HEAD~1..HEAD`
after a commit. Or the instructions take the shape the owner proposed, above: the
commits not yet pushed before each push, and the whole branch before the merge. Or a design session rules that the instruction alone is enough, and this entry
closes with that ruling.
