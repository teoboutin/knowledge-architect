# Usage and cost of managed orchestration versus native delegation (2026-12-22)

Scripts beside this file reproduce every count: ops.py, req.py (execution.sqlite), jr2.py (journal.sqlite),
work.py (old work.sqlite), cl.py + an.py/an2.py/last.py (Claude transcripts), cx.py/cx2.py/cx3.py (Codex main
session), git.py (Git). Databases opened read-only and immutable.

## 1. Construction (git log --since=2026-12-14, no merges on main, 484 commits)
Path filter: crates/{execution,agents,harnesses,orchestration,journal,local-state,work,worktree-pool}, cli and testing files
whose path names operation/journal/mcp/ground/review/worker/work. A commit counts once in the union: 111 touch it, 77 change its Rust.
Partition of those 77 by date/subject (my classification):
| group | commits | Rust + | Rust - |
| first design (Work/ground/review/audit), 12-17 | 40 | 13455 | 713 |
| repairs and tools for it, 12-17..19 | 9 | 2053 | 678 |
| second design (operations), 12-19 | 20 | 9651 | 701 |
| retirement of first, 5f883f650 | 1 | 574 | 10980 |
| after the first launched operation | 7 | 212 | 52 |
The 12-17 group includes worktree-pool changes and 4 to 5 commits that touch these files incidentally.
Current Rust, src/test lines: execution 2078/1164, agents 986/555, harnesses 780/717, orchestration 1392/510,
journal 600/211, local-state 438/285, worktree-pool 4955/330 (pool predates this: 2026-12-05). Without pool 6274/3442.
Limits: rebased history, so commits are contribution units, not effort; repairs folded into earlier commits are invisible.

## 2. Operations (execution.sqlite, 2026-12-20 00:04 to 12-22 00:01 local)
46 operations, 70 conversations, 76 exchanges/attempts. 34 review, 12 search. 43 operations on Claude (67 conversations,
73 exchanges), 3 on Codex (3). 40 of 46 on 12-21. ALL from one Codex main session. None from a Claude session.
Exits: 72 code 0, 3 timed out (900 s), 1 signal 9. 68 of 70 conversations have delivery Report. Missing: one timed-out search (operation cda7cb, its written supplement was kept) and one Codex sandbox access test (80dd67).
Continued exchanges: 6 in 5 operations (2 after timeout, 1 after signal 9, 3 follow-ups). All 76 leases released.
Launch options (journal, all 46): --expect 23, --base 32, --model 42, --parallel 5, --journal 7, --material 2, --instructions 1,
--prepare 0, --register/--partitions/--classify 0. Single task 35, multiple 11 (max 6).
Roles: searcher 12, knowledge 9, instructions 8, general 6, correctness 5, transcript 4, cold 1, foundations 1.
Recover 1, cancel 0, clone capacity never changed from its default of 20.
From tool-call text in the Codex transcript (approximate): show 215, wait 60, inspect 33, list 7, previews 39.
First design: work.sqlite holds 18 Work items; 101 Claude worker transcripts in its scratch checkouts, 12-17 to 12-19 mostly.

## 3. Other routes
See the reply. Per-run quartiles in last.py output.
