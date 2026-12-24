# What the worktree pool does today, and whom each behaviour serves

Commit 6e6121841, debug build, Git 2.53.0, Cargo 1.98.0, Linux, 32 logical CPUs.

**How to read this.** "Ran" is an experiment in a new repository; the name in brackets (C1, G2...) is
its heading in `logs/`. "Mutated" means I took the guard out in my slot, ran the tests of `worktree-pool`
and `git`, and put it back (`mutate.py`, `logs/mutate.log`). "Read" means code only. "Infer" is marked.
I read the code and tests before the design. Code comments quote the design, so I was not blind to it.
I did not repeat what loss-today.md covers.

**Rerunning.** `t1.sh` to `t9.sh` source `lib.sh`, which needs `mkdir exp bin logs` and a `klarch` copied to
`bin/klarch`. `t7.sh` needs `bin/klarch-noguard`, built with the nine non-lock names removed from the list
in `slot_admin`. The binaries and trial repositories are deleted. `usage.py` rebuilds the 830 MB
`usage.json` that `usage2.py`, `usage3.py` and `q.py` read. `takes.py <common>/klarch` reads take records.

**One trial left its repository.** In E1 a `worktree list` ran in a trial directory without a manifest and
found the real project. The "built from another checkout" refusal stopped it. Nothing was done there.

## 0. What matters most

| | Finding | State |
| --- | --- | --- |
| P1 | A released slot left in the middle of a merge, cherry-pick, rebase or bisect is never taken or pruned again. The release contract says its contents are disposable | New. Ran C9 |
| P2 | One take at a commit that tracks a file under `target/` makes **every free slot** unusable for later takes | New. Ran C1 |
| P3 | In a clone with sparse checkout, or any `git config --worktree` setting, every take that needs a new slot fails, and leaves one more slot each time. With sparse checkout `feature` fails too and keeps its checkout and branch | New. Ran C4, C5 |
| P4 | `prune` on a slot holding a read-only directory reports "skipped", but Git has already forgotten the slot. It leaves `list`, and its files stay on disk with nothing pointing to them | New. Ran H1, J1 |
| P5 | `list` calls such slots `free`. The README says a slot no take can use has an `unusable:` line | New. Ran G5 |
| P6 | `list` shows `target 0 MB` for a project in a subdirectory, whatever its size | New. Ran B3 |
| P7 | The README tells people to run `klarch init child --vcs git` in scratch. It exits 2, because of the `Cargo.toml` the take put there. Only `--docs-only` works | New. Ran B1, B2 |
| P8 | The `git worktree prune` that `prune` runs is not needed for its slots, and the one in `take` has a harmless replacement. The open issue can be answered | Mutated, ran G4, J3, J6 |

P1 to P3 share a cause: a check from the time when a slot could hold something worth keeping, or one that
guards "the next assignment", now turns a disposable slot into one that needs a hand.
The README and the design do say that an unfinished operation, a sparse checkout and per-worktree
configuration skip a slot. Neither says that the slot stays lost, or that a sparse clone gets no slot at all.
None of P1 to P4 was found in real use. In local transcripts, the only skip outside trials was
"tracked files differ", on 6 December, under the policy since dropped.

## 1. The ordinary path

### Take, build, release, take again (ran A1, A1b)

| Step | Checks before writing | Prints | Leaves |
| --- | --- | --- | --- |
| `take --agent a --at C` | names, `GIT_INDEX_FILE`, commit, `target/` ignored where it runs, literal pool rule in the principal's `.gitignore`, nothing tracked under the pool | take id and commit, then per agent: slot, path, target, scratch, jobs. Warnings on stderr | worktree `slots/1`, detached and locked; `scratch/<id>/a/Cargo.toml`; under `.git/klarch/`: state `slots/1`, record `takes/<id>`, reservations `worktrees/1` and `scratch/<id>`; marker `klarch-slot-1` in the worktree's Git directory |
| build | none | Cargo's output | `target/` in the slot, and Cargo.lock if untracked |
| `release <id>` | id shape, take known, every named slot | one line per lease | the lock is gone, release times written. Everything else stays |
| second `release` | same | `no lease was ended: the slots named are free`, exit 1 | nothing |
| next `take` | per slot: lock, identity, private state, target path; reset; the same again; ignore question; clean | same as the first | same slot, same `target/`. The second build took 0.00 s |

Cost, in a copy of this repository with 1480 files: 0.38 s for one new slot, 0.65 s to reuse four.
A reuse of four starts about 290 Git processes (`cost.sh`). Time is no argument here. Complexity may be.

### A feature worktree (ran A3)

`feature feat/x` makes `features/feat+x` on a new branch and prints the path alone on the first line.
It leaves a reservation under `.git/klarch/features/`. No other verb knows the worktree. After
`git worktree remove` and `git branch -D`, the same name works again.

### What a caller has to know

- `--at` and `feature` default to HEAD **of the directory the command runs in**. From the principal checkout
  that is main, not your branch. Inside a slot it is the slot's own HEAD (E4).
- Only the take id ends the lease. A closed or full stdout therefore ends the take's leases.
- A `post-checkout` hook runs, and the clean comes **after** it. An ignored file the hook prepares, such as `.env`,
  is missing in a slot and present in a feature worktree (C3). Neither help nor README says so.
- Submodules are not filled in. If an agent does it, the slot is skipped as long as a take asks for a
  commit with another submodule revision (C6). `git worktree remove` refuses a feature worktree with submodules.
- Two projects in one repository share the slots. Each take deletes the other project's `target/` (E1).
- Every verb needs a readable manifest and a matching version pin, `release` too (E2).
- A bare clone with worktrees around it cannot use the pool (C7). The message says why.

## 2. Real use

From take records and local transcripts of this project and one other (`takes.py`, `usage2.py`).

| | This clone, 5 to 23 December | The other project |
| --- | --- | --- |
| Takes, agents | 383, 837 | 48, 192 |
| One agent per take | 299 | 24 |
| Largest take | 14 agents | 23 agents |
| Agents leased at once | 20, over at most 6 takes | 23, over 2 |
| Time held | median 5 min, 99% under 1.2 h, longest 27.8 h | median 7 min, longest 4.8 h, plus one abandoned on 18 December |
| Layout | every slot and most features in the old `.git/klarch/` place | every slot in the old place |

| Option | Use | Judgement |
| --- | --- | --- |
| `--at` | about 3 in 4 takes, 1 in 4 features | Needed |
| Several agents in one take | 84 of 383 takes here | Needed. Two or more takes in the same second happened, up to six |
| `name=kind` | 28 of 837 agents here, 15 of 192 there. The words were `review`, `build`, `full`, `mut`, probes | Almost unused, and not in the handbook. Most real takes give every agent one word or none, where it changes little. It has its own ordering rule and four tests |
| `take --json` | trials, and a few plain takes on 17 December | The design justifies it by saved workflows. None is left in the repository |
| `list --json` | only trials | No user found |
| `release <take> <slot>` | only trials | No user found. The lease check it carries matters only with it |
| `release --force` | once outside trials, on 6 December, for the 27.8 h lease a take had warned about 2 h earlier. Who authorised it was not checked | Needed. It is the only way out for a lease whose id is lost |
| job count | about two thirds of the prompts naming a slot or feature path mention jobs. Nearly all did from 6 to 15 December, 12 of 46 on 23 December (counted by pattern) | Used when the dispatch text asked for it. The handbook no longer mentions it |
| `prune` | never on a real pool. This one holds 383 takes and about 190 GB of builds | Its behaviour has had no real trial |

Commands are counted as typed, and records only where they still exist.

## 3. Each check: who needs it

### Earns its place

| Check | Realistic situation | If gone |
| --- | --- | --- |
| Exclusive lock, exclusive directory and id | Six takes in one second here | Two agents in one checkout |
| Pool rule and `target/` rule in the caller's checkout | A project's first take | Slots and reports show up as untracked files, and `git add -A` picks them up |
| Reset of hidden index entries | An agent experiments with `skip-worktree` | The next agent reads an edited file. Forced checkout alone leaves it. Mutated: one test fails |
| Marker `klarch-slot-<n>` | Someone makes a worktree by hand at a pool path | Their files are deleted |
| HEAD and tracked files compared after checkout | A hook edits files | A reviewer judges another tree |
| Clearing the mutation record | A killed mutation run | The next mutation run finds a stranger's record (infer) |
| Removing the worktree after a failing hook | `git-lfs` missing (E6) | An incomplete checkout is handed out later |
| Pool verbs refuse an enclosing project | A trial repository in scratch | Known, D3 of loss-today |

### Costs more than it protects

| Check | Why | Tried |
| --- | --- | --- |
| Refusing `MERGE_HEAD`, `CHERRY_PICK_HEAD`, `REVERT_HEAD` | A forced checkout clears them by itself (G1) | Without the check the slots were taken and `git status` was clean (`t7`). Only a test that borrows `config.worktree` as "some reason to skip" failed |
| Refusing `rebase-merge`, `BISECT_*` | A forced checkout does **not** clear these. The next agent would see a rebase in progress (`t7`). Clearing them would fit the contract better than refusing. `prune` has no reason to refuse any of them: `git worktree remove --force` works in every one of these states (G1) | Remedy not built |
| Refusing `config.worktree` | Git copies it from the principal into each new worktree (J2), so this refuses ordinary clones | Without the check C5 passes. Sparse checkout needs more, since the files stay hidden |
| Refusing a slot whose **old** index tracks `target/` | Asked before the reset, about content the reset replaces (P2). Asked after the reset, it is right to refuse the commit | Not built. All target checks removed at once: no test fails |
| Asking the `target/` rule **in the slot** | The clean names the target itself, so the build survives without the rule. What remains is that `git add -A` or our clean-tree checks in a disposable slot see the build. The price: no take at a commit older than the rule (G6). The first remedy offered, the project's `.gitignore`, cannot change an old commit. The second, `.git/info/exclude`, works | Mutated: three tests fail, all about the refusal itself |
| Refusing a symbolic link as pool directory | Someone with 190 GB of builds may want them on another disk (G3). It protects against a link nobody would plant | One test fails |

For a **feature** worktree the `target/` question is better founded, since `git worktree remove` would then
refuse. It has the same difficulty with old commits.

### Covered twice, or not reachable in practice

| Check | What covers it |
| --- | --- |
| `index.lock`, `HEAD.lock` in `slot_admin` | Git refuses the checkout itself (G1). For `prune`, `git worktree remove --force` ignores a stale lock, so there the check does decide something |
| Link at `target/` | The ignore question fails on it too (J4). The clean would remove the link without following it (G2) |
| Second listing after the clean | `git clean` already fails when it cannot delete (H1). Mutated: no test |
| Project prefix rules in `clean_slot` | Git itself supplies the prefix. Mutated: no test |
| Reservation file, asked in `slots()` | The marker decides reuse. The reservation serves number allocation against older binaries. Mutated: no test |
| `row.verify`, `prunable` | `slot_admin` and each other. Mutated one at a time: no test |
| `unexpected HEAD` before the first reset of a new slot | Only a hook that commits during `worktree add` |
| "ambiguous slot number" and "ambiguous scratch" | Reservations prevent both. If it did happen, one bad entry would still stop every verb (read) |
| Second "already exists" message of `feature` | An earlier check catches all but a race, so the helpful text about `/` and `+` is never seen (H2) |
| Agent names and take ids | Checked by the argument parser, the conversion and the library. Cheap |
| `GIT_INDEX_FILE` in `take` | The library refuses as well. The pool only words it better. No occurrence found |

The code for the old layout is **not** in this group. Version 0.12.0 still made slots under `.git/klarch/`,
and both pools I looked at live there. It can go once no such pool is left.

## 4. Text against behaviour

| Where | Says | Does |
| --- | --- | --- |
| README, scratch project | `klarch init child --vcs git` | Exits 2 (P7) |
| README, `list` | An unusable slot has an `unusable:` line | Only for a branch, a missing directory or an unverifiable registration (P5) |
| README, CLI README, help | "the size of its target directory" | 0 in a subdirectory project (P6) |
| `feature`, name taken | `a feature worktree already exists for a+b` | The one there is `a/b`. An empty or foreign directory gives the same text (H2, E3b) |
| `release <id>`, nothing held | `the slots named are free` | No slot was named |
| Skip messages | `inspect private Git state MERGE_HEAD` | Names neither the place nor a remedy |
| Stale lease warning | "`list` shows it" | Does not mention `release --force` or who decides. The other project has been warned since 18 December |
| `list`, leased slot whose directory is gone | `leased by cannot read the lease of slot 1: ...` | Reads as a holder's name (H3) |
| Crate changelog | "Next release" is empty | The root changelog has the new layout and the release contract. Whether the crate's file should too is the project's rule to apply |
| Handbook, review | A take prints a checkout, a build directory and a scratch directory | It prints a job count too, which nothing tells the reader to use |
| `worktree --help` | | The one-line summary of `feature` is about 100 words of failure cases |

The release contract is stated alike in help, README and handbook, and holds apart from P1 and P2.

## 5. Tests

91 unit tests pass. With `TMPDIR` inside a repository three tests of `git` fail
(`the_common_directory_is_...`, `a_worktree_prefix_is_...`, `a_directory_outside_a_worktree_...`).
`GIT_CEILING_DIRECTORIES` repairs them.

### Protect something a user cares about

- `released_experiments_leave_only_the_assigned_cache`: the contract in one scenario.
- `two_racing_takes_never_share_a_slot`: seen in use.
- `reset_clears_hidden_edits_and_index_flags`: the only test that notices.
- `replacing_a_slot_does_not_transfer_ownership`, `an_unreserved_checkout_is_never_cleaned`.
- `a_package_made_in_a_scratch_directory_leaves_the_main_workspace_unchanged`: runs Cargo.
- `a_slot_switched_to_a_branch_stops_no_other_slot`, `a_repository_inside_a_project_does_not_reach_its_pool`:
  guard repaired defects.
- `a_failure_of_git_after_it_made_a_slot_removes_its_worktree`: the missing `git-lfs` case.
- `prune_never_removes_a_take_directory_whose_take_holds_a_lease`.

### Incidental, duplicate or unreachable

| Test | Reason |
| --- | --- |
| `a_slot_at_its_last_take_s_commit_that_no_ref_reaches_is_taken`, `ownership_survives_expiry_of_the_take_record`, `a_take_at_a_commit_no_ref_reaches_takes_the_slots_it_makes` | They tell apart cases of the dropped skip policy. Nothing reads reachability now |
| `moved_head_survives_add` | A hook that commits during `worktree add` |
| `attached_slot_is_not_delivered`, `switched_feature_is_not_delivered` | A hook that moves HEAD to a branch at the same commit. `moved_head_blocks_delivery` covers the plausible neighbour |
| `redirected_slot_state_blocks_release_before_unlocking` | Someone replaces a state file inside `.git` by a link |
| `redirected_recovery_and_cache_paths_cannot_delete_external_content` | Passes with every target check removed, because the ignore question refuses first |
| `a_question_git_cannot_answer_in_the_new_worktree_removes_it_with_its_branch` | The project's directory was a symbolic link at the requested commit |
| `a_failure_of_git_after_it_made_a_slot_on_the_retry_removes_its_worktree` | A slot deleted by hand **and** a failing hook |
| `the_lines_of_list_show_each_slot_and_each_take` | Pins every word of output declared internal |
| `the_entries_with_a_kind_are_leased_first`, `a_kind_orders_its_slots_first_and_no_kind_prefers_none` | The two whole-take tests of kinds cover the visible effect. All four depend on keeping kinds |
| `list_and_prune_convert_their_fields`, `feature_converts_every_field`, `take_converts_every_field` | Field copies, also seen through the binary in `testing/tests/worktree.rs` |

`an_empty_directory_at_the_path_is_refused_and_no_branch_made` claims to catch `create_dir` made
`create_dir_all`. It no longer does. Comments also name `warn_stale_leases`, which is now
`warn_about_slots`, and a call in `closed_stdout.rs` that was reworded.

### No test

A slot with an unfinished operation, a commit that tracks `target/`, sparse checkout and
`config.worktree` as such, a submodule, a read-only directory, `list` in a subdirectory project, the
README's `init` command. That a take or prune leaves other worktrees' records alone.

## 6. Open issues

| Issue | Still accurate? |
| --- | --- |
| pruning-worktree-records-forgets-a-worktree-that-is-away | Yes, and its question has an answer. `git worktree remove` drops a slot's record even when the directory is gone (J3). The call in `prune` only clears records of worktrees an agent nested **inside** a slot (J6). Without it no test fails. In `take`, `git worktree add --force` on the one path replaces it: an absent worktree kept its record (G4b), no test failed, and a single force does not override a lock (Git's message in H3) |
| two-branch-names-share-one-directory | Yes (K1) |
| the-job-count-divides-one-take | Yes, now measurable. The printed counts of takes held together reached 192 on 32 CPUs, and exceeded 32 for about 12 hours in all. This counts permission, not builds |
| git-in-scratch-reaches-the-principal-checkout | Yes (K2) |
| release-could-name-what-still-runs | Yes. Nothing built |
| removing-a-feature-worktree-deletes-ignored-files, git-clean-deletes-reports | Yes, per loss-today. Not repeated |
| a-session-lists-every-skill-again | Not checked. It needs a project with skills |

None is obsolete.

## 7. Facts worth keeping as findings

| Fact | Status |
| --- | --- |
| `git checkout --force --detach` clears an unfinished merge, cherry-pick and revert, and leaves an unfinished rebase and bisect | Ran G1 |
| `git worktree remove --force` works in all of those states and with a stale `index.lock` | Ran G1 |
| `git worktree remove --force` that cannot delete a directory exits 255, has dropped the record and leaves the files | Ran J1 |
| `git worktree add` copies `config.worktree` and the sparse state of the worktree it runs in | Ran J2, C4 |
| `git worktree remove` on an absent directory drops its record. `add` refuses a missing registered path, and `add --force` accepts it unless locked | Ran J3, G4, H3 |
| `git clean -ffdx` deletes a nested worktree and leaves its record | Ran J6 |
| `git check-ignore target` misses a `/target/` rule while the directory is absent. `target/` finds it. Through a link it fails with exit 128 | Ran J4, J5 |
| `git worktree remove` refuses a worktree with a filled submodule | Ran C6 |
| `git worktree add -b x -- <dir>/@` exits 255 and leaves the branch. Onto a non-empty path it fails and leaves the branch | Ran K3, K4 |
| `git worktree add` accepts an existing empty directory | Ran K4 |
| Cargo searches upwards for a workspace. A package copied into scratch without a `[workspace]` of its own is refused; `cargo new` there is added to the scratch workspace | Ran B2b |
| `cargo klarch` in a scratch directory exits 101 | Ran |
| Exclusive creation over a directory reports "access denied" on Windows | Record only. Not checked |

All on Git 2.53.0 and Linux alone.

## 8. The current design subjects

### False today

| Subject | Statement | Finding |
| --- | --- | --- |
| `take-resets-slot` | A slot that fails a check is skipped "and a later take reclaims it again" | Not for P1, P2, a read-only directory or a stale lock |
| same | An unfinished operation "could change the next assignment" | True of rebase and bisect only |
| `pool-holds-no-format-version` | `take` skips a slot whose state or take record it cannot read | True of legacy slots. Otherwise take reads the marker alone and rewrites the state |
| `take-output` | A saved workflow takes the JSON whole as its arguments | No such workflow is left |
| `clean-under-the-pin` | "The review's invariants ask a reviewer for a target directory the project's ignore rules cover" | I found no such passage in the handbook or the roles |
| `pool-location` | "The adversarial reviewer receives this instruction" about Cargo configuration | There is no such role, and I found no such instruction in the current ones. The advice itself holds, and nobody receives it |
| `feature-worktree-verb` | Plain Git loses nothing after the checks | Known, D7 |

### Matters less than its length

- `clean-under-the-pin`: 60 lines for a question whose first reason is gone. Most of it is about which record
  holds the ask.
- `kind-is-a-preference`: argues against fixed classes. The open question is whether anyone needs kinds.
- `scratch-in-command`, `warnings-on-stderr`, `take-output`: one behaviour, "what a take prints and where".
- `feature-worktree-takes-no-hook-input`: a mode nobody has. It keeps the owner's condition for reopening.
- `clean-keeps-ignored-paths` and `take-deletes-unignored-untracked-files` describe one command. Their
  identifiers say the opposite of what happens now, since ignored files are deleted.
- `feature-worktrees-under-the-common-directory`: they no longer are.
- `pool-depends-on-git-alone`: true. It serves a contributor's build time.

### Holds, and a reader needs it

`slot-persistence`, `slot-lease`, `slot-naming`, `release-names-its-take`, `scratch-per-agent-of-a-take`,
`scratch-holds-a-workspace-of-its-own`, `the-pool-is-the-repository-s-own`,
`a-failed-feature-run-leaves-nothing-of-its-own`, and `build-jobs-bound` with its own admission that the
count was not shown to prevent the failure.

### Behaviour no subject explains

- The clean comes after the hook, so a hook cannot prepare a slot.
- That the pool does not work in a sparse clone. Submodules, bare clones, and several projects in one repository.
- Every verb depends on a readable manifest and a matching pin.
- When the old layout may be dropped.

## 9. Not covered

Windows and macOS, other Git versions, network filesystems, a full disk, and whether a repair of P1 to P4
is wanted. I built none of them beyond the mutations named. The owner's reasons are for the other report:
"no user found" here means none in local transcripts and records.
