---
kind: question
---
# The pull request opens only once the review is done, so the run on Windows starts late and finds early defects late

`design@knowledge-architect@ci-trigger-shape` opens a branch's pull request once it is rebased and
its review's repairs are pushed, on the premise that a run in the middle of the work has a verdict
of little value. `platforms.yml`, which runs Windows on pull requests only, then starts
after the review. On one branch both of its failures came from tests written before the review
began, which no repair touched, and the owner twice changed the order by hand.

## Context

The texts, on main at `v0.11.0-412`:

- the root CLAUDE.md at that revision, `## Git` point 4: "Once the branch is rebased and the
  repairs are pushed, open its pull request, not as a draft"; point 5 reads the platforms run after
  the merge, per `design@knowledge-architect@blocking-jobs`.
- the design of that time: "so a run judges the work as it reaches main,
  never a state in the middle of the work, whose verdict has little value and is one more thing an
  agent watches".

The instance: P1 of the project file 2026-12-05-knowledge-architect-permanent-worktree-slots, the
branch that built the worktree pool, begun at `v0.11.0-117`. The owner first asked that the merge
wait for the Windows gate, stricter than point 5; later, while the review's last record-only rounds
ran, the owner asked the pull request opened to start the Windows job early, since those rounds
would change no source. The Windows job then failed twice, each a failure only Windows shows: the
runner's `core.autocrlf` in two tests of the git crate, and a verbatim path prefix in a test of
`path@testing@tests/worktree.rs` that runs only once the earlier binaries pass. Both tests came
from step commits present when the review began, and no repair touched them. Each fix was a
test-only commit and one more run. The job's length is measured in
`issue@knowledge-architect@the-windows-ci-job-is-spent-in-two-test-binaries-that-start-processes`.

A second instance: pull request 131, the slice "replay and gather" of the history milestone. Its
Windows job failed on `path@git@tests/update_worktree_refusal.rs`, the runner's `core.autocrlf`
again, a test added by a step commit present when the review began, which no repair touched. The
job ended 29 seconds after the merge, which point 5 allows, and the fix was a test-only branch
with one more run.

Suspected mechanism, in one sentence: the head's premise holds for `ci.yml`, whose gates the
session runs before the merge, and not for `platforms.yml`, whose failures only its machines show
and come from tests written early.

The shapes, none ranked by the record:

- the pull request opens once the branch's code is final, which may be before the review's
  record-only rounds end, point 4 reworded, as the project file proposes; a branch whose review
  repairs change code pays one more platforms run;
- point 5's read of the platforms run moves before the merge for a branch the platforms could
  judge, which `design@knowledge-architect@blocking-jobs` and the post-merge read decide against
  today;
- the order stays and a branch that looks sensitive to the system opens its pull request earlier.
  The owner directed that on this branch and twice after it, and the design now advises it to
  whoever does the work. Whether agents recognise such a branch is not established.

A run started by a dispatch rather than a pull request satisfies no required check, per
`design@knowledge-architect@ci-trigger-shape`, and making every system block a merge
brings back `design@knowledge-architect@blocking-jobs`.

Re-entry point: the next change to `design@knowledge-architect@ci-trigger-shape` or to
`platforms.yml`'s trigger, whose work decides when a pull request opens or what the platforms run
blocks. A branch whose platforms run fails after its review on a test the review did not touch adds
its instance here.

## Why it matters

Each failure only Windows shows, found after the review, costs a test-only commit and one more
slow run after the work was judged done, and the owner's time to change the order by hand. It
strains `design@knowledge-architect@ci-trigger-shape`, whose premise the instance defeats for
`platforms.yml`, and serves `goal@branch-work-shaped-for-review`.

## Possible resolution

A decision under design guidance on when a branch's pull request opens, or when
the platforms run is read, written in `design@knowledge-architect@ci-trigger-shape`
and in the integration instructions; or a ruling that the order stays, with the reason.
