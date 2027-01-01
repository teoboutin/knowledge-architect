---
kind: observation
---
# Few tests notice a broken promise of the worktree lock

`design@worktree-pool@one-command-at-a-time` says how long a command waits and when it lets others in. Four readers of an early version of 66b7f7535 broke these on purpose on 31 December 2026, and the tests that they ran still passed. They ran those of this crate, and some of `testing` or `cli`. One of the changes was made again on main on
1 January 2027, and the tests of this crate passed.

| Broken on purpose | What a user would notice |
| --- | --- |
| After two seconds the command goes on without the lock (also tried on main) | The random failures that the lock prevents come back whenever a command takes longer |
| The lock lies in the Git directory of each worktree and not in the shared one | Commands from two worktrees no longer wait for each other |
| `prune` takes no turn after its first | A `release` or `list` beside it can fail again |
| No message after two seconds | A silent wait |
| `prune` keeps one turn to the end, or `list` measures inside its turn | Others wait longer |

The first three would bring the failures back without a sign. The last two cost only time.

## Leads

- For the shared directory, a few lines that hold the lock and run a command from a feature worktree.
- A test that waits longer than two seconds slows the suite, unless the time can be passed in.
- A test of the turns of `prune` needs a way to stop it between two of them. The owner wants this part small, so weigh that against what it protects.
