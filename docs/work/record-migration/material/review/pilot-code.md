# Correctness review of fb090f564, b76eddda2 and 97b24f656, as they stand at 0bd6dbe0f

Assignment: does it work, what did the removed guards catch, would the tests notice. Reviewed fresh,
in slot 2. The owner's global instructions were in my context; the conversation behind the work was not.

## Findings

### 1. A take hands over a slot with files of the commit missing (defect, regression of fb090f564)
`design@worktree-pool@take-resets-slot` promises "the files of the commit it asked for, nothing else",
compared after the checkout. `visible_index` in worktree-pool/src/unrecorded.rs now uses `hidden_files`,
which ignores a skip-worktree entry whose file is absent. That suits a feature worktree. In a slot, an
absent file is exactly the difference to report. Two ways to reach it, both exit 0 with no warning and
an empty `git status` in the slot. The code before fb090f564 refused both, tried with a build of it.
- `core.sparseCheckout=true` in the clone's shared config with `.git/info/sparse-checkout`, the way
  sparse checkouts were set up before `git sparse-checkout`. The slot lacks `big/`. Deleting
  `config.worktree` helps only where the setting lives there, which is all the test covers.
- A `post-checkout` hook that sets skip-worktree on a file and deletes it.
How common the first is among users is unknown. A reviewer would judge an incomplete tree unawares.
Possible repair: for a slot, refuse any `hidden_index_entries` after the reset; keep `hidden_files` for
features. That would refuse slots in such a clone again, unless the take also turns the setting off.
Script: t/take2.sh, t/take3.sh.

### 2. A take can add an entry to the stash every worktree shares (defect, regression of fb090f564)
A holder runs `git merge --autostash` (or has merge.autoStash) with a local edit, it conflicts, the slot
is released. `reset_detached_slot` runs `git checkout --force`, which saves MERGE_AUTOSTASH as
`stash@{0}: autostash`. Seen with Git 2.53 and 2.43. Another session's `git stash pop` then gets a
stranger's edit. The code deletes the rebase state by hand to avoid precisely this, and misses the
merge. Before, a slot with MERGE_HEAD was skipped and the stash stayed empty. Deleting MERGE_AUTOSTASH
from the slot's Git directory before the checkout should do; I did not try it. Script: t/take.sh.

### 3. A rewrite succeeds where Git reports a conflict that names no path (defect, older than these commits)
`git merge-tree` exits 1 with an empty path list for "directory rename split" and for one kind of
"implicit dir rename". `replay` in history/src/replay.rs tests `conflicted.is_empty()`, so
`Merged::Conflicted { paths: [] }` counts as clean. Case: main splits `d/` between `a/` and `b/`, the
branch adds `d/added`. `git rebase` stops with exit 1. `move-commits --onto main` says "--apply would
succeed", applies and exits 0, leaving `d/added` in a directory main no longer has. No content is lost.
It affects `--onto`, reordering and `--fixups`, on both Gits. A build from before the three commits does
the same, and its patch-id check did not notice. Repair: refuse on the variant, not on the list of paths.
Script: t/dirs.sh.

### 4. A leased slot whose directory was deleted stops every take that needs a new slot (defect, older)
`slots.md` says a take skips such a slot, "One bad slot does not stop the others". With no other free
slot it fails with exit 2, since `new_slot` picks the lowest number with no directory and Git refuses a
missing but locked worktree. `release` refuses too. The warning does name the command that repairs it.
Same before the change. Either the loop should pass a registered number, or the text should say so.

### 5. A submodule checked out in a slot is not reset (gap in "whatever state it was left in", older)
An untracked file in it reaches the next holder (`git clean` does not enter a submodule and the check
ignores its untracked files). A tracked edit in it makes every later take at that commit skip the slot.
The record gives up "repositories inside the slot" and excepts only `target/`. Matters only to projects
with submodules. By reading, the earlier code had the same calls; I did not run it for this case.

## What the removed guards caught

| Removed | Caught by nothing now | Does it matter |
| --- | --- | --- |
| Patch-id comparison | A merge driver that drops a change; anything `git rebase` also merges silently | I found no other loss. See the comparison below. It did not catch finding 3. |
| Regeneration at each fold step | Nothing in the result: the last step is regenerated | No |
| Refusal of any hidden entry, and of a sparse slot | Finding 1 | Yes |
| Refusal of an unfinished merge | Finding 2 | Yes |
| Copied-header check and dry run of `reword` | A malformed author line: plan exits 0, `--apply` exits 2, no ref moved | As documented |
| `GIT_INDEX_FILE` refusal in `history` | `reword` and `backups` now run. `move-commits` and `squash-scattered` still exit 2. In a pre-commit hook a reword makes the commit itself fail, nothing lost | No |
| Reservations and the pool of 0.12 | Old slots are ignored, not touched, by reading. The changelog says to clear them first | No |

## Would the tests notice?
Suites of git, history, worktree-pool, testing: exit 0 with Git 2.53 (all of testing ran under the
mutations below that survived). With 2.43.0 one failure, the known submodule test.
22 mutations, 18 caught. The four that survived:
- **The hook never runs inside a fold** (`hook.filter(|_| step.closes)`), full history, testing and cli
  suites. This is a promised use: commit one, commit two, two fixups of one, each regenerating an
  index. The first fixup conflicts in the generated file alone. The real code folds it; the mutant
  refuses. A test that catches it: base index.md; "one" adds b.md; "two" adds c.md; "fixup! one" adds
  d.md; "fixup! one" adds e.md, each with its index.md, then `--fixups --apply` with the `Index` hook.
- **`rollback_worktree` ignores a moved HEAD**. fb090f564 removed `moved_head_survives_add`, the test
  that covered it. `feature-worktrees.md` still promises to leave what changed after a failed hook.
- **HEAD.lock ignored**. The record names it beside index.lock, which is tested.
- REBASE_HEAD left behind. No effect seen in `git status`; minor.
The last three survived git, worktree-pool and, for the first two of them, testing and cli.
Other removed tests covered only removed code, as far as I read them.

## What withstood the challenge
- 1,195 random histories (edits, renames, directory renames and splits, deletions), `--onto`,
  reorder and `--fixups`, compared with a scripted `git rebase` on 2.53 and 2.43 (fuzz/fuzz.py). 718
  applied with the same trees, authors and subjects as the rebase. In 18 the rebase stopped as in
  finding 3. The rest were refused; I did not check whether rebase would have managed those. Plan and `--apply` agreed, the files were clean afterwards, a refusal never moved a branch.
- A partial sparse principal checkout stays clean after `--onto`.
- Slots: conflicts, hidden edits, index and mode changes, a file turned directory, per-worktree config,
  `target` as a link, the project directory replaced by a link to outside (outside files survived),
  a slot on a branch (skipped, branch kept), a hand-made checkout (tests).

## Not covered
Windows and macOS, a filesystem that ignores case, kills in the middle of a command, two takes racing
beyond the existing test, LFS, and an upgrade with a real 0.12 pool.
Trials, scripts and logs are in this directory (t/, fuzz/, mut.py, mut.txt).
