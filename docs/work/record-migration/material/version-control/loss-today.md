# What the Git tools do today to keep someone from losing work

Commit 9daad69c3174da3c8647d742d990d518845b76b2, debug build of `klarch`, Git 2.53.0 (Debian), Linux.
Git facts were also run on 2.40.0 and 2.43.0 built from source. Windows was not examined.

**How to read this.** "Ran" means an experiment in a new repository; its name in brackets (T1, W3...)
is the heading in `logs/`. "Read" means code, tests or help. "Infer" is marked. I wrote sections 1 to 6
from code, help, READMEs and runs, and opened the design documents only afterwards (section 7).
Code comments quote some design wording, so I was not wholly blind to it.

**Rerunning.** Scripts `h1..h6`, `p1..p5`, `gc.sh` need `mkdir exp bin` and a `klarch` copied to
`bin/klarch`. `shim/git` runs an action just before a chosen Git call, which is how races and kills
were placed. `git-facts.sh <new dir>` needs only Git.

**Two invalid trials, so nobody trusts them.** In `h2.log` K1/K2 the kill did not happen. In `h3.log`
K1/K2 only klarch was killed and its Git child went on to finish. The valid ones are in `h4.log`.

**A near miss that is itself a finding.** My first pool experiment ran in a scratch repository with no
manifest. `klarch worktree take` searched upwards and found the real project. Only the "built from
another checkout" guard stopped it. I checked afterwards: no take, branch or backup ref of mine exists
in the real repository. See D3.

## 0. Findings that matter most

| | What happens | Known? |
| --- | --- | --- |
| D1 | A tracked file whose timestamp changed but not its content makes `move-commits --onto --apply` fail **after** the branch moved, although the plan said `--apply would succeed` | New |
| D2 | One slot switched to a branch stops take, list, release, release --force and prune for **every** slot. README and design say it is skipped | New (a test pins the refusal of take) |
| D3 | `klarch worktree ...` in a repository without a manifest inside a klarch project acts on the enclosing project. `prune` there deleted the outer project's reports | New; related to the known git-in-scratch issue |
| D4 | `git clean -xdf` in the principal checkout deletes every scratch report, live takes included. The old location inside `.git` was out of its reach | New |
| D5 | `prune`, and a take that retries, run `git worktree prune` with no grace period, dropping the record of any unrelated worktree whose directory is absent for the moment. A commit held only there was lost | New |
| D6 | `squash-scattered` of two authors' commits keeps one author and prints "messages and authors kept" | New |
| D7 | `git worktree remove`, the way the README says to retire a feature worktree, silently deletes ignored files and edits hidden by index flags. No tool checks for them there | Not recorded |
| D8 | Killing a tree-changing rewrite between the branch move and the tree update leaves an index that reverts the new base. Nothing was printed; a following `git commit -a` deleted the base's changes | New |

No run lost committed work through a history command itself: the backup ref always held it.

## 1. Each operation

### History commands with `--apply`

Common to the three rewrites (read `backup.rs`, `rewrite.rs`, `replay.rs`; ran H1, R4, G1, G2):

- **Can destroy:** the branch's old commits become unreachable from the branch.
- **Refuses:** detached HEAD or HEAD outside `refs/heads/` (so also during a rebase, P2), a merge in the
  range, `GIT_INDEX_FILE` set, a verification mismatch.
- **Keeps:** a ref `refs/klarch-history/<command>/<branch>/<UTC>` at the old head, made before the move.
  It survived expiring every reflog and `git gc --prune=now` (H1). It lasts until someone deletes it.
- **Moves** the branch by compare-and-swap. A commit landing meanwhile wins and the run exits 1 (R4).
- **Says:** the backup name, the undo command, dropped signatures, notes left on old commits (G3).
- **Does not say:** that another branch or tag still points into the old range (G2).

| Command | Extra risk | Checks |
| --- | --- | --- |
| `reword` | None to files. Admits staged and unstaged edits and keeps them (H1) | Does not read the working tree. Runs during a merge and leaves `MERGE_HEAD` (P1) |
| `move-commits`, `squash-scattered` | Rewrites files where old and new tips differ. In practice that is `--onto`; the others keep the tree at HEAD | Clean tree including untracked; refuses an ignored file at a path the new tip adds (R3c) |
| `backups --apply` | Drops a backup ref | Only where another ref or a live worktree's HEAD reaches every commit; deletes at the value listed |

The backup is local. A clone and `push --all` do not carry it, `push --mirror` does (F7).
`backups` can never drop the ref of an ordinary rewrite, because nothing else holds the old commits
(H1b). That is known: `backup-refs-of-a-branch-merged-by-rebase-accumulate`.

**What a squash loses in the branch, though the backup keeps it.** Two authors gathered into one: the
second name is gone from the new commit, and neither the plan nor the result says so (A1). The body of a
`fixup!` commit is dropped; the plan shows the final message but does not mention the dropped text (A2).
Git's autosquash drops it too.

### Pool

| Operation | Destroys | Checks and refusals | Way back |
| --- | --- | --- | --- |
| `release` | Nothing at once. It ends the protection | Take id must match; judges all slots first. Does not look at contents or running processes, and prints only `released slot N` | Until the next take or prune |
| `release --force` | The same, for anyone's live lease | None beyond naming the slot. No warning in the output (W8b) | None once retaken |
| `take` (reused slot) | Edits, staged content, hidden edits, untracked, ignored, nested repositories, mutation record. Keeps the assigned `target/` | Identity both ways, ownership marker, lease, unfinished Git operation, locks, sparse checkout, per-worktree config, links, tracked files under `target/`; rechecks after the hook | Commits stay in the slot's HEAD reflog, which even `gc --prune=now` honours, until the slot is pruned or the entry expires (W1, F5). Staged blobs until gc. Unstaged and untracked: none |
| `prune --unused-for N` | Free slots whole, **and** scratch directories of released takes | Never a leased slot or a take with a lease. No plan, no confirmation, runs at once; no default age | None for scratch (W2). Slot commits dangle until gc (W1b) |
| `feature` | Nothing of others. Rollback removes its own worktree and branch | Exclusive directory, new branch only; keeps the checkout if hidden or changed content appears | n/a |
| removing a feature worktree | No verb. `git worktree remove`, `git branch -D` | Git refuses modified and untracked files. It does not refuse ignored files or hidden edits (W7, F3b, F4) | Branch commits stay until `branch -D`, which also deletes the branch reflog (F9) |

Help for take, release and prune does state the disposal. A nested worktree made inside a slot is also
removed, its uncommitted files with it (W10).

### Library functions

`move_ref`, `create_ref`, `delete_ref` carry an expected old value and `--no-deref`. `update_worktree` is
`read-tree -u -m`: Git refuses tracked edits it would overwrite and unignored untracked files, and
overwrites ignored ones. `remove_worktree` passes no force; `remove_slot` passes one, which a lock defeats.
`clean_untracked`, `detach_at` and `unreached_commit_since` have **no production caller** (searched
`crates` and `tools`). They are left from the time a take skipped slots that held work.

## 2. Left to the user or to Git

- **Reflog.** Rewrites write HEAD and branch entries with an empty message (H1, F8), so `git reflog` does
  not say which tool moved the branch. Backup refs have no reflog.
- **Garbage collection.** No tool runs it. The tools pass `gc.auto=0`, which has no effect (F15).
- **Ignored files.** Protected on the forward rewrite only. Not by the printed undo (known issue; it said
  "not measured"; U1 now measures it: the file is overwritten, exit 0). Not on feature removal, not in slots.
- **Hooks.** `reference-transaction` runs and can veto. `post-rewrite` does not run (G1), so tools that
  copy notes or metadata there are bypassed. `post-checkout` runs in takes and features and is rechecked.
- **Stash.** A stash made in a slot survives; it lives in the shared `refs/stash` (L1).
- **Who still uses a slot.** Nobody checks. Known: `release-could-name-what-still-runs-in-a-slot`.

## 3. Failure in the middle

| Killed between | Left behind | Consequence |
| --- | --- | --- |
| backup and branch move (K2) | An extra backup ref | Harmless. Rerun works and makes a second one |
| branch move and tree update (K1) | New branch, old index and files, no output about it | **D8.** Rerun says "nothing moves". Repair: `git read-tree -u -m <backup ref> HEAD` (K1r) |
| tree update failing (T1, R1, R3) | The same state, but backup and undo are printed, exit 1 | The one-line undo restores consistency (T1u) |
| klarch killed alone | Its Git child carries on and finishes (h3.log K1, K2) | State can change after the tool is gone |
| directory made, no worktree yet (Q1) | Empty numbered directory, a take with no record | Number unusable; scratch never pruned |
| worktree added, not marked (Q2) | A slot skipped on every take, prune exits 1 | Needs a hand |
| lease written, before reset or clean (Q3, Q4) | A leased slot; the new holder never got the id | Contents intact or half cleaned; `release <id>` works, the id is in `list` |
| lock created, text not written (Q3b, simulated) | "another tool" lease | Only `--force` ends it |
| `feature` before add (Q5b) | Empty directory | The name is refused as "already exists" for good, until removed by hand |
| slot state truncated (Q6) | Prune skips it; take repairs it | State files are not written atomically |
| stale `index.lock` in a slot (Q8) | Slot skipped by take and prune | Needs a hand |

The pool fails towards keeping things. The history rewrite is the one place where a kill leaves a state
that invites damage.

## 4. Two actors at once

| Case | Result |
| --- | --- |
| Commit lands during a rewrite (R4) | Kept, run exits 1 |
| Tracked edit during a rewrite, on a file it writes (R1) | Edit kept, branch moved, exit 1 |
| Same, on a file it does not write; or staged late (R2, R5b) | Kept |
| **Ignored** file created after the check at a path the new tip adds (R3b) | **Overwritten, exit 0.** Narrow window |
| Someone switches branch during a rewrite (R5) | The old-to-new change is applied to the *other* branch's checkout as staged changes, reported as success |
| Undo pasted after later work (U2) | First line refuses, second still runs, leaving a staged reversal of the base. The two printed lines are not joined by `&&` |
| Branch checked out in two worktrees (G4) | The other one shows staged reversals |
| 12 parallel takes, on an empty and on a free pool (C1, C2) | 12 distinct slots each time |
| Holder keeps working after release (W8) | Its edits vanish at the next take, then both share one directory |
| Lock taken by hand on a free slot (O1) | Take and prune leave it alone |
| **Slot as holder of a backup (BK2)** | `backups` counted a leased slot's HEAD as "held by another ref" and dropped the backup. The next take moved that HEAD and no ref held the commits. They survived only in the branch's reflog |

## 5. The same idea in several crates

| Idea | Where alike | Where different, and the visible reason |
| --- | --- | --- |
| Expected value before a ref write | rewrites, `backups`, feature rollback | None |
| Exclusive create | backup names, slot leases, directories | None |
| Refuse `GIT_INDEX_FILE` | all three | None |
| Clean tree | `worktree_clean` (history, gate) and `tracked_differs_from_head` (pool) | Only history uses `--no-optional-locks` |
| Hidden index entries | Pool and clean gate check them | **History does not.** No reason seen; known issue `a-hidden-edit-passes-the-clean-tree-check` |
| Ignored files | History refuses to overwrite them | Slots delete them (released by contract). Feature removal deletes them, with **no** reason visible |
| Commit no ref holds | History keeps a permanent ref | Pool discards. Reason: the release contract. Yet history trusts a pool slot's HEAD as a holder, and the two rules clash there |
| Plan first | Every history command | `prune` has none, though it deletes what cannot be recovered. No reason seen in code |
| Unexpected state | A single bad slot is skipped (lock, config, marker) | A branch in a slot, a missing locked slot (W4), or a stray directory in scratch (N2) stops the whole pool. Looks accidental: the errors come from the listing, before the per-slot check |

## 6. Facts about Git

`git-facts.sh` gives identical results on 2.40.0, 2.43.0 and 2.53.0 (Linux, default configuration,
files ref backend). Outputs in `logs/facts*.txt`; F15 is `gc.sh`, run on the same three.

| | Fact | Conditions |
| --- | --- | --- |
| F1 | `read-tree -u -m A B` refuses a file whose cached stat is stale though its content is unchanged. `update-index --refresh` or a plain `git status` first makes it pass; `git --no-optional-locks status` reports clean and does not | File differs between A and B |
| F2 | `read-tree -u -m` and `git checkout` overwrite an ignored untracked file; `read-tree` refuses an unignored one | Path added by B |
| F3 | An edit hidden by `assume-unchanged` or `skip-worktree` is absent from `git status`, `read-tree -u -m` refuses to overwrite it, `git worktree remove` without force **deletes** it | |
| F3c | `checkout --force` to the same commit restores an `assume-unchanged` file and leaves a `skip-worktree` one | |
| F4 | `git worktree remove` without force deletes ignored files | |
| F5 | A commit held only by a linked worktree's HEAD reflog survives `gc --prune=now`; not after `worktree remove` | Entry not expired |
| F6 | `git gc` keeps the record of a worktree whose directory is absent; `git worktree prune` drops it at once, and the directory, once back, is no longer a repository | Not locked; gc's default expiry (3 months, documented, not measured) |
| F7 | A ref under a custom prefix keeps commits from gc, has no reflog, and is carried by `push --mirror` but not by clone or `push --all` | `core.logAllRefUpdates` unset |
| F8 | `update-ref` on the checked-out branch adds HEAD and branch reflog entries with an empty message, and leaves index and files alone | |
| F9 | `git branch -D` deletes the branch's reflog | |
| F10 | `git clean -xdf` deletes ignored directories but skips linked worktrees; `-ffdx` deletes those too | |
| F11 | One `--force` does not remove a locked worktree, two do | |
| F12 | A staged blob survives `gc --prune=now` while in an index, not after a reset | |
| F13 | `worktree add -b` onto a non-empty path fails and leaves the new branch | |
| F14 | A failing `post-checkout` makes `worktree add` exit 1 with the worktree registered | |
| F15 | `update-ref`, `read-tree`, `hash-object -w`, `merge-tree`, `commit-tree`, `worktree add/remove/prune` and `checkout` start no automatic gc; `git commit` does | `gc.auto=1`, 800 loose objects. `mktree` was not run |

## Reproductions of the defects

**D1** (`h5.log` T1):
```sh
git switch topic; sleep 1.1; touch f        # f differs between topic's base and main
klarch history move-commits --onto main --base main          # --apply would succeed
klarch history move-commits --onto main --base main --apply  # not updated: Entry 'f' not uptodate; exit 1
```
`git rebase main` succeeds in the same state (T1b). Any tool that rewrites a tracked file with the same
bytes should do it (infer). Cause: `worktree_clean` uses `--no-optional-locks`, so nobody refreshes the
index that `read-tree` compares. The printed undo's `read-tree` fails the same way (T1e).
A refresh just before the check or the update is the obvious direction; I did not try it in the code.

**D2** (`p1.log` W3): take two agents, `git switch -c fix` in slot 1, then any `worktree` verb exits 2
with `slots/1 is not a live detached slot`. `git switch --detach` there repairs it (W3b). The error does
not say so.

**D3** (`p2.log` W9, `p5.log` N1): in a scratch directory, `git init trial; cd trial; klarch worktree
prune --unused-for 0` prints `removed take ...` for the outer project. `worktree feature` made its branch
in the outer repository. History commands do not have this problem: they start from Git's top level, and a
test covers it (`a_repository_nested_in_a_project_is_governed_by_no_manifest`).

**D4** `p1.log` W5. **D5** `p2.log` W6 and W6c, control W6b. **D6** `p4.log` A1.
**D7** `p2.log` W7. **D8** `h4.log` K1.

## 7. Compared with the design documents

### Statements the behaviour contradicts

| Statement | What happens |
| --- | --- |
| `design@worktree-pool@take-resets-slot`: a slot attached to a branch is refused, reported, and another is taken. Same in the README | The whole command fails (D2) |
| `design@worktree-pool@pool-holds-no-format-version`: missing ownership information costs "at most a skipped slot" | True of a slot's marker. A missing scratch or number reservation stops take, list and prune (N2, N1 in `p4.log`) |
| `design@history@report-before-apply`: a plan exiting 0 means `--apply` would succeed | False for a touched file (D1) and for a hidden edit (known) |
| `design@git@worktree-brought-to-the-new-tip-after-the-branch-moves`: `git status` prints nothing after a rewrite from a clean tree; Git refuses where a file *differs* | It also refuses where only the timestamp differs (D1) |
| `design@history@a-tree-changing-rewrite-needs-a-clean-tree...`: "the update after the move overwrites what it holds"; the clean check establishes no tracked edits would be lost | For tracked edits Git itself refuses (R1). What the check prevents is a failure after the move. Only ignored files are really overwritten. The Git component's record says this correctly, so the two disagree |
| `design@worktree-pool@feature-worktree-verb`: Git refuses to remove a worktree holding uncommitted content, so plain Git loses nothing | Not for ignored files or hidden edits (D7) |
| Comment in `take.rs` `new_slot`: an absent worktree loses its record "as to `git gc`" | gc waits; `worktree prune` does not (D5) |

### Behaviour that matters and is not explained

- The exposure of scratch to `git clean -xdf` (D4). `pool-location` weighs `cargo clean` against `target/`
  and never `git clean`, which its chosen place is open to.
- Why `prune` has no plan while history has one.
- That a slot's HEAD, disposable by contract, counts as a holder of a backup (BK2). The design says "any
  holder can move after the drop" but does not mention slots.
- The kill window of a rewrite and its repair (D8).
- The second author lost in a gather (D6). I found no mention of authors in the subject on gathering.
- Which directory the pool verbs act on when repositories nest (D3).

### Holds up

The backup before the move, compare-and-swap, `--no-deref`, exclusive leases, one force against a lock,
the post-hook recheck, and the reset of `skip-worktree` entries all behaved as described. The design also
says plainly that `gc.auto=0` changes nothing; F15 agrees.

## 8. Tests met on the way

Read, not mutated: judgements, not proofs. I did not read every test.

### Look manufactured or left over

| Test | Why | Lost by removing it |
| --- | --- | --- |
| `git/src/refs.rs` `every_writing_invocation_of_the_refs_turns_automatic_gc_off` | Repeats the argument list of three functions to protect an option with no effect | `--no-deref` on create is checked only here, as its own comment says. The expected-value arguments are covered by behaviour in `a_stale_move_...` |
| `git/src/worktree.rs` `the_worktree_update_runs_with_automatic_gc_off` | The same, one function | Nothing: `the_working_tree_is_brought_to_the_new_tip` covers the behaviour |
| `take.rs` `a_slot_holding_a_commit_a_ref_reaches_is_taken` | Its recorded mutation is in `unreached_commit_since`, which take no longer calls, so it cannot catch it | Nothing: `released_experiments_leave_only_the_assigned_cache` retakes a slot holding a commit **no** ref reaches |
| `take.rs` `a_slot_at_its_last_take_s_commit_that_no_ref_reaches_is_taken` | Tells apart cases the old skip policy distinguished | Little, same reason |
| `git/src/worktree.rs` `a_commit_made_on_a_detached_head...`, `a_commit_no_ref_reaches_is_given_only_past_since`, `the_clean_keeps_an_ignored_target...`, `the_clean_deletes_a_target_only_the_per_user...`, `a_detach_reads_an_option_shaped_value...` | Thorough tests of functions only tests call | Nothing if the functions go too. Decide on the functions first |
| `testing/tests/history_reword.rs` `a_rewrite_drops_no_backup_ref` | Guards against code nobody has a reason to write; names no mutation | A cheap check that two rewrites leave two backups |

Worth a look, less sure: `backups_never_select_a_symbolic_ref_or_a_ref_naming_no_commit` and
`a_symbolic_ref_or_a_head_into_the_backup_refs_holds_nothing` cover refs no tool creates. Someone would
have to make them by hand, but the failure would be a lost commit, so I would keep one.

Not manufactured, though they look odd: `a_lost_compare_and_swap_leaves_the_backup_ref_and_exits_1` and
`a_lock_after_verification_still_defeats_removal` place a real race.

### Protections that matter and have no test I could find

- The refusal of a **tracked** edit by a tree-changing rewrite. `a_dirty_tree_untracked_files_included...`
  uses only an untracked file.
- The branch where the tree update fails after the move: no test contains `not updated`.
- A touched file (D1), and an edit hidden by index flags, in a rewrite.
- That one bad slot does not stop the others. `branch_in_slot_directory_is_left_alone` pins the opposite
  for take; it rightly protects the files, and would need its expected error changed if D2 is repaired.
- That `prune` leaves other worktrees' records alone.
- That pool verbs stay in the repository they are run from.

## 9. Not covered

Windows, submodules in slots, the reftable backend, network filesystems, a crash of the machine rather
than a process, and `stage_generated` (the library's index write, used by `check --fix`), which I only
located. I did not measure how often D1 occurs in real use, or Git's default expiry times.
