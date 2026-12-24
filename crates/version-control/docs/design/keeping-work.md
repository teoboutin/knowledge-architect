# How the Git tools avoid losing someone's work

## Which work do we protect, and what may disappear? `subject:work-worth-protecting`

An agent rewrites a branch, resets a checkout or clears old directories many
times in a day. A mistake can cost someone an afternoon. Guarding against
every mistake has a cost too, and we have paid both.

### What has gone wrong

| What happened | What answers it |
| --- | --- |
| The owner reported that agents kept losing commits while editing history, and that getting them back from the reflog was painful. | The `history` commands show their plan, keep the old head and print one command to go back. See `design@history@old-head-kept`. |
| Agents destroyed their own unsaved edits with `git checkout`, `git rm -f` and `git reset --hard`. We found five cases between October and December 2026. In three the work had to be redone. | No tool of ours. The agents typed Git commands themselves. `design@knowledge-architect@git-typed-by-hand` says what to look at before a command that discards. |
| Agents sharing a directory overwrote each other's files. Others changed the principal checkout from a scratch directory. | Each agent has a slot and a scratch directory of its own. See `design@worktree-pool@scratch-per-agent-of-a-take`. |
| Slots were kept because they might hold something. One rule skipped all 14 free slots on 5 December. The next day the owner had to say what to do with three others. | A released slot is disposable. See `design@worktree-pool@release-relinquishes-the-slot`. |

The last row is the opposite mistake. A place kept "in case" stops being
usable, and somebody has to go and look.

### What each place promises

| Place | What we promise |
| --- | --- |
| The principal checkout, a feature worktree and a branch | They can hold the only copy of someone's work. An ordinary mistake with our tools does not destroy it. |
| A slot | It belongs to its holder until the release. After that everything in it but the build cache can go. |
| A scratch directory | It stays until someone runs `prune`. Copy a report that matters to a lasting place. |
| The backup of a rewrite | It lets you go back shortly after. Whoever made the rewrite removes it once the result is checked. |

A rewrite that completes prints one command that goes back.

### Beyond that, be no stricter than Git

The backup, the printed plan and the clean tree answer problems people had.
Almost everything we had added beyond them came from one rule, that no operation can lose
content. Reviewers applied it to repositories they had built to break it, and
each finding became another guard. `backups` ended up reasoning about symbolic
refs, grafts files and removed worktrees, and could not drop a single ordinary
backup.

We proposed these limits in December 2026 and the owner approved them.
They rest on what the owner had said before.

- There are "infinite adversarial cases that are hard to handle, and often not very
  likely". A tool may fail outside its intended conditions, and should notice
  early when that is cheap.
- A history command can expect that nobody else is writing the refs it rewrites.
- Losing data "due to adversarial conditions is sometime ok too". Git itself can delete data
  "under adversarial conditions", and "we have no reason to be more conservative when we are
  the ones driving git". This says nothing in favour of a loss in ordinary use.

Before adding a guard, ask who lost something this way, or how someone
would in ordinary use. That a careful reader can construct the case does not
answer the question. A cheap check in one place can still be worth having.
The refusal to overwrite an ignored file is one.

### Where work can still be lost

These are the ways we know of.

- An agent can type a Git command that discards its own unsaved edits, as in
  the table above.
- Git run by hand in a scratch directory can reach the principal checkout.
  `issue@worktree-pool@git-in-scratch-reaches-the-principal-checkout`
- `git clean -xdf` in the principal checkout deletes every scratch directory.
  `issue@worktree-pool@git-clean-in-the-principal-checkout-deletes-reports`
- Removing a feature worktree deletes its ignored files.
  `issue@worktree-pool@removing-a-feature-worktree-deletes-ignored-files`
- Going back after a rewrite can overwrite an ignored file.
  `issue@history@the-printed-undo-overwrites-an-ignored-file`
- A rewrite killed between two steps leaves files that undo the new base.
  `issue@history@a-rewrite-killed-before-its-files-are-updated-says-nothing`
